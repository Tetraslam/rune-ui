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
}
impl Slider {
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self {
            inner: rune_headless::Slider::new(key, value),
            label: None,
            hide: false,
            width: 180.,
            fill: false,
            size: ControlSize::Regular,
            state: State::Rest,
        }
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
    pub fn build(self, k: &Kit) -> El {
        // Legacy callers supply only a kit, sometimes a local clone with a custom accent.
        let theme = [
            Theme::RetroWin95,
            Theme::HardwareSpecimen,
            Theme::EvangelionNerv,
            Theme::FrutigerAero,
            Theme::WarmPaper,
            Theme::Lens,
        ]
        .into_iter()
        .find(|t| {
            let s = t.spec(k.dark);
            s.bg_panel == k.c.bg_base && s.ink == k.c.text_base
        })
        .unwrap_or_default();
        self.render(
            k,
            Paint::themed(theme, k.dark, crate::Density::Standard, 1.),
        )
    }
    pub fn build_themed(self, p: Paint) -> El {
        self.render(p.k, p)
    }
    fn render(self, k: &Kit, p: Paint) -> El {
        let hit: f32 = match self.size {
            ControlSize::Mini => 16.,
            ControlSize::Small => 20.,
            ControlSize::Large => 28.,
            ControlSize::ExtraLarge => 36.,
            _ => 24.,
        };
        let glass = p.theme == Theme::FrutigerAero;
        let pin = matches!(p.theme, Theme::WarmPaper | Theme::Lens);
        let bar = if pin { 2. } else { (hit / 6.).round() };
        let height = (hit * 0.68).round();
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
        let mut rail = el().min_w(footprint).h(hit).grid_columns(&[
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
            rail = rail.child(line("fill", 2).mr(footprint / 2.).fill(k.c.bg_accent));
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
                        .fill(k.c.bg_accent)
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
            rail.w(self.width.max(footprint))
        };
        let id = self.inner.key().to_owned();
        let mut inner = self.inner.knob_size(footprint).disabled(disabled);
        if let Some(l) = &self.label {
            inner = inner.label(l.clone());
        }
        let control = inner.content(k.disabled_dim(rail, disabled)).build();
        let control = if disabled {
            control
        } else {
            crate::interact::focus_ring(crate::motion::tactile_press(control, p), p, 1.)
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
