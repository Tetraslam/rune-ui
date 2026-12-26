//! Host-owned controls for an instrument panel. No audio thread or transport clock.
use crate::{
    DirectionTheme as Theme, Lens, Paint, Tickable,
    behaviors::{GridFocus2D, Nav, RovingFocus},
    color::{mix_srgb, srgb, wcag},
    interact::focus_ring,
    motion::tactile_press,
    physics::{Detent, DragDeadband, DragOutcome, Hitstop, Input},
    surface,
};
use rune::{Color, Cursor, Drag, El, Key, Phase, Shape, Tx, canvas, col, el, row, text};
use std::rc::Rc;

/// Positive ranges support equal travel per octave. Other ranges stay linear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Taper {
    #[default]
    Linear,
    Log,
}

/// Call `tick` from the host tick (or include in a `TickGroup`) for the snap halo.
#[derive(Clone, Copy, Debug)]
pub struct KnobState {
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    reset: f32,
    drag: Option<(f32, DragDeadband)>,
    stop: Hitstop,
}

impl KnobState {
    /// Invalid bounds fall back to 0..=1, invalid steps to 1% of travel.
    pub fn new(value: f32, min: f32, max: f32, step: f32) -> Self {
        let (min, max) = if (max - min).is_finite() && max > min {
            (min, max)
        } else {
            (0., 1.)
        };
        let value = if value.is_finite() {
            value.clamp(min, max)
        } else {
            min
        };
        let step = if step.is_finite() && step > 0. {
            step
        } else {
            (max - min) / 100.
        };
        Self {
            value,
            min,
            max,
            step,
            reset: value,
            drag: None,
            stop: Hitstop::default(),
        }
    }
    pub fn value(&self) -> f32 {
        self.value
    }
    pub fn set(&mut self, value: f32) {
        if !value.is_nan() {
            self.value = value.clamp(self.min, self.max);
        }
    }
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }
    fn fraction(&self, taper: Taper) -> f32 {
        if taper == Taper::Log && self.min > 0. {
            ((self.value as f64 / self.min as f64).ln() / (self.max as f64 / self.min as f64).ln())
                as f32
        } else {
            (self.value - self.min) / (self.max - self.min)
        }
    }
    fn increment(&self, taper: Taper, steps: f32) -> f32 {
        if taper == Taper::Log && self.min > 0. {
            // One step at the lower stop defines the ratio everywhere else.
            (self.value as f64 * (1. + self.step as f64 / self.min as f64).powf(steps as f64))
                as f32
        } else {
            self.value + self.step * steps
        }
    }

    fn capture(
        &mut self,
        d: &Drag,
        tx: &mut Tx,
        detents: &[Detent],
        reset: Option<f32>,
        taper: Taper,
        reduced: bool,
    ) -> Option<f32> {
        if d.cancelled() {
            if let Some((origin, _)) = self.drag.take() {
                self.value = origin;
            }
            self.stop = Hitstop::default();
            return None;
        }
        let log = taper == Taper::Log && self.min > 0.;
        let units = if log {
            1.
        } else {
            (self.max - self.min) / 160.
        };
        if matches!(d.phase, Phase::Down) {
            self.drag = Some((
                self.value,
                DragDeadband::start(if log { 0. } else { self.value }, Input::from_drag(d))
                    .units_per_point(units),
            ));
            self.stop = Hitstop::default();
            return None;
        }
        let (origin, mut gesture) = self.drag?;
        let mods = tx.mods();
        if let Some(DragOutcome::Drag(raw)) = gesture.update(-d.dy, mods.shift, &[], true) {
            let (raw, units) = if log {
                let slope = (self.max as f64 / self.min as f64).ln() / 160.;
                let value =
                    ((origin as f64 * (slope * raw as f64).exp()) as f32).clamp(self.min, self.max);
                (value, value * slope as f32)
            } else {
                (raw, units)
            };
            let snap =
                self.stop
                    .evaluate_scaled(raw, detents, mods.alt, tx.clock(), reduced, units);
            self.set(snap.value);
            if let Some(t) = self.deadline() {
                tx.wake_at(t);
            }
        }
        if matches!(d.phase, Phase::Up) {
            self.drag = None;
            if d.clicks == 2 && gesture.finish(false, None) == DragOutcome::Click {
                self.set(reset.unwrap_or(self.reset));
            }
            Some(origin)
        } else {
            self.drag = Some((origin, gesture));
            None
        }
    }
}
impl Tickable for KnobState {
    fn advance(&mut self, now: f64) -> bool {
        self.stop.advance(now)
    }
    fn deadline(&self) -> Option<f64> {
        self.stop.deadline()
    }
}

type Preview<S> = Box<dyn Fn(&mut S, f32)>;
type Commit<S> = Box<dyn Fn(&mut S, f32, f32)>;

/// Vertical travel spans the range in 160 points. `step` governs keyboard input.
pub struct RotaryKnob<S> {
    key: String,
    label: String,
    state: Lens<S, KnobState>,
    reset: Option<f32>,
    bipolar: bool,
    taper: Taper,
    formatter: Option<Box<dyn Fn(f32) -> String>>,
    unit: String,
    decimals: usize,
    detents: Vec<Detent>,
    change: Option<Preview<S>>,
    commit: Option<Commit<S>>,
}
impl<S: 'static> RotaryKnob<S> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: Lens<S, KnobState>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            state,
            reset: None,
            bipolar: false,
            taper: Taper::Linear,
            formatter: None,
            unit: String::new(),
            decimals: 2,
            detents: vec![],
            change: None,
            commit: None,
        }
    }
    pub fn default_value(mut self, v: f32) -> Self {
        self.reset = v.is_finite().then_some(v);
        self
    }
    pub fn bipolar(mut self, b: bool) -> Self {
        self.bipolar = b;
        self
    }
    /// Changes dial angle, drag scaling and arrow increments together. Log steps
    /// multiply by `1 + step/min`; nonpositive ranges fall back to linear.
    pub fn taper(mut self, taper: Taper) -> Self {
        self.taper = taper;
        self
    }
    pub fn log(self) -> Self {
        self.taper(Taper::Log)
    }
    /// Replaces the numeric readout and accessible value, including units.
    pub fn format_value(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.formatter = Some(Box::new(f));
        self
    }
    pub fn unit(mut self, u: impl Into<String>) -> Self {
        self.unit = u.into();
        self
    }
    pub fn decimals(mut self, n: usize) -> Self {
        self.decimals = n.min(9);
        self
    }
    pub fn detents(mut self, stops: impl IntoIterator<Item = Detent>) -> Self {
        self.detents = stops.into_iter().collect();
        self
    }
    /// Includes cancellation, so the audio engine hears the restored value.
    pub fn on_change(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.change = Some(Box::new(f));
        self
    }
    /// Receives the original and final values once per edit, excluding no-ops.
    pub fn on_commit(mut self, f: impl Fn(&mut S, f32, f32) + 'static) -> Self {
        self.commit = Some(Box::new(f));
        self
    }
    fn notify(&self, s: &mut S, old: f32, origin: Option<f32>) {
        let v = (self.state.get)(s).value;
        if old != v
            && let Some(f) = &self.change
        {
            f(s, v);
        }
        if let Some(start) = origin
            && start != v
            && let Some(f) = &self.commit
        {
            f(s, start, v);
        }
    }
    pub fn build(self, s: &S, p: Paint) -> El {
        let state = self.state;
        let n = (state.get)(s);
        let display = self.formatter.as_ref().map_or_else(
            || format!("{:.*}{}", self.decimals, n.value, self.unit),
            |f| f(n.value),
        );
        let ink = legend(p);
        let mut control = col()
            .key(self.key.clone())
            .center()
            .min_w(76.)
            .min_h(44.)
            .gap(2.)
            .role("slider")
            .label(self.label.clone())
            .focusable(true)
            .cursor(Cursor::ResizeNs)
            .range_value(n.value.into(), n.min.into(), n.max.into())
            .range_step((n.increment(self.taper, 1.) - n.value).into())
            .a11y_value(display.clone())
            .child(
                text(self.label.clone())
                    .font(p.label())
                    .color(ink)
                    .nowrap()
                    .inert()
                    .a11y_hidden(),
            );
        if p.theme == Theme::RawText {
            control = control.child(
                text(format!("[O {display}]"))
                    .font(p.mono())
                    .color(ink)
                    .nowrap()
                    .inert()
                    .a11y_hidden(),
            );
        } else {
            let frac = n.fraction(self.taper);
            control = control
                .child(
                    canvas(dial(p, frac, self.bipolar, n.stop.pulse))
                        .size(68., 68.)
                        .inert()
                        .a11y_hidden(),
                )
                .child(
                    text(display)
                        .font(p.tabular(p.row_title()))
                        .color(ink)
                        .nowrap()
                        .inert()
                        .a11y_hidden(),
                );
        }
        let drag = Rc::new(self);
        let keys = drag.clone();
        let access = drag.clone();
        let steps = drag.clone();
        focus_ring(control, p, 1.)
            .on_drag(move |s: &mut S, d, tx| {
                let n = (state.get_mut)(s);
                let old = n.value;
                let origin = n.capture(
                    d,
                    tx,
                    &drag.detents,
                    drag.reset,
                    drag.taper,
                    p.reduced_motion,
                );
                drag.notify(s, old, origin);
            })
            .on_step(move |s: &mut S, delta, _| {
                let n = (state.get_mut)(s);
                if !n.is_dragging() {
                    let old = n.value;
                    n.set(n.increment(steps.taper, delta as f32));
                    steps.notify(s, old, Some(old));
                }
            })
            .on_set_value(move |s: &mut S, v, _| {
                let n = (state.get_mut)(s);
                if !n.is_dragging() {
                    let old = n.value;
                    n.set(v as f32);
                    access.notify(s, old, Some(old));
                }
            })
            .on_key(move |s: &mut S, e, _| {
                let n = (state.get_mut)(s);
                // Rune cancels capture (including Escape) via Drag::cancelled.
                if n.is_dragging() {
                    return false;
                }
                let old = n.value;
                let step = if e.mods.shift { 0.1 } else { 1. };
                n.set(match e.key {
                    Key::Up | Key::Right => n.increment(keys.taper, step),
                    Key::Down | Key::Left => n.increment(keys.taper, -step),
                    Key::Home => n.min,
                    Key::End => n.max,
                    _ => return false,
                });
                keys.notify(s, old, Some(old));
                true
            })
    }
}

fn legend(p: Paint) -> Color {
    legible_ink(p.text(), p.spec.bg_panel)
}

fn legible_ink(ink: Color, bg: Color) -> Color {
    if wcag(ink, bg) >= 4.5 {
        ink
    } else if wcag(Color::BLACK, bg) >= 4.5 {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

// Angles in degrees clockwise from noon. The open bottom leaves room for the readout.
fn point(r: f32, a: f32) -> [f32; 2] {
    let (x, y) = a.to_radians().sin_cos();
    [34. + r * x, 34. - r * y]
}
fn arc(r: f32, a: f32, b: f32) -> Vec<[f32; 2]> {
    let count = ((b - a).abs() / 5.).ceil().max(1.) as usize;
    (0..=count)
        .map(|i| point(r, a + (b - a) * i as f32 / count as f32))
        .collect()
}
fn dial_style(p: Paint, ink: Color) -> (Color, Color, Color, usize, f32) {
    use Theme::*;
    let paper = p.spec.bg_panel;
    match p.theme {
        BraunFunctionalism => (srgb(0x333431), srgb(0xff571d), srgb(0xff752e), 24, 2.5),
        HardwareSpecimen => (srgb(0x10191a), srgb(0x81ffc2), Color::WHITE, 32, 3.),
        EvangelionNerv => (srgb(0x23162b), srgb(0xff751d), srgb(0xffbe35), 32, 3.),
        Blueprint => (srgb(0x184784), p.accent_fill(), Color::WHITE, 32, 2.),
        FrutigerAero => (surface::sapphire(p), srgb(0x00dffd), Color::WHITE, 8, 3.),
        RetroWin95 => (srgb(0xdadada), if p.dark() { p.accent_fill() } else { srgb(0x000080) }, Color::BLACK, 12, 2.),
        RetroClassicMac => (paper, ink, ink, 12, 2.),
        RisographZine => (srgb(0x3255a4), srgb(0xff48b0), srgb(0xfff6d9), 8, 4.),
        TufteDataInk => (paper, ink, ink, 4, 1.),
        SwissTypographic => (ink, p.accent_fill(), paper, 0, 4.),
        IlluminatedManuscript => (paper, srgb(0xb68626), ink, 24, 3.),
        UkiyoeWoodblock => (paper, srgb(0xd34628), ink, 12, 3.5),
        WarmPaper => (mix_srgb(paper, ink, 0.06), p.accent(), ink, 16, 1.5),
        Painterly => (mix_srgb(paper, p.accent(), 0.18), p.accent(), ink, 8, 4.),
        LiveDither => (ink, p.accent_fill(), paper, 32, 2.),
        Lens => (mix_srgb(paper, ink, 0.09), p.accent(), ink, 8, 2.),
        _ => (paper, p.accent(), ink, 12, 2.),
    }
}
fn dial(p: Paint, f: f32, bipolar: bool, pulse: f32) -> Shape {
    use Theme::*;
    let ink = legend(p);
    let tech = matches!(p.theme, HardwareSpecimen | EvangelionNerv | Blueprint);
    let (cap, signal, needle, ticks, width) = dial_style(p, ink);
    let mut shape = Shape::new();
    if pulse > 0. {
        shape = shape.stroke(arc(31., 0., 360.), 3., signal.alpha(pulse));
    }
    if matches!(p.theme, RisographZine | RetroClassicMac) {
        let shadow = arc(21., 0., 360.)
            .into_iter()
            .map(|[x, y]| [x + 1., y + 1.])
            .collect::<Vec<_>>();
        shape = shape.fill(shadow, ink);
    }
    if p.theme != TufteDataInk {
        shape = shape.fill(arc(21., 0., 360.), cap).stroke(
            arc(21., 0., 360.),
            1.,
            if p.theme == BraunFunctionalism {
                Color::BLACK.alpha(0.6)
            } else {
                ink
            },
        );
    }
    match p.theme {
        BraunFunctionalism => {
            shape = shape
                .stroke(arc(20., -125., 35.), 1., Color::WHITE.alpha(0.16))
                .stroke(arc(21.5, 65., 205.), 1.5, Color::BLACK.alpha(0.4));
        }
        RetroWin95 => {
            let w = 2.;
            for (r, top, bottom) in [
                (22., Color::BLACK, Color::WHITE),
                (19., Color::WHITE, Color::BLACK),
            ] {
                shape = shape.stroke(arc(r, -135., 45.), w, top.alpha(0.72)).stroke(
                    arc(r, 45., 225.),
                    w,
                    bottom.alpha(0.72),
                );
            }
        }
        FrutigerAero | Lens => {
            let mut gloss = arc(18., -65., 65.);
            gloss.extend(arc(13., 40., -40.));
            shape = shape.fill(gloss, Color::WHITE.alpha(0.28));
        }
        IlluminatedManuscript => shape = shape.stroke(arc(18., 0., 360.), 1., signal),
        _ => {}
    }
    if ticks > 0 {
        for i in 0..=ticks {
            let a = -135. + 270. * i as f32 / ticks as f32;
            let major = i * 2 == ticks || i % (if ticks == 12 { 3 } else { 4 }) == 0;
            shape = shape.stroke(
                vec![point(29., a), point(if major { 33. } else { 30.5 }, a)],
                if major { 1.5 } else { 1. },
                ink.alpha(if major || p.theme == FrutigerAero {
                    1.
                } else {
                    0.65
                }),
            );
        }
    }
    let angle = -135. + 270. * f;
    let start = if bipolar { 0. } else { -135. };
    shape = shape.stroke(arc(25.5, -135., 135.), width, ink.alpha(0.18));
    if tech || p.theme == LiveDither {
        let lo = angle.min(start);
        let hi = angle.max(start);
        if tech && hi > lo {
            shape = shape.stroke(arc(25.5, lo, hi), 6., signal.alpha(0.2));
        }
        for i in 0..36 {
            let a = -135. + 7.5 * i as f32;
            if a.max(lo) < (a + 5.5).min(hi) {
                shape = shape.stroke(arc(25.5, a.max(lo), (a + 5.5).min(hi)), width, signal);
            }
        }
    } else if start != angle {
        shape = shape.stroke(arc(25.5, start, angle), width, signal);
    }
    let notch = p.theme == BraunFunctionalism;
    if bipolar {
        shape = shape.stroke(vec![point(23.5, 0.), point(27.5, 0.)], 2., signal);
    }
    if !notch {
        shape = shape
            .fill(arc(3., 0., 360.), needle)
            .fill(arc(1.5, 0., 360.), cap);
    }
    shape
        .stroke(
            vec![
                point(if notch { 10. } else { 3. }, angle),
                point(19., angle),
            ],
            if notch { 3. } else { 2. },
            needle,
        )
        .view_box(68., 68.)
}

const PAD: f32 = 28.;
const PITCH: f32 = 32.;
fn left(step: usize) -> f32 {
    step as f32 * PITCH + (step / 4) as f32 * 10.
}

#[derive(Clone, Debug)]
struct Sweep {
    before: Vec<u8>,
    velocity: u8,
    last: [f32; 2],
}

/// Row-major, zero-based steps. Velocities are 0 (off), 1 (normal), 2 (accent).
#[derive(Clone, Debug)]
pub struct StepMatrix {
    rows: Vec<String>,
    steps: usize,
    cells: Vec<u8>,
    sweep: Option<Sweep>,
    pub playhead: Option<usize>,
}
impl StepMatrix {
    pub fn new(rows: impl IntoIterator<Item = impl Into<String>>, steps: usize) -> Self {
        let rows: Vec<_> = rows.into_iter().map(Into::into).collect();
        Self {
            cells: vec![0; rows.len() * steps],
            rows,
            steps,
            sweep: None,
            playhead: None,
        }
    }
    pub fn velocity(&self, row: usize, step: usize) -> Option<u8> {
        (row < self.rows.len() && step < self.steps).then(|| self.cells[row * self.steps + step])
    }
    pub fn set(&mut self, row: usize, step: usize, velocity: u8) {
        if row < self.rows.len() && step < self.steps {
            self.cells[row * self.steps + step] = velocity.min(2);
        }
    }
    fn toggle(&mut self, i: usize, accent: bool) {
        if let Some(v) = self.cells.get_mut(i) {
            *v = if accent {
                if *v == 2 { 1 } else { 2 }
            } else {
                u8::from(*v == 0)
            };
        }
    }
    fn paint(&mut self, i: usize, d: &Drag, shift: bool) {
        if d.cancelled() {
            if let Some(sweep) = self.sweep.take() {
                self.cells = sweep.before;
            }
            return;
        }
        if i >= self.cells.len() {
            return;
        }
        let pos = [
            left(i % self.steps) + d.start_x + d.dx,
            (i / self.steps) as f32 * PITCH + d.start_y + d.dy,
        ];
        if matches!(d.phase, Phase::Down) {
            let before = self.cells.clone();
            self.toggle(i, shift);
            self.sweep = Some(Sweep {
                before,
                velocity: self.cells[i],
                last: pos,
            });
            return;
        }
        let Some(sweep) = self.sweep.as_mut() else {
            return;
        };
        let [x, y] = sweep.last;
        let dx = pos[0] - x;
        let dy = pos[1] - y;
        // Coalesced input can jump an entire bar. Sample the segment, not just
        // the destination, and respect gutters between pads and beat groups.
        let samples = (dx.abs().max(dy.abs()) / (PAD / 4.))
            .ceil()
            .clamp(1., 16384.) as usize;
        for j in 1..=samples {
            let t = j as f32 / samples as f32;
            let x = x + dx * t;
            let y = y + dy * t;
            if x < 0. || y < 0. || x >= left(self.steps) || y >= self.rows.len() as f32 * PITCH {
                continue;
            }
            let group = (x / left(4)) as usize;
            let c = 4 * group + ((x - group as f32 * left(4)) / PITCH) as usize;
            let r = (y / PITCH) as usize;
            if c < self.steps
                && r < self.rows.len()
                && (0.0..PAD).contains(&(x - left(c)))
                && y % PITCH < PAD
            {
                self.cells[r * self.steps + c] = sweep.velocity;
            }
        }
        sweep.last = pos;
        if matches!(d.phase, Phase::Up) {
            self.sweep = None;
        }
    }
    fn neighbor(&self, i: usize, key: &Key) -> Option<usize> {
        let nav = match key {
            Key::Left => Nav::Left,
            Key::Right => Nav::Right,
            Key::Up => Nav::Up,
            Key::Down => Nav::Down,
            Key::Home => Nav::Home,
            Key::End => Nav::End,
            _ => return None,
        };
        let next = GridFocus2D(RovingFocus {
            current: Some(i),
            rtl: false,
            page: self.steps,
            wrap: false,
        })
        .navigate(nav, self.cells.len(), self.steps, |_| true)?;
        if matches!(nav, Nav::Left | Nav::Right) && next / self.steps != i / self.steps {
            Some(i)
        } else {
            Some(next)
        }
    }
    pub fn build<S: 'static>(&self, p: Paint, key: &str, state: Lens<S, Self>) -> El {
        let mut grid = el()
            .key(key.to_owned())
            .role("grid")
            .row_count(self.rows.len())
            .column_count(self.steps)
            .focus_group()
            .focus_group_wrap(false)
            .focus_group_memory(true)
            .label("Step sequencer");
        if self.cells.is_empty() {
            return grid;
        }
        let h = (self.rows.len() - 1) as f32 * PITCH + PAD;
        let pad_prefix = format!("{key}-");
        grid = grid.size(left(self.steps - 1) + PAD, h).on_a11y_action(
            move |s: &mut S, id, action, _| {
                if action != rune::a11y::Action::Click {
                    return false;
                }
                let Some(i) = id
                    .strip_prefix(&pad_prefix)
                    .and_then(|v| v.parse::<usize>().ok())
                else {
                    return false;
                };
                (state.get_mut)(s).toggle(i, false);
                true
            },
        );
        for first in (4..self.steps).step_by(8) {
            let last = (first + 3).min(self.steps - 1);
            grid = grid.child(
                el().absolute(left(first) - 4., -4.)
                    .size(left(last) - left(first) + PAD + 8., h + 8.)
                    .fill(legend(p).alpha(0.08))
                    .inert(),
            );
        }
        if let Some(c) = self.playhead.filter(|&c| c < self.steps) {
            grid = grid.child(
                el().absolute(left(c) + 2., -5.)
                    .size(24., 3.)
                    .fill(legend(p))
                    .inert(),
            );
        }
        let prefix = Rc::new(key.to_owned());
        for (i, &v) in self.cells.iter().enumerate() {
            let c = i % self.steps;
            let r = i / self.steps;
            let id = format!("{key}-{i}");
            let prefix = prefix.clone();
            let status = match v {
                2 => "accent",
                1 => "active",
                _ => "off",
            };
            let pad = pad_face(p, v)
                .key(id.clone())
                .absolute(left(c), r as f32 * PITCH)
                .size(PAD, PAD)
                .role("gridcell")
                .row_index(r + 1)
                .column_index(c + 1)
                .a11y_selected(v != 0)
                .focusable(true)
                .cursor(Cursor::Pointer)
                .label(format!("{} step {}: {status}", self.rows[r], c + 1))
                .on_drag(move |s: &mut S, d, tx| {
                    if matches!(d.phase, Phase::Down) {
                        tx.focus(id.clone(), false);
                    }
                    (state.get_mut)(s).paint(i, d, tx.mods().shift);
                })
                .on_key_preview(move |s: &mut S, e, tx| {
                    let m = (state.get_mut)(s);
                    if e.key == Key::Enter || matches!(&e.key,Key::Text(t) if t==" ") {
                        m.toggle(i, e.mods.shift);
                        return true;
                    }
                    if let Some(j) = m.neighbor(i, &e.key) {
                        tx.focus(format!("{prefix}-{j}"), true);
                        return true;
                    }
                    false
                });
            grid = grid.child(focus_ring(tactile_press(pad, p), p, 1.));
        }
        grid
    }
}

fn pad_led(p: Paint, accented: bool) -> Color {
    use Theme::*;
    match p.theme {
        BraunFunctionalism | EvangelionNerv => srgb(0xff6428),
        HardwareSpecimen => srgb(0x70ffc0),
        RisographZine => srgb(0xff48b0),
        FrutigerAero => surface::sapphire(p),
        RetroClassicMac => legend(p),
        // The light LCD's middle green only gives a paper pixel 4.39:1.
        GameBoyDmg if accented && !p.dark() => p.text(),
        _ => p.accent_fill(),
    }
}

fn dot_ground(p: Paint, led: Color) -> Color {
    match p.theme {
        // The dot sits 13pt down the 22pt illuminated cap, not on its bright top edge.
        Theme::BraunFunctionalism | Theme::HardwareSpecimen | Theme::EvangelionNerv => {
            mix_srgb(led, Color::BLACK, 0.28 * 13. / 22.)
        }
        _ => led,
    }
}

fn accent_dot(p: Paint, led: Color) -> Color {
    if p.theme == Theme::GameBoyDmg {
        return p.spec.bg_panel;
    }
    legible_ink(crate::ornament::ink_on(p, led), dot_ground(p, led))
}

fn pad_face(p: Paint, v: u8) -> El {
    use Theme::*;
    let ink = legend(p);
    let on = v > 0;
    let led = pad_led(p, v == 2);
    let idle = if p.theme == KineticMenu && p.dark() {
        p.spec.bg_sidebar
    } else {
        mix_srgb(p.spec.bg_panel, ink, 0.1)
    };
    let fill = if on { led } else { idle };
    let base = el().center();
    let base = if p.theme == RawText {
        base
    } else {
        base.hover_fill(mix_srgb(fill, ink, 0.16))
    };
    let mut face = match p.theme {
        RawText => base.child(
            text(match v {
                2 => "[!]",
                1 => "[#]",
                _ => "[.]",
            })
            .font(p.mono())
            .color(ink)
            .a11y_hidden()
            .inert(),
        ),
        RetroWin95 => surface::bevel(base.fill(fill), p, !on),
        FrutigerAero if on => surface::aqua_gel(base, p, surface::AQUA_CIRCLE),
        FrutigerAero => base
            .radius(14.)
            .gradient(
                if p.dark() {
                    srgb(0x284664)
                } else {
                    Color::WHITE
                },
                if p.dark() { srgb(0x091b30) } else { idle },
            )
            .border(1., p.spec.border_strong),
        RisographZine => base
            .child(el().absolute(2., 2.).size(PAD, PAD).fill(ink).inert())
            .child(
                el().absolute(0., 0.)
                    .size(PAD, PAD)
                    .fill(fill)
                    .border(1., ink)
                    .inert(),
            ),
        BraunFunctionalism | HardwareSpecimen | EvangelionNerv => {
            let stone = p.theme == BraunFunctionalism && !p.dark();
            let nerv = p.theme == EvangelionNerv;
            let radius: f32 = if p.theme == BraunFunctionalism {
                5.
            } else {
                1.
            };
            let (well, top, bottom) = if stone {
                (0xb4afa2, 0xeeeae1, 0xd2cdc2)
            } else if nerv {
                (0x110f16, 0x211c23, 0x120e18)
            } else {
                (0x222326, 0x55575a, 0x393b3e)
            };
            base.fill(srgb(well))
                .radius(radius)
                .border(
                    1.,
                    if nerv {
                        led.alpha(0.56)
                    } else {
                        p.spec.border_strong
                    },
                )
                .child(
                    el().size(22., 22.)
                        .radius((radius - 3.).max(0.))
                        .gradient(
                            if on { led } else { srgb(top) },
                            if on {
                                mix_srgb(led, Color::BLACK, 0.28)
                            } else {
                                srgb(bottom)
                            },
                        )
                        .inert()
                        .child(
                            el().absolute(6., 4.)
                                .size(10., 2.)
                                .fill(if on {
                                    Color::WHITE
                                } else if nerv {
                                    srgb(0x948037)
                                } else if stone {
                                    srgb(0x999589)
                                } else {
                                    Color::BLACK
                                })
                                .inert(),
                        ),
                )
        }
        _ => base
            .fill(fill)
            .radius(p.m.radii.sm)
            .border(1., p.spec.border_strong),
    };
    if v == 2 && p.theme != RawText {
        face = face.child(
            el().absolute(
                10.,
                if matches!(
                    p.theme,
                    BraunFunctionalism | HardwareSpecimen | EvangelionNerv
                ) {
                    12.
                } else {
                    10.
                },
            )
            .size(8., 8.)
            .radius(if p.theme == GameBoyDmg { 0. } else { 4. })
            .fill(accent_dot(p, led))
            .inert(),
        );
    }
    face
}

/// Caller supplies dB values and owns peak decay. No timer while audio is idle.
pub struct LevelMeter {
    key: String,
    label: String,
    levels: [f32; 2],
    peaks: [Option<f32>; 2],
    stereo: bool,
    horizontal: bool,
    length: f32,
}
fn db(v: f32) -> f32 {
    if v.is_nan() { -60. } else { v.clamp(-60., 0.) }
}
// -60 dB is silence. Each complete 2 dB lights one cell; only 0 lights clip.
fn lit(level: f32) -> usize {
    (30. - (-db(level) / 2.).ceil()) as usize
}
fn segment_color(p: Paint, at: f32) -> Color {
    let status = p.spec.status;
    match p.theme {
        Theme::RetroClassicMac => legend(p),
        Theme::RisographZine => {
            if at >= -6. {
                srgb(0xff48b0)
            } else {
                legend(p)
            }
        }
        Theme::Blueprint if at < 0. => {
            if at >= -6. {
                legend(p)
            } else {
                p.accent_fill()
            }
        }
        _ if at >= 0. => status.danger.signal,
        _ if at >= -6. => status.warning.signal,
        _ => status.success.signal,
    }
}
impl LevelMeter {
    pub fn new(key: impl Into<String>, level: f32) -> Self {
        Self {
            key: key.into(),
            label: "Level".into(),
            levels: [db(level); 2],
            peaks: [None; 2],
            stereo: false,
            horizontal: false,
            length: 120.,
        }
    }
    pub fn stereo(key: impl Into<String>, left: f32, right: f32) -> Self {
        let mut m = Self::new(key, left);
        m.stereo = true;
        m.levels[1] = db(right);
        m
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    pub fn peak(mut self, value: f32) -> Self {
        self.peaks = [Some(db(value)); 2];
        self
    }
    pub fn peaks(mut self, left: f32, right: f32) -> Self {
        self.peaks = [Some(db(left)), Some(db(right))];
        self
    }
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }
    /// Length along the level axis (width for horizontal meters).
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.length = height.max(60.);
        }
        self
    }
    fn channel(&self, p: Paint, i: usize) -> El {
        let (w, h) = if self.horizontal {
            (self.length, 10.)
        } else {
            (10., self.length)
        };
        let level = self.levels[i];
        let mut shape = Shape::new();
        let rect = |at: f32, len: f32| {
            if self.horizontal {
                [at, 0., len, h]
            } else {
                [0., h - at - len, w, len]
            }
        };
        let pitch = self.length / 30.;
        let well = mix_srgb(
            p.spec.bg_panel,
            Color::BLACK,
            if p.dark() { 0.42 } else { 0.12 },
        );
        shape = shape.rect([0., 0., w, h], well);
        let unlit = mix_srgb(well, legend(p), if p.dark() { 0.24 } else { 0.18 });
        for j in 0..30 {
            let color = if j < lit(level) {
                segment_color(p, 2. * (j + 1) as f32 - 60.)
            } else {
                unlit
            };
            shape = shape.rect(rect(j as f32 * pitch, pitch - 1.), color);
        }
        let mut display = format!("{level:.1} dB");
        if let Some(peak) = self.peaks[i] {
            let cells = lit(peak);
            if cells > 0 {
                shape = shape.rect(rect(cells as f32 * pitch - 2., 1.), legend(p));
            }
            display.push_str(&format!(", peak {peak:.1} dB"));
        }
        let (key, label) = if self.stereo {
            let side = if i == 0 { "left" } else { "right" };
            (
                format!("{}-{side}", self.key),
                format!("{} {side}", self.label),
            )
        } else {
            (self.key.clone(), self.label.clone())
        };
        canvas(shape.view_box(w, h))
            .size(w, h)
            .key(key)
            .role("meter")
            .label(label)
            .range_value(level.into(), -60., 0.)
            .a11y_value(display)
    }
    pub fn build(self, p: Paint) -> El {
        let first = self.channel(p, 0);
        if !self.stereo {
            return first;
        }
        let pair = if self.horizontal { col() } else { row() };
        pair.key(self.key.clone())
            .gap(3.)
            .child(first)
            .child(self.channel(p, 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, KeyEvent, Mods, PhysicalInput, Runtime};

    #[test]
    fn win95_active_arc_reads_on_the_synth_panel() {
        for dark in [false, true] {
            let p = Paint::themed(Theme::RetroWin95, dark, crate::Density::Standard, 2.);
            let (_, signal, ..) = dial_style(p, legend(p));
            assert_eq!(signal, p.accent_fill());
            assert!(wcag(signal, p.spec.bg_panel) >= 4.5);
        }
    }

    #[test]
    fn accented_pads_keep_their_signal_across_vanguard() {
        for &theme in Theme::VANGUARD {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, crate::Density::Standard, 2.);
                let led = pad_led(p, true);
                let dot = accent_dot(p, led);
                assert!(wcag(dot, led) >= 4.5, "{theme:?} dark={dark}");
                assert!(wcag(dot, dot_ground(p, led)) >= 4.5, "{theme:?} dark={dark}");
                if theme == Theme::GameBoyDmg {
                    assert_eq!(dot, p.spec.bg_panel);
                }
            }
        }
    }

    struct Rig {
        knob: KnobState,
        matrix: StepMatrix,
        previews: Vec<f32>,
        history: Vec<(f32, f32)>,
        p: Paint,
    }
    fn mount(theme: Theme, dark: bool) -> Runtime<Rig> {
        let mut matrix = StepMatrix::new(["Kick", "Snare", "Hat", "Ride"], 16);
        matrix.playhead = Some(3);
        matrix.set(3, 15, 2);
        let rig = Rig {
            knob: KnobState::new(-0.5, -1., 1., 0.1),
            matrix,
            previews: vec![],
            history: vec![],
            p: Paint::themed(theme, dark, crate::Density::Standard, 1.),
        };
        let mut rt = Runtime::new(
            rig,
            |s: &Rig, _| {
                let p = s.p;
                col()
                    .child(el().h(100.))
                    .child(
                        RotaryKnob::new("pan", "Pan", crate::lens!(Rig=>knob))
                            .bipolar(true)
                            .default_value(0.25)
                            .unit(" st")
                            .decimals(2)
                            .detents([Detent {
                                value: 0.,
                                capture_pt: 3.,
                                label: "Center",
                            }])
                            .on_change(|s, v| s.previews.push(v))
                            .on_commit(|s, a, b| s.history.push((a, b)))
                            .build(s, p),
                    )
                    .child(s.matrix.build(p, "seq", crate::lens!(Rig=>matrix)))
                    .child(LevelMeter::new("mono", 0.).peak(-3.).build(p))
                    .child(
                        LevelMeter::stereo("out", -16., -3.)
                            .peaks(-9., 0.)
                            .horizontal(true)
                            .build(p),
                    )
            },
            (800., 640.),
            Env::new(dark, 1.),
        );
        rt.frame(0.);
        rt.settle_all();
        rt.frame(0.01);
        rt
    }
    fn center(rt: &Runtime<Rig>, id: &str) -> (f32, f32) {
        let [x, y, w, h] = rt.presented(id).unwrap().0;
        (x + w / 2., y + h / 2.)
    }
    fn key(rt: &mut Runtime<Rig>, key: Key, shift: bool) {
        rt.key(KeyEvent {
            key,
            mods: Mods {
                shift,
                ..Default::default()
            },
        });
        rt.frame(0.01);
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-6, "{a} != {b}");
    }

    #[test]
    fn fine_drag_is_incremental_and_escape_rolls_back_preview() {
        let mut rt = mount(Theme::BraunFunctionalism, false);
        let (x, y) = center(&rt, "pan");
        rt.pointer_down(x, y);
        rt.pointer_move(x, y - 2.);
        rt.frame(0.01);
        assert!(rt.state.knob.is_dragging());
        assert!(rt.state.previews.is_empty());
        rt.pointer_move(x, y - 19.);
        rt.frame(0.01);
        near(rt.state.knob.value(), -0.3);
        rt.physical_input(PhysicalInput::Modifiers(Mods {
            shift: true,
            ..Default::default()
        }));
        rt.pointer_move(x, y - 27.);
        rt.frame(0.01);
        near(rt.state.knob.value(), -0.29);
        rt.physical_input(PhysicalInput::Modifiers(Mods::default()));
        rt.pointer_move(x, y - 35.);
        rt.frame(0.01);
        near(rt.state.knob.value(), -0.19);
        key(&mut rt, Key::Escape, false);
        rt.pointer_up(x, y - 35.);
        rt.frame(0.01);
        assert_eq!(rt.state.knob.value(), -0.5);
        assert_eq!(rt.state.previews.last(), Some(&-0.5));
        assert!(rt.state.history.is_empty());
        assert!(!rt.state.knob.is_dragging());
    }
    #[test]
    fn detent_bypass_and_one_transaction_per_drag() {
        for alt in [false, true] {
            let mut rt = mount(Theme::HardwareSpecimen, true);
            let (x, y) = center(&rt, "pan");
            assert_eq!(rt.state.knob.deadline(), None);
            rt.pointer_down(x, y);
            rt.pointer_move(x, y - 20.);
            rt.frame(0.01);
            rt.physical_input(PhysicalInput::Modifiers(Mods {
                alt,
                ..Default::default()
            }));
            rt.pointer_move(x, y - 42.);
            rt.frame(0.01);
            let start = rt.state.knob.deadline();
            if !alt {
                near(rt.state.knob.stop.pulse, 1.);
            }
            assert!(rt.state.history.is_empty());
            rt.pointer_up(x, y - 42.);
            rt.frame(0.01);
            let n = &mut rt.state.knob;
            near(n.value(), if alt { -0.0125 } else { 0. });
            assert_eq!(rt.state.history, vec![(-0.5, n.value())]);
            if !alt {
                let start = start.unwrap();
                assert!(n.advance(start + 0.0375));
                near(n.stop.pulse, 0.5);
                assert!(n.advance(start + 0.076));
            }
            assert_eq!(n.deadline(), None);
            assert!(!n.advance(5.));
        }
    }
    #[test]
    fn double_click_reset_and_keyboard_edits() {
        let mut rt = mount(Theme::RawText, false);
        let (x, y) = center(&rt, "pan");
        for _ in 0..2 {
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.03);
        }
        assert_eq!(rt.state.history, vec![(-0.5, 0.25)]);
        rt.update(|_, tx| tx.focus("pan", true));
        rt.frame(0.01);
        for (k, shift, want) in [
            (Key::Up, false, 0.35),
            (Key::Down, true, 0.34),
            (Key::Right, true, 0.35),
            (Key::Left, false, 0.25),
            (Key::Home, false, -1.),
            (Key::End, false, 1.),
        ] {
            key(&mut rt, k, shift);
            near(rt.state.knob.value(), want);
        }
        assert_eq!(rt.state.history.len(), 7);
    }
    #[test]
    fn assistive_actions_edit_the_same_model() {
        use rune::a11y::Action;
        let mut rt = mount(Theme::TufteDataInk, false);
        assert!(rt.accessibility_action("pan", Action::Increment, None));
        rt.frame(0.01);
        near(rt.state.knob.value(), -0.4);
        assert_eq!(rt.state.history.len(), 1);
        assert!(rt.accessibility_action("seq-1", Action::Click, None));
        rt.frame(0.01);
        assert_eq!(rt.state.matrix.velocity(0, 1), Some(1));
    }
    #[test]
    fn arrows_toggle_and_accent() {
        let mut rt = mount(Theme::RetroWin95, false);
        rt.update(|_, tx| tx.focus("seq-0", true));
        rt.frame(0.01);
        for k in [Key::Right, Key::Down, Key::Enter] {
            key(&mut rt, k, false);
        }
        assert_eq!(rt.state.matrix.velocity(1, 1), Some(1));
        key(&mut rt, Key::Text(" ".into()), true);
        assert_eq!(rt.state.matrix.velocity(1, 1), Some(2));
        for k in [Key::Left, Key::Up, Key::Text(" ".into())] {
            key(&mut rt, k, false);
        }
        assert_eq!(rt.state.matrix.velocity(0, 0), Some(1));
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.label.as_deref() == Some("Kick step 1: active"))
        );
    }
    #[test]
    fn sweep_crosses_beat_gaps_retraces_and_erases() {
        let mut rt = mount(Theme::BraunFunctionalism, false);
        let (x, y) = center(&rt, "seq-0");
        let (end, _) = center(&rt, "seq-15");
        for v in [1, 0] {
            rt.pointer_down(x, y);
            rt.pointer_move(end, y);
            rt.frame(0.01);
            rt.pointer_move(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.01);
            assert_eq!(&rt.state.matrix.cells[..16], &[v; 16]);
            assert_eq!(&rt.state.matrix.cells[16..32], &[0; 16]);
        }
        rt.pointer_down(x, y);
        rt.pointer_move(end, y);
        key(&mut rt, Key::Escape, false);
        assert_eq!(&rt.state.matrix.cells[..16], &[0; 16]);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.01);
        assert_eq!(rt.state.matrix.velocity(0, 0), Some(1));
    }
    #[test]
    fn levels_hold_independently_and_light_overload_only_at_full_scale() {
        let mono = LevelMeter::new("in", f32::NAN).peak(2.);
        assert_eq!(mono.levels[0], -60.);
        assert_eq!(mono.peaks[0], Some(0.));
        let stereo = LevelMeter::stereo("out", -100., 5.).peaks(-9., 1.);
        assert_eq!(stereo.levels, [-60., 0.]);
        assert_eq!(stereo.peaks, [Some(-9.), Some(0.)]);
        let p = Paint::themed(Theme::HardwareSpecimen, true, crate::Density::Standard, 1.);
        assert_eq!(segment_color(p, -8.), p.spec.status.success.signal);
        assert_eq!(segment_color(p, -6.), p.spec.status.warning.signal);
        assert_eq!(segment_color(p, 0.), p.spec.status.danger.signal);
        assert_eq!(
            [-60., -58., -4.15, -4., -0.01, 0.].map(lit),
            [0, 1, 27, 28, 29, 30]
        );
    }
    #[test]
    fn log_sweep_and_keyboard_preserve_ratios() {
        let mut knob = KnobState::new(1800., 80., 14000., 10.);
        assert!((knob.fraction(Taper::Log) - 0.603).abs() < 0.001);
        knob.set(knob.increment(Taper::Log, 1.));
        assert_eq!(knob.value(), 2025.);
        knob.set(knob.increment(Taper::Log, -1.));
        assert_eq!(knob.value(), 1800.);
        let bipolar = KnobState::new(0., -1., 1., 0.1);
        assert_eq!(bipolar.fraction(Taper::Log), 0.5);
    }
    #[test]
    fn panel_semantics_and_targets_across_vanguard() {
        for &theme in Theme::VANGUARD {
            for dark in [false, true] {
                let rt = mount(theme, dark);
                let p = rt.state.p;
                assert!(
                    !rt.animating() && !rt.live_pending() && rt.next_wake().is_none(),
                    "{theme:?} dark={dark}"
                );
                assert!(wcag(legend(p), p.spec.bg_panel) >= 4.5);
                let elements = rt.elements();
                assert_eq!(elements.iter().filter(|e| e.role == "meter").count(), 3);
                assert_eq!(elements.iter().filter(|e| e.role == "gridcell").count(), 64);
                assert!(elements.iter().any(|e| e.role == "slider" && e.focusable));
                for i in 0..64 {
                    let [_, _, w, h] = rt.presented(&format!("seq-{i}")).unwrap().0;
                    assert!(w >= 24. && h >= 24.);
                }
                let [_, _, w, h] = rt.presented("pan").unwrap().0;
                assert!(w >= 44. && h >= 44.);
            }
        }
    }
}
