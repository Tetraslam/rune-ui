use super::FieldInks;
use crate::{DirectionTheme, Paint, color::mix_srgb, ornament};
use rune::{Curve, Easing, El, FileHandle, Live, Shadow, Tx, col, el, row, text};

#[derive(Default, Clone, Copy)]
struct Track {
    from: f32,
    value: f32,
    to: f32,
    start: f64,
}
impl Track {
    fn aim(&mut self, on: bool, now: f64, animate: bool) {
        self.start = now;
        self.from = self.value;
        self.to = f32::from(on);
        if !animate {
            self.value = self.to;
        }
    }
    fn tick(&mut self, now: f64, duration: f32, ease: Easing) -> bool {
        if self.value == self.to {
            return false;
        }
        let t = ((now - self.start) as f32 / duration).clamp(0., 1.);
        self.value = if t >= 1. { self.to } else { self.from + (self.to - self.from) * ease.eval(t) };
        true
    }
}
const OUT: Easing = Easing::cubic(0., 0., 0.2, 1.);
const DISK: Easing = Easing::cubic(0.4, 0., 0.2, 1.);

/// Field time per second at rest, and while the zone is hovered, focused or dragged over.
const REST: f64 = 0.2;
const LIVE: f64 = 0.6;
/// Seconds to change speed.
const RAMP: f64 = 0.5;

// Speed eases from `from` to `to` and then holds. Integrating it exactly, instead of adding a
// step per frame, keeps the phase continuous across retargets, dropped frames and refresh rates.
#[derive(Clone, Copy)]
struct Flow {
    start: f64,
    base: f64,
    from: f64,
    to: f64,
}
impl Flow {
    /// Field time and speed at `now`.
    fn sample(&self, now: f64) -> (f64, f64) {
        let age = (now - self.start).max(0.);
        let u = (age / RAMP).min(1.);
        let gain = self.to - self.from;
        let eased = RAMP * (u.powi(3) - 0.5 * u.powi(4)) + (age - RAMP).max(0.);
        (self.base + self.from * age + gain * eased, self.from + gain * u * u * (3. - 2. * u))
    }
}

/// One per mounted zone. Forward `AppSpec::poll` to `tick(now, tx)`. File validation, picker
/// permissions and submit belong to the host.
pub struct DropMotion {
    hover: bool,
    focus: bool,
    drag: bool,
    rejected: bool,
    submit_hover: bool,
    submit_focus: bool,
    edge: Track,
    zoom: Track,
    disk: Track,
    wash: Track,
    submit_edge: Track,
    /// The drift layer is on screen: Dither, in a focused window, with motion allowed.
    mounted: bool,
    flow: Option<Flow>,
    /// The clock at the last sample.
    seen: f64,
    phase: Live<f32>,
    edge_uniform: Live<f32>,
    zoom_uniform: Live<f32>,
}
impl Default for DropMotion {
    fn default() -> Self {
        Self {
            hover: false,
            focus: false,
            drag: false,
            rejected: false,
            submit_hover: false,
            submit_focus: false,
            edge: Track::default(),
            zoom: Track::default(),
            disk: Track::default(),
            wash: Track::default(),
            submit_edge: Track::default(),
            mounted: false,
            flow: None,
            seen: 0.,
            phase: Live::new(0.),
            edge_uniform: Live::new(0.),
            zoom_uniform: Live::new(1.),
        }
    }
}
impl DropMotion {
    /// Start from a settled pointer pose, without scheduling a transition.
    pub fn hovered() -> Self {
        let mut motion = Self::default();
        motion.change(|m| m.hover = true, false, &mut Tx::default());
        motion
    }
    /// Cancel pending motion without invalidating shader bindings on a same-frame remount.
    pub fn reset(&mut self) {
        *self = Self {
            mounted: self.mounted,
            seen: self.seen,
            phase: self.phase.clone(),
            edge_uniform: self.edge_uniform.clone(),
            zoom_uniform: self.zoom_uniform.clone(),
            ..Self::default()
        };
        self.phase.set(0.);
        self.steer(self.seen);
        self.publish();
    }
    /// Host validation is a hard cut, even while a drag is animating.
    pub fn set_rejected(&mut self, rejected: bool) {
        self.rejected = rejected;
        let on = self.active();
        for track in [&mut self.edge, &mut self.zoom, &mut self.disk] {
            track.aim(on, 0., false);
        }
        self.steer(self.seen);
        self.publish();
    }
    /// The integrated angle the warp draws, in `0..TAU`. It is periodic, so wrapping never shows.
    pub fn phase(&self) -> &Live<f32> {
        &self.phase
    }
    /// When [`Self::tick`] is next due; `None` while nothing moves.
    pub fn next_wake(&self) -> Option<f64> {
        let quick = self.tracking() || self.flow.is_some_and(|f| f.to > REST || f.sample(self.seen).1 > REST);
        // The resting drift moves a dot every few frames; it does not need the display rate.
        (quick || self.flow.is_some()).then(|| self.seen + if quick { 1. / 120. } else { 1. / 30. })
    }
    fn active(&self) -> bool {
        !self.rejected && (self.hover || self.focus || self.drag)
    }
    fn tracking(&self) -> bool {
        [self.edge, self.zoom, self.disk, self.wash, self.submit_edge].iter().any(|t| t.value != t.to)
    }
    fn set_mounted(&mut self, mounted: bool, tx: &mut Tx) {
        self.mounted = mounted;
        self.steer(tx.clock());
        self.wake(tx);
    }
    /// Retarget the flow from exactly where it is, or stop it.
    fn steer(&mut self, now: f64) {
        self.advance_phase(now);
        if !self.mounted {
            self.flow = None;
            return;
        }
        let to = if self.active() { LIVE } else { REST };
        if self.flow.is_some_and(|f| f.to == to) {
            return;
        }
        let (base, from) = self.flow.map_or((2. * f64::from(self.phase.get()), 0.), |f| f.sample(now));
        self.flow = Some(Flow { start: now, base, from, to });
    }
    fn advance_phase(&mut self, now: f64) {
        self.seen = now;
        if let Some(flow) = &self.flow {
            // The reference shader turns by half its clock.
            self.phase.set((0.5 * flow.sample(now).0).rem_euclid(std::f64::consts::TAU) as f32);
        }
    }
    fn publish(&self) {
        self.edge_uniform.set(self.edge.value);
        self.zoom_uniform.set(1. + 0.05 * self.zoom.value);
    }
    fn wake(&self, tx: &mut Tx) {
        if let Some(at) = self.next_wake() {
            tx.wake_at(at);
        }
    }
    fn change(&mut self, set: impl FnOnce(&mut Self), animate: bool, tx: &mut Tx) {
        let active = self.active();
        let submit = self.submit_hover || self.submit_focus;
        set(self);
        let now = tx.clock();
        let on = self.active();
        if on != active {
            for track in [&mut self.edge, &mut self.zoom, &mut self.disk] {
                track.aim(on, now, animate);
            }
        }
        if submit != (self.submit_hover || self.submit_focus) {
            self.wash.aim(!submit, now, animate);
            self.submit_edge.aim(!submit, now, animate);
        }
        self.steer(now);
        self.publish();
        self.wake(tx);
    }
    /// Returns whether the view must rebuild. The drift itself only moves live uniforms.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        self.advance_phase(now);
        let rebuild = self.edge.tick(now, 0.5, OUT)
            | self.disk.tick(now, 0.5, DISK)
            | self.zoom.tick(now, 0.7, OUT)
            | self.wash.tick(now, 0.5, OUT)
            | self.submit_edge.tick(now, 0.3, DISK);
        self.publish();
        self.wake(tx);
        rebuild
    }
}
impl crate::lens::Tickable for DropMotion {
    fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        DropMotion::tick(self, now, tx)
    }
}

fn activate<S: 'static>(button: El, action: impl Fn(&mut S, &mut Tx) + 'static) -> El {
    let action = std::rc::Rc::new(action);
    let keys = action.clone();
    button
        .cursor(rune::Cursor::Pointer)
        .on_press(move |s: &mut S, tx: &mut Tx| action(s, tx))
        .on_key(move |s: &mut S, ev, tx| {
            if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt {
                return false;
            }
            if ev.key == rune::Key::Enter || matches!(&ev.key,rune::Key::Text(t) if t==" ") {
                if !tx.key_repeat() {
                    keys(s, tx);
                }
                return true;
            }
            false
        })
}

/// File intake with a separate, explicit submit action. `staged` is the host's
/// accepted file count; no submission is inferred from hover or drop.
pub struct ReactiveDropZone<'a, S> {
    key: &'a str,
    state: &'a DropMotion,
    access: fn(&mut S) -> &mut DropMotion,
    staged: usize,
    rows: Option<El>,
    scale: f32,
    contrast: f32,
    extensions: &'a [&'a str],
}
impl<'a, S: 'static> ReactiveDropZone<'a, S> {
    pub fn new(key: &'a str, state: &'a DropMotion, access: fn(&mut S) -> &mut DropMotion) -> Self {
        Self {
            key,
            state,
            access,
            staged: 0,
            rows: None,
            scale: 1.,
            contrast: 1.,
            extensions: &[],
        }
    }
    pub fn from_lens(key: &'a str, host: &'a S, lens: crate::lens::Lens<S, DropMotion>) -> Self {
        Self::new(key, (lens.get)(host), lens.get_mut)
    }
    /// Host-owned file review between the stable target and its submit action.
    pub fn rows(mut self, mut rows: El) -> Self {
        // Review rows belong to the host. Only their actions (e.g. Remove) are buttons.
        fn actions(node: &mut El) {
            if node.handlers.on_press.is_some() {
                *node = std::mem::replace(node, rune::el()).cursor(rune::Cursor::Pointer);
            }
            node.children.iter_mut().for_each(actions);
        }
        actions(&mut rows);
        self.rows = Some(rows);
        self
    }
    /// Zoom the artwork, never the hit target or type. Limit brightness for text contrast.
    pub fn field(mut self, scale: f32, contrast: f32) -> Self {
        self.scale = scale.clamp(1., 4.);
        self.contrast = contrast.clamp(0., 1.);
        self
    }
    pub fn staged(mut self, count: usize) -> Self {
        self.staged = count;
        self
    }
    pub fn extensions(mut self, extensions: &'a [&'a str]) -> Self {
        self.extensions = extensions;
        self
    }
    pub fn build(
        self,
        p: Paint,
        cx: &rune::Cx<S>,
        browse: impl Fn(&mut S, &mut Tx) + 'static,
        drop_files: impl Fn(&mut S, &[FileHandle], &mut Tx) + 'static,
        submit: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        let Self { key, state: s, access, staged, rows, scale, contrast, extensions } = self;
        let renderer = cx.renderer_kind();
        let animate = ornament::glides(p);
        let compact = staged > 0;
        let active = s.active();
        let edge = if animate { s.edge.value } else { f32::from(active) };
        let disk = if animate { s.disk.value } else { 0. };
        let dither = p.theme == DirectionTheme::Dither;
        let inks = FieldInks::of(p.dark());
        let accent = if s.rejected {
            p.danger()
        } else if dither {
            inks.rim
        } else {
            p.accent()
        };
        let ink_text = p.text();
        let title = if s.rejected {
            "Unsupported file type".to_owned()
        } else if s.drag {
            "Release to add files".to_owned()
        } else if compact {
            format!("{staged} staged · Add more files")
        } else {
            "Drop files here or browse files".to_owned()
        };
        let hint = if extensions.is_empty() {
            "All file types".to_owned()
        } else {
            extensions.join("   ·   ")
        };
        let button = |e: El| crate::interact::focus_ring(e.role("button").focusable(true).keyboard_focus_only(), p, 0.).instant_changes();
        let rim = if s.rejected { p.danger() } else { mix_srgb(p.spec.border, accent, edge) };
        let radius = p.round(p.m.radii.lg);
        let frame = p.corner(super::layer(), radius).border(p.spec.border_width.max(p.hair), rim);
        let frame = if dither && edge > 0. {
            frame.box_shadow(Shadow { blur: 40., spread: -10., color: accent.alpha(0.15 * edge), ..Shadow::default() })
        } else {
            frame
        };
        let ground = if dither { inks.back } else { p.spec.bg_card };
        let art: Vec<El> = if dither {
            let field = super::warp_in(p, renderer, &s.phase, &s.edge_uniform).opacity(contrast).scale(scale);
            let field = if animate { field.live_scale(&s.zoom_uniform) } else { field };
            // Mounted only while the field may drift, so the clock follows theme, Reduce Motion and
            // window focus. (Only a root hears `on_window_focus`; this read rebuilds on a change.)
            let clock = (animate && cx.window_focused()).then(|| {
                super::layer()
                    .key("drift")
                    .on_mount(move |s: &mut S, tx| access(s).set_mounted(true, tx))
                    .on_unmount(move |s: &mut S, tx| access(s).set_mounted(false, tx))
            });
            vec![field].into_iter().chain(clock).collect()
        } else if p.theme == DirectionTheme::Drafting {
            vec![super::grid_in(p, renderer)]
        } else {
            Vec::new()
        };
        let diameter = if compact { 40. } else { 64. };
        let ink = if active && !animate {
            accent
        } else {
            mix_srgb(ink_text, accent, disk).alpha(0.56 + 0.44 * disk)
        };
        let plus = el()
            .size(diameter, diameter)
            .radius(p.round(diameter / 2.))
            .center()
            .scale(1. + 0.1 * disk)
            .fill(accent.alpha(0.035 + 0.065 * edge))
            .inert()
            .a11y_hidden()
            .child(el().size(diameter * 0.32, 1.5).radius(1.).fill(ink).offset(0., -2. * disk))
            .child(
                el().absolute(diameter / 2. - 0.75, diameter * 0.34)
                    .size(1.5, diameter * 0.32)
                    .radius(1.)
                    .fill(ink)
                    .offset(0., -2. * disk),
            );
        let fold = if animate { Curve::tween(0.3, DISK) } else { Curve::Instant };
        let instruction = if !compact && !s.drag && !s.rejected {
            row()
                .gap(4.)
                .center()
                .child(
                    text("Drop files here or")
                        .font(p.row_title())
                        .color(ink_text)
                        .truncate()
                        .shrink()
                        .min_w(0.),
                )
                .child(text("browse files").font(p.strong()).color(accent).nowrap())
        } else {
            text(title.clone()).font(p.strong()).color(ink_text).truncate()
        };
        let mut zone = button(
            col()
                .key(key.to_owned())
                .w_full()
                .animated_height(if compact { 144. } else { 260. }, fold)
                .center()
                .gap(if compact { 16. } else { 24. }),
        )
        .label(title)
        .description(hint.clone())
        .radius(radius)
        .child(
            p.corner(super::layer(), radius)
                .clip_rounded(radius)
                .fill(ground)
                .children(art)
                .child(super::layer().fill(accent.alpha(if dither { 0. } else { 0.05 * edge })))
                .child(super::layer().radial_gradient(
                    [0.5, 0.65],
                    0.46,
                    [(0., ground), (0.34, ground.alpha(0.92)), (1., ground.alpha(0.))],
                )),
        )
        .child(frame)
        .child(plus)
        .child(
            col()
                .w_full()
                .px(8.)
                .center()
                .gap(8.)
                .inert()
                .a11y_hidden()
                .child(instruction)
                .children((!compact || s.rejected).then(|| text(hint).font(p.meta()).color(p.muted()).truncate())),
        )
        .on_hover_change(move |s: &mut S, b, tx| access(s).change(|s| s.hover = b, animate, tx))
        .on_focus_change(move |s: &mut S, b, tx| access(s).change(|s| s.focus = b, animate, tx))
        .on_drop_hover(move |s: &mut S, b, tx| access(s).change(|s| s.drag = b, animate, tx))
        .on_drop_rejected_hover(move |s: &mut S, b, tx| access(s).change(|s| s.rejected = b, animate, tx))
        .on_drop_file_handles(move |s: &mut S, files, tx| {
            access(s).change(
                |s| {
                    s.drag = false;
                    s.rejected = false;
                },
                animate,
                tx,
            );
            drop_files(s, files, tx);
        });
        if !extensions.is_empty() {
            zone = zone.accepts_extensions(extensions);
        }
        let stack = col().key(format!("{key}-intake")).w_full().gap(16.).child(activate(zone, browse));
        if !compact {
            return stack;
        }
        let w = if animate { s.wash.value } else { f32::from(s.submit_focus || s.submit_hover) };
        let edge = if animate { s.submit_edge.value } else { w };
        let return_to = key.to_owned();
        let radius = p.round(p.m.radii.md);
        let face = p
            .corner(row().key(format!("{key}-submit")).w_full().h(48.).center(), radius)
            .clip_rounded(radius)
            .fill(p.spec.bg_card);
        let face = face.border(p.hair.max(1.), accent.alpha(0.3 + 0.3 * edge));
        stack.children(rows).child(activate(
            button(crate::motion::tactile_press(face, p))
                .label(if staged == 1 {
                    "Submit 1 file".to_owned()
                } else {
                    format!("Submit {staged} files")
                })
                .child(super::layer().origin(0., 0.5).scale_xy(w, 1.).fill(accent.alpha(0.08)))
                .child(text("Submit").font(p.strong()).color(accent).a11y_hidden())
                .child(text("→").font(p.strong()).color(accent).a11y_hidden().ml(8.).offset(if p.reduced_motion { 0. } else { 2. * edge }, 0.))
                .on_hover_change(move |s: &mut S, b, tx| access(s).change(|s| s.submit_hover = b, animate, tx))
                .on_focus_change(move |s: &mut S, b, tx| access(s).change(|s| s.submit_focus = b, animate, tx)),
            move |s: &mut S, tx: &mut Tx| {
                if tx.by_keys() {
                    tx.focus(return_to.clone(), true);
                }
                submit(s, tx);
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(clock: f64) -> Tx {
        Tx { clock, ..Tx::default() }
    }

    fn mounted() -> (DropMotion, Tx) {
        let (mut m, mut tx) = (DropMotion::default(), Tx::default());
        m.set_mounted(true, &mut tx);
        (m, tx)
    }

    #[test]
    fn reset_preserves_live_bindings_and_settles_every_track() {
        let (mut m, mut tx) = mounted();
        let (phase, edge) = (m.phase.clone(), m.edge_uniform.clone());
        m.change(|s| s.hover = true, true, &mut tx);
        assert!(m.tick(0.71, &mut tx));
        assert_eq!(edge.get(), 1.);
        m.set_rejected(true);
        assert!(!m.active() && !m.tracking());
        m.reset();
        assert_eq!((phase.get(), edge.get(), m.zoom_uniform.get()), (0., 0., 1.));
        m.change(|s| s.focus = true, false, &mut tx);
        assert_eq!(edge.get(), 1.);
    }

    #[test]
    fn phase_is_the_same_at_every_refresh_rate() {
        // Rest ramps from 0 to 0.2, then a hover at 1 s ramps to 0.6; the shader takes half.
        let expected = 0.5 * (0.2 * 0.75 + 0.2 + 0.4 * 0.75);
        for hz in [30, 60, 120, 144, 240] {
            let (mut m, mut tx) = mounted();
            let mut last = 0.;
            for frame in 1..=2 * hz {
                if frame == hz + 1 {
                    m.change(|s| s.hover = true, true, &mut at(1.));
                    assert!((m.phase.get() - last).abs() < 1e-6, "a hover never jumps the field");
                }
                m.tick(frame as f64 / hz as f64, &mut tx);
                assert!(m.phase.get() >= last);
                last = m.phase.get();
            }
            assert!((last - expected).abs() < 1e-5, "{hz} Hz: {last}");
            assert!(!m.tracking() && (m.zoom_uniform.get() - 1.05).abs() < 1e-6);
        }
    }

    #[test]
    fn resting_drift_moves_uniforms_without_rebuilding() {
        let (mut m, mut tx) = mounted();
        assert!(!m.tick(1., &mut tx));
        assert!(m.phase.get() > 0.);
        let wait = m.next_wake().map(|at| at - 1.);
        assert!(wait.is_some_and(|w| w > 1. / 60.), "rest does not run at the display rate");
    }

    #[test]
    fn nothing_wakes_while_the_drift_layer_is_away() {
        let mut m = DropMotion::default();
        let mut tx = Tx::default();
        m.tick(1., &mut tx);
        assert_eq!(m.next_wake(), None);

        // Blurring the window unmounts the drift layer; focusing it mounts it again.
        let (mut m, _) = mounted();
        m.set_mounted(false, &mut at(2.));
        let held = m.phase.get();
        assert!(held > 0.);
        assert_eq!(m.next_wake(), None);
        m.tick(9., &mut tx);
        assert_eq!(m.phase.get(), held);
        m.set_mounted(true, &mut at(9.));
        assert!((m.phase.get() - held).abs() < 1e-6, "it resumes from where it stopped");
        assert!(m.next_wake().is_some());
    }

    #[test]
    fn a_reduced_pose_lands_at_once_and_sleeps() {
        let mut m = DropMotion::default();
        m.change(|s| s.hover = true, false, &mut at(1.));
        assert_eq!(m.edge_uniform.get(), 1.);
        assert_eq!(m.next_wake(), None);
    }
}
