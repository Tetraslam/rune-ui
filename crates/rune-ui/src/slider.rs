//! Direction-aware chrome over Rune's native capture, stepping, cancellation and accessibility.
use crate::{DirectionTheme as Theme, Paint};
use rune::{El, GridTrack, Tx, el};
use rune_kit::{ControlSize, Kit, State};

/// The same scale and cap are used on both scalar fields and time axes. Geometry
/// stays independent of the native slider's capture, keyboard and focus target.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ScrubberLook {
    Fader, Needle, Scope, Dot, Square, Written, Bevel, Gel, Plain,
}

impl ScrubberLook {
    pub(crate) fn of(theme: Theme) -> Self {
        match theme {
            Theme::BraunFunctionalism => Self::Fader,
            Theme::WarmPaper | Theme::Lens => Self::Needle,
            Theme::HardwareSpecimen => Self::Scope,
            Theme::TufteDataInk => Self::Dot,
            Theme::SwissTypographic => Self::Square,
            Theme::RawText => Self::Written,
            Theme::RetroWin95 => Self::Bevel,
            Theme::FrutigerAero => Self::Gel,
            _ => Self::Plain,
        }
    }

    pub(crate) fn geometry(self, size: f32) -> (f32, f32, f32) {
        let h = (size * 0.68).round();
        match self {
            Self::Fader => (3., (h * 0.52).round(), h.min(12.)),
            Self::Needle => (2., 4., h),
            Self::Scope => (5., 2., h.min(12.)),
            Self::Dot => (1., 6., 6.),
            Self::Square => (4., 10., 10.),
            Self::Written => (6., 7., 14.),
            Self::Bevel => (4., 10., h),
            Self::Gel => (5., h, h),
            Self::Plain => (3., 4., h),
        }
    }

    pub(crate) fn signal(self, p: Paint) -> rune::Color {
        match self {
            Self::Square | Self::Written | Self::Dot => p.text(),
            Self::Scope => p.spec.accent,
            _ => p.accent_fill(),
        }
    }

    pub(crate) fn track(self, line: El, p: Paint, played: bool, signal: rune::Color) -> El {
        let ink = if played { signal } else { p.spec.border_strong };
        if !played && p.theme == Theme::Blueprint {
            return line.fill(ink.alpha(0.32));
        }
        match self {
            Self::Bevel => crate::surface::bevel(line.fill(p.spec.bg_panel), p, false),
            Self::Gel if played => line.radius(2.5).gradient(crate::color::srgb(0x2a9bdf), crate::surface::sapphire(p))
                .child(el().key("specular").pin(Some(1.), Some(0.), Some(1.), None).h(2.)
                    .gradient(rune::Color::WHITE.alpha(0.85), rune::Color::WHITE.alpha(0.18)).inert()),
            Self::Written if played => pattern(line.fill(p.spec.bg_panel), ink, &EQUAL, [8., 6.]),
            Self::Written => pattern(line, p.muted(), &DASH, [8., 6.]),
            Self::Scope => pattern(line, ink, &SEGMENT, [5., 5.]),
            Self::Needle | Self::Gel => line.fill(ink).radius(2.),
            _ => line.fill(ink),
        }
    }

    pub(crate) fn scale(self, rail: El, p: Paint, hit: f32) -> El {
        match self {
            Self::Scope | Self::Fader => {
                let marks = el().key("scale").absolute(0., hit / 2. + 8.).w_full().h(4.).inert().a11y_hidden();
                rail.child(pattern(marks, p.muted(), &TICKS, [20., 4.]))
            }
            Self::Written => {
                let bracket = |s| rune::text(s).font(p.row_title()).color(p.text()).inert().a11y_hidden();
                let top = (hit - p.row_title().line_height) / 2.;
                rail.child(bracket("[").absolute(-7., top)).child(bracket("]").pin(None, Some(top), Some(-7.), None))
            }
            _ => rail,
        }
    }

    pub(crate) fn cap(self, knob: El, p: Paint, h: f32) -> El {
        let knob = knob.center().fill(p.text());
        match self {
            Self::Fader => knob.border(1., p.spec.border).child(el().size(1., h * 0.5).fill(p.spec.bg_panel)),
            Self::Scope => knob.fill(p.spec.accent),
            Self::Dot => knob.radius(h / 2.).fill(p.accent()),
            Self::Square => knob.fill(p.spec.bg_panel).border(1., p.text()),
            Self::Bevel => crate::surface::bevel(knob.fill(p.spec.bg_panel), p, true),
            Self::Gel => crate::surface::aqua_gel(knob, p, h / 2.),
            _ => knob,
        }
    }
}

// A fixed-pitch glyph strip stays aligned across both halves of a moving rail.
thread_local! {
    static EQUAL: rune::Pixels = mask(&["######..", "........", "........", "######.."]);
    static DASH: rune::Pixels = mask(&["......", "#####.", "......"]);
    static SEGMENT: rune::Pixels = mask(&["####."]);
    static TICKS: rune::Pixels = mask(&["#....#....#....#....", "#..................."]);
}

fn mask(rows: &[&str]) -> rune::Pixels {
    let bytes = rows.iter().flat_map(|s| s.bytes())
        .flat_map(|c| [255, 255, 255, if c == b'#' { 255 } else { 0 }]).collect();
    rune::Pixels::from_rgba(rows[0].len() as u32, rows.len() as u32, bytes)
}

fn pattern(line: El, ink: rune::Color, mask: &'static std::thread::LocalKey<rune::Pixels>, pitch: [f32; 2]) -> El {
    mask.with(|tile| line.pixels_tile(tile, pitch).pixels_tint(ink).image_filter(rune::ImageFilter::Nearest))
}

pub struct Slider {
    inner: rune_headless::Slider,
    label: Option<String>,
    hide: bool,
    width: f32,
    fill: bool,
    size: ControlSize,
    state: State,
    accent: Option<rune::Color>,
}
impl Slider {
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self::from_inner(rune_headless::Slider::new(key, value))
    }
    fn from_inner(inner: rune_headless::Slider) -> Self {
        Self {
            inner,
            label: None,
            hide: false,
            width: 180.,
            fill: false,
            size: ControlSize::Regular,
            state: State::Rest,
            accent: None,
        }
    }
    pub(crate) fn parameter<S: 'static>(
        key: String,
        value: f64,
        range: std::ops::RangeInclusive<f64>,
        step: f64,
        change: impl Fn(&mut S, f64, bool, &mut Tx) + 'static,
    ) -> Self {
        let inner = rune_headless::Slider::new_f64(key, value)
            .range_f64(range)
            .step_f64(step)
            .keyboard_step_f64(step)
            .on_change_f64_tx(change);
        Self::from_inner(inner)
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn hide_label(mut self) -> Self {
        self.hide = true;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        if w.is_finite() {
            self.width = w;
        }
        self
    }
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        if disabled {
            self.state = State::Disabled;
        }
        self
    }
    pub fn control_size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
    pub fn range(mut self, r: std::ops::RangeInclusive<f32>) -> Self {
        self.inner = self.inner.range(r);
        self
    }
    pub fn step(mut self, v: f32) -> Self {
        self.inner = self.inner.step(v);
        self
    }
    pub fn keyboard_step(mut self, v: f32) -> Self {
        self.inner = self.inner.keyboard_step(v);
        self
    }
    pub fn mixed(mut self, v: bool) -> Self {
        self.inner = self.inner.mixed(v);
        self
    }
    pub fn knobless(mut self) -> Self {
        self.inner = self.inner.knobless(true);
        self
    }
    pub fn value_text(mut self, v: impl Into<String>) -> Self {
        self.inner = self.inner.value_text(v);
        self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, bool) + 'static) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, f32, bool, &mut Tx) + 'static,
    ) -> Self {
        self.inner = self.inner.on_change_tx(f);
        self
    }
    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.inner = self.inner.on_cancel(f);
        self
    }
    pub fn on_cancel_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.inner = self.inner.on_cancel_tx(f);
        self
    }
    pub fn accent(mut self, color: rune::Color) -> Self {
        self.accent = Some(color);
        self
    }
    /// Kit-only compatibility path: neutral geometry, caller's exact palette.
    pub fn build(self, k: &Kit) -> El {
        self.render(k, None)
    }
    pub fn build_themed(self, p: Paint) -> El {
        self.build_paint(p)
    }
    pub fn build_paint(self, p: Paint) -> El {
        self.render(p.k, Some(p))
    }
    fn render(self, k: &Kit, paint: Option<Paint>) -> El {
        let look = paint.map_or(ScrubberLook::Plain, |p| ScrubberLook::of(p.theme));
        let accent = self.accent.unwrap_or_else(|| paint.map_or(k.c.bg_accent, |p| look.signal(p)));
        let visual: f32 = match self.size {
            ControlSize::Mini => 16.,
            ControlSize::Small => 20.,
            ControlSize::Large => 28.,
            ControlSize::ExtraLarge => 36.,
            _ => 24.,
        };
        let hit = visual.max(26.);
        let (bar, width, height) = look.geometry(visual);
        let width = if self.inner.is_knobless() { 0. } else { width };
        let footprint = if width > 0. && self.size == ControlSize::Mini {
            12.
        } else {
            width
        };
        let spec = self.inner.spec();
        let f = spec.frac(spec.value);
        let disabled = self.state == State::Disabled;
        let mut rail = el().min_w(24.).h(hit).grid_columns(&[
            GridTrack::new(0., 2. * f),
            GridTrack::fixed(footprint),
            GridTrack::new(0., 2. * (1. - f).max(0.)),
        ]);
        let line = |key: &'static str, n, played| {
            let bar = if paint.is_some_and(|p| p.theme == Theme::Blueprint) {
                if played { 3.5 } else { 1.5 }
            } else { bar };
            el().key(key)
                .grid_place(0, n, 0, 1)
                .h(bar)
                .mt((hit - bar) / 2.)
                .a11y_hidden()
        };
        let track = |line: El, played| match paint {
            Some(p) => look.track(line, p, played, accent),
            None => line.fill(if played { accent } else { k.c.border_base }),
        };
        rail = rail.child(track(line("track", 3, false), false));
        if let Some(p) = paint { rail = look.scale(rail, p, hit); }
        if !self.inner.is_mixed() {
            rail = rail.child(track(line("fill", 2, true).mr(footprint / 2.), true));
            if width > 0. {
                let knob = el().key("thumb").size(width, height).a11y_hidden();
                let knob = match paint {
                    Some(p) => look.cap(knob, p, height),
                    None => knob.fill(k.c.text_base),
                };
                rail = rail.child(
                    el().key("knob")
                        .grid_place(1, 1, 0, 1)
                        .size(footprint, height.max(footprint))
                        .mt((hit - height.max(footprint)) / 2.)
                        .center()
                        .a11y_hidden()
                        .child(knob),
                );
            }
        }
        rail = if self.fill {
            rail.w_full().shrink()
        } else {
            rail.w(self.width.max(24.))
        };
        let id = self.inner.key().to_owned();
        let mut inner = self.inner.knob_size(footprint).disabled(disabled);
        if let Some(l) = &self.label {
            inner = inner.label(l.clone());
        }
        let control = inner.content(k.disabled_dim(rail, disabled)).build();
        let control = if disabled {
            control
        } else if let Some(p) = paint {
            crate::interact::focus_ring(crate::motion::tactile_press(control, p), p, 1.)
        } else {
            control.focus_ring(1., 1., accent)
        };
        if !self.hide
            && let Some(l) = self.label
        {
            let field = rune::col()
                .key(format!("{id}-field"))
                .gap(4.)
                .child(
                    rune::text(l)
                        .font(k.ty.small)
                        .color(k.c.text_base)
                        .a11y_hidden(),
                )
                .child(control);
            if self.fill {
                field.w_full().shrink()
            } else {
                field
            }
        } else {
            control
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_and_glass_across_directions() {
        for theme in Theme::ALL {
            for dark in [true, false] {
                let p = Paint::themed(theme, dark, crate::Density::Standard, 2.);
                let mut rt = rune::Runtime::new(
                    p,
                    |p, _| {
                        rune::col().children(
                            [
                                ControlSize::Mini,
                                ControlSize::Small,
                                ControlSize::Regular,
                                ControlSize::Large,
                                ControlSize::ExtraLarge,
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(i, size)| {
                                Slider::new(i.to_string(), 0.5)
                                    .control_size(size)
                                    .accent(rune::Color::WHITE)
                                    .build_paint(*p)
                            }),
                        )
                    },
                    (300., 300.),
                    rune::Env::new(dark, 2.),
                );
                rt.frame(0.);
                if matches!(theme, Theme::BraunFunctionalism | Theme::HardwareSpecimen) {
                    let thumb = rt.presented("thumb").unwrap().0;
                    let marks = rt.presented("scale").unwrap().0;
                    assert!(marks[1] >= thumb[1] + thumb[3] + 2.);
                }
                for i in 0..5 {
                    let [_, _, w, h] = rt.presented(&i.to_string()).unwrap().0;
                    assert!(w >= 24. && h >= 26., "{theme:?} {i} {h}");
                }
                assert_eq!(
                    rt.presented("specular").is_some(),
                    theme == Theme::FrutigerAero
                );
            }
        }
    }
}
