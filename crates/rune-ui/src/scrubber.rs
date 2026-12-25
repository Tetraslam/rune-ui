//! Time in seconds throughout, including chapter values. Capture radii stay in points.
use crate::{
    Paint, Tickable,
    physics::{Detent, Hitstop},
    surface,
};
use rune::{Drag, El, Key, Live, Phase, Tx, el};
use std::{cell::Cell, rc::Rc};

#[derive(Default, Debug)]
pub struct ScrubberState {
    pub hit: Hitstop,
    pub dragging: bool,
    pub hover: Option<f32>,
    raw: f32,
    dx: f32,
}
impl Tickable for ScrubberState {
    fn deadline(&self) -> Option<f64> {
        self.hit.deadline()
    }
    fn advance(&mut self, now: f64) -> bool {
        self.hit.advance(now)
    }
}

type Seek<S> = Rc<dyn Fn(&mut S, f32)>;
/// Bind to a state field and route `on_seek` to the player's authoritative clock.
/// Include the state in your TickGroup for the brief detent pulse.
pub struct TimeScrubber<'a, S> {
    key: String,
    thumb_key: &'static str,
    label: String,
    state: &'a ScrubberState,
    access: fn(&mut S) -> &mut ScrubberState,
    value: f32,
    duration: f32,
    width: f32,
    step: f32,
    marks: &'a [Detent],
    seek: Seek<S>,
    toggle: Option<fn(&mut S)>,
    live: Option<Live<f32>>,
    preview: Option<Box<dyn FnOnce(f32) -> El + 'a>>,
    size: [f32; 2],
}
impl<'a, S: 'static> TimeScrubber<'a, S> {
    pub fn new(
        key: impl Into<String>,
        state: &'a ScrubberState,
        access: fn(&mut S) -> &mut ScrubberState,
    ) -> Self {
        Self {
            key: key.into(),
            thumb_key: "playhead",
            label: "Seek".into(),
            state,
            access,
            value: 0.,
            duration: 1.,
            width: 240.,
            step: 5.,
            marks: &[],
            seek: Rc::new(|_, _| {}),
            toggle: None,
            live: None,
            preview: None,
            size: [144., 100.],
        }
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    /// Name the moving cap independently of the accessible slider.
    pub fn thumb_key(mut self, key: &'static str) -> Self {
        self.thumb_key = key;
        self
    }
    pub fn value(mut self, t: f32) -> Self {
        self.value = t.max(0.);
        self
    }
    pub fn duration(mut self, t: f32) -> Self {
        self.duration = if t.is_finite() { t.max(0.) } else { 0. };
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        if w.is_finite() {
            self.width = w.max(24.)
        }
        self
    }
    pub fn keyboard_step(mut self, t: f32) -> Self {
        if t.is_finite() && t > 0. {
            self.step = t
        }
        self
    }
    pub fn detents(mut self, d: &'a [Detent]) -> Self {
        self.marks = d;
        self
    }
    pub fn preview(mut self, f: impl FnOnce(f32) -> El + 'a) -> Self {
        self.preview = Some(Box::new(f));
        self
    }
    pub fn preview_size(mut self, w: f32, h: f32) -> Self {
        self.size = [w.max(1.), h.max(1.)];
        self
    }
    pub fn on_seek(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.seek = Rc::new(f);
        self
    }
    pub fn on_toggle(mut self, f: fn(&mut S)) -> Self {
        self.toggle = Some(f);
        self
    }
    /// Playback writes a normalized fraction (0..=1). Seeking writes back to the same handle.
    pub fn live(mut self, position: &Live<f32>) -> Self {
        self.live = Some(position.clone());
        self
    }
    pub fn build(self, p: Paint) -> El {
        let Self {
            key,
            thumb_key,
            label,
            state,
            access,
            value,
            duration: len,
            width: w,
            step,
            marks,
            seek,
            toggle,
            live,
            preview,
            size: [pw, ph],
        } = self;
        let fraction = live
            .as_ref()
            .map_or_else(
                || if len > 0. { (value / len).min(1.) } else { 0. },
                Live::get,
            )
            .clamp(0., 1.);
        let mut rail = el()
            .key(key.clone())
            .size(w, 28.)
            .role("slider")
            .label(label)
            .range_value((fraction * len) as f64, 0., len as f64)
            .range_step(step as f64);
        if len == 0. {
            return rail
                .disabled(true)
                .child(el().absolute(0., 12.).size(w, 4.).fill(p.spec.border));
        }
        let marks: Vec<_> = marks
            .iter()
            .copied()
            .filter(|d| (0. ..=len).contains(&d.value))
            .collect();
        // More than one action can arrive between view commits.
        let pending = Rc::new(Cell::new(value));
        let previous = pending.clone();
        let position = live.clone();
        let current = move || {
            position
                .as_ref()
                .map_or_else(|| previous.get(), |l| l.get() * len)
                .clamp(0., len)
        };
        let origin = current.clone();
        let binding = live.clone();
        let apply = move |s: &mut S, t: f32| {
            let t = t.clamp(0., len);
            pending.set(t);
            if let Some(l) = &binding {
                l.set(t / len);
            }
            seek(s, t)
        };
        let step_from = current.clone();
        let advance = apply.clone();
        let limit = apply.clone();
        let units = if live.is_some() { len } else { 1. };
        let set = apply.clone();
        let drag = apply.clone();
        let look = crate::slider::ScrubberLook::of(p.theme);
        let (h, cap_w, cap_h) = look.geometry(24.);
        let signal = look.signal(p);
        let track = |played: bool| {
            let line = el().absolute(0., 14. - h / 2.).size(w, h).inert().a11y_hidden();
            let mut line = look.track(line, p, played, signal);
            for d in &marks {
                let x = d.value / len * w;
                if x >= 1. && x <= w - 1. {
                    line = line.child(el().absolute(x - 1., 0.).size(2., h).fill(if played {
                        p.spec.bg_panel
                    } else {
                        p.text().alpha(0.68)
                    }))
                }
            }
            line
        };
        // Clip a second print of the ticks at the moving playhead. The live width
        // affects the clip and trailing border, never the children's coordinates.
        let mut played = track(true).key("played").clip_soft(0.);
        let pin = cap_h + 6. * state.hit.pulse;
        let mut thumb = el().key(thumb_key).absolute(0., 14. - pin / 2.).size(w, pin).inert().a11y_hidden();
        if let Some(l) = &live {
            rail = rail.range_value(fraction as f64, 0., 1.).range_step((step / len) as f64).live_range_value(l);
            played = played.origin(0., 0.5).live_w_frac(l);
            // Width bindings resize the node, never its descendants. Keep the cursor
            // on the live edge even when the host skips rebuilding a playback frame.
            thumb = thumb.border_sides([0., cap_w, 0., 0.], if cap_h <= 6. { p.accent() } else { signal })
                .origin(0., 0.5).live_w_frac(l);
        } else {
            played = played.w(w * fraction);
            let x = (w * fraction - cap_w / 2.).clamp(0., (w - cap_w).max(0.));
            thumb = look.cap(thumb.absolute(x, 14. - pin / 2.).size(cap_w, pin), p, pin);
        }
        rail = look.scale(rail.child(track(false)).child(played), p, 28.).child(thumb);
        if let (Some(t), Some(draw)) = (state.hover, preview) {
            let t = t.clamp(0., len);
            let pw = pw.min(w);
            rail = rail.child(
                surface::apply(el(), p, crate::SurfaceLevel::Floating, p.round(7.))
                    .key(format!("{key}-preview"))
                    .absolute((t / len * w - pw / 2.).clamp(0., w - pw), -ph - 4.)
                    .size(pw, ph)
                    .center()
                    .inert()
                    .a11y_hidden()
                    .child(draw(t)),
            );
        }
        let reduced = p.reduced_motion;
        crate::interact::focus_ring(rail, p, 1.)
            .focusable(true)
            .cursor(rune::Cursor::ResizeEw)
            .on_step(move |s: &mut S, n, _| advance(s, step_from() + n as f32 * step))
            .on_step_limit(move |s: &mut S, end, _| limit(s, if end { len } else { 0. }))
            .on_set_value(move |s: &mut S, v, _| {
                if v.is_finite() {
                    set(s, v as f32 * units)
                }
            })
            .on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                let st = access(s);
                if d.cancelled() {
                    *st = ScrubberState::default();
                    drag(s, d.data);
                    return;
                }
                let scale = len / d.w.max(1.);
                let mods = tx.mods();
                if matches!(d.phase, Phase::Down) {
                    tx.focus(key.clone(), true);
                    d.data = origin();
                    st.dragging = true;
                    st.dx = 0.;
                    st.hit = Hitstop::default();
                    st.raw = if mods.shift || (d.x - d.data / scale).abs() <= 4. {
                        d.data
                    } else {
                        d.x * scale
                    };
                }
                st.raw = (st.raw + (d.dx - st.dx) * scale * if mods.shift { 0.1 } else { 1. })
                    .clamp(0., len);
                st.dx = d.dx;
                let snap =
                    st.hit
                        .evaluate_scaled(st.raw, &marks, mods.alt, tx.clock(), reduced, scale);
                if let Some(at) = st.hit.deadline() {
                    tx.wake_at(at)
                }
                st.dragging = !matches!(d.phase, Phase::Up);
                st.hover = (st.dragging
                    || ((0. ..=d.w).contains(&d.x) && (0. ..=d.h).contains(&d.y)))
                .then_some(snap.value);
                tx.instant();
                drag(s, snap.value)
            })
            .on_pointer_move_local(move |s: &mut S, e: rune::PointerEvent, _: &mut Tx| {
                let st = access(s);
                if !st.dragging {
                    st.hover = Some(len * (e.x / e.w.max(1.)).clamp(0., 1.))
                }
            })
            .on_hover_change(move |s: &mut S, over, _| {
                let st = access(s);
                if !over && !st.dragging {
                    st.hover = None
                }
            })
            .on_key(move |s: &mut S, e, tx| {
                let by = if e.mods.shift { step * 0.1 } else { step };
                let t = match &e.key {
                    Key::Left => current() - by,
                    Key::Right => current() + by,
                    Key::Home => 0.,
                    Key::End => len,
                    Key::Text(t) if t == " " => {
                        if let Some(f) = toggle {
                            if !tx.key_repeat() {
                                f(s);
                            }
                            return true;
                        }
                        return false;
                    }
                    _ => return false,
                };
                apply(s, t);
                true
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, KeyEvent, Mods, Runtime};
    type Model = (ScrubberState, f32, bool, Live<f32>);
    fn mount() -> Runtime<Model> {
        let mut rt = Runtime::new(
            (ScrubberState::default(), 20., false, Live::new(0.2)),
            |s, _| {
                let p = Paint::new(false, crate::Density::Standard, 1.);
                rune::col().pt(120.).child(
                    TimeScrubber::new("time", &s.0, |s: &mut Model| &mut s.0)
                        .duration(100.)
                        .value(s.1)
                        .live(&s.3)
                        .width(200.)
                        .detents(&[Detent {
                            value: 50.,
                            label: "Middle",
                            capture_pt: 5.,
                        }])
                        .preview(|t| rune::text(t.to_string()))
                        .on_seek(|s, t| s.1 = t)
                        .on_toggle(|s| s.2 = !s.2)
                        .build(p),
                )
            },
            (300., 200.),
            Env::new(false, 1.),
        );
        rt.frame(0.);
        rt
    }
    fn key(k: Key) -> KeyEvent {
        KeyEvent {
            key: k,
            mods: Mods::default(),
        }
    }
    #[test]
    fn ordinary_clock_accumulates_keys_before_redraw() {
        type State = (ScrubberState, f32);
        let mut rt = Runtime::new(
            (ScrubberState::default(), 10f32),
            |s, _| {
                TimeScrubber::new("clock", &s.0, |s: &mut State| &mut s.0)
                    .value(s.1)
                    .duration(30.)
                    .on_seek(|s, t| s.1 = t)
                    .build(Paint::new(false, crate::Density::Standard, 1.))
            },
            (240., 28.),
            Env::new(false, 1.),
        );
        rt.frame(0.);
        rt.update(|_, tx| tx.focus("clock", true));
        rt.frame(0.02);
        assert_eq!(
            rt.elements().iter().filter(|e| e.role == "slider").count(),
            1
        );
        for _ in 0..3 {
            rt.key(key(Key::Right))
        }
        rt.frame(0.02);
        assert_eq!(rt.state.1, 25.);
    }
    #[test]
    fn capture_and_cancel() {
        let mut rt = mount();
        rt.pointer_move(102., 134.);
        rt.frame(0.02);
        assert!(rt.presented("time-preview").is_some());
        rt.pointer_down(102., 134.);
        rt.frame(0.02);
        assert_eq!(rt.state.1, 50.);
        assert!(rt.state.0.dragging);
        rt.pointer_move(107., 134.);
        rt.frame(0.02);
        assert_eq!(rt.state.1, 50.);
        rt.key(key(Key::Escape));
        rt.frame(0.02);
        assert_eq!(rt.state.1, 20.);
        assert!(!rt.state.0.dragging);
        assert_eq!(rt.state.3.get(), 0.2);
    }
    #[test]
    fn modifiers() {
        let mut rt = mount();
        rt.physical_input(rune::PhysicalInput::Modifiers(Mods {
            alt: true,
            ..Mods::default()
        }));
        rt.pointer_down(104., 134.);
        rt.frame(0.02);
        assert_eq!(rt.state.1, 52.);
        let mut rt = mount();
        rt.physical_input(rune::PhysicalInput::Modifiers(Mods {
            shift: true,
            ..Mods::default()
        }));
        rt.pointer_down(100., 134.);
        rt.pointer_move(160., 134.);
        rt.pointer_up(160., 134.);
        rt.frame(0.02);
        assert_eq!(rt.state.1, 23.);
    }
    #[test]
    fn live_and_keys() {
        let mut rt = mount();
        rt.state.3.set(0.75);
        rt.frame(0.02);
        assert_eq!(rt.presented("playhead").unwrap().0[2], 150.);
        rt.update(|_, tx| tx.focus("time", true));
        rt.frame(0.02);
        for (k, v) in [
            (Key::Right, 80.),
            (Key::Left, 75.),
            (Key::Home, 0.),
            (Key::End, 100.),
            (Key::Text(" ".into()), 100.),
        ] {
            rt.key(key(k));
            rt.frame(0.02);
            assert_eq!(rt.state.1, v)
        }
        assert!(rt.state.2);
    }
}
