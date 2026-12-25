use crate::{Paint, color::mix_srgb, ornament};
use rune::{Curve, Easing, El, FileHandle, Live, Tx, col, el, row, text};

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

// Antiderivative of 1-smoothstep, including its plateau. Frame skips and
// sub-frame retargets integrate exactly, independent of refresh rate.
struct Impulse {
    start: f64,
    base: f64,
    rate: f64,
    hold: f64,
    decay: f64,
}
impl Impulse {
    fn sample(&self, now: f64) -> (f64, f64) {
        let age = (now - self.start).max(0.);
        let u = ((age - self.hold) / self.decay).clamp(0., 1.);
        let area = age.min(self.hold) + self.decay * (u - u.powi(3) + 0.5 * u.powi(4));
        (self.base + self.rate * area, self.rate * (1. - u * u * (3. - 2. * u)))
    }
}

/// One per mounted zone. Forward `AppSpec::poll` to `tick(now, tx)` and reset
/// on unmount. File validation, picker permissions and submit belong to the host.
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
    impulse: Option<Impulse>,
    phase: Live<f32>,
    edge_uniform: Live<f32>,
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
            impulse: None,
            phase: Live::new(0.),
            edge_uniform: Live::new(0.),
        }
    }
}
impl DropMotion {
    /// Start from a settled pointer pose, without scheduling a transition.
    pub fn hovered() -> Self {
        let mut motion = Self::default();
        motion.change(|m| m.hover = true, false, &mut Tx::default());
        motion.phase.set(0.1875);
        motion
    }
    /// Cancel pending motion without invalidating shader bindings on a same-frame remount.
    pub fn reset(&mut self) {
        self.phase.set(0.);
        self.edge_uniform.set(0.);
        *self = Self {
            phase: self.phase.clone(),
            edge_uniform: self.edge_uniform.clone(),
            ..Self::default()
        };
    }
    /// Host validation is a hard cut, even while a drag is animating.
    pub fn set_rejected(&mut self, rejected: bool) {
        self.rejected = rejected;
        self.impulse = None;
        let on = self.active();
        for track in [&mut self.edge, &mut self.zoom, &mut self.disk] {
            track.aim(on, 0., false);
        }
        self.edge_uniform.set(self.edge.value);
    }
    fn active(&self) -> bool {
        !self.rejected && (self.hover || self.focus || self.drag)
    }
    fn change(&mut self, set: impl FnOnce(&mut Self), animate: bool, tx: &mut Tx) {
        let active = self.active();
        let submit = self.submit_hover || self.submit_focus;
        set(self);
        let now = tx.clock();
        let on = self.active();
        if on != active {
            let (base, rate) = self.impulse.as_ref().map_or((self.phase.get() as f64, 0.), |i| i.sample(now));
            self.phase.set(base as f32);
            self.impulse = animate.then_some(Impulse {
                start: now,
                base,
                rate: if on { 0.30 } else { rate },
                hold: if on { 0.35 } else { 0. },
                decay: if on { 0.55 } else { 0.24 },
            });
            for track in [&mut self.edge, &mut self.zoom, &mut self.disk] {
                track.aim(on, now, animate);
            }
        }
        if submit != (self.submit_hover || self.submit_focus) {
            self.wash.aim(!submit, now, animate);
            self.submit_edge.aim(!submit, now, animate);
        }
        self.edge_uniform.set(self.edge.value);
        if animate && self.running() {
            tx.wake_at(now + 1. / 120.);
        }
    }
    fn running(&self) -> bool {
        self.impulse.is_some() || [self.edge, self.zoom, self.disk, self.wash, self.submit_edge].iter().any(|t| t.value != t.to)
    }
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let moving = self.impulse.is_some();
        if let Some(i) = &self.impulse {
            let (phase, rate) = i.sample(now);
            self.phase.set(phase as f32);
            if rate <= 0. {
                self.impulse = None;
            }
        }
        let rebuild = self.edge.tick(now, 0.5, OUT)
            | self.disk.tick(now, 0.5, DISK)
            | self.zoom.tick(now, 0.7, OUT)
            | self.wash.tick(now, 0.5, OUT)
            | self.submit_edge.tick(now, 0.3, DISK);
        self.edge_uniform.set(self.edge.value);
        if self.running() {
            tx.wake_at(now + 1. / 120.);
        }
        moving || rebuild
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
    pub fn rows(mut self, rows: El) -> Self {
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
        renderer: rune::RendererKind,
        browse: impl Fn(&mut S, &mut Tx) + 'static,
        drop_files: impl Fn(&mut S, &[FileHandle], &mut Tx) + 'static,
        submit: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        let Self { key, state: s, access, staged, rows, scale, contrast, extensions } = self;
        let animate = ornament::glides(p);
        let compact = staged > 0;
        let active = s.active();
        let edge = if animate { s.edge.value } else { f32::from(active) };
        let disk = if animate { s.disk.value } else { 0. };
        let accent = if s.rejected { p.danger() } else { p.accent() };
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
        let classic = p.spec.surface_style == crate::SurfaceStyle::BevelClassic;
        let frame = if classic {
            crate::surface::bevel(super::layer(), p, false)
        } else {
            let rim = if p.theme == crate::DirectionTheme::UkiyoeWoodblock && active {
                p.spec.border_strong
            } else {
                rim
            };
            p.corner(super::layer(), radius).border(p.spec.border_width.max(1.), rim)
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
                .fill(p.spec.bg_card)
                .children((!classic).then(|| {
                    super::warp_in(p, renderer, &s.phase, &s.edge_uniform)
                        .opacity(contrast)
                        .scale(scale * if animate { 1. + s.zoom.value * 0.05 } else { 1. })
                }))
                .child(super::layer().radial_gradient(
                    [0.5, 0.65],
                    0.46,
                    [(0., p.spec.bg_card), (0.34, p.spec.bg_card.alpha(0.92)), (1., p.spec.bg_card.alpha(0.))],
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
        let face = if classic {
            crate::surface::bevel(face, p, true)
        } else {
            face.border(1., p.accent().alpha(0.3 + 0.3 * edge))
        };
        let accent = p.accent();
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
    #[test]
    fn reset_preserves_live_bindings_and_cancels_the_impulse_tail() {
        let mut m = DropMotion::default();
        let (phase, edge) = (m.phase.clone(), m.edge_uniform.clone());
        let mut tx = Tx::default();
        m.change(|s| s.hover = true, true, &mut tx);
        assert!(m.tick(0.71, &mut tx));
        assert!(crate::lens::Tickable::tick(&mut m, 0.78, &mut tx));
        assert_eq!(edge.get(), 1.);
        m.set_rejected(true);
        assert!(!m.active());
        m.reset();
        assert!(!m.running());
        assert_eq!((phase.get(), edge.get()), (0., 0.));
        m.change(|s| s.focus = true, false, &mut tx);
        assert_eq!(edge.get(), 1.);
    }
    #[test]
    fn independent_tracks_and_exact_phase() {
        for hz in [30, 60, 120, 144, 240] {
            let mut m = DropMotion::default();
            let mut tx = Tx::default();
            m.change(|s| s.hover = true, true, &mut tx);
            let mut last = 0.;
            for frame in 1..=hz {
                let time = frame as f64 / hz as f64;
                m.tick(time, &mut tx);
                assert!(m.phase.get() >= last);
                last = m.phase.get();
                if (time - 0.1).abs() < 1e-6 {
                    assert!((m.edge.value - 0.5).abs() < 0.002);
                    assert!((m.disk.value - 0.1339).abs() < 0.002);
                }
            }
            assert_eq!(last, 0.1875);
            assert!(!m.running());
            m.change(|s| s.drag = true, true, &mut tx);
            assert!(!m.running());
        }
    }
}
