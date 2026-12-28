//! Floating surfaces share the runtime's collision solver, focus return and menu aim tracker.
//! Keep one TooltipGroup per toolbar and a HoverPath per citation stack. Pass the frame's
//! monotonic clock when building; callbacks schedule just the next deadline, never a poll.
use crate::{Paint, SurfaceLevel, Tickable, physics::HoverIntent};
use rune::{El, PointerPress, Tx};
pub use rune_kit::{MenuEntry as ContextEntry, MenuItem as ContextItem, Placement, Popover};

#[derive(Default, Debug)]
pub struct TooltipGroup {
    target: Option<(String, f64)>,
    warm_until: Option<f64>,
    wake: Option<f64>,
    focused: Option<String>,
    leave: Option<f64>,
}
impl TooltipGroup {
    pub fn visible(&self, key: &str, now: f64) -> bool {
        self.target
            .as_ref()
            .is_some_and(|(id, at)| id == key && now >= *at && self.leave.is_none_or(|t| now < t))
    }
    fn change(&mut self, key: &str, inside: bool, now: f64) -> Option<f64> {
        if !now.is_finite() || self.focused.is_some() {
            return None;
        }
        self.advance(now);
        if inside {
            self.leave = None;
            let warm = self.warm_until.is_some_and(|t| now <= t)
                || self.target.as_ref().is_some_and(|(_, at)| now >= *at);
            let at = if warm { now } else { now + 0.45 };
            self.target = Some((key.to_owned(), at));
            self.wake = (!warm).then_some(at);
            return self.wake;
        }
        if self.visible(key, now) {
            self.warm_until = Some(now + 0.32);
            self.leave = Some(now + 0.12);
            return self.leave;
        }
        self.dismiss(key);
        None
    }
    fn dismiss(&mut self, key: &str) {
        if self.target.as_ref().is_some_and(|(id, _)| id == key) {
            self.target = None;
            self.wake = None;
            self.leave = None;
            self.focused = None;
        }
    }
}
impl Tickable for TooltipGroup {
    fn deadline(&self) -> Option<f64> {
        self.leave.or(self.wake)
    }
    fn advance(&mut self, now: f64) -> bool {
        if self.leave.is_some_and(|t| now >= t) {
            self.target = None;
            self.leave = None;
            self.wake = None;
            return true;
        }
        self.wake.take_if(|t| now >= *t).is_some()
    }
}
pub struct Tooltip<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub group: &'a TooltipGroup,
    pub now: f64,
}
impl Tooltip<'_> {
    pub fn build<S: 'static>(
        self,
        p: Paint,
        trigger: El,
        access: impl Fn(&mut S) -> &mut TooltipGroup + Copy + 'static,
        layer: &mut Vec<El>,
    ) -> El {
        self.placed(p, trigger, access, layer, Placement::Bottom)
    }
    pub fn placed<S: 'static>(
        self,
        p: Paint,
        trigger: El,
        access: impl Fn(&mut S) -> &mut TooltipGroup + Copy + 'static,
        layer: &mut Vec<El>,
        placement: Placement,
    ) -> El {
        let id = self.key.to_owned();
        let close = id.clone();
        let focus = id.clone();
        let trigger = trigger
            .chain_on_hover_change_handler(rune::BoolHandler::new(move |s: &mut S, over, tx| {
                if let Some(at) = access(s).change(&id, over, tx.clock()) {
                    tx.wake_at(at);
                }
            }))
            .chain_on_focus_change(move |s: &mut S, on, tx| {
                if on {
                    let group = access(s);
                    group.focused = Some(focus.clone());
                    group.wake = None;
                    group.leave = None;
                    group.target = Some((focus.clone(), tx.clock()))
                } else {
                    access(s).dismiss(&focus)
                }
            });
        let before = layer.len();
        let trigger = rune_kit::Tooltip::new(self.key)
            .placement(placement)
            .trigger(trigger)
            .text(p.k, self.label)
            .open(self.group.visible(self.key, self.now))
            .on_escape(move |s: &mut S, _| access(s).dismiss(&close))
            .build(p.k, layer);
        if layer.len() > before
            && let Some(tip) = layer.pop()
        {
            let key = self.key.to_owned();
            layer.push(tip.on_hover_change(move |s: &mut S, on, tx| {
                if let Some(t) = access(s).change(&key, on, tx.clock()) {
                    tx.wake_at(t);
                }
            }));
        }
        trigger
    }
}

/// Each depth owns a single sibling. Descendant entry cancels pending ancestor dismissal;
/// crossing the gap into a child does not destroy the parent card.
#[derive(Default, Debug)]
pub struct HoverPath {
    cards: Vec<(String, Option<f64>)>,
    transit: Option<Transit>,
    intent: HoverIntent<(usize, String)>,
    focused: Option<(usize, String)>,
}

#[derive(Debug)]
struct Transit {
    depth: usize,
    previous: [f32; 2],
    last: [f32; 2],
    at: f64,
}
impl Transit {
    // Aim at the near edge of the actual, collision-resolved card. A slow diagonal
    // approach gets extra time, but never a permanent hold if the pointer stops.
    fn approaching(&self, [x, y, w, h]: [f32; 4], now: f64) -> bool {
        let [a, b] = self.previous;
        let (target_a, target_b) = if a < x || a > x + w {
            let edge = a.clamp(x, x + w);
            ([edge, y - 4.], [edge, y + h + 4.])
        } else {
            let edge = b.clamp(y, y + h);
            ([x - 4., edge], [x + w + 4., edge])
        };
        crate::physics::SafeTriangle {
            apex: self.previous,
            target_a,
            target_b,
            expires_at: self.at + 0.12,
        }
        .approaching(self.last, [self.last[0] - a, self.last[1] - b], now)
    }
}
impl HoverPath {
    /// Zero keeps immediate inline references; ordinary previews wait for intent.
    pub fn open_delay(mut self, seconds: f64) -> Self {
        if seconds.is_finite() {
            self.intent.open_delay = seconds.max(0.);
        }
        self
    }
    fn dwell(&mut self, d: usize, key: &str, on: bool, speed: f32, now: f64) -> Option<f64> {
        if !now.is_finite() {
            return None;
        }
        if on && self.intent.open_delay == 0. {
            return self.change(d, key, true, now);
        }
        if on && !self.visible(d, key, now) {
            self.intent.update(Some((d, key.into())), speed, now);
            return self.intent.deadline();
        }
        if !on && !self.visible(d, key, now) {
            self.intent.cancel_pending(&(d, key.into()));
            return None;
        }
        if !on && self.focused.as_ref().is_some_and(|(depth, _)| *depth >= d) {
            return None;
        }
        self.change(d, key, on, now)
    }
    /// Open a citation from a command or restored reading position.
    pub fn open(&mut self, depth: usize, key: &str, now: f64) {
        self.change(depth, key, true, now);
    }
    /// Forward the host poll so a scheduled close invalidates the view exactly once.
    pub fn tick(&mut self, now: f64) -> bool {
        if self.intent.advance(now)
            && let Some((depth, key)) = self.intent.open().cloned()
        {
            self.change(depth, &key, true, now);
            return true;
        }
        let Some(depth) = self
            .cards
            .iter()
            .position(|(_, at)| at.is_some_and(|t| now >= t))
        else {
            return false;
        };
        self.close_from(depth);
        true
    }
    pub fn peel(&mut self) -> bool {
        let Some(depth) = self.cards.len().checked_sub(1) else {
            return false;
        };
        self.close_from(depth);
        true
    }
    pub fn visible(&self, depth: usize, key: &str, now: f64) -> bool {
        self.cards.get(depth).is_some_and(|(id, _)| id == key)
            && self.cards[..=depth]
                .iter()
                .all(|(_, until)| until.is_none_or(|t| now < t))
    }
    fn change(&mut self, depth: usize, key: &str, inside: bool, now: f64) -> Option<f64> {
        if let Some(expired) = self
            .cards
            .iter()
            .position(|(_, until)| until.is_some_and(|t| t <= now))
        {
            self.cards.truncate(expired);
        }
        if inside && depth <= self.cards.len() {
            if !self.visible(depth, key, now) {
                self.cards.truncate(depth);
                self.cards.push((key.to_owned(), None));
            }
            for (_, until) in &mut self.cards[..=depth] {
                *until = None;
            }
            return None;
        }
        if self.visible(depth, key, now) {
            let at = now + 0.23;
            for (_, until) in &mut self.cards {
                *until = Some(at);
            }
            return Some(at);
        }
        None
    }
    pub fn close_from(&mut self, depth: usize) {
        self.intent.cancel();
        if self.focused.as_ref().is_some_and(|(d, _)| *d >= depth) {
            self.focused = None;
        }
        self.cards.truncate(depth);
        for (_, until) in &mut self.cards {
            *until = None;
        }
    }
}
impl Tickable for HoverPath {
    fn deadline(&self) -> Option<f64> {
        self.cards
            .iter()
            .filter_map(|(_, t)| *t)
            .chain(self.intent.deadline())
            .min_by(f64::total_cmp)
    }
    fn advance(&mut self, now: f64) -> bool {
        self.tick(now)
    }
}
pub struct HoverCard<'a> {
    pub key: &'a str,
    pub depth: usize,
    pub path: &'a HoverPath,
    pub now: f64,
}
impl HoverCard<'_> {
    /// Bind a hover surface to a parent in the window host. The trigger stays
    /// in flow and the card retains Rune's native collision and focus handling.
    pub fn build_in<S: 'static>(
        self,
        p: Paint,
        trigger: El,
        content: El,
        access: impl Fn(&mut S) -> &mut HoverPath + Copy + 'static,
        layer: &mut Vec<El>,
        host: &crate::layers::LayerHost,
    ) -> El {
        use crate::layers::*;
        let key = format!("{}-card", self.key);
        let depth = self.depth.min(255) as u8;
        let mut bodies = vec![];
        let button = self.build(p, trigger, content, access, &mut bodies);
        let parent = host
            .stack()
            .entries()
            .iter()
            .rev()
            .find(|e| e.layer.kind != LayerKind::Persistent)
            .map(|e| e.id);
        if let Some(mut body) = bodies.pop()
            && host
                .bind(
                    parent,
                    Layer::new(key, LayerKind::HoverCard { depth }),
                    &mut body,
                )
                .is_some()
        {
            layer.push(body);
        }
        button
    }
    /// Construct descendants only while open. Parent first in the layer so descendants
    /// resolve their anchor in the parent and paint above it, even after collision flips.
    pub fn nested<S: 'static>(
        self,
        p: Paint,
        trigger: El,
        access: impl Fn(&mut S) -> &mut HoverPath + Copy + 'static,
        layer: &mut Vec<El>,
        content: impl FnOnce(&mut Vec<El>) -> El,
    ) -> El {
        let mut children = Vec::new();
        let body = if self.path.visible(self.depth, self.key, self.now) {
            content(&mut children)
        } else {
            rune::el()
        };
        let trigger = self.build(p, trigger, body, access, layer);
        layer.extend(children);
        trigger
    }

    pub fn build<S: 'static>(
        self,
        p: Paint,
        trigger: El,
        content: El,
        access: impl Fn(&mut S) -> &mut HoverPath + Copy + 'static,
        layer: &mut Vec<El>,
    ) -> El {
        let id = self.key.to_owned();
        let d = self.depth;
        let focus = id.clone();
        let card = id.clone();
        let before = layer.len();
        let trigger = rune_kit::HoverCard::new(self.key)
            .placement(if d == 0 {
                Placement::Bottom
            } else {
                Placement::Left
            })
            .gutter(if d == 0 { 6. } else { 24. })
            .trigger(trigger)
            .child(content)
            .surface_fill(SurfaceLevel::Floating.fill(p))
            .open(self.path.visible(d, self.key, self.now))
            .on_hover_tx(move |s: &mut S, on, tx| {
                if let Some(at) = access(s).dwell(d, &card, on, 0., tx.clock()) {
                    tx.wake_at(at);
                }
            })
            .on_trigger_focus_tx(move |s: &mut S, on, tx| {
                let path = access(s);
                if on {
                    path.focused = Some((d, focus.clone()));
                    path.intent.cancel();
                } else if path
                    .focused
                    .as_ref()
                    .is_some_and(|(depth, key)| *depth == d && key == &focus)
                {
                    path.focused = None;
                }
                if let Some(at) = path.change(d, &focus, on, tx.clock()) {
                    tx.wake_at(at);
                }
            })
            .on_escape(move |s: &mut S, _| access(s).close_from(d));
        let trigger = if self.path.visible(d, self.key, self.now) {
            trigger.build(&popup_kit(p, true), layer)
        } else {
            trigger.build(p.k, layer)
        };
        if layer.len() > before
            && let Some(el) = layer.pop()
        {
            let side = if d == 0 {
                rune::Side::Bottom
            } else {
                rune::Side::Left
            };
            layer.push(
                crate::surface::apply(el, p, SurfaceLevel::Floating, p.m.radii.md)
                    .transition(crate::motion::popover(p, side, rune::Align::Center)),
            );
        }
        let key = id.clone();
        trigger
            .focusable(true)
            .chain_on_hover_change_handler(rune::BoolHandler::new(move |s: &mut S, on, tx| {
                if let Some(at) = access(s).dwell(d, &id, on, 0., tx.clock()) {
                    tx.wake_at(at);
                    if !on && let Some(aim) = access(s).transit.take().filter(|t| t.depth == d) {
                        let target = format!("{id}-card");
                        tx.read_elements(move |s: &mut S, elements, tx| {
                            if elements.iter().any(|e| {
                                e.key.as_ref() == Some(&target)
                                    && !e.exiting
                                    && aim.approaching(e.rect, tx.clock())
                            }) {
                                for (_, deadline) in &mut access(s).cards {
                                    if *deadline == Some(at) {
                                        *deadline = Some(at + 0.32);
                                        tx.wake_at(at + 0.32);
                                    }
                                }
                            }
                        });
                    }
                }
            }))
            .chain_on_pointer_move_local_handler(rune::PointerHandler::new(
                move |s: &mut S, ev, tx| {
                    let path = access(s);
                    let last = [ev.window_x, ev.window_y];
                    let at = tx.clock();
                    let previous = path
                        .transit
                        .as_ref()
                        .filter(|t| t.depth == d && at - t.at < 0.12)
                        .map_or(last, |t| t.last);
                    let speed = path.transit.as_ref().filter(|t| at > t.at).map_or(0., |t| {
                        (last[0] - previous[0]).hypot(last[1] - previous[1]) / (at - t.at) as f32
                    });
                    if !path.visible(d, &key, at)
                        && let Some(t) = path.dwell(d, &key, true, speed, at)
                    {
                        tx.wake_at(t);
                    }
                    path.transit = Some(Transit {
                        depth: d,
                        previous,
                        last,
                        at,
                    });
                    tx.live_only();
                },
            ))
    }
}

/// The kit's popup and menu dressed as [`SurfaceLevel::Floating`]: the edge is one device pixel and it
/// casts the direction's own shadows. `bare` leaves both off, for a body that goes on through
/// [`crate::surface::apply`].
pub(crate) fn popup_kit(p: Paint, bare: bool) -> rune_kit::Kit {
    let mut kit = p.k.clone();
    let mut metrics = kit.metrics.popover.take().unwrap_or_else(|| rune_kit::PopoverMetrics::kit(&kit));
    metrics.border_width = if bare { 0. } else { p.hair };
    metrics.border_color = Some(SurfaceLevel::Floating.rim(p).0);
    kit.metrics.popover = Some(metrics);
    let mut menu = kit.metrics.menu.take().unwrap_or_else(|| rune_kit::MenuMetrics::kit(&kit));
    (menu.border_width, menu.standard_inner_border) = (p.hair, p.hair);
    kit.metrics.menu = Some(menu);
    kit.elevation.md = if bare { Vec::new() } else { SurfaceLevel::Floating.shadows(p) };
    kit.elevation.floating = kit.elevation.md.clone();
    // The kit recolours unblurred layers as rings; a hard shadow keeps its own ink.
    kit.ring = None;
    kit
}

fn menu_motion(bodies: &mut [El], p: Paint) {
    for body in bodies {
        *body = std::mem::replace(body, rune::el()).transition(crate::motion::menu(
            p,
            rune::Side::Bottom,
            rune::Align::Start,
        ));
    }
}
pub trait IntoContextEntry {
    fn into_entry(self) -> ContextEntry;
}
impl IntoContextEntry for ContextItem {
    fn into_entry(self) -> ContextEntry {
        ContextEntry::item(self)
    }
}
impl IntoContextEntry for ContextEntry {
    fn into_entry(self) -> ContextEntry {
        self
    }
}
/// Use `ContextItem::submenu_entries` with stable item keys, including in nested menus.
#[derive(Default)]
pub struct ContextMenu {
    point: Option<PointerPress>,
    owner: Option<String>,
    state: rune_kit::MenuState,
}
impl ContextMenu {
    /// Let global shortcuts defer to menu navigation while open.
    pub fn is_open(&self) -> bool {
        self.state.is_open()
    }

    pub fn open_for(&mut self, id: impl Into<String>, point: PointerPress) {
        self.open(point);
        self.owner = Some(id.into());
    }
    pub fn owner(&self) -> Option<&str> {
        self.owner.as_deref()
    }
    pub fn open(&mut self, point: PointerPress) {
        self.owner = None;
        self.point = Some(point);
        self.state.close();
        self.state.open();
    }
    pub fn close(&mut self) {
        self.state.close();
        self.point = None;
        self.owner = None;
    }
    pub fn build<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        trigger: El,
        items: Vec<impl IntoContextEntry>,
        access: impl Fn(&mut S) -> &mut Self + Copy + 'static,
        layer: &mut Vec<El>,
    ) -> El {
        // Native secondary press also routes ContextMenu and Shift+F10 from focused descendants.
        let trigger =
            trigger.on_secondary_press(move |s: &mut S, point, _: &mut Tx| access(s).open(point));
        let start = layer.len();
        let menu = self.menu(p, key, trigger, items, access);
        let trigger = if self.is_open() { menu.build(&popup_kit(p, false), layer) } else { menu.build(p.k, layer) };
        menu_motion(&mut layer[start..], p);
        trigger
    }
    /// Bind one shared context menu to the same stack as its owning window.
    pub fn mount_in<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        items: Vec<impl IntoContextEntry>,
        access: impl Fn(&mut S) -> &mut Self + Copy + 'static,
        layer: &mut Vec<El>,
        host: &crate::layers::LayerHost,
    ) -> Option<crate::layers::LayerId> {
        let mut bodies = vec![];
        self.mount(p, key, items, access, &mut bodies);
        let parent = host
            .stack()
            .entries()
            .iter()
            .rev()
            .find(|e| e.layer.kind != crate::layers::LayerKind::Persistent)
            .map(|e| e.id);
        let entry = crate::layers::Layer::new(
            key,
            crate::layers::LayerKind::Popover {
                eat_outside_press: true,
            },
        );
        let id = host.bind(parent, entry, bodies.first_mut()?)?;
        layer.extend(bodies);
        Some(id)
    }
    pub fn build_layer<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        items: Vec<impl IntoContextEntry>,
        access: impl Fn(&mut S) -> &mut Self + Copy + 'static,
        layer: &mut Vec<El>,
    ) {
        self.mount(p, key, items, access, layer);
    }
    /// Mount one point menu for many virtualized triggers. Each cell calls
    /// `open` itself so selection and anchoring change in the same event.
    pub fn mount<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        items: Vec<impl IntoContextEntry>,
        access: impl Fn(&mut S) -> &mut Self + Copy + 'static,
        layer: &mut Vec<El>,
    ) {
        let start = layer.len();
        let menu = self.menu(p, key, rune::el(), items, access);
        if self.is_open() {
            menu.build_overlay(&popup_kit(p, false), layer);
        } else {
            menu.build_overlay(p.k, layer);
        }
        menu_motion(&mut layer[start..], p);
    }
    fn menu<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        trigger: El,
        items: Vec<impl IntoContextEntry>,
        access: impl Fn(&mut S) -> &mut Self + Copy + 'static,
    ) -> rune_kit::Menu {
        let mut menu = rune_kit::context_menu(key, trigger, self.point)
            .open_state(&self.state, move |s: &mut S| &mut access(s).state)
            .surface_fill(SurfaceLevel::Floating.fill(p))
            .border_color(SurfaceLevel::Floating.rim(p).0)
            .on_close(move |s: &mut S| access(s).close());
        for item in items {
            menu = match item.into_entry() {
                ContextEntry::Item(i) => menu.item(*i),
                ContextEntry::Label(l) => menu.group_label(l),
                ContextEntry::Separator => menu.separator(),
                ContextEntry::Custom(e) => menu.custom(e),
            };
        }
        menu
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leaving_parent_after_child_timed_out_closes_the_stack() {
        let mut path = HoverPath::default();
        path.change(0, "a", true, 0.);
        path.change(1, "b", true, 0.1);
        path.change(1, "b", false, 0.2);
        path.change(0, "a", true, 0.3);
        assert!(path.visible(0, "a", 1.));
        assert!(!path.visible(1, "b", 1.));
        assert!(path.change(0, "a", false, 1.).is_some());
        assert!(!path.visible(0, "a", 1.3));
    }
    #[test]
    fn tooltip_wakes_once_and_survives_keyboard_focus() {
        let mut t = TooltipGroup::default();
        t.change("a", true, 0.);
        assert_eq!(t.deadline(), Some(0.45));
        assert!(t.advance(0.45));
        assert!(!t.advance(0.46));
        t.focused = Some("a".into());
        t.change("a", false, 0.5);
        assert!(t.visible("a", 2.));
        assert_eq!(t.deadline(), None);
    }
    #[test]
    fn cold_warm_and_stale_exit() {
        let mut t = TooltipGroup::default();
        assert_eq!(t.change("a", true, 0.), Some(0.45));
        assert!(!t.visible("a", 0.44));
        t.change("a", false, 0.46);
        t.change("b", true, 0.5);
        t.change("a", false, 0.51);
        assert!(t.visible("b", 0.51));
        t.change("b", false, 0.6);
        assert!(t.change("c", true, 1.).is_some());
    }
    #[test]
    fn dwell_and_parent_exit() {
        let mut path = HoverPath::default();
        path.dwell(0, "a", true, 0., 0.);
        path.dwell(0, "a", true, 999., 0.2);
        assert!(!path.advance(0.3));
        assert!(path.advance(0.45));
        path.open(1, "b", 0.5);
        path.change(0, "a", false, 0.6);
        assert!(path.advance(0.9));
        assert!(path.cards.is_empty());
        assert_eq!(path.deadline(), None);
    }
    #[test]
    fn citations_bridge_and_replace() {
        let mut h = HoverPath::default();
        h.change(0, "a", true, 0.);
        h.change(0, "a", false, 0.1);
        h.change(1, "b", true, 0.2);
        assert!(h.visible(0, "a", 1.));
        h.change(1, "c", true, 1.);
        h.change(1, "b", false, 1.1);
        assert!(h.visible(1, "c", 2.));
        h.change(1, "c", false, 2.);
        assert!(!h.visible(0, "a", 2.3));
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Runtime, col, el};
    #[derive(Default)]
    struct Host {
        menu: ContextMenu,
        picked: usize,
    }
    fn view(s: &Host, _: &mut Cx<Host>) -> El {
        let p = Paint::new(true, crate::Density::Standard, 1.);
        let mut layer = Vec::new();
        let item = ContextItem::new("Export")
            .key("export")
            .submenu_entries(vec![ContextEntry::item(
                ContextItem::new("Image")
                    .key("image")
                    .on_select(|s: &mut Host| s.picked += 1),
            )]);
        let area = s.menu.build(
            p,
            "actions",
            el().key("area").size(500., 300.).child(
                el().key("command")
                    .size(30., 30.)
                    .focusable(true)
                    .label("Open"),
            ),
            vec![
                ContextEntry::Label("File".into()),
                ContextEntry::Separator,
                ContextEntry::item(item),
            ],
            |s: &mut Host| &mut s.menu,
            &mut layer,
        );
        col().size(500., 300.).child(area).children(layer)
    }
    #[test]
    fn keyboard_context_menu_from_focused_descendant() {
        for key in [Key::ContextMenu, Key::Function(10)] {
            let mut rt = Runtime::new(Host::default(), view, (500., 300.), Env::new(true, 1.));
            rt.frame(0.);
            rt.update(|_, tx| tx.focus("command", true));
            rt.frame(0.01);
            let shift = key == Key::Function(10);
            rt.key(KeyEvent {
                key,
                mods: rune::Mods {
                    shift,
                    ..Default::default()
                },
            });
            rt.frame(0.01);
            assert!(rt.state.menu.is_open());
        }
    }
    #[test]
    fn secondary_press_opens_a_keyboard_cascade_near_the_edge() {
        let mut rt = Runtime::new(Host::default(), view, (500., 300.), Env::new(true, 1.));
        rt.frame(0.);
        rt.secondary_down(490., 285.);
        rt.secondary_up(490., 285.);
        rt.frame(0.1);
        rt.settle_all();
        rt.frame(0.2);
        assert!(rt.state.menu.state.is_open());
        for k in [Key::Down, Key::Right] {
            rt.key(KeyEvent {
                key: k,
                mods: Default::default(),
            });
            rt.frame(0.1);
            rt.settle_all();
            rt.frame(0.1);
        }
        assert_eq!(rt.state.menu.state.open_submenu_path(), ["export"]);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Default::default(),
        });
        rt.frame(0.1);
        assert_eq!(rt.state.picked, 1);
        assert!(!rt.state.menu.state.is_open());
    }
}
