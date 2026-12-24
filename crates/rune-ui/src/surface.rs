//! Surface material system: renders panels, cards, floating popovers, overlays, and fields
//! according to the active theme's [`SurfaceStyle`] (StudioLit, HardOffset, BevelClassic,
//! AquaGloss, TechnicalHairline, PixelStep, PrintOutline, SoftBloom).

use rune::{Color, El, Shadow, TextStyle, row, text};

use crate::color::mix_srgb;
use crate::theme::{Paint, SurfaceStyle};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SurfaceLevel {
    Panel,
    #[default]
    Card,
    Floating,
    Overlay,
}

impl SurfaceLevel {
    pub const ALL: [SurfaceLevel; 4] = [Self::Panel, Self::Card, Self::Floating, Self::Overlay];

    pub fn fill(self, p: Paint) -> Color {
        match self {
            Self::Panel => p.spec.bg_panel,
            Self::Card => p.spec.bg_card,
            Self::Floating => p.spec.bg_floating,
            Self::Overlay => p.spec.bg_overlay,
        }
    }

    pub fn backdrop_blur(self, p: Paint) -> Option<f32> {
        let glass = matches!(p.spec.surface_style, SurfaceStyle::StudioLit | SurfaceStyle::AquaGloss | SurfaceStyle::SoftBloom);
        if !glass {
            return None;
        }
        match self {
            Self::Floating => Some(18.0),
            Self::Overlay => Some(14.0),
            Self::Panel | Self::Card => None,
        }
    }

    pub fn rim(self, p: Paint) -> (Color, Color) {
        self.rim_over(p, over_page(p, self.fill(p)))
    }

    pub fn rim_over(self, p: Paint, ground: Color) -> (Color, Color) {
        match p.spec.surface_style {
            SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => (p.spec.border_strong, p.spec.border_strong),
            SurfaceStyle::PrintOutline => (p.spec.border_strong, p.spec.border_strong),
            SurfaceStyle::TechnicalHairline => match self {
                Self::Panel | Self::Card => (p.spec.border, p.spec.border),
                Self::Floating | Self::Overlay => (p.spec.border_strong, p.spec.border_strong),
            },
            SurfaceStyle::BevelClassic => (p.spec.bevel_light, p.spec.bevel_dark),
            SurfaceStyle::AquaGloss => {
                let top = mix_srgb(p.spec.border_strong, Color::WHITE, if p.dark() { 0.35 } else { 0.55 });
                let bot = p.spec.border_strong;
                (top, bot)
            }
            SurfaceStyle::SoftBloom => {
                let top = mix_srgb(p.spec.border, p.spec.accent, 0.20);
                let bot = p.spec.border;
                (top, bot)
            }
            SurfaceStyle::StudioLit => {
                let (top, bottom) = if p.dark() {
                    match self {
                        Self::Panel => (0.11, 0.08),
                        Self::Card => (0.075, 0.065),
                        Self::Floating => (0.14, 0.09),
                        Self::Overlay => (0.15, 0.10),
                    }
                } else {
                    match self {
                        Self::Panel => (0.07, 0.10),
                        Self::Card => (0.08, 0.08),
                        Self::Floating => (0.07, 0.12),
                        Self::Overlay => (0.08, 0.13),
                    }
                };
                let ink = if p.dark() { Color::WHITE } else { Color::BLACK };
                (blended(ink.alpha(top), ground), blended(ink.alpha(bottom), ground))
            }
        }
    }

    pub fn drops(self, p: Paint) -> &'static [(f32, f32, f32)] {
        match p.spec.surface_style {
            SurfaceStyle::TechnicalHairline => match (self, p.dark()) {
                (Self::Floating | Self::Overlay, true) => &[(8.0, 20.0, 0.45)],
                (Self::Floating | Self::Overlay, false) => &[(6.0, 16.0, 0.10)],
                _ => &[],
            },
            SurfaceStyle::SoftBloom => match (self, p.dark()) {
                (Self::Panel, true) => &[(4.0, 16.0, 0.28)],
                (Self::Card, true) => &[(4.0, 14.0, 0.18)],
                (Self::Floating, true) => &[(10.0, 28.0, 0.42)],
                (Self::Overlay, true) => &[(18.0, 44.0, 0.52)],
                (Self::Panel, false) => &[(4.0, 14.0, 0.08)],
                (Self::Card, false) => &[(3.0, 12.0, 0.07)],
                (Self::Floating, false) => &[(10.0, 26.0, 0.14)],
                (Self::Overlay, false) => &[(18.0, 42.0, 0.18)],
            },
            _ => match (self, p.dark()) {
                (Self::Panel, true) => &[(2.0, 4.0, 0.30), (1.0, 2.0, 0.30)],
                (Self::Card, _) => &[],
                (Self::Floating, true) => &[(12.0, 28.0, 0.48), (4.0, 10.0, 0.36), (1.0, 2.0, 0.42)],
                (Self::Overlay, true) => &[(24.0, 60.0, 0.56), (8.0, 20.0, 0.38), (1.0, 2.0, 0.42)],
                (Self::Panel, false) => &[(2.0, 4.0, 0.04), (1.0, 2.0, 0.06)],
                (Self::Floating, false) => &[(12.0, 28.0, 0.12), (4.0, 10.0, 0.08), (1.0, 2.0, 0.06)],
                (Self::Overlay, false) => &[(24.0, 60.0, 0.14), (8.0, 20.0, 0.10), (1.0, 2.0, 0.06)],
            },
        }
    }
}

pub const RIM: f32 = 0.5;
pub const GLASS_FLOATING: (f32, f32) = (0.95, 0.93);
pub const GLASS_OVERLAY: (f32, f32) = (0.97, 0.96);
pub const SCROLL_RULE: (f32, f32) = (2.0, 18.0);

pub fn scroll_rule_opacity(scroll_y: f32) -> f32 {
    let (from, to) = SCROLL_RULE;
    if scroll_y.is_finite() { ((scroll_y - from) / (to - from)).clamp(0.0, 1.0) } else { 0.0 }
}

fn page(p: Paint) -> Color {
    p.spec.bg_panel
}

fn over_page(p: Paint, fill: Color) -> Color {
    if fill.a >= 1.0 { fill } else { mix_srgb(page(p), fill.alpha(1.0), fill.a) }
}

fn blended(c: Color, ground: Color) -> Color {
    rune::theme::for_blend(c, ground)
}

pub fn apply(el: El, p: Paint, level: SurfaceLevel, radius: f32) -> El {
    apply_fill(el, p, level, radius, level.fill(p))
}

/// A hard, unblurred offset shadow `d` points down and to the right.
fn offset_shadow(d: f32, color: Color) -> Shadow {
    Shadow { x: d, y: d, blur: 0.0, color, ..Shadow::default() }
}

/// Whether `c` is a spot colour rather than a neutral: a printed second ink, not a shade.
fn chromatic(c: Color) -> bool {
    c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b) > 0.12
}

/// The two-step bevel of a 1995 control: an outer and an inner edge, lit from the top left.
/// `raised` stands off the surface (a button, a window frame); otherwise it is cut into it (a
/// field, a list well).
pub fn bevel(el: El, p: Paint, raised: bool) -> El {
    let s = p.spec;
    let face = mix_srgb(s.bg_panel, s.bevel_light, 0.5);
    let (outer_tl, inner_tl, inner_br, outer_br) = if raised {
        (s.bevel_light, face, s.bevel_dark, s.border_strong)
    } else {
        (s.bevel_dark, s.border_strong, face, s.bevel_light)
    };
    let edge = |d: f32, color: Color| Shadow { x: d, y: d, blur: 0.0, color, inset: true, ..Shadow::default() };
    // Painted in order: the two-point edges first, the one-point outer edges over them.
    el.box_shadow(edge(2.0, inner_tl))
        .box_shadow(edge(-2.0, inner_br))
        .box_shadow(edge(1.0, outer_tl))
        .box_shadow(edge(-1.0, outer_br))
}

pub fn apply_fill(el: El, p: Paint, level: SurfaceLevel, radius: f32, fill: Color) -> El {
    let (top, bottom) = level.rim_over(p, over_page(p, fill));
    let style = p.spec.surface_style;
    let bw = if style == SurfaceStyle::BevelClassic { 0.0 } else { p.spec.border_width.max(RIM) };
    let mut el = p.corner(el.fill(fill), radius);
    if bw > 0.0 {
        el = el.border_gradient(bw, top, bottom);
    }
    let lift = p.spec.lift;

    match style {
        SurfaceStyle::HardOffset => {
            let offset = lift
                * match level {
                    SurfaceLevel::Panel => 0.0,
                    SurfaceLevel::Card => 3.0,
                    SurfaceLevel::Floating => 4.0,
                    SurfaceLevel::Overlay => 6.0,
                };
            if offset > 0.0 {
                el = el.box_shadow(offset_shadow(offset, p.spec.shadow_color));
            }
        }
        SurfaceStyle::PixelStep => {
            let offset = lift
                * match level {
                    SurfaceLevel::Panel => 2.0,
                    SurfaceLevel::Card => 2.0,
                    SurfaceLevel::Floating | SurfaceLevel::Overlay => 4.0,
                };
            if offset > 0.0 {
                el = el.box_shadow(offset_shadow(offset, p.spec.shadow_color));
            }
        }
        SurfaceStyle::BevelClassic => {
            // A card is a well cut into the grey; everything else stands off it.
            el = bevel(el, p, level != SurfaceLevel::Card);
        }
        SurfaceStyle::AquaGloss => {
            let sheen = Color::WHITE.alpha(if p.dark() { 0.14 } else { 0.55 });
            el = el.box_shadow(Shadow {
                y: 1.5,
                blur: 3.0,
                color: sheen,
                inset: true,
                ..Shadow::default()
            });
            if let Some(sigma) = level.backdrop_blur(p) {
                el = el.backdrop_blur(sigma);
            }
            for &(y, blur, alpha) in level.drops(p) {
                let color = blended(p.spec.shadow_color.alpha(alpha), page(p));
                el = el.box_shadow(Shadow { y, blur, color, ..Shadow::default() });
            }
        }
        SurfaceStyle::PrintOutline => {
            let offset = lift
                * match level {
                    SurfaceLevel::Panel => 0.0,
                    SurfaceLevel::Card => 1.5,
                    SurfaceLevel::Floating => 3.0,
                    SurfaceLevel::Overlay => 4.0,
                };
            if offset > 0.0 {
                // A second ink prints solid, out of register; a neutral is only a contact shade.
                let alpha = if chromatic(p.spec.shadow_color) { 0.9 } else if p.dark() { 0.40 } else { 0.16 };
                el = el.box_shadow(offset_shadow(offset, p.spec.shadow_color.alpha(alpha)));
            }
        }
        SurfaceStyle::StudioLit | SurfaceStyle::TechnicalHairline | SurfaceStyle::SoftBloom => {
            if let Some(sigma) = level.backdrop_blur(p) {
                el = el.backdrop_blur(sigma);
            }
            for &(y, blur, alpha) in level.drops(p) {
                let color = blended(p.spec.shadow_color.alpha(alpha), page(p));
                el = el.box_shadow(Shadow { y, blur, color, ..Shadow::default() });
            }
        }
    }
    el
}

pub fn control_rim(p: Paint) -> (Color, Color) {
    control_rim_over(p, page(p))
}

pub fn control_rim_over(p: Paint, ground: Color) -> (Color, Color) {
    match p.spec.surface_style {
        SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => (p.spec.border_strong, p.spec.border_strong),
        SurfaceStyle::BevelClassic => (p.spec.bevel_dark, p.spec.bevel_light),
        SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline => (p.spec.border_strong, p.spec.border_strong),
        _ => {
            let (top, bottom) = if p.dark() { (0.12, 0.06) } else { (0.09, 0.17) };
            let ink = if p.dark() { Color::WHITE } else { Color::BLACK };
            (blended(ink.alpha(top), ground), blended(ink.alpha(bottom), ground))
        }
    }
}

/// How far a well stands in from each side of its pane: half the window's gutter, so two wells
/// side by side stand a whole gutter apart.
pub const WELL_INSET: f32 = crate::theme::PANEL_INSET / 2.0;

/// Sinks `el` (a scrolling list, a document) into the chrome as a content well where the
/// direction has one: a white list bevelled into a grey 1995 window. Anywhere else `el` comes
/// back as it was. Give the result the growth the element had.
pub fn well(el: El, p: Paint) -> El {
    match p.spec.bg_well {
        // The bevel's two points stay clear of the content, which is clipped inside them.
        Some(fill) => bevel(rune::col().key("well").mx(WELL_INSET).mb(2.0 * WELL_INSET).px(2.0).py(2.0).fill(fill), p, false)
            .child(el.w_full().h_full().min_h(0.0)),
        None => el,
    }
}

pub fn control_fill(p: Paint, active: bool) -> Color {
    let base = p.spec.bg_control;
    if active {
        mix_srgb(base, p.spec.ink, if p.dark() { 0.08 } else { 0.05 })
    } else {
        base
    }
}

pub fn control_contact(p: Paint) -> Color {
    blended(p.spec.shadow_color.alpha(if p.dark() { 0.28 } else { 0.06 }), page(p))
}

/// A surface that takes something from the reader (a field, a search box): the control fill,
/// the direction's rim or sunken bevel, and its field print underneath whatever is added next.
pub fn control_field(el: El, p: Paint, radius: f32, active: bool) -> El {
    let fill = control_fill(p, active);
    let (top, bottom) = control_rim_over(p, page(p));
    let style = p.spec.surface_style;
    let mut el = p.corner(el, radius).fill(fill);
    if style != SurfaceStyle::BevelClassic {
        el = el.border_gradient(p.spec.border_width.max(RIM), top, bottom);
    }
    el = match style {
        SurfaceStyle::BevelClassic => bevel(el, p, false),
        SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => {
            if active { el.box_shadow(offset_shadow(2.0 * p.spec.lift, p.spec.shadow_color)) } else { el }
        }
        SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline => el,
        _ => el.shadow(1.0, 2.0, control_contact(p)),
    };
    field_print(el, p, radius)
}

/// Lays the direction's field print under `el`'s later children.
pub fn field_print(el: El, p: Paint, radius: f32) -> El {
    crate::material::printed(el, p.spec.material.field, p.hair, radius)
}

pub fn callout_rim(p: Paint, base_border: Color) -> (Color, Color) {
    let (lift, settle) = if p.dark() { (0.12, 0.10) } else { (0.30, 0.06) };
    (mix_srgb(base_border, Color::WHITE, lift), mix_srgb(base_border, Color::BLACK, settle))
}

const MINI_CAP_SMALL: f32 = 20.0;

pub fn tint(p: Paint, dark: f32, light: f32) -> Color {
    if p.dark() { p.spec.ink.alpha(dark) } else { p.spec.ink.alpha(light) }
}

pub fn mini_caps<K: AsRef<str>>(p: Paint, key: &str, keys: &[K], h: f32) -> El {
    let small = h < MINI_CAP_SMALL;
    // A key legend is the mono face, upright, whatever the direction does to its labels.
    let font = TextStyle {
        line_height: 12.0,
        family: p.spec.type_voice.mono_family,
        size: p.k.ty.small.size,
        weight: 500.0,
        italic: false,
        tracking: 0.0,
        ..p.k.ty.small_medium
    };
    let font = if small { TextStyle { size: 10.5, ..font } } else { font };
    let inset = (h * 0.25).floor();
    let cap_radius = if p.m.radii.sm == 0.0 { 0.0 } else { inset.min(p.m.radii.sm) };
    let rim = Shadow { spread: 0.5, color: p.spec.border, inset: true, ..Shadow::default() };
    row().key(key.to_owned()).gap(if small { 2.0 } else { 3.0 }).center_y().a11y_hidden().children(
        keys.iter().enumerate().map(|(at, legend)| {
            let legend = legend.as_ref();
            let shown = if legend.chars().count() == 1 { legend.to_uppercase() } else { legend.to_owned() };
            let cap = row()
                .key(format!("cap-{at}"))
                .min_w(h)
                .h(h)
                .px(inset)
                .center()
                .fill(tint(p, 0.09, 0.06))
                .box_shadow(rim)
                .child(text(shown).font(font).color(p.muted()));
            p.corner(cap, cap_radius)
        }),
    )
}

#[cfg(test)]
#[path = "surface_tests.rs"]
mod tests;
