//! Input physics in logical points and monotonic seconds. Motion preferences affect
//! decoration only, never precision, hover safety, or the commit point of a drag.
use crate::Tickable;
pub use rune_headless::MenuAimTracker;
use std::collections::VecDeque;
#[derive(Debug, Clone, Copy)]
pub enum Input {
    Mouse,
    Pen,
    Touch,
}
impl Input {
    pub(crate) fn from_drag(d: &rune::Drag) -> Self {
        if d.touch {
            Self::Touch
        } else if d.pointer_kind() == rune::PointerKind::Pen {
            Self::Pen
        } else {
            Self::Mouse
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DragOutcome {
    Click,
    Drag(f32),
    Commit(f32),
    Rollback(f32),
    Reset(f32),
}
/// A one-axis gesture. Feed cumulative displacement, not successive offsets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragDeadband {
    origin: f32,
    threshold: f32,
    crossed: bool,
    previous: f32,
    raw: f32,
    units: f32,
    value: f32,
}
impl DragDeadband {
    pub fn start(origin: f32, input: Input) -> Self {
        Self {
            origin,
            threshold: match input {
                Input::Mouse => 3.,
                Input::Pen => 2.,
                Input::Touch => 8.,
            },
            crossed: false,
            previous: 0.,
            raw: origin,
            units: 1.,
            value: origin,
        }
    }
    pub fn units_per_point(mut self, units: f32) -> Self {
        if units.is_finite() && units > 0. {
            self.units = units;
        }
        self
    }
    pub fn update(
        &mut self,
        delta: f32,
        fine: bool,
        detents: &[Detent],
        bypass: bool,
    ) -> Option<DragOutcome> {
        self.scaled(delta, if fine { 0.1 } else { 1. }, detents, bypass)
    }
    pub(crate) fn scaled(
        &mut self,
        delta: f32,
        scale: f32,
        detents: &[Detent],
        bypass: bool,
    ) -> Option<DragOutcome> {
        if !delta.is_finite() {
            return None;
        }
        if !self.crossed {
            if delta.abs() < self.threshold {
                return None;
            }
            self.previous = self.threshold.copysign(delta);
            self.crossed = true;
        }
        self.raw += (delta - self.previous) * scale * self.units;
        self.previous = delta;
        self.value =
            nearest(self.raw, detents, bypass, self.units).map_or(self.raw, |i| detents[i].value);
        Some(DragOutcome::Drag(self.value))
    }
    /// For a handle anchored to the pointer, ease the dead zone back in over
    /// the next 12pt so a long drag tracks 1:1 without jumping at latch.
    pub(crate) fn handle_value(&self) -> f32 {
        let travel = self.raw - self.origin;
        self.raw + self.threshold * (travel / 12.).clamp(-1., 1.)
    }
    pub fn finish(self, cancelled: bool, double_click_default: Option<f32>) -> DragOutcome {
        if cancelled {
            DragOutcome::Rollback(self.origin)
        } else if self.crossed {
            DragOutcome::Commit(self.value)
        } else {
            double_click_default.map_or(DragOutcome::Click, DragOutcome::Reset)
        }
    }
}
impl Tickable for DragDeadband {}
#[derive(Debug, Clone, Copy)]
pub struct Detent {
    pub value: f32,
    pub capture_pt: f32,
    pub label: &'static str,
}
impl Tickable for Detent {}
fn nearest(raw: f32, detents: &[Detent], bypass: bool, units: f32) -> Option<usize> {
    if bypass {
        return None;
    }
    let dist = |i: usize| (raw - detents[i].value).abs();
    (0..detents.len())
        .filter(|&i| dist(i) <= detents[i].capture_pt * units)
        .min_by(|&a, &b| dist(a).total_cmp(&dist(b)))
}
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Hitstop {
    snap: Option<usize>,
    until: Option<f64>,
    wake: Option<f64>,
    pub pulse: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct SnapResult {
    pub value: f32,
    pub snapped_to: Option<usize>,
    pub just_snapped: bool,
    pub pulse: f32,
}
impl Hitstop {
    const DURATION: f64 = 0.075;
    pub fn evaluate(
        &mut self,
        raw: f32,
        detents: &[Detent],
        bypass: bool,
        now: f64,
        reduced_motion: bool,
    ) -> SnapResult {
        self.evaluate_scaled(raw, detents, bypass, now, reduced_motion, 1.)
    }
    /// Convert the capture and release radii from screen points into domain values.
    pub fn evaluate_scaled(
        &mut self,
        raw: f32,
        detents: &[Detent],
        bypass: bool,
        now: f64,
        reduced_motion: bool,
        units_per_point: f32,
    ) -> SnapResult {
        let units = if units_per_point.is_finite() && units_per_point > 0. {
            units_per_point
        } else {
            1.
        };
        let snap = self
            .snap
            .filter(|&i| {
                !bypass
                    && detents.get(i).is_some_and(|d| {
                        let release_pt = d.capture_pt + (d.capture_pt * 0.5).max(1.);
                        (raw - d.value).abs() <= release_pt * units
                    })
            })
            .or_else(|| nearest(raw, detents, bypass, units));
        let just_snapped = snap.is_some() && snap != self.snap;
        self.snap = snap;
        if reduced_motion || !now.is_finite() {
            self.until = None
        } else if just_snapped {
            self.until = Some(now + Self::DURATION)
        }
        self.advance(now);
        SnapResult {
            value: snap.map_or(raw, |i| detents[i].value),
            snapped_to: snap,
            just_snapped,
            pulse: self.pulse,
        }
    }
}
impl Tickable for Hitstop {
    fn deadline(&self) -> Option<f64> {
        self.wake
    }
    fn advance(&mut self, now: f64) -> bool {
        let old = self.pulse;
        self.until = self.until.filter(|&t| t > now);
        self.wake = self.until.map(|_| now);
        self.pulse = self
            .until
            .map_or(0., |t| ((t - now) / Self::DURATION).min(1.) as f32);
        old != self.pulse
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Preview,
    Destructive,
}
/// Grace begins on the falling edge only. Destructive actions always require a live hit.
#[derive(Debug, Default)]
pub struct CoyoteTime {
    inside: bool,
    until: Option<f64>,
    duration: f64,
}
impl CoyoteTime {
    pub fn new(seconds: f64) -> Self {
        Self {
            duration: seconds.clamp(0., 0.5),
            ..Default::default()
        }
    }
    pub fn update(&mut self, inside: bool, now: f64) {
        if inside {
            self.until = None
        } else if self.inside && self.duration > 0. {
            self.until = Some(now + self.duration)
        }
        self.inside = inside;
        self.advance(now);
    }
    pub fn allows(&self, intent: Intent, now: f64) -> bool {
        self.inside || (intent == Intent::Preview && self.until.is_some_and(|t| now < t))
    }
}
impl Tickable for CoyoteTime {
    fn deadline(&self) -> Option<f64> {
        self.until
    }
    fn advance(&mut self, now: f64) -> bool {
        if self.until.is_some_and(|t| now >= t) {
            self.until = None;
            true
        } else {
            false
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub struct SafeTriangle {
    pub apex: [f32; 2],
    pub target_a: [f32; 2],
    pub target_b: [f32; 2],
    pub expires_at: f64,
}
impl SafeTriangle {
    pub fn contains(&self, p: [f32; 2], now: f64) -> bool {
        let cross = |a: [f32; 2], b: [f32; 2], q: [f32; 2]| {
            (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])
        };
        let (a, b, c) = (self.apex, self.target_a, self.target_b);
        let area = cross(a, b, c);
        now < self.expires_at
            && area.abs() > f32::EPSILON
            && [cross(a, b, p), cross(b, c, p), cross(c, a, p)]
                .iter()
                .all(|v| *v * area >= 0.)
    }
    pub fn approaching(&self, p: [f32; 2], velocity: [f32; 2], now: f64) -> bool {
        self.contains(p, now)
            && (0..2)
                .map(|i| velocity[i] * ((self.target_a[i] + self.target_b[i]) * 0.5 - self.apex[i]))
                .sum::<f32>()
                > 0.
    }
}
impl Tickable for SafeTriangle {}
#[derive(Debug)]
pub struct HoverIntent<K> {
    pub open_delay: f64,
    pub close_delay: f64,
    pub max_open_speed: f32,
    open: Option<K>,
    sample: Option<([f32; 2], f64)>,
    pending: Option<(Option<K>, f64)>,
}
impl<K> Default for HoverIntent<K> {
    fn default() -> Self {
        Self {
            open_delay: 0.24,
            close_delay: 0.09,
            max_open_speed: 500.,
            open: None,
            sample: None,
            pending: None,
        }
    }
}
impl<K: PartialEq> HoverIntent<K> {
    pub fn open(&self) -> Option<&K> {
        self.open.as_ref()
    }
    pub(crate) fn cancel_pending(&mut self, key: &K) {
        self.pending.take_if(|(k, _)| k.as_ref() == Some(key));
    }
    pub fn cancel(&mut self) {
        self.pending = None;
        self.open = None
    }
    /// The trigger and its card report the same key. A fast flyover restarts dwell.
    pub fn update(&mut self, target: Option<K>, speed: f32, now: f64) {
        if !now.is_finite() || !speed.is_finite() {
            return;
        }
        if target == self.open {
            self.pending = None;
            return;
        }
        let opening = target.is_some();
        let fast = opening && speed.abs() > self.max_open_speed;
        if !fast && self.pending.as_ref().is_some_and(|(k, _)| *k == target) {
            return;
        }
        self.pending = Some((
            target,
            now + if opening && (fast || self.open.is_none()) {
                self.open_delay
            } else {
                self.close_delay
            },
        ));
    }
    /// Hold the current child while crossing siblings. Rune owns menu geometry and
    /// the maximum stall duration; use SafeTriangle for freely positioned previews.
    pub fn menu_move(
        &mut self,
        aim: &mut MenuAimTracker,
        parent: &str,
        child: &str,
        point: [f32; 2],
        target: Option<K>,
        now: f64,
    ) {
        if !now.is_finite() {
            return;
        }
        let speed = self
            .sample
            .replace((point, now))
            .filter(|(_, t)| now > *t)
            .map_or(0., |([x, y], t)| {
                (point[0] - x).hypot(point[1] - y) / (now - t) as f32
            });
        aim.record_pointer_move(parent, None, point, now);
        self.update(target, speed, now);
        if self.open.is_some()
            && let Some(delay) = aim.remaining_grace(parent, child, now)
            && let Some((_, due)) = &mut self.pending
        {
            *due = due.max(now + delay.as_secs_f64())
        }
    }
}
impl<K> Tickable for HoverIntent<K> {
    fn deadline(&self) -> Option<f64> {
        self.pending.as_ref().map(|(_, t)| *t)
    }
    fn advance(&mut self, now: f64) -> bool {
        if let Some((k, _)) = self.pending.take_if(|(_, t)| now >= *t) {
            self.open = k;
            true
        } else {
            false
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct StickToBottom {
    pub enabled: bool,
    pub at_bottom: bool,
    pub unseen_count: usize,
}
impl Tickable for StickToBottom {}
#[derive(Debug, Clone, PartialEq)]
pub enum ScrollIntent {
    Bottom,
    Offset(f32),
    Reveal(String),
}
#[derive(Default, Debug)]
pub struct ScrollAnchor {
    pub sticky: StickToBottom,
    scope: Option<String>,
    positions: VecDeque<(String, f32, StickToBottom)>,
    pending: Option<(u64, ScrollIntent)>,
    revision: u64,
}
impl ScrollAnchor {
    fn request(&mut self, intent: ScrollIntent) {
        self.revision = self.revision.wrapping_add(1);
        self.pending = Some((self.revision, intent))
    }
    pub fn pending(&self) -> Option<&(u64, ScrollIntent)> {
        self.pending.as_ref()
    }
    pub fn complete(&mut self, revision: u64) -> bool {
        self.pending.take_if(|(r, _)| *r == revision).is_some()
    }
    pub fn reveal(&mut self, id: impl Into<String>) {
        self.request(ScrollIntent::Reveal(id.into()))
    }
    pub fn user_scroll(&mut self, y: f32, max_y: f32, wheel_up: bool) {
        self.scope.get_or_insert_with(String::new);
        self.pending = None;
        self.sticky.at_bottom = max_y <= 0. || (!wheel_up && y >= max_y - 1.5);
        if self.sticky.at_bottom {
            self.sticky.unseen_count = 0
        }
    }
    pub fn appended(&mut self, n: usize) {
        if !self.sticky.enabled || n == 0 {
            return;
        }
        if self.sticky.at_bottom && !matches!(self.pending, Some((_, ScrollIntent::Reveal(_)))) {
            self.request(ScrollIntent::Bottom)
        } else {
            self.sticky.unseen_count = self.sticky.unseen_count.saturating_add(n)
        }
    }
    pub fn jump_to_bottom(&mut self) {
        self.sticky.at_bottom = true;
        self.sticky.unseen_count = 0;
        self.request(ScrollIntent::Bottom)
    }
    pub fn switch_scope(&mut self, next: impl Into<String>, current_y: f32) {
        let next = next.into();
        if self.scope.as_ref() == Some(&next) {
            return;
        }
        let restored = self
            .positions
            .iter()
            .position(|(k, _, _)| k == &next)
            .and_then(|i| self.positions.remove(i));
        if let Some(old) = self.scope.replace(next) {
            if self.positions.len() >= 128 {
                self.positions.pop_front();
            }
            self.positions.push_back((old, current_y, self.sticky));
        }
        let (_, y, sticky) = restored.unwrap_or_else(|| {
            (
                String::new(),
                0.,
                StickToBottom {
                    enabled: self.sticky.enabled,
                    at_bottom: self.sticky.enabled,
                    unseen_count: 0,
                },
            )
        });
        self.sticky = sticky;
        self.request(if sticky.enabled && sticky.at_bottom {
            ScrollIntent::Bottom
        } else {
            ScrollIntent::Offset(y)
        })
    }
}
impl Tickable for ScrollAnchor {}
#[cfg(test)]
mod tests {
    use super::*;
    const D: [Detent; 1] = [Detent {
        value: 10.,
        capture_pt: 2.,
        label: "Default",
    }];
    #[test]
    fn drag_latches() {
        let mut d = DragDeadband::start(2., Input::Touch);
        assert_eq!(d.update(5., false, &D, false), None);
        assert_eq!(d.finish(false, Some(4.)), DragOutcome::Reset(4.));
        assert_eq!(
            d.update(17., false, &D, false),
            Some(DragOutcome::Drag(10.))
        );
        d.update(9., false, &D, false);
        assert_eq!(d.finish(false, None), DragOutcome::Commit(3.));
        assert_eq!(d.finish(true, None), DragOutcome::Rollback(2.))
    }
    #[test]
    fn live_precision_and_hysteresis() {
        let mut d = DragDeadband::start(0., Input::Touch).units_per_point(0.01);
        assert_eq!(d.update(8., false, &[], false), Some(DragOutcome::Drag(0.)));
        d.update(108., false, &[], false);
        d.update(109., true, &[], false);
        assert!((d.value - 1.001).abs() < 1e-5);
        let mut h = Hitstop::default();
        h.evaluate(10., &D, false, 0., false);
        assert_eq!(h.evaluate(12.8, &D, false, 0.004, false).value, 10.);
        assert!(h.evaluate(15., &D, false, 0.008, false).pulse > 0.);
        assert!(h.advance(0.012));
    }
    #[test]
    fn bounded_sticky_scopes() {
        let mut s = ScrollAnchor::default();
        s.sticky.enabled = true;
        s.switch_scope("room", 0.);
        assert!(s.positions.is_empty() && s.sticky.at_bottom);
        s.user_scroll(0., 0., true);
        s.appended(5);
        assert_eq!(s.sticky.unseen_count, 0);
        for i in 0..200 {
            s.switch_scope(i.to_string(), 0.);
        }
        assert_eq!(s.positions.len(), 128);
    }
    #[test]
    fn snap_and_sleep() {
        let mut h = Hitstop::default();
        assert!(h.evaluate(9., &D, false, 0., false).just_snapped);
        assert!(h.advance(0.04));
        assert!(h.pulse > 0.);
        assert!(h.advance(0.1));
        assert_eq!(h.deadline(), None);
        assert_eq!(h.evaluate(9., &D, true, 0.2, false).value, 9.);
        assert_eq!(h.evaluate(9., &D, false, 0.3, true).value, 10.);
        assert_eq!(h.deadline(), None)
    }
    #[test]
    fn grace() {
        let mut g = CoyoteTime::new(0.1);
        g.update(true, 0.);
        g.update(false, 1.);
        g.update(false, 1.05);
        assert!(g.allows(Intent::Preview, 1.05));
        assert!(!g.allows(Intent::Destructive, 1.05));
        assert!(g.advance(1.1));
        assert_eq!(g.deadline(), None)
    }
    #[test]
    fn corridor() {
        let t = SafeTriangle {
            apex: [0., 0.],
            target_a: [10., -5.],
            target_b: [10., 5.],
            expires_at: 1.,
        };
        assert!(t.approaching([5., 2.], [1., 0.], 0.));
        assert!(!t.approaching([5., 2.], [-1., 0.], 0.));
        assert!(!t.contains([5., 2.], 1.));
        let mut h = HoverIntent::default();
        h.update(Some(1), 0., 0.);
        h.update(Some(1), 700., 0.2);
        assert!(!h.advance(0.3));
        assert!(h.advance(0.5));
        h.update(None, 0., 0.6);
        h.update(Some(1), 0., 0.65);
        assert_eq!(h.deadline(), None);
        assert_eq!(h.open(), Some(&1))
    }
    #[test]
    fn scroll_supersession() {
        let mut s = ScrollAnchor::default();
        s.sticky.enabled = true;
        s.jump_to_bottom();
        s.user_scroll(50., 50., true);
        s.appended(3);
        assert_eq!(s.sticky.unseen_count, 3);
        s.reveal("a");
        let old = s.pending().unwrap().0;
        s.reveal("b");
        assert!(!s.complete(old));
        s.user_scroll(25., 50., false);
        assert!(s.pending().is_none());
        s.switch_scope("2", 25.);
        s.switch_scope("", 0.);
        assert_eq!(s.pending().unwrap().1, ScrollIntent::Offset(25.));
        s.user_scroll(50., 50., false);
        s.appended(1);
        assert_eq!(s.pending().unwrap().1, ScrollIntent::Bottom)
    }

    #[test]
    fn submenu_diagonal_uses_bounded_native_grace() {
        let mut tracker = MenuAimTracker::default();
        tracker.record_layout("menu", [20., 40., 160., 220.]);
        tracker.record_layout("sub", [180., 60., 160., 120.]);
        tracker.sync_open_submenu("menu", Some("sub"));
        let mut hover = HoverIntent::default();
        hover.update(Some(1), 0., 0.);
        hover.advance(0.3);
        hover.menu_move(&mut tracker, "menu", "sub", [60., 72.], Some(1), 1.);
        hover.menu_move(&mut tracker, "menu", "sub", [90., 90.], None, 1.05);
        assert!(!hover.advance(1.145));
        assert!(hover.advance(1.16));
        assert_eq!(hover.deadline(), None);
    }
}
