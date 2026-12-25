//! A confirm-in-place button for everyday destructive actions ("Delete", "Reset") that don't
//! deserve a modal: the first press arms it, the second, within [`ARMED_SECS`], confirms.
//!
//! At rest it is a plain neutral [`crate::button::Button`]. Armed, it widens on a critically
//! damped spring into a calm pill of the danger button's material (a danger wash under a
//! top-lit danger rim, danger ink) while its label rolls in place from "Delete" to "Confirm
//! delete?". It disarms on its
//! own after [`ARMED_SECS`], on Escape, and when it loses focus; assistive technology hears the
//! armed step as it happens. Under Reduce Motion the change lands at once.
//!
//! The host keeps a [`ConfirmState`] and ticks it from its poll hook, so an idle window draws
//! nothing and the armed pill relaxes on its own:
//!
//! ```ignore
//! fn poll(s: &mut App, now: f64, _: &mut Tx) -> bool {
//!     s.delete.tick(now)
//! }
//!
//! ConfirmButton::new("delete-vault", "Delete", s.delete, |s: &mut App| &mut s.delete)
//!     .on_confirm(|s: &mut App, tx| s.delete_vault(tx))
//!     .build(p)
//! ```

use std::rc::Rc;

use rune::{El, Key, LiveRegion, Spring, Tx, WakeKey, el, row, text};
use rune_kit::RollingText;

use crate::button::{self, ButtonSize, ButtonTone, DISABLED_ALPHA};
use crate::motion;
use crate::theme::Paint;

/// How long an armed button waits for its second press, in seconds on [`Tx::clock`].
pub const ARMED_SECS: f64 = 4.0;
/// The morph between rest and armed: width, corners, fill, rim and the label's roll share it.
pub const MORPH: Spring = Spring::new(0.24, 0.0);

/// Where a confirm-in-place button stands: at rest, or armed until a deadline on [`Tx::clock`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ConfirmState {
    #[default]
    Idle,
    /// Waiting for the second press until `until` (seconds on [`Tx::clock`]).
    Armed { until: f64 },
}

impl ConfirmState {
    pub const fn is_armed(&self) -> bool {
        matches!(self, Self::Armed { .. })
    }

    /// Arms for [`ARMED_SECS`] from `now`, and asks the window to wake when that runs out so
    /// [`Self::tick`] can relax it.
    pub fn arm(&mut self, now: f64, tx: &mut Tx) {
        let until = now + ARMED_SECS;
        *self = Self::Armed { until };
        tx.wake_at(until);
    }

    /// Back to rest at once (Escape, focus moving away, the action done elsewhere). Returns
    /// `true` when it was armed.
    pub fn disarm(&mut self) -> bool {
        let was = self.is_armed();
        *self = Self::Idle;
        was
    }

    /// Relaxes an armed button whose time ran out. Returns `true` only when that changed what
    /// shows, so a poll hook built on it asks for no frames while nothing happens.
    pub fn tick(&mut self, now: f64) -> bool {
        match *self {
            Self::Armed { until } if now >= until => self.disarm(),
            _ => false,
        }
    }

    /// A press: the first arms and returns `false`; a second before the deadline confirms,
    /// returns `true` and rests the button. A press after the deadline (before a tick caught
    /// it) arms afresh rather than confirming a stale question.
    pub fn press(&mut self, now: f64, tx: &mut Tx) -> bool {
        match *self {
            Self::Armed { until } if now < until => {
                *self = Self::Idle;
                true
            }
            _ => {
                self.arm(now, tx);
                false
            }
        }
    }
}

type ConfirmAccess<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut ConfirmState>;
type ConfirmCallback<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

/// A push button that asks once, in place, before a destructive action. See the module docs.
pub struct ConfirmButton<S> {
    key: String,
    label: String,
    confirm_label: Option<String>,
    state: ConfirmState,
    access: ConfirmAccess<S>,
    on_confirm: Option<ConfirmCallback<S>>,
    danger_at_rest: bool,
    disabled: bool,
}

impl<S: 'static> ConfirmButton<S> {
    /// `key` must be unique in the window and stable between builds (it also keys the rolling
    /// label); `state` is the host's [`ConfirmState`] as it stands, `access` reaches it.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: ConfirmState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut ConfirmState + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            confirm_label: None,
            state,
            access: Rc::new(access),
            on_confirm: None,
            danger_at_rest: false,
            disabled: false,
        }
    }

    /// The armed label. Defaults to "Confirm delete?" for "Delete".
    pub fn confirm_label(mut self, label: impl Into<String>) -> Self {
        self.confirm_label = Some(label.into());
        self
    }

    /// Sets the resting label in danger ink, for an action that is destructive at a glance.
    pub fn danger_at_rest(mut self, on: bool) -> Self {
        self.danger_at_rest = on;
        self
    }

    /// Dims the button and stops it taking focus or presses; a disabled button never shows
    /// armed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs on the confirming (second) press.
    pub fn on_confirm(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(f));
        self
    }

    /// The label the armed button shows and says.
    pub fn armed_label(&self) -> String {
        self.confirm_label.clone().unwrap_or_else(|| default_confirm_label(&self.label))
    }

    pub fn build(self, p: Paint) -> El {
        let k = p.k;
        let armed = self.state.is_armed() && !self.disabled;
        let confirm = self.armed_label();
        let shown = if armed { confirm.clone() } else { self.label.clone() };
        // A regular push button, so the resting button matches its neighbours exactly.
        let size = ButtonSize::Regular;
        let height = size.height(p);
        let tone = if armed { ButtonTone::Danger } else { ButtonTone::Neutral };
        let ink = if armed || self.danger_at_rest { k.c.danger.fg } else { tone.material(p).ink };
        let spring = if !crate::ornament::glides(p) { Spring::NONE }
            else if p.spec.motion == crate::theme::MotionProfile::Studio { MORPH }
            else { p.spec.motion.disclosure_springs().enter };

        let label = RollingText::new(format!("{}.label", self.key), shown.clone())
            .font(p.strong())
            .color(ink)
            .spring(spring)
            .reduced_motion(p.reduced_motion)
            .build(k)
            .a11y_hidden();
        // Its edges spring on the label's own curve, so the padding holds as the label widens.
        let base = row()
            .key(self.key.clone())
            .h(height)
            .px(size.padding_x())
            .center()
            .motion(spring)
            .width_leads()
            .role("button")
            .label(shown)
            .child(label);

        // The resting corner is the push button's; armed, the corner springs out to a capsule.
        let radius = if armed { height / 2.0 } else { size.radius(p) };
        if self.disabled {
            return button::dress(base, p, tone, radius, false).disabled(true).layer_opacity(DISABLED_ALPHA);
        }

        let mut button = button::dress(base, p, tone, radius, true)
            .focusable(true)
            .keyboard_focus_only()
            .focus_ring(crate::interact::ring(p).0, crate::interact::ring_offset(p, 0.0), crate::interact::ring(p).2);
        if armed {
            button = button.description("Press again to confirm.");
        }
        button = motion::tactile_press(button, p);

        let access = Rc::clone(&self.access);
        let on_confirm = self.on_confirm;
        let hint = format!("{confirm} Press again to confirm.");
        button = button.on_press(move |s: &mut S, tx: &mut Tx| {
            if access(s).press(tx.clock(), tx) {
                if let Some(ref confirmed) = on_confirm {
                    confirmed(s, tx);
                }
            } else {
                tx.announce(hint.clone(), LiveRegion::Assertive);
            }
        });
        if armed {
            let on_escape = Rc::clone(&self.access);
            let on_blur = Rc::clone(&self.access);
            button = button
                .on_escape(move |s: &mut S, _: &mut Tx| {
                    on_escape(s).disarm();
                })
                .on_focus_lost(move |s: &mut S, _: &mut Tx| {
                    on_blur(s).disarm();
                });
        }
        button
    }
}

const HITSTOP: f64 = 0.040;
const REWIND: f64 = 0.140;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Input {
    Pointer,
    Space,
    Enter,
}

fn activation(key: &Key) -> Option<Input> {
    match key {
        Key::Enter => Some(Input::Enter),
        Key::Text(t) if t == " " => Some(Input::Space),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Idle,
    Holding { input: Input, start: f64, duration: f64 },
    Locked { until: f64 },
    Ready,
    Rewind { start: f64, from: f32 },
}

/// One latch per destructive target. Call `state.tick(now, tx)` from the app's poll hook
/// (combine multiple polls with `|`, not short-circuiting `||`). Call `abort` if the
/// target changes in place or the window deactivates.
#[derive(Clone, Copy, Debug, Default)]
pub struct HoldState {
    phase: Phase,
    progress: f32,
    wake: Option<WakeKey>,
}

impl HoldState {
    fn schedule(&mut self, now: f64, end: f64, tx: &mut Tx) {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x686f6c6400000000);
        let key = self.wake.get_or_insert_with(|| WakeKey::new(NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let due = if matches!(self.phase, Phase::Locked { .. }) { end } else { (now + 1.0 / 120.0).min(end) };
        tx.wake_at_key(*key, due);
    }

    /// Cancel immediately, including during the final lock.
    pub fn abort(&mut self, tx: &mut Tx) {
        if let Some(key) = self.wake {
            tx.cancel_wake(key);
        }
        *self = Self::default();
    }

    fn begin(&mut self, input: Input, duration: f64, tx: &mut Tx) {
        if matches!(self.phase, Phase::Idle | Phase::Rewind { .. }) {
            let start = tx.clock();
            self.phase = Phase::Holding { input, start, duration };
            self.progress = 0.0;
            self.schedule(start, start + duration, tx);
        }
    }

    fn release(&mut self, source: Input, reduced: bool, tx: &mut Tx) {
        let Phase::Holding { input, start, duration } = self.phase else { return };
        if source != input { return; }
        let now = tx.clock();
        // Only a frame that witnessed the full hold can lock it. A late delivery
        // of a release (or cancellation) must never manufacture a confirmation.
        if reduced || now <= start {
            self.abort(tx);
        } else {
            self.progress = ((now - start) / duration).min(1.0) as f32;
            self.phase = Phase::Rewind { start: now, from: self.progress };
            self.schedule(now, now + REWIND, tx);
        }
    }

    /// Advance on Rune's monotonic clock. Returns whether the view changed.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let before = (self.phase, self.progress);
        match self.phase {
            Phase::Idle | Phase::Ready => return false,
            Phase::Holding { start, duration, .. } if now >= start + duration => {
                // Even a late frame must show the whole lock before dispatch.
                self.progress = 1.0;
                self.phase = Phase::Locked { until: now + HITSTOP };
                self.schedule(now, now + HITSTOP, tx);
            }
            Phase::Holding { start, duration, .. } => {
                self.progress = ((now - start) / duration).clamp(0.0, 1.0) as f32;
                self.schedule(now, start + duration, tx);
            }
            Phase::Locked { until } if now + 1e-12 >= until => {
                self.abort(tx);
                self.phase = Phase::Ready;
                self.progress = 1.0;
            }
            Phase::Locked { until } => self.schedule(now, until, tx),
            Phase::Rewind { start, .. } if now >= start + REWIND => self.abort(tx),
            Phase::Rewind { start, from } => {
                let spring = Spring::new(REWIND as f32, 0.0);
                self.progress = spring.sample(from, 0.0, 0.0, (now - start) as f32).0;
                self.schedule(now, start + REWIND, tx);
            }
        }
        before != (self.phase, self.progress)
    }
}

/// Hold a primary press, Space or Enter for 550 ms to commit. Escape cancels.
/// Supply a stable target key, a snapshot and access to the same host-owned [`HoldState`].
pub struct HoldButton<S> {
    key: String,
    label: String,
    state: HoldState,
    access: Rc<dyn Fn(&mut S) -> &mut HoldState>,
    duration: f64,
    confirm: Option<ConfirmCallback<S>>,
}

impl<S: 'static> HoldButton<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, state: HoldState,
        access: impl Fn(&mut S) -> &mut HoldState + 'static) -> Self {
        Self { key: key.into(), label: label.into(), state, access: Rc::new(access), duration: 0.550, confirm: None }
    }

    /// Fill time in seconds, excluding the fixed 40 ms lock.
    pub fn hold_duration(mut self, seconds: f64) -> Self {
        if seconds.is_finite() && seconds > 0.0 { self.duration = seconds; }
        self
    }

    pub fn on_confirm(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.confirm = Some(Rc::new(f));
        self
    }

    pub fn build(self, p: Paint) -> El {
        let size = ButtonSize::Regular;
        let radius = p.round(size.radius(p));
        let locked = matches!(self.state.phase, Phase::Locked { .. } | Phase::Ready);
        let danger = p.tone_mark(crate::theme::Tone::Danger);
        let fill = if locked { p.text() } else { danger.alpha(0.12) };
        let ink = if locked { crate::ornament::ink_on(p, fill) }
            else if self.state.progress > 0.0 { p.text() }
            else { p.danger() };
        let duration = self.duration;
        let mut button = button::dress(row(), p, ButtonTone::Danger, radius, true)
            .key(self.key).role("button").label(self.label.clone())
            .description(format!("Hold for {:.0} milliseconds to confirm. Escape cancels.", duration * 1000.0))
            .h(size.height(p)).px(size.padding_x()).center().instant_changes()
            .fill(fill)
            .focusable(true)
            .focus_ring(crate::interact::ring(p).0, crate::interact::ring_offset(p, 0.0), crate::interact::ring(p).2);
        if self.state.progress > 0.0 && !locked {
            let f = self.state.progress;
            let edge = Some(if p.spec.surface_style == crate::theme::SurfaceStyle::BevelClassic { 2. } else { 1. });
            let wash = row().key("wash").pin(edge, edge, edge, edge).clip_rounded((radius - 1.).max(0.))
                .inert().a11y_hidden()
                .child(el().grow(f).h_full().fill(danger.alpha(0.29)))
                .child(el().key("front").w(1.0).h_full().fill(danger))
                .child(el().grow(1.0 - f));
            button = button.child(wash);
        }
        button = button.child(text(self.label).font(p.strong()).color(ink).nowrap().a11y_hidden());
        // A mounted edge delivers the callback to the live owner, never a stale timer
        // closure after the sheet was dismissed. Consume before invoking app code.
        if self.state.phase == Phase::Ready {
            let access = self.access.clone();
            button = button.child(el().key("commit").absolute(0.0, 0.0).a11y_hidden().on_mount(move |s: &mut S, tx| {
                if access(s).phase == Phase::Ready {
                    access(s).abort(tx);
                    if let Some(f) = &self.confirm { f(s, tx); }
                }
            }));
        }
        let pointer = self.access.clone();
        if self.state.phase != Phase::Idle {
            let escape = self.access.clone();
            button = button.on_escape(move |s: &mut S, tx| escape(s).abort(tx));
        }
        let down = self.access.clone();
        let up = self.access.clone();
        let blur = self.access.clone();
        let reduced = p.reduced_motion;
        button
            // Capture the gesture, not hover: only a fresh down can start another hold.
            .on_drag(move |s: &mut S, d, tx| {
                match d.phase {
                    rune::Phase::Down => pointer(s).begin(Input::Pointer, duration, tx),
                    rune::Phase::Move if (0.0..d.w).contains(&d.x) && (0.0..d.h).contains(&d.y) => {}
                    rune::Phase::Up if d.cancelled() => pointer(s).abort(tx),
                    _ => pointer(s).release(Input::Pointer, reduced, tx),
                }
            })
            .on_key_preview(move |s: &mut S, ev, tx| {
                if ev.key == Key::Escape && down(s).phase != Phase::Idle {
                    down(s).abort(tx);
                    return true;
                }
                let Some(input) = activation(&ev.key) else { return false };
                if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt { return false; }
                if !tx.key_repeat() { down(s).begin(input, duration, tx); }
                true
            })
            .on_key_up(move |s: &mut S, ev, tx| {
                let Some(input) = activation(&ev.key) else { return false };
                up(s).release(input, reduced, tx);
                true
            })
            .on_focus_lost(move |s: &mut S, tx| blur(s).abort(tx))
            .on_unmount(move |s: &mut S, tx| (self.access)(s).abort(tx))
    }
}

/// "Delete" → "Confirm delete?": the verb, lower-cased after "Confirm", asked.
fn default_confirm_label(label: &str) -> String {
    let verb = label.trim().trim_end_matches('…');
    let mut chars = verb.chars();
    let lowered = match (chars.next(), chars.clone().next()) {
        // An acronym ("SSH keys") keeps its capitals.
        (Some(_), Some(second)) if second.is_uppercase() => verb.to_owned(),
        (Some(first), _) => first.to_lowercase().chain(chars).collect(),
        (None, _) => String::new(),
    };
    format!("Confirm {lowered}?")
}

#[cfg(test)]
#[path = "confirm_button_tests.rs"]
mod tests;

#[cfg(test)]
mod hold_tests {
    use super::*;
    use crate::theme::Density;
    use rune::{App, AppSpec, Cx, Env, KeyEvent, Mods, Runtime, col};

    #[derive(Default)]
    struct Host {
        state: HoldState,
        hits: usize,
        reduced: bool,
    }

    fn runtime(reduced: bool) -> Runtime<Host> {
        let view = |s: &Host, _: &mut Cx<Host>| {
            let p = Paint::new(true, Density::Standard, 1.0).with_reduced_motion(s.reduced);
            col().key("root").instant_changes().child(
                HoldButton::new("halt", "Hold to halt", s.state, |s: &mut Host| &mut s.state)
                    .on_confirm(|s, _| s.hits += 1).build(p),
            ).child(el().key("other").focusable(true).size(40.0, 24.0))
        };
        let spec = AppSpec {
            poll: Some(|s: &mut Host, now, tx| s.state.tick(now, tx)),
            ..AppSpec::new("hold", (240.0, 80.0), Host::default, view)
        };
        let mut rt = App::new(spec).headless_runtime((240.0, 80.0), Env::new(true, 1.0));
        rt.state.reduced = reduced;
        rt.frame(0.0);
        rt
    }

    fn key(key: Key) -> KeyEvent { KeyEvent { key, mods: Mods::default() } }

    #[test]
    fn idle_sleeps_and_late_frame_cannot_skip_lock() {
        let mut state = HoldState::default();
        let mut tx = Tx::default();
        assert!(!state.tick(0.0, &mut tx));
        assert!(state.wake.is_none());
        state.begin(Input::Enter, 0.2, &mut tx);
        state.tick(0.1, &mut tx);
        assert_eq!(state.progress, 0.5);
        state.tick(1.0, &mut tx);
        assert!(!state.tick(1.039, &mut tx));
        assert!(state.tick(1.04, &mut tx));
        assert_eq!(state.phase, Phase::Ready);
        assert!(state.wake.is_none());
    }

    #[test]
    fn pointer_fills_locks_then_fires_once_and_sleeps() {
        let mut rt = runtime(false);
        assert!(rt.next_wake().is_none());
        rt.pointer_down(16.0, 16.0);
        rt.frame(0.0);
        assert!(matches!(rt.state.state.phase, Phase::Holding { .. }), "{:?} {:?}", rt.state.state, rt.find("halt"));
        rt.frame(0.275);
        assert_eq!(rt.state.state.progress, 0.5, "{:?}", rt.state.state);
        assert_eq!(rt.find("front"), rt.find("halt"));
        rt.frame(0.275);
        assert!(matches!(rt.state.state.phase, Phase::Locked { .. }));
        rt.frame(0.039);
        assert_eq!(rt.state.hits, 0);
        rt.frame(0.001);
        assert_eq!(rt.state.hits, 1);
        rt.frame(1.3);
        rt.pointer_move(16.0, 72.0);
        rt.frame(0.0);
        rt.pointer_move(16.0, 16.0);
        rt.frame(0.0);
        rt.frame(0.7);
        rt.pointer_up(16.0, 16.0);
        rt.frame(2.0);
        assert_eq!(rt.state.hits, 1);
        assert!(rt.next_wake().is_none());
    }

    #[test]
    fn early_release_rewinds_or_cuts_and_cancels_wakes() {
        for reduced in [false, true] {
            let mut rt = runtime(reduced);
            rt.pointer_down(16.0, 16.0);
            rt.frame(0.0);
            rt.frame(0.549);
            rt.pointer_up(16.0, 16.0);
            rt.frame(0.0);
            rt.frame(0.031);
            let f = rt.state.state.progress;
            if reduced { assert_eq!(f, 0.0); } else { assert!(f > 0.0 && f < 0.99); }
            rt.frame(0.110);
            assert_eq!(rt.state.state.phase, Phase::Idle);
            assert_eq!(rt.state.hits, 0);
            assert!(rt.next_wake().is_none());
        }
    }

    #[test]
    fn escape_during_pointer_capture_cannot_resume() {
        let mut rt = runtime(false);
        rt.pointer_down(16.0, 16.0);
        rt.frame(0.0);
        rt.frame(0.3);
        rt.key(key(Key::Escape));
        rt.frame(0.0);
        rt.pointer_move(22.0, 12.0);
        rt.frame(0.8);
        rt.pointer_up(22.0, 12.0);
        rt.frame(0.0);
        assert_eq!(rt.state.state.phase, Phase::Idle);
        assert_eq!(rt.state.hits, 0);
        assert!(rt.next_wake().is_none());
    }

    #[test]
    fn tab_away_and_pointer_drag_out_cancel() {
        let mut rt = runtime(false);
        rt.key(key(Key::Tab));
        rt.frame(0.0);
        rt.key(key(Key::Enter));
        rt.frame(0.0);
        rt.frame(0.3);
        assert!(rt.state.state.progress > 0.0);
        rt.key(key(Key::Tab));
        rt.frame(0.0);
        rt.frame(0.7);
        assert_eq!(rt.state.state.phase, Phase::Idle);
        rt.key_up(key(Key::Enter));
        rt.pointer_down(16.0, 16.0);
        rt.frame(0.0);
        rt.frame(0.3);
        assert!(rt.state.state.progress > 0.0);
        rt.pointer_move(16.0, 72.0);
        rt.frame(0.0);
        rt.frame(0.7);
        assert_eq!(rt.state.state.phase, Phase::Idle);
        assert_eq!(rt.state.hits, 0);
        assert!(rt.next_wake().is_none());
    }

    #[test]
    fn keyboard_hold_release_and_escape() {
        for activation in [Key::Enter, Key::Text(" ".into())] {
            let mut rt = runtime(true);
            rt.key(key(Key::Tab));
            rt.frame(0.0);
            rt.key(key(activation.clone()));
            rt.frame(0.0);
            assert!(matches!(rt.state.state.phase, Phase::Holding { .. }), "{:?} {:?}", rt.state.state, rt.has_focus());
            rt.frame(0.25);
            assert!(rt.state.state.progress > 0.0);
            rt.key_up(key(activation.clone()));
            rt.frame(0.0);
            assert_eq!(rt.state.state.phase, Phase::Idle);
            rt.key(key(activation.clone()));
            rt.frame(0.0);
            rt.frame(0.550);
            assert!(matches!(rt.state.state.phase, Phase::Locked { .. }), "{activation:?} {:?}", rt.state.state);
            rt.key(key(Key::Escape));
            rt.frame(0.0);
            assert_eq!(rt.state.state.phase, Phase::Idle, "{activation:?}");
            rt.key_up(key(activation.clone()));
            rt.frame(0.0);
            rt.frame(1.0);
            assert_eq!(rt.state.hits, 0);
            rt.key(key(activation.clone()));
            rt.frame(0.0);
            rt.frame(0.551);
            rt.frame(0.041);
            assert_eq!(rt.state.hits, 1);
            rt.key_up(key(activation));
            rt.frame(0.0);
            rt.frame(2.0);
            assert!(rt.next_wake().is_none());
        }
    }
}
