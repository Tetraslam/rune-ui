//! Push buttons. Each direction gives them a different answer to the hand: Studio, Editorial and
//! Specimen wash and give a little, Drafting darkens its rule, Computah reverses ink for paper,
//! and Dither draws a curtain of its lit ink across from the leading edge.

use rune::{Color, El, Icon, IntoPressHandler, Shadow, Tx, TxHandler, icon, row, text};
use rune_headless::format_shortcut;
use rune_kit::{ButtonMetrics, ControlSize, RollingText};

use crate::DirectionTheme::{Computah, Dither, Drafting, Editorial, Specimen, Studio};
use crate::color::mix_srgb;
use crate::interact;
use crate::motion;
use crate::reactive_field::FieldInks;
use crate::theme::{Paint, ThemeSpec};

pub const DISABLED_ALPHA: f32 = 0.45;
const ICON_GAP: f32 = 6.0;
/// A HyperCard push button is the one rounded thing in a square direction.
const PUSH_RADIUS: f32 = 6.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonTone {
    #[default]
    Neutral,
    Primary,
    Ghost,
    GhostMuted,
    Danger,
}

impl ButtonTone {
    pub const ALL: [ButtonTone; 5] = [Self::Neutral, Self::Primary, Self::Ghost, Self::GhostMuted, Self::Danger];

    pub fn material(self, p: Paint) -> ButtonMaterial {
        let s = p.spec;
        let dark = p.dark();
        let (white, black) = (Color::WHITE, Color::BLACK);
        let signal = p.k.c.danger.icon;
        // Drawn directions rule a button off in one line; lit ones catch light along the top.
        let ruled = matches!(p.theme, Editorial | Specimen | Drafting | Computah);
        let contact = |dark_a: f32, light_a: f32| (!ruled).then(|| s.shadow_color.alpha(if dark { dark_a } else { light_a }));
        let mut m = match self {
            Self::Primary => {
                let fill = s.primary_fill;
                let light = fill.luminance() > 0.35;
                ButtonMaterial {
                    fill,
                    hover: if light { mix_srgb(fill, black, 0.08) } else { mix_srgb(fill, white, 0.12) },
                    pressed: mix_srgb(fill, black, if light { 0.16 } else { 0.14 }),
                    rim: Some(if ruled { (fill, fill) } else { (white.alpha(0.24), black.alpha(0.24)) }),
                    glint: (p.theme == Studio && !dark).then_some(white.alpha(0.14)),
                    contact: contact(0.34, 0.16),
                    ink: s.primary_ink,
                    icon: s.primary_ink,
                    lit: None,
                }
            }
            Self::Neutral => {
                let fill = s.bg_control;
                ButtonMaterial {
                    fill,
                    hover: if dark { mix_srgb(fill, white, 0.07) } else { mix_srgb(fill, black, 0.035) },
                    pressed: mix_srgb(fill, black, if dark { 0.16 } else { 0.07 }),
                    rim: Some(if ruled {
                        (s.border_strong, s.border_strong)
                    } else if dark {
                        (white.alpha(0.14), white.alpha(0.07))
                    } else {
                        (black.alpha(0.09), black.alpha(0.16))
                    }),
                    glint: None,
                    contact: contact(0.35, 0.06),
                    ink: s.ink,
                    icon: s.ink,
                    lit: None,
                }
            }
            Self::Danger => {
                let (strong, quiet) = DANGER_RIM;
                let (top, bottom) = if dark { (strong, quiet) } else { (quiet, strong) };
                let ink = if dark { mix_srgb(p.danger(), white, DANGER_LIFT) } else { p.danger() };
                ButtonMaterial {
                    fill: signal.alpha(DANGER_WASH.0),
                    hover: signal.alpha(wash_step(DANGER_WASH.0, DANGER_WASH.1)),
                    pressed: signal.alpha(wash_step(DANGER_WASH.0, DANGER_WASH.2)),
                    rim: Some((signal.alpha(top), signal.alpha(bottom))),
                    glint: None,
                    contact: None,
                    ink,
                    icon: ink,
                    lit: None,
                }
            }
            Self::Ghost | Self::GhostMuted => {
                let muted = self == Self::GhostMuted;
                let ink = if muted { s.ink_muted } else { s.ink };
                ButtonMaterial {
                    fill: Color::TRANSPARENT,
                    hover: p.k.c.hover,
                    pressed: p.k.c.pressed,
                    rim: None,
                    glint: None,
                    contact: None,
                    ink,
                    icon: ink,
                    lit: muted.then_some(s.ink),
                }
            }
        };
        match (p.theme, self) {
            (Editorial, Self::Primary) if dark => {
                m.hover = mix_srgb(m.fill, white, 0.08);
                m.pressed = mix_srgb(m.fill, black, 0.06);
            }
            (Drafting, Self::Neutral) => {
                m.fill = Color::TRANSPARENT;
                m.hover = s.ink.alpha(0.06);
                m.pressed = s.ink.alpha(0.11);
            }
            // Danger keeps its own signal: the wash deepens under the curtain's edge.
            (Dither, Self::Danger) => {}
            (Dither, Self::Primary) => {
                m.hover = mix_srgb(m.fill, FieldInks::of(dark).rim, 0.5);
                m.pressed = mix_srgb(m.hover, black, 0.08);
            }
            (Dither, _) => {
                let ground = if m.fill.a > 0.0 { m.fill } else { s.bg_panel };
                m.hover = interact::curtain(p, ground);
                m.pressed = mix_srgb(m.hover, black, 0.08);
            }
            // The ground takes the ink and the copy takes the paper.
            (Computah, _) => {
                let (ground, copy) = match self {
                    Self::Primary => (s.bg_panel, s.ink),
                    Self::Danger => (m.ink, s.bg_panel),
                    _ => (s.ink, s.bg_panel),
                };
                (m.hover, m.pressed, m.lit) = (ground, ground, Some(copy));
            }
            _ => {}
        }
        m
    }
}

pub const DANGER_WASH: (f32, f32, f32) = (0.12, 0.18, 0.22);
pub const DANGER_LIFT: f32 = 0.25;
pub const DANGER_RIM: (f32, f32) = (0.34, 0.20);

fn wash_step(from: f32, to: f32) -> f32 {
    if from >= 1.0 { 0.0 } else { ((to - from) / (1.0 - from)).clamp(0.0, 1.0) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonMaterial {
    pub fill: Color,
    pub hover: Color,
    pub pressed: Color,
    pub rim: Option<(Color, Color)>,
    pub glint: Option<Color>,
    pub contact: Option<Color>,
    pub ink: Color,
    pub icon: Color,
    pub lit: Option<Color>,
}

impl ButtonMaterial {
    pub fn inks(&self) -> [Color; 3] {
        let lit = self.lit.unwrap_or(self.ink);
        [self.ink, lit, lit]
    }

    pub fn seen(&self, ground: Color) -> [Color; 3] {
        let rest = rune_kit::over(self.fill, ground);
        [rest, rune_kit::over(self.hover, rest), rune_kit::over(self.pressed, rest)]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonSize {
    #[default]
    Regular,
    Small,
}

impl ButtonSize {
    pub const ALL: [ButtonSize; 2] = [Self::Regular, Self::Small];

    pub fn height(self, p: Paint) -> f32 {
        let table = p.k.metrics.button.unwrap_or_else(|| ButtonMetrics::kit(p.k));
        match self {
            Self::Regular => table.get(ControlSize::Large).height,
            Self::Small => table.get(ControlSize::Regular).height,
        }
    }

    pub const fn padding_x(self) -> f32 {
        match self {
            Self::Regular => 12.0,
            Self::Small => 8.0,
        }
    }

    pub fn radius(self, p: Paint) -> f32 {
        match self {
            _ if p.theme == Computah => PUSH_RADIUS,
            _ if p.theme == Specimen => p.m.radii.xs.min(2.0),
            Self::Regular => p.spec.button_radius.unwrap_or(p.m.radii.md),
            Self::Small => p.spec.button_radius.map_or(p.m.radii.sm, |r| (r - 1.0).max(0.0)),
        }
    }

    fn glyph(self) -> f32 {
        match self {
            Self::Regular => 16.0,
            Self::Small => 14.0,
        }
    }
}

/// Lays a button's face on `el`, whatever its content. Copy the caller set keeps its ink under
/// the pointer, so the face only reverses while it is held; [`Button`] reverses on hover too.
pub fn dress(el: El, p: Paint, tone: ButtonTone, radius: f32, live: bool) -> El {
    let m = tone.material(p);
    let el = face(el, p, m, radius);
    match p.theme {
        _ if !live => el,
        Dither => ignite(el, p, m, radius),
        _ => interact::control(el, p, m.hover, m.pressed),
    }
}

/// The resting face: fill, corner, rim and the shadow it stands on.
fn face(el: El, p: Paint, m: ButtonMaterial, radius: f32) -> El {
    // Set directly: `Paint::corner` would square a push button off along with Computah's cards.
    let el = if p.theme == Computah { el.radius(radius) } else { p.corner(el, radius) };
    let mut el = el.fill(m.fill);
    let line = if p.theme == Computah { 1.0 } else { p.hair };
    el = match m.rim {
        Some((_, bottom)) if p.theme == Drafting && m.fill == Color::TRANSPARENT => el.border_sides([0., 0., line, 0.], bottom),
        Some((top, bottom)) if top == bottom => el.border(line, top),
        Some((top, bottom)) => el.border_gradient(line, top, bottom),
        None => el,
    };
    if let Some(color) = m.contact {
        el = el.box_shadow(Shadow { y: 1.0, blur: 2.0, color, ..Shadow::default() });
    }
    if let Some(color) = m.glint {
        el = el.box_shadow(Shadow { y: p.hair, color, inset: true, ..Shadow::default() });
    }
    el
}

/// Animate only the paint width. The stationary host sees the whole hit area
/// even when the cloth is fully furled. No sibling ever reflows.
pub(crate) fn curtain(host: El, p: Paint, fill: Color, radius: f32, lift: Option<rune::Live<[f32; 2]>>) -> El {
    let layer = || rune::el().absolute(0., 0.).w_full().h_full().a11y_hidden();
    let (arrive, leave) = interact::hover_curves(p);
    let width = rune::Live::new(0.);
    let cloth = layer().key("wash").fill(fill).origin(0., 0.5)
        .live_w_frac(width.smooth_with(arrive).rest_with(leave));
    let curtain = p.corner(layer().key("curtain"), radius).clip_rounded(p.round(radius))
        .group_opacity(0., 1.)
        .fill(p.spec.accent.alpha(0.05))
        .child(cloth)
        .child(p.corner(layer(), radius).border(p.hair, p.spec.accent.alpha(0.45)));
    host.hover_group().hover_motion(arrive, leave).child(curtain)
        .on_hover_change_any(move |on, tx| {
            width.set(f32::from(on));
            if let Some(lift) = &lift { lift.set([0., -f32::from(on)]); }
            tx.live_only();
        })
}

/// Dither's answer: the curtain and the halo go under whatever `el` already holds. A press
/// darkens the whole face, since an overlay would lie beneath the curtain.
fn ignite(mut el: El, p: Paint, m: ButtonMaterial, radius: f32) -> El {
    let (arrive, leave) = interact::hover_curves(p);
    let content = std::mem::take(&mut el.children);
    // Danger's hover is a wash; the curtain needs the colour it lands on.
    let cloth = rune_kit::over(m.hover, rune_kit::over(m.fill, p.spec.bg_panel));
    let lift = rune::Live::new([0., 0.]);
    curtain(el, p, cloth, radius, Some(lift.clone()))
        .press_brightness(0.92)
        .child(p.corner(rune::el().key("halo").absolute(0., 0.).w_full().h_full().a11y_hidden(), radius)
            .shadow(0., 18., p.spec.accent.alpha(0.18)).group_opacity(0., 1.))
        .children(content.into_iter().map(|part| part.live_offset(lift.smooth_with(arrive).rest_with(leave))))
}

pub(crate) fn retune_kit(k: &mut rune_kit::Kit, spec: &ThemeSpec) {
    (k.c.bg_contrast, k.c.text_contrast) = (spec.primary_fill, spec.primary_ink);
    let input = inner_edges(k.elevation.input());
    let e = &mut k.elevation;
    e.button_neutral = inner_edges(&e.button_neutral);
    e.button_contrast = inner_edges(&e.button_contrast);
    k.elevation = std::mem::take(&mut k.elevation).with_input(input);
}

fn tooltip(help: Option<&str>, label: &str, shortcut: Option<&str>) -> Option<String> {
    let help = help.filter(|h| !h.trim().is_empty());
    let keys = shortcut.map(format_shortcut).filter(|k| !k.is_empty());
    match (help, keys) {
        (Some(help), Some(keys)) => Some(format!("{help}  {keys}")),
        (None, Some(keys)) if !label.trim().is_empty() => Some(format!("{label}  {keys}")),
        (None, Some(keys)) => Some(keys),
        (Some(help), None) => Some(help.to_owned()),
        (None, None) => None,
    }
}

pub fn inner_edges(layers: &[Shadow]) -> Vec<Shadow> {
    layers
        .iter()
        .map(|s| match *s {
            Shadow { inset: false, blur, x, y, spread, .. } if blur == 0.0 && x == 0.0 => {
                if spread > 0.0 && y == 0.0 {
                    Shadow { inset: true, ..*s }
                } else if spread == 0.0 && y < 0.0 {
                    Shadow { y: -y, inset: true, ..*s }
                } else {
                    *s
                }
            }
            _ => *s,
        })
        .collect()
}

pub struct Button {
    label: String,
    said: Option<String>,
    key: Option<String>,
    tone: ButtonTone,
    size: ButtonSize,
    icon: Option<&'static Icon>,
    disabled: bool,
    min_width: Option<f32>,
    press: Option<TxHandler>,
    rolling: Option<String>,
    focusable: bool,
    help: Option<String>,
    shortcut: Option<String>,
    icon_only: bool,
    circle: bool,
    active: Option<bool>,
    caps: Vec<String>,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            said: None,
            key: None,
            tone: ButtonTone::Neutral,
            size: ButtonSize::Regular,
            icon: None,
            disabled: false,
            min_width: None,
            press: None,
            rolling: None,
            focusable: true,
            help: None,
            shortcut: None,
            icon_only: false,
            circle: false,
            active: None,
            caps: Vec::new(),
        }
    }

    /// A labelled toolbar action. The label remains available to assistive technology.
    pub fn icon_only(key: impl Into<String>, glyph: &'static Icon, label: impl Into<String>) -> Self {
        Self { icon_only: true, ..Self::new(label).key(key).icon(glyph) }
    }

    pub fn circle(mut self) -> Self {
        self.circle = true;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Visible key legends and their spoken equivalent, without binding the shortcut.
    pub fn shortcut_caps(mut self, keys: &[&str]) -> Self {
        self.caps = keys.iter().filter(|k| !k.is_empty()).map(|k| (*k).to_owned()).collect();
        self
    }

    pub fn tone(mut self, tone: ButtonTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn label(mut self, said: impl Into<String>) -> Self {
        self.said = Some(said.into());
        self
    }

    pub fn rolling(mut self, key: impl Into<String>) -> Self {
        self.rolling = Some(key.into());
        self
    }

    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub fn help(mut self, text: impl Into<String>) -> Self {
        self.help = Some(text.into());
        self
    }

    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    pub fn on_press<M>(self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_press_handler(handler.into_tx_handler())
    }

    pub fn on_press_tx<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_press_handler(TxHandler::new(f))
    }

    pub fn on_press_handler(mut self, handler: TxHandler) -> Self {
        self.press = Some(handler);
        self
    }

    pub fn build(self, p: Paint) -> El {
        let size = self.size;
        let live = !self.disabled;
        let tone = if self.active == Some(true) { ButtonTone::Primary } else { self.tone };
        // Computah's default action wears a second ring instead of a reversed face, which there
        // means "under the pointer". A latched tool is the one that stays reversed.
        let ringed = p.theme == Computah && tone == ButtonTone::Primary && self.active.is_none();
        let m = if ringed { ButtonTone::Neutral } else { tone }.material(p);
        let lit = m.lit.filter(|_| live);
        let brighten = |el: El| match lit {
            Some(ink) => interact::reversed(el, ink),
            None => el,
        };

        let font = if self.tone == ButtonTone::GhostMuted { p.row_title() } else { p.strong() };
        let square = self.icon_only && self.caps.is_empty();
        let side = if size == ButtonSize::Small { 28. } else { 30. };
        let height = if square { side } else { size.height(p) };
        let mut said = self.said.unwrap_or_else(|| self.label.clone());
        if !self.caps.is_empty() {
            said.push_str("  ");
            said.push_str(&self.caps.join(" "));
        }
        let mut el = row()
            .h(height)
            .px(if square { 0. } else { size.padding_x() })
            .gap(ICON_GAP)
            .center()
            .role("button")
            .label(said);
        if square { el = el.w(side).min_w(side); }
        if let Some(active) = self.active { el = el.checked(active); }
        if let Some(key) = self.key {
            el = el.key(key);
        }
        if let Some(tip) = tooltip(self.help.as_deref(), &self.label, self.shortcut.as_deref()) {
            el = el.help(tip);
        }
        if let Some(help) = self.help.filter(|h| !h.trim().is_empty()) {
            el = el.description(help);
        }
        if let Some(keys) = self.shortcut.as_deref().map(format_shortcut).filter(|k| !k.is_empty()) {
            el = el.shortcut_hint(keys);
        }
        if let Some(width) = self.min_width {
            el = el.min_w(if square { width.max(side) } else { width });
        }

        if let Some(glyph) = self.icon {
            let glyph = brighten(icon(glyph, size.glyph()).key("icon").color(m.icon).a11y_hidden());
            el = el.child(if live && !matches!(tone, ButtonTone::Primary | ButtonTone::Danger) { interact::glint(glyph, p) } else { glyph });
        }
        el = match self.rolling {
            _ if self.icon_only => el,
            Some(key) => {
                let label = RollingText::new(key, self.label)
                    .font(font)
                    .color(m.ink)
                    .reduced_motion(p.reduced_motion)
                    .build(p.k)
                    .a11y_hidden();
                let el = if p.reduced_motion { el } else { el.motion(RollingText::SPRING).width_leads() };
                el.child(brighten(label))
            }
            None => el.child(brighten(text(self.label).key("label").font(font).color(m.ink).a11y_hidden())),
        };
        if !self.caps.is_empty() {
            let on_face = p.theme == Computah || tone == ButtonTone::Primary || (m.fill.a == 1. && m.ink != p.text());
            let caps = if on_face {
                face_caps(p, &self.caps, m)
            } else {
                crate::surface::mini_caps(p, "shortcut", &self.caps, 18.)
            };
            el = el.child(brighten(caps.a11y_hidden()));
        }

        let radius = if self.circle { height / 2. } else { size.radius(p) };
        let mut el = face(el, p, m, radius);
        if self.circle && p.theme != Editorial { el = el.radius(radius); }
        if ringed {
            let ring = rune::el().key("default-ring").pin(Some(-3.5), Some(-3.5), Some(-3.5), Some(-3.5));
            el = el.child(ring.radius(radius + 3.5).border(1.5, p.text()).inert().a11y_hidden());
        }
        if !live {
            return el.disabled(true).layer_opacity(DISABLED_ALPHA);
        }
        el = match p.theme {
            Dither => ignite(el, p, m, radius),
            Computah => el
                .hover_group()
                .hover_fill(m.hover)
                .press_fill(m.pressed)
                .hover_border(m.ink)
                .hover_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                .press_motion(rune::Anim::INSTANT, rune::Anim::INSTANT),
            _ => interact::control(el, p, m.hover, m.pressed),
        };
        if let Some(ink) = lit {
            el = el.hover_group().press_color(ink);
        }
        el = if self.focusable {
            interact::focus_ring(el.focusable(true).keyboard_focus_only(), p, if ringed { 3. } else { 0. })
        } else {
            el.focusable(false)
        };
        if let Some(press) = self.press {
            el = el.on_press(press);
        }
        motion::tactile_press(el.cursor(rune::Cursor::Pointer), p)
    }
}

fn cap_wash(m: ButtonMaterial) -> Color {
    // Keep the label ink. On midtone faces, skip or reverse the wash
    // rather than dimming a small legend below 5:1.
    let wash = m.ink.alpha(0.10);
    if crate::color::wcag(m.ink, rune_kit::over(wash, m.fill)) >= 5. {
        wash
    } else if m.fill.a == 1. && crate::color::wcag(m.ink, m.fill) < 5. {
        let away = if m.ink.luminance() < m.fill.luminance() { Color::WHITE } else { Color::BLACK };
        mix_srgb(m.fill, away, 0.12)
    } else {
        Color::TRANSPARENT
    }
}

fn face_caps(p: Paint, keys: &[String], m: ButtonMaterial) -> El {
    let ink = m.ink;
    let font = rune::TextStyle {
        family: p.spec.type_voice.mono_family, size: 10.5, line_height: 12.,
        weight: 500., italic: false, tracking: 0., ..p.k.ty.small_medium
    };
    let wash = cap_wash(m);
    row().key("shortcut").center_y().gap(2.).children(keys.iter().enumerate().map(|(i, key)| {
        let legend = if key.chars().count() == 1 { key.to_uppercase() } else { key.clone() };
        let cap = row().key(format!("cap-{i}")).min_w(18.).h(18.).px(4.).center()
            .border(p.hair, ink.alpha(0.52)).fill(wash);
        let cap = p.corner(cap, p.m.radii.sm.min(4.));
        let cap = match m.lit {
            Some(lit) => cap.group_border(lit.alpha(0.52)),
            None => cap,
        };
        cap.child(text(legend).font(font).color(ink).nowrap())
    }))
}

#[cfg(test)]
#[path = "button_tests.rs"]
mod tests;
