//! Push buttons cut from the active theme's surface physics: studio top-lit squircles,
//! neobrutalist hard-offset blocks, Win95 bevels, Classic Mac default rings, Frutiger Aero glossy pills,
//! or crisp technical/pixel controls.

use rune::{Color, El, Icon, IntoPressHandler, Shadow, Tx, TxHandler, icon, row, text};
use rune_headless::format_shortcut;
use rune_kit::{ButtonMetrics, ControlSize, RollingText};

use crate::color::mix_srgb;
use crate::motion;
use crate::surface::RIM;
use crate::theme::{Paint, SurfaceStyle, ThemeSpec};

pub const DISABLED_ALPHA: f32 = 0.45;
const ICON_GAP: f32 = 6.0;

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
        let c = &p.k.c;
        let s = p.spec;
        let dark = p.dark();
        let (white, black) = (Color::WHITE, Color::BLACK);
        if p.theme == crate::DirectionTheme::RetroClassicMac && self == Self::Primary {
            // The ring, not a reversed face, identifies the default action.
            return Self::Neutral.material(p);
        }
        // External tool legends also read this material, before Button::build.
        if self == Self::Primary && matches!(p.theme, crate::DirectionTheme::RawText | crate::DirectionTheme::TufteDataInk) {
            let mut m = Self::Ghost.material(p);
            m.ink = p.accent();
            m.icon = m.ink;
            return m;
        }
        if s.surface_style == SurfaceStyle::AquaGloss && self == Self::Primary {
            let fill = crate::surface::sapphire(p);
            return ButtonMaterial {
                fill, hover: mix_srgb(fill, white, 0.06), pressed: mix_srgb(fill, black, 0.12),
                ink: white, icon: white, rim: None, glint: None, contact: None, lit: None,
            };
        }
        match self {
            Self::Primary => {
                let fill = s.primary_fill;
                let hover = if fill.luminance() > 0.35 {
                    mix_srgb(fill, black, 0.08)
                } else {
                    mix_srgb(fill, white, 0.12)
                };
                let pressed = if fill.luminance() > 0.35 {
                    mix_srgb(fill, black, 0.16)
                } else {
                    mix_srgb(fill, black, 0.14)
                };
                let rim = match s.surface_style {
                    SurfaceStyle::HardOffset | SurfaceStyle::PixelStep | SurfaceStyle::PrintOutline => {
                        Some((s.border_strong, s.border_strong))
                    }
                    SurfaceStyle::BevelClassic => Some((s.bevel_light, s.bevel_dark)),
                    _ => Some((white.alpha(0.24), black.alpha(0.24))),
                };
                ButtonMaterial {
                    fill,
                    hover,
                    pressed,
                    rim,
                    glint: match s.surface_style {
                        SurfaceStyle::AquaGloss => Some(white.alpha(0.45)),
                        SurfaceStyle::StudioLit if !dark => Some(white.alpha(0.14)),
                        _ => None,
                    },
                    contact: Some(s.shadow_color.alpha(if dark { 0.34 } else { 0.16 })),
                    ink: s.primary_ink,
                    icon: s.primary_ink,
                    lit: None,
                }
            }
            Self::Neutral => {
                // A 1995 push button is cut from the window's own grey, not from a field's white.
                let fill = match p.theme {
                    crate::DirectionTheme::FrutigerAero if dark => mix_srgb(s.bg_panel, white, 0.09).alpha(0.76),
                    crate::DirectionTheme::FrutigerAero => s.bg_panel.alpha(0.68),
                    crate::DirectionTheme::SwissTypographic if dark => mix_srgb(s.bg_control, s.ink, 0.14),
                    crate::DirectionTheme::WarmPaper | crate::DirectionTheme::LiveDither if !dark =>
                        mix_srgb(s.bg_panel, s.bg_sidebar, 0.55),
                    _ if s.surface_style == SurfaceStyle::BevelClassic => s.bg_panel,
                    _ => s.bg_control,
                };
                let hover = if s.surface_style == SurfaceStyle::BevelClassic {
                    fill
                } else if dark {
                    mix_srgb(fill, white, 0.07)
                } else {
                    mix_srgb(fill, black, 0.035)
                };
                let pressed = mix_srgb(fill, black, if dark { 0.16 } else { 0.07 });
                let rim = match s.surface_style {
                    SurfaceStyle::HardOffset | SurfaceStyle::PixelStep | SurfaceStyle::PrintOutline => {
                        Some((s.border_strong, s.border_strong))
                    }
                    SurfaceStyle::BevelClassic => Some((s.bevel_light, s.bevel_dark)),
                    SurfaceStyle::TechnicalHairline => Some((s.border_strong, s.border_strong)),
                    SurfaceStyle::AquaGloss if dark => Some((white.alpha(0.56), s.accent.alpha(0.52))),
                    SurfaceStyle::AquaGloss => Some((s.accent.alpha(0.42), s.accent.alpha(0.68))),
                    _ if !dark && matches!(p.theme, crate::DirectionTheme::WarmPaper | crate::DirectionTheme::LiveDither) =>
                        Some((s.border_strong.alpha(0.6), s.border_strong)),
                    _ => Some(if dark {
                        (white.alpha(0.14), white.alpha(0.07))
                    } else {
                        (black.alpha(0.09), black.alpha(0.16))
                    }),
                };
                ButtonMaterial {
                    fill,
                    hover,
                    pressed,
                    rim,
                    glint: (s.surface_style == SurfaceStyle::AquaGloss)
                        .then_some(white.alpha(if dark { 0.16 } else { 0.55 })),
                    contact: Some(s.shadow_color.alpha(if dark { 0.30 } else { 0.06 })),
                    ink: s.ink,
                    icon: s.ink,
                    lit: None,
                }
            }
            Self::Danger => {
                let signal = c.danger.icon;
                let (strong, quiet) = DANGER_RIM;
                let (top, bottom) = if dark { (strong, quiet) } else { (quiet, strong) };
                let ink = if dark { mix_srgb(c.danger.fg, white, DANGER_LIFT) } else { c.danger.fg };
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
                ButtonMaterial {
                    fill: Color::TRANSPARENT,
                    hover: c.hover,
                    pressed: c.pressed,
                    rim: None,
                    glint: None,
                    contact: None,
                    ink: if muted { s.ink_muted } else { s.ink },
                    icon: if muted { s.ink_muted } else { s.ink },
                    lit: muted.then_some(s.ink),
                }
            }
        }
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
        if p.theme == crate::DirectionTheme::HardwareSpecimen { return p.m.radii.xs.min(2.); }
        match self {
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

pub fn dress(el: El, p: Paint, tone: ButtonTone, radius: f32, live: bool) -> El {
    dress_face(el, p, tone, radius, live, false)
}

fn dress_face(el: El, p: Paint, tone: ButtonTone, radius: f32, live: bool, flat: bool) -> El {
    let m = tone.material(p);
    let style = p.spec.surface_style;
    let solid = !matches!(tone, ButtonTone::Ghost | ButtonTone::GhostMuted);
    let bevelled = style == SurfaceStyle::BevelClassic && solid;
    let bw = p.spec.border_width.max(RIM);
    if p.spec.sketch {
        // A drawn box; the primary action is the one that is filled in.
        let el = el.fill(m.fill);
        let el = if solid { el.children(crate::sketch::frame(p, p.spec.border_strong)) } else { el };
        return if live { crate::interact::control(el, p, m.hover, m.pressed) } else { el };
    }
    if p.theme == crate::DirectionTheme::RawText {
        return if live {
            el.hover_group().hover_fill(p.text()).press(p.text()).press_color(p.spec.bg_panel)
        } else { el };
    }
    if p.theme == crate::DirectionTheme::TufteDataInk && tone != ButtonTone::Danger {
        return if live {
            el.border_sides([0., 0., p.hair, 0.], Color::TRANSPARENT).hover_border(p.text()).press_color(p.accent())
        } else { el };
    }
    if style == SurfaceStyle::AquaGloss && tone == ButtonTone::Primary {
        let face = crate::surface::aqua_gel(el, p, radius);
        return if live { crate::interact::control(face, p, m.hover, m.pressed) } else { face };
    }
    let mut el = p.corner(el, radius).fill(m.fill);
    if tone == ButtonTone::Neutral && !p.dark() {
        match p.theme {
            crate::DirectionTheme::WarmPaper => el = el.radius(2.),
            crate::DirectionTheme::LiveDither => {
                let content = std::mem::take(&mut el.children);
                el = el.child(crate::surface::bayer(p, 0.085).radius(radius)).children(content);
            }
            _ => {}
        }
    }

    if p.theme == crate::DirectionTheme::RetroClassicMac && tone == ButtonTone::Primary {
        // Keep the halo outside layout, including on small controls. The paper
        // between contours stays visible when the face reverses on press.
        let ring = rune::el().absolute(0., 0.).w_full().h_full().radius(6.)
            .border(1.5, p.spec.bg_panel)
            .box_shadow(Shadow { spread: 3., color: p.text(), ..Shadow::default() })
            .padding(1.5)
            .child(rune::el().w_full().h_full().radius(6.).border(1., p.text()))
            .inert().a11y_hidden();
        let face = el.radius(6.).child(ring);
        return if live { crate::interact::control(face, p, m.hover, m.pressed) } else { face };
    }

    if solid && p.spec.idiom.header == crate::theme::HeaderStyle::Striped {
        // Classic Mac controls have their own curved contour on otherwise square windows.
        el = el.radius(radius).border(1.0, p.spec.ink);
        return if live { crate::interact::control(el, p, m.hover, m.pressed) } else { el };
    }
    if solid && p.theme == crate::DirectionTheme::BraunFunctionalism {
        let shadow = Shadow { y: 1.5, blur: 2., color: Color::BLACK.alpha(if p.dark() { 0.38 } else { 0.16 }), ..Shadow::default() };
        el = el.box_shadow(Shadow { y: 1.0, inset: true, color: Color::WHITE.alpha(0.32), ..Shadow::default() });
        if live {
            let foot = rune::el().key("contact").absolute(0., 0.).w_full().h_full()
                .radius(p.round(radius)).box_shadow(shadow).group_press_scale(0.001)
                .press_motion(rune::Anim::INSTANT, rune::Anim::INSTANT).inert().a11y_hidden();
            el = el.press_group().child(foot);
            if !p.reduced_motion {
                el = el.press_offset(0., 2.);
            }
        } else {
            el = el.box_shadow(shadow);
        }
    }
    if p.theme == crate::DirectionTheme::UkiyoeWoodblock && solid && live && !p.reduced_motion {
        el = el.press_offset(0.75, 0.75);
    }
    if bevelled {
        el = crate::surface::bevel(el, p, true);
        if live {
            // Held, the bevel reverses: shadow along the top and left, light along the foot.
            let edge = |key: &'static str, sides: [f32; 4], lit: Color| {
                rune::el()
                    .key(key)
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .border_sides(sides, Color::TRANSPARENT)
                    .group_press()
                    .press_border(lit)
                    .press_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                    .a11y_hidden()
            };
            el = el
                .press_group()
                .child(edge("held-shade", [2.0, 0.0, 0.0, 2.0], p.spec.bevel_dark))
                .child(edge("held-light", [0.0, 2.0, 2.0, 0.0], p.spec.bevel_light));
        }
        if tone == ButtonTone::Primary {
            // The default button: one more black line round the bevel.
            el = el.box_shadow(Shadow { spread: 1.0, color: p.spec.border_strong, ..Shadow::default() });
        }
    } else if solid && p.theme == crate::DirectionTheme::BraunFunctionalism {
        el = el.border(1., Color::BLACK.alpha(0.4));
    } else if let Some((top, bottom)) = m.rim {
        el = el.border_gradient(bw, top, bottom);
    }

    match style {
        SurfaceStyle::HardOffset | SurfaceStyle::PixelStep if solid && !flat => {
            let d = crate::motion::hard_sink(p);
            if live {
                // The shadow is two strips of its own, so that a press can take it away: the
                // face travels the shadow's depth and lands where the shadow was.
                let strip = |key: &'static str| {
                    rune::el()
                        .key(key)
                        .fill(p.spec.shadow_color)
                        .group_press()
                        .press_fill(Color::TRANSPARENT)
                        .press_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
                        .a11y_hidden()
                };
                let r = p.round(radius);
                el = el
                    .press_group()
                    .child(strip("shadow-side").pin(None, Some(d), Some(-d), Some(-d)).w(d).corners([0.0, r, r, 0.0]))
                    .child(strip("shadow-foot").pin(Some(d), None, Some(0.0), Some(-d)).h(d).corners([0.0, 0.0, 0.0, r]));
            } else {
                el = el.box_shadow(Shadow { x: d, y: d, blur: 0.0, color: p.spec.shadow_color, ..Shadow::default() });
            }
        }
        SurfaceStyle::BevelClassic | SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => {}
        SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline => {}
        _ if solid && p.theme == crate::DirectionTheme::BraunFunctionalism => {}
        _ => {
            if let Some(color) = m.contact {
                el = el.box_shadow(Shadow { y: 1.0, blur: 2.0, color, ..Shadow::default() });
            }
            if let Some(color) = m.glint {
                el = el.box_shadow(Shadow { y: 0.5, color, inset: true, ..Shadow::default() });
            }
        }
    }

    if live { crate::interact::control(el, p, m.hover, m.pressed) } else { el }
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
        let small = self.size == ButtonSize::Small;
        let tone = if self.active == Some(true) {
            ButtonTone::Primary
        } else if small && self.tone == ButtonTone::Ghost && p.dark() && p.theme == crate::DirectionTheme::FrutigerAero {
            // Compact toolbar actions need a visible contour over smoked glass.
            ButtonTone::Neutral
        } else {
            self.tone
        };
        // Latching a micro-toggle changes its ink, not its depth.
        let flat = small && self.tone != ButtonTone::Primary && p.spec.surface_style == SurfaceStyle::HardOffset;
        let latched = self.active == Some(true) && p.theme == crate::DirectionTheme::RetroWin95;
        let mut m = if latched { ButtonTone::Neutral } else { tone }.material(p);
        // Braun action keys also take signal-orange faces in transport controls.
        if small && tone == ButtonTone::Primary && p.dark() && p.theme == crate::DirectionTheme::BraunFunctionalism {
            m.ink = Color::BLACK;
            m.icon = m.ink;
        }
        let raw = p.theme == crate::DirectionTheme::RawText;
        if tone == ButtonTone::Danger && (raw || p.theme == crate::DirectionTheme::TufteDataInk) {
            m.ink = p.danger();
            m.icon = m.ink;
        }
        if raw { m.lit = Some(p.spec.bg_panel); }
        let size = self.size;
        let font = if latched {
            rune::TextStyle { weight: 700., ..p.strong() }
        } else if self.tone == ButtonTone::GhostMuted { p.row_title() } else { p.strong() };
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
        let live = !self.disabled;
        let lit = m.lit.filter(|_| live);
        let brighten = |el: El| match lit {
            Some(ink) => el.group_color(ink),
            None => el,
        };
        let label = if raw { format!("[ {} ]", self.label) } else { self.label };
        if let Some(glyph) = self.icon.filter(|_| !raw || self.icon_only) {
            el = el.child(brighten(icon(glyph, size.glyph()).key("icon").color(m.icon).a11y_hidden()));
        }
        el = match self.rolling {
            _ if self.icon_only => el,
            Some(key) => {
                let label = RollingText::new(key, label)
                    .font(font)
                    .color(m.ink)
                    .reduced_motion(p.reduced_motion)
                    .build(p.k)
                    .a11y_hidden();
                let el = if p.reduced_motion { el } else { el.motion(RollingText::SPRING).width_leads() };
                el.child(brighten(label))
            }
            None => el.child(brighten(text(label).key("label").font(font).color(m.ink).a11y_hidden())),
        };
        if let Some(ink) = lit {
            el = el.hover_group().press_color(ink);
        }

        if !self.caps.is_empty() {
            let caps = if tone == ButtonTone::Primary || (m.fill.a == 1. && m.ink != p.text()) {
                face_caps(p, &self.caps, m)
            } else {
                crate::surface::mini_caps(p, "shortcut", &self.caps, 18.)
            };
            el = el.child(brighten(caps.a11y_hidden()));
        }
        // The caller may enlarge a transport key after building it. Clamp the
        // gel mask to the final box, not the nominal 30pt icon target.
        let radius = if self.circle && p.spec.surface_style == SurfaceStyle::AquaGloss {
            crate::surface::AQUA_CIRCLE
        } else if self.circle || (tone == ButtonTone::Neutral && p.dark() && p.theme == crate::DirectionTheme::FrutigerAero) {
            height / 2.
        } else {
            size.radius(p)
        };
        let mut el = if latched {
            thread_local! {
                static CHECKS: rune::Pixels = rune::Pixels::from_rgba(2, 2, vec![
                    255,255,255,255, 0,0,0,0, 0,0,0,0, 255,255,255,255,
                ]);
            }
            let face = CHECKS.with(|tile| el.fill(p.spec.bg_panel).pixels_tile(tile, [2., 2.])
                .pixels_tint(latch_checks(p)).image_filter(rune::ImageFilter::Nearest));
            crate::surface::bevel(face, p, false)
        } else {
            dress_face(el, p, tone, radius, live, flat)
        };
        if self.circle { el = el.radius(radius); }
        if !latched && self.active == Some(true) && p.spec.surface_style == SurfaceStyle::BevelClassic {
            el = crate::surface::bevel(el, p, false);
        }
        if self.disabled {
            use crate::DirectionTheme::*;
            let alpha = match (p.dark(), p.theme, self.tone) {
                (false, GameBoyDmg, ButtonTone::Neutral) => 0.65,
                (false, ReceiptThermal | EditorialGrandeur, ButtonTone::Neutral) => 0.55,
                _ => DISABLED_ALPHA,
            };
            return el.disabled(true).layer_opacity(alpha);
        }
        let mut el = if self.focusable {
            crate::interact::focus_ring(el.focusable(true).keyboard_focus_only(), p, 0.)
        } else {
            el.focusable(false)
        };
        if let Some(press) = self.press {
            el = el.on_press(press);
        }
        if flat { el } else { motion::tactile_press(el, p) }
    }
}

fn latch_checks(p: Paint) -> Color {
    p.spec.bevel_light.alpha(if p.dark() { 0.28 } else { 0.6 })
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
    let chord = row().key("shortcut").center_y().gap(2.);
    if crate::surface::KeyLook::of(p) == crate::surface::KeyLook::Written {
        return chord.child(text(crate::surface::written_chord(p, keys)).font(font).color(ink).nowrap());
    }
    let wash = cap_wash(m);
    chord.children(keys.iter().enumerate().map(|(i, key)| {
        let legend = if key.chars().count() == 1 { key.to_uppercase() } else { key.clone() };
        let cap = row().key(format!("cap-{i}")).min_w(18.).h(18.).px(4.).center()
            .border(p.hair, ink.alpha(0.52)).fill(wash);
        let cap = if p.spec.surface_style == SurfaceStyle::AquaGloss {
            cap.radius(4.).gradient(ink.alpha(0.16), ink.alpha(0.04))
        } else { p.corner(cap, p.m.radii.sm.min(4.)) };
        cap.child(text(legend).font(font).color(ink).nowrap())
    }))
}

#[cfg(test)]
#[path = "button_tests.rs"]
mod tests;

#[test]
fn aqua_reserves_the_meniscus_for_primary_and_active_faces() {
    for dark in [true, false] {
        let p = Paint::themed(crate::DirectionTheme::FrutigerAero, dark, crate::Density::Standard, 1.);
        let neutral = Button::new("Find").build(p);
        assert!(neutral.vis.fill.a < 1.);
        assert_eq!(ButtonTone::Neutral.material(p).ink, p.text());
        assert!(!neutral.children.iter().any(|c| c.key_ref() == Some("meniscus")));
        for button in [Button::new("EXT").active(true), Button::new("Apply").tone(ButtonTone::Primary)] {
            let face = button.build(p);
            assert_eq!(face.vis.fill, crate::surface::sapphire(p));
            assert!(face.children.iter().any(|c| c.key_ref() == Some("meniscus")));
        }
    }
}

#[test]
fn win95_latched_ink_reads_on_both_checker_squares() {
    for dark in [true, false] {
        let p = Paint::themed(crate::DirectionTheme::RetroWin95, dark, crate::Density::Standard, 1.);
        let face = Button::new("EXT").active(true).build(p);
        let ink = face.children.iter().find_map(|c| c.text.as_ref()).unwrap().color;
        assert_eq!(ink, p.text());
        for bg in [face.vis.fill, rune_kit::over(latch_checks(p), face.vis.fill)] {
            assert!(crate::color::wcag(ink, bg) >= 4.5, "{dark} {bg:?}");
        }
    }
}

#[test]
fn unfilled_tools_share_their_ink_with_external_legends() {
    for theme in [crate::DirectionTheme::RawText, crate::DirectionTheme::TufteDataInk] {
        for dark in [false, true] {
            let p = Paint::themed(theme, dark, crate::Density::Standard, 1.);
            let m = ButtonTone::Primary.material(p);
            let tool = Button::icon_only("select", &crate::icons::PENCIL, "Select").active(true).build(p);
            assert_eq!(tool.children[0].vis.icon.as_ref().unwrap().1, m.ink);
            assert!(crate::color::wcag(m.ink, p.spec.bg_panel) >= 4.5);
        }
    }
}

#[test]
fn light_stock_buttons_leave_the_white_field_behind() {
    for theme in [crate::DirectionTheme::WarmPaper, crate::DirectionTheme::LiveDither] {
        let p = Paint::themed(theme, false, crate::Density::Standard, 1.);
        let face = Button::new("New message").build(p);
        assert_ne!(face.vis.fill, p.spec.bg_control);
        if theme == crate::DirectionTheme::LiveDither {
            assert_eq!(face.children[0].key_ref(), Some("grain"));
        }
    }
}

#[test]
fn braun_primary_shortcut_reads_on_its_own_face() {
    let p = Paint::themed(crate::DirectionTheme::BraunFunctionalism, true, crate::Density::Standard, 1.);
    let button = Button::new("Apply").tone(ButtonTone::Primary).shortcut_caps(&["Enter"]).build(p);
    let caps = button.children.iter().find(|c| c.key_ref() == Some("shortcut")).unwrap();
    let ink = caps.children[0].children[0].text.as_ref().unwrap().color;
    let m = ButtonTone::Primary.material(p);
    assert_eq!(ink, m.ink);
    assert_eq!(cap_wash(m), ink.alpha(0.10));
    assert!(crate::color::wcag(ink, rune_kit::over(cap_wash(m), m.fill)) >= 7.);
}

#[test]
fn cap_wash_preserves_readable_primary_contrast() {
    for theme in crate::DirectionTheme::ALL {
        for dark in [true, false] {
            let p = Paint::themed(theme, dark, crate::Density::Standard, 1.);
            let m = ButtonTone::Primary.material(p);
            let floor = crate::color::wcag(m.ink, m.fill).min(4.5);
            assert!(crate::color::wcag(m.ink, rune_kit::over(cap_wash(m), m.fill)) >= floor, "{theme:?}");
        }
    }
}

#[test]
fn tools_keep_their_name_and_speak_the_key_legends() {
    let p = Paint::new(false, crate::Density::Standard, 2.);
    let tool = Button::icon_only("compose", &crate::icons::PENCIL, "Compose").circle().active(true).build(p);
    assert_eq!(tool.label_ref(), Some("Compose"));
    let action = Button::new("Send").label("Send reply").shortcut_caps(&["Ctrl", "Enter"]).build(p);
    assert_eq!(action.label_ref(), Some("Send reply  Ctrl Enter"));
}

#[test]
fn dark_action_keys_read_against_their_actual_faces() {
    use crate::DirectionTheme::*;
    let paint = |theme| Paint::themed(theme, true, crate::Density::Standard, 1.25);
    let p = paint(BraunFunctionalism);
    let play = Button::new("Play").size(ButtonSize::Small).tone(ButtonTone::Primary).build(p);
    let ink = play.children[0].text.as_ref().unwrap().color;
    for fill in [play.vis.fill, crate::color::srgb(0xff773e)] {
        assert!(crate::color::wcag(ink, fill) >= 7.);
    }
    let p = paint(SwissTypographic);
    let compose = Button::new("New message").build(p);
    assert!(crate::color::wcag(compose.vis.fill, crate::surface::control_fill(p, false)) >= 1.3);
    let p = paint(FrutigerAero);
    let mute = Button::new("M").size(ButtonSize::Small).tone(ButtonTone::Ghost).active(false).build(p);
    assert_eq!(mute.vis.fill, ButtonTone::Neutral.material(p).fill);
    assert!(mute.vis.fill.a > 0. && mute.vis.fill.a < 1.);
}

#[test]
fn kinetic_switches_stay_flat_even_when_latched() {
    for dark in [false, true] {
        let p = Paint::themed(crate::DirectionTheme::KineticMenu, dark, crate::Density::Standard, 1.25);
        let raised = |button: Button| button.build(p).children.iter().any(|c| c.key_ref() == Some("shadow-foot"));
        for active in [false, true] {
            assert!(!raised(Button::new("M").size(ButtonSize::Small).active(active)));
        }
        assert!(raised(Button::new("Play").size(ButtonSize::Small).tone(ButtonTone::Primary)));
        assert!(raised(Button::new("New message")));
    }
}

#[test]
fn vanguard_primary_caps_match_the_label_and_clear_five_to_one() {
    for &theme in crate::DirectionTheme::VANGUARD {
        for dark in [false, true] {
            let p = Paint::themed(theme, dark, crate::Density::Standard, 2.);
            let button = Button::new("Report").size(ButtonSize::Small)
                .tone(ButtonTone::Primary).shortcut_caps(&["Space"]).build(p);
            let label = button.children.iter().find(|c| c.key_ref() == Some("label")).unwrap();
            let chord = button.children.iter().find(|c| c.key_ref() == Some("shortcut")).unwrap();
            let cap = &chord.children[0];
            let ink = cap.text.as_ref().unwrap_or_else(|| cap.children[0].text.as_ref().unwrap()).color;
            assert_eq!(ink, label.text.as_ref().unwrap().color);
            if cap.text.is_none() {
                assert_eq!(cap.vis.border(), ink.alpha(0.52));
            }
            let face = rune_kit::over(button.vis.fill, p.spec.bg_panel);
            let ratio = crate::color::wcag(ink, rune_kit::over(cap.vis.fill, face));
            assert!(ratio >= 5., "{theme:?} dark={dark}: {ratio}");
        }
    }
}
