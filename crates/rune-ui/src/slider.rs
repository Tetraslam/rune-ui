//! Direction-aware chrome over Rune's native capture, stepping, cancellation and accessibility.
use crate::{DirectionTheme as Theme, Paint};
use rune::{El, GridTrack, Tx, el};
use rune_kit::{ControlSize, Kit, State};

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
        let accent = self.accent.unwrap_or(k.c.bg_accent);
        let visual: f32 = match self.size {
            ControlSize::Mini => 16.,
            ControlSize::Small => 20.,
            ControlSize::Large => 28.,
            ControlSize::ExtraLarge => 36.,
            _ => 24.,
        };
        let hit = visual.max(24.);
        let theme = paint.map(|p| p.theme);
        let glass = theme == Some(Theme::FrutigerAero);
        let pin = matches!(theme, Some(Theme::WarmPaper | Theme::Lens));
        let bar = if pin { 2. } else { (visual / 6.).round() };
        let height = (visual * 0.68).round();
        let width = if self.inner.is_knobless() {
            0.
        } else if pin {
            4.
        } else if glass {
            height * 0.76
        } else {
            (height * 0.52).round()
        };
        let footprint = if width > 0. && self.size == ControlSize::Mini {
            12.
        } else {
            width
        };
        let radius = if glass || pin { height / 2. } else { 0. };
        let spec = self.inner.spec();
        let f = spec.frac(spec.value);
        let disabled = self.state == State::Disabled;
        let mut rail = el().min_w(24.).h(hit).grid_columns(&[
            GridTrack::new(0., 2. * f),
            GridTrack::fixed(footprint),
            GridTrack::new(0., 2. * (1. - f).max(0.)),
        ]);
        let line = |key: &'static str, n| {
            el().key(key)
                .grid_place(0, n, 0, 1)
                .h(bar)
                .mt((hit - bar) / 2.)
                .radius(radius.min(bar / 2.))
                .a11y_hidden()
        };
        rail = rail.child(line("track", 3).fill(k.c.border_base));
        if !self.inner.is_mixed() {
            let mut fill = line("fill", 2).mr(footprint / 2.).fill(accent);
            if glass {
                fill = fill
                    .gradient(
                        crate::color::mix_srgb(accent, rune::Color::WHITE, 0.25),
                        accent,
                    )
                    .child(
                        el().key("specular")
                            .pin(Some(1.), Some(0.), Some(1.), None)
                            .h(1.)
                            .radius(0.5)
                            .fill(rune::Color::WHITE.alpha(0.75))
                            .inert(),
                    );
            }
            rail = rail.child(fill);
            if width > 0. {
                let mut knob = el()
                    .key("thumb")
                    .size(width, height)
                    .radius(radius)
                    .center()
                    .fill(k.c.text_base)
                    .a11y_hidden();
                if glass {
                    knob = knob
                        .fill(accent)
                        .border_gradient(1., rune::Color::WHITE, k.c.border_base)
                        .child(
                            el().size(width * 0.6, height * 0.28)
                                .absolute(width * 0.1, 1.)
                                .radius(radius)
                                .fill(rune::Color::WHITE.alpha(0.68)),
                        );
                } else if !pin {
                    knob = knob
                        .border(1., k.c.border_base)
                        .child(el().size(1., height * 0.48).fill(k.c.bg_base));
                }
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
                for i in 0..5 {
                    let [_, _, w, h] = rt.presented(&i.to_string()).unwrap().0;
                    assert!(w >= 24. && h >= 24., "{theme:?} {i} {h}");
                }
                assert_eq!(
                    rt.presented("specular").is_some(),
                    theme == Theme::FrutigerAero
                );
            }
        }
    }
}
