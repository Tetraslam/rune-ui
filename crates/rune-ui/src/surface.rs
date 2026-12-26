//! Surface material system: renders panels, cards, floating popovers, overlays, and fields
//! according to the active theme's [`SurfaceStyle`] (StudioLit, HardOffset, BevelClassic,
//! AquaGloss, TechnicalHairline, PixelStep, PrintOutline, SoftBloom).

use rune::{Color, El, Shadow, TextStyle, row, text};

use crate::color::mix_srgb;
use crate::theme::{Paint, SurfaceStyle};

/// Release maturity of a direction, independent of its visual category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeTier {
    Vanguard,
    Experimental,
}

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
        if p.theme == crate::DirectionTheme::RetroWin95 {
            return p.spec.bg_panel;
        }
        match self {
            Self::Panel => p.spec.bg_panel,
            Self::Card => p.spec.bg_card,
            Self::Floating => p.spec.bg_floating,
            Self::Overlay => p.spec.bg_overlay,
        }
    }

    pub fn backdrop_blur(self, p: Paint) -> Option<f32> {
        if self == Self::Panel && p.spec.surface_style == SurfaceStyle::AquaGloss {
            return Some(10.);
        }
        let glass = matches!(
            p.spec.surface_style,
            SurfaceStyle::StudioLit | SurfaceStyle::AquaGloss | SurfaceStyle::SoftBloom
        );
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
        if self == Self::Panel && p.theme == crate::DirectionTheme::KineticMenu && p.dark() {
            return (p.spec.border, p.spec.border);
        }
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
        use crate::DirectionTheme::*;
        if matches!(p.theme, UkiyoeWoodblock | TufteDataInk | RawText | RetroWin95 | EvangelionNerv) {
            return &[];
        }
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

/// Gives a text field the direction's insertion point: a block the width of a character cell
/// where the direction is a terminal, the thin bar everywhere else.
pub fn caret(input: El, p: Paint, font: TextStyle) -> El {
    if !p.spec.block_caret {
        return input;
    }
    input
        .caret_style(rune::CaretStyle { width: (font.size * 0.6).round(), inset: 0.0, radius: 0.0, pulse: None })
        .caret_color(p.spec.ink.alpha(0.55))
}

/// Whether this direction sets content in blocks of their own ([`block`]) and not on one
/// continuous page.
pub fn blocks(p: Paint) -> bool {
    p.spec.idiom.block != crate::theme::Block::Plain
}

/// Sets `el` (a piece of content, not yet padded) as the direction sets a block: left as it
/// is on a continuous page, a tile in a grid of tiles, or a clipping mounted on the page.
/// `seed` picks which stock and which tilt a clipping gets, so neighbours differ and a block
/// keeps its own from frame to frame.
pub fn block(el: El, p: Paint, seed: usize) -> El {
    use crate::theme::Block;
    let s = p.spec;
    match s.idiom.block {
        Block::Plain => el,
        Block::Tile => {
            // A tile within a tile: a step down from the pane it sits in, with its own edge.
            let fill = mix_srgb(s.bg_card, s.ink, if p.dark() { 0.07 } else { 0.035 });
            p.corner(el.padding(14.0), p.m.radii.lg).fill(fill).border(p.hair.max(0.5), s.border)
        }
        Block::Clipping => {
            // Three stocks (writing paper, a ruled index card's cream, kraft) and four tilts.
            let stocks = if p.dark() { [0x2f2a24, 0x353026, 0x3a3127] } else { [0xfffdf7, 0xfbf3dc, 0xeadcc2] };
            let tilt = [-0.006, 0.004, -0.003, 0.007][seed % 4];
            let tape = crate::color::srgb(if p.dark() { 0x8a7f5a } else { 0xe6d9a8 }).alpha(0.72);
            el.padding(16.0)
                .fill(crate::color::srgb(stocks[seed % 3]))
                .rotate(tilt)
                .box_shadow(Shadow { y: 1.0, blur: 3.0, color: s.shadow_color.alpha(if p.dark() { 0.5 } else { 0.18 }), ..Shadow::default() })
                .box_shadow(Shadow { y: 0.5, blur: 0.0, color: s.shadow_color.alpha(0.10), ..Shadow::default() })
                .child(
                    rune::el()
                        .key("tape")
                        .absolute(22.0 + (seed % 3) as f32 * 9.0, -7.0)
                        .size(58.0, 15.0)
                        .fill(tape)
                        .rotate(-tilt * 7.0)
                        .a11y_hidden(),
                )
        }
    }
}

/// How a scrolling page meets its edges. Keep hard edges on print and bevelled wells.
pub fn edge_fade(p: Paint) -> rune::ScrollFade {
    if p.spec.bg_well.is_some()
        || p.spec.motion == crate::MotionProfile::Instant
        || matches!(p.spec.surface_style, SurfaceStyle::PixelStep | SurfaceStyle::BevelClassic | SurfaceStyle::HardOffset | SurfaceStyle::PrintOutline)
    {
        return rune::ScrollFade::strength(0.0);
    }
    // Leave the last complete baseline at full contrast in line-snapped readers.
    rune::ScrollFade::strength(10.0).linear().with_end(rune::ScrollFade::feather(5.))
}

pub(crate) fn sheet_print(p: Paint) -> Option<El> {
    use crate::material::{self, Print, Texture};
    use crate::DirectionTheme;
    use rune::el;
    if !matches!(p.theme, DirectionTheme::Blueprint | DirectionTheme::UkiyoeWoodblock) { return None; }
    let sheet = el().key("sheet-print").absolute(0., 0.).w_full().inert().a11y_hidden();
    match p.theme {
        DirectionTheme::UkiyoeWoodblock => {
            let sky = crate::color::srgb(if p.dark() { 0x559aca } else { 0x144d78 });
            Some(sheet.h(88.).gradient(sky.alpha(0.17), sky.alpha(0.)))
        }
        DirectionTheme::Blueprint => {
            let grid = Print::new(Texture::Grid, p.text(), 0.095);
            let mut sheet = material::printed(sheet.h_full(), grid, p.hair, 0.);
            for (x, y) in [(true, true), (false, true), (true, false), (false, false)] {
                let ink = if x && y {
                    crate::color::srgb(if p.dark() { 0xff6b5a } else { 0xc9382b })
                } else { p.text().alpha(0.48) };
                sheet = sheet.child(el().size(10., 10.).pin(x.then_some(2.), y.then_some(2.), (!x).then_some(2.), (!y).then_some(2.))
                    .child(el().absolute(0., 5.).size(10., p.hair).fill(ink))
                    .child(el().absolute(5., 0.).size(p.hair, 10.).fill(ink)));
            }
            Some(sheet)
        }
        _ => None,
    }
}

pub fn apply_fill(el: El, p: Paint, level: SurfaceLevel, radius: f32, fill: Color) -> El {
    use crate::DirectionTheme::*;
    let quiet = matches!(level, SurfaceLevel::Panel | SurfaceLevel::Card);
    let el = if level == SurfaceLevel::Card && p.spec.detail_sheet && el.key_ref() == Some("split-detail") {
        el.children(sheet_print(p))
    } else { el };
    match p.theme {
        UkiyoeWoodblock if quiet => return el.fill(fill),
        UkiyoeWoodblock => return el.fill(fill).border(1.5, p.spec.border_strong),
        RawText if !quiet => return el.fill(fill).border(p.hair, p.spec.ink),
        RawText | TufteDataInk if quiet => return el.fill(if fill == level.fill(p) { p.spec.bg_panel } else { fill }),
        _ => {}
    }
    let (top, bottom) = level.rim_over(p, over_page(p, fill));
    let style = p.spec.surface_style;
    let bw = if style == SurfaceStyle::BevelClassic { 0.0 } else { p.spec.border_width.max(RIM) };
    if p.spec.sketch {
        // Drawn, not ruled: a flat fill inside four pen strokes, and no shadow.
        let line = if level == SurfaceLevel::Panel { p.spec.border } else { p.spec.border_strong };
        return el.fill(fill).children(crate::sketch::frame(p, line));
    }
    let mut el = p.corner(el.fill(fill), radius);
    if bw > 0.0 {
        el = el.border_gradient(bw, top, bottom);
    }
    if p.theme == ReceiptThermal && level != SurfaceLevel::Floating {
        el = el.children(crate::ornament::tear_edges(p));
    }
    if matches!(level, SurfaceLevel::Card | SurfaceLevel::Overlay)
        && matches!(p.theme, HardwareSpecimen | ArtDeco | MuseumArchive)
    {
        let (w, ink) = match p.theme {
            MuseumArchive => (0.5, p.spec.border_strong.alpha(0.6)),
            ArtDeco => (0.75, p.spec.border_strong),
            _ => (p.hair, p.spec.ink),
        };
        for (key, left, top) in [
            ("datum-tl", true, true), ("datum-tr", false, true),
            ("datum-bl", true, false), ("datum-br", false, false),
        ] {
            let corner = |inset, arm| {
                let side = |on: bool| if on { w } else { 0. };
                rune::el().pin(left.then_some(inset), top.then_some(inset), (!left).then_some(inset), (!top).then_some(inset))
                    .size(arm, arm).border_sides([side(top), side(!left), side(!top), side(left)], ink)
                    .inert().a11y_hidden()
            };
            let mark = match p.theme {
                MuseumArchive => corner(4., 8.),
                ArtDeco => corner(3., 12.).child(corner(3., 6.)),
                _ => corner(0., 4.),
            };
            el = el.child(mark.key(key));
        }
    }
    if p.theme == WarmPaper && matches!(level, SurfaceLevel::Floating | SurfaceLevel::Panel) {
        el = el.box_shadow(Shadow { y: 0.5, inset: true, color: Color::WHITE.alpha(if p.dark() { 0.13 } else { 0.85 }), ..Shadow::default() });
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
            let haze = if quiet { 0.74 } else { 0.94 };
            let sky = crate::color::srgb(if p.dark() { 0x5ce1ff } else { 0xffffff });
            let water = crate::color::srgb(if p.dark() { 0x006768 } else { 0x85dbef });
            let top = mix_srgb(fill, sky, if p.dark() { 0.10 } else { 0.61 }).alpha(haze);
            let foot = mix_srgb(fill, water, 0.12).alpha(haze);
            el = if quiet {
                el.gradient(top, foot)
            } else {
                glass(el, top, foot, sky, p.dark())
            };
            let sheen = Color::WHITE.alpha(if p.dark() { 0.42 } else { 0.92 });
            el = el.box_shadow(Shadow {
                x: 1.,
                y: 1.,
                blur: 0.,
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
            if p.theme == Lens {
                let sun = crate::color::srgb(if p.dark() { 0xffbf87 } else { 0xfff8d9 });
                el = el.gradient(mix_srgb(fill, sun, if p.dark() { 0.045 } else { 0.34 }).alpha(fill.a), fill);
                el = if p.dark() {
                    el.border_gradient(1., sun.alpha(0.16), crate::color::srgb(0x6da6e8).alpha(0.06))
                } else {
                    el.box_shadow(Shadow { x: 1., y: 1., inset: true, color: sun.alpha(0.55), ..Shadow::default() })
                };
            }
            // Modal sheets are opaque and already rack-focus their backdrop.
            if !(p.theme == Lens && level == SurfaceLevel::Overlay && fill.a == 1.)
                && let Some(sigma) = level.backdrop_blur(p)
            {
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

/// Optical ground at the text baseline. Gel labels always knock out to white.
pub(crate) fn sapphire(p: Paint) -> Color {
    crate::color::srgb(if p.dark() { 0x074382 } else { 0x0756a6 })
}

pub(crate) const AQUA_CIRCLE: f32 = 999.;

/// Put the reflections below the content, independent of the caller's padding.
pub(crate) fn aqua_gel(mut face: El, p: Paint, radius: f32) -> El {
    use crate::color::srgb;
    let content = std::mem::take(&mut face.children);
    let foot = sapphire(p);
    let water = srgb(0x7cf0ff);
    let layer = |key: &'static str| rune::el().key(key).inert().a11y_hidden().radius(radius);
    let meniscus = layer("meniscus").pin(Some(2.), Some(1.5), Some(2.), None).h_frac(0.56)
        .linear_gradient(std::f32::consts::PI, [
            (0., Color::WHITE.alpha(0.68)), (0.42, Color::WHITE.alpha(0.18)),
            (0.68, Color::WHITE.alpha(0.085)), (0.84, Color::WHITE.alpha(0.035)), (1., Color::WHITE.alpha(0.)),
        ]);
    let bounce = layer("caustic").pin(Some(2.), None, Some(2.), Some(1.)).h_frac(0.32)
        .radial_gradient([0.5, 1.], [72., 8.], [(0., water.alpha(0.62)), (1., water.alpha(0.))]);
    // Only fully rounded caps need a separate mask. Keep the shadow and
    // keyboard ring outside the clipped reflections.
    let face = if radius == AQUA_CIRCLE {
        face.child(layer("gel-lens").absolute(0., 0.).w_full().h_full().clip_rounded(radius)
            .child(bounce).child(meniscus))
    } else {
        face.child(bounce).child(meniscus)
    };
    face.radius(radius).fill(foot).gradient(srgb(if p.dark() { 0x0755a5 } else { 0x0962ad }), foot)
        .border(1., srgb(0x03386c))
        .box_shadow(Shadow { y: 1., inset: true, color: Color::WHITE.alpha(0.85), ..Shadow::default() })
        .box_shadow(Shadow { y: 1., blur: 2., color: srgb(0x003461).alpha(0.34), ..Shadow::default() })
        .children(content)
}

/// A sharp horizon between sky and water, with a second reflection at grazing incidence.
pub(crate) fn glass(el: El, sky: Color, water: Color, caustic: Color, dark: bool) -> El {
    el.linear_gradient(std::f32::consts::PI, [
        (0., sky), (0.44, mix_srgb(sky, water, 0.32)),
        (0.441, water), (0.74, water), (1., mix_srgb(water, caustic, 0.19)),
    ]).box_shadow(Shadow { y: -1., inset: true, color: caustic.alpha(if dark { 0.68 } else { 0.94 }), ..Shadow::default() })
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
/// direction has one: a list bevelled into a grey 1995 window. Anywhere else `el` comes
/// back as it was. A well fills its bounded viewport.
pub fn well(el: El, p: Paint) -> El {
    match p.spec.bg_well {
        // The bevel's two points stay clear of the content, which is clipped inside them.
        Some(fill) => {
            // A full-width box with margins would overrun the neighbouring pane.
            let frame = rune::col().w_full().h_full().grow(1.).shrink().min_h(0.)
                .px(WELL_INSET).pb(2. * WELL_INSET);
            let well = rune::col().key("well").w_full().h_full().grow(1.).min_h(0.).px(2.).py(2.).fill(fill);
            frame.child(bevel(well, p, false).child(el.w_full().h_full().min_h(0.)))
        }
        None => el,
    }
}

pub fn control_fill(p: Paint, active: bool) -> Color {
    let base = p.spec.bg_well.unwrap_or(p.spec.bg_control);
    if active && p.spec.surface_style != SurfaceStyle::BevelClassic {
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
    use crate::DirectionTheme::*;
    let rule = if active { p.spec.accent } else { p.spec.border_strong };
    match p.theme {
        TufteDataInk => return el.border_sides([0., 0., p.hair, 0.], rule),
        RawText => return el.pl(18.).child(row().key("prompt").pin(Some(2.), Some(0.), None, Some(0.))
            .center_y().inert().a11y_hidden().child(text(">").font(p.strong()).color(p.spec.accent_ink))),
        WarmPaper | Painterly => return el.radius(1.).fill(control_fill(p, active)).border(p.hair, rule.alpha(if active { 1. } else { 0.58 }))
            .box_shadow(Shadow { y: p.hair, inset: true, color: p.spec.shadow_color.alpha(0.16), ..Shadow::default() })
            .box_shadow(Shadow { y: p.hair, color: Color::WHITE.alpha(if p.dark() { 0.08 } else { 0.85 }), ..Shadow::default() }),
        _ => {}
    }
    let fill = if p.theme == BraunFunctionalism && p.dark() {
        crate::color::srgb(0x121210)
    } else { control_fill(p, active) };
    let (top, bottom) = control_rim_over(p, page(p));
    let style = p.spec.surface_style;
    if p.spec.sketch {
        let line = if active { p.spec.accent } else { p.spec.border_strong };
        return field_print(el.fill(fill).children(crate::sketch::frame(p, line)), p, 0.0);
    }
    let mut el = p.corner(el, radius).fill(fill);
    if p.theme == crate::DirectionTheme::UkiyoeWoodblock {
        let line = p.spec.border_strong;
        return if active {
            el.border(1.5, line).box_shadow(offset_shadow(0.75, p.spec.header_fill))
        } else { el.border(1., line.alpha(0.55)) };
    }
    if style != SurfaceStyle::BevelClassic {
        el = el.border_gradient(p.spec.border_width.max(RIM), top, bottom);
    }
    el = match style {
        _ if p.theme == crate::DirectionTheme::BraunFunctionalism => el
            .box_shadow(Shadow { y: 1.5, inset: true, color: Color::BLACK.alpha(0.14), ..Shadow::default() })
            .box_shadow(Shadow { y: -0.5, inset: true, color: Color::WHITE.alpha(if p.dark() { 0.08 } else { 0.7 }), ..Shadow::default() }),
        SurfaceStyle::BevelClassic => bevel(el, p, false),
        SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => {
            if active { el.box_shadow(offset_shadow(2.0 * p.spec.lift, p.spec.shadow_color)) } else { el }
        }
        SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline => el,
        // Among gels, what you press stands proud and what you type into is cut in: a field is
        // a recess, shaded under its top lip and lit along its foot.
        SurfaceStyle::AquaGloss => crystal_rim(el, p)
            .box_shadow(Shadow { y: 1.5, blur: 3.0, color: p.spec.shadow_color.alpha(if p.dark() { 0.55 } else { 0.22 }), inset: true, ..Shadow::default() })
            .box_shadow(Shadow { y: 1.0, blur: 0.0, color: Color::WHITE.alpha(if p.dark() { 0.08 } else { 0.7 }), ..Shadow::default() }),
        _ => el.shadow(1.0, 2.0, control_contact(p)),
    };
    // Where the print is kept for one input, that input asks for it itself ([`field_print`]).
    if p.spec.one_live_field { el } else { field_print(el, p, radius) }
}

pub(crate) fn crystal_rim(el: El, p: Paint) -> El {
    el.box_shadow(Shadow { spread: 1. + p.hair, inset: true, color: Color::WHITE.alpha(0.65), ..Shadow::default() })
}

// Give sparse regions of the warp a continuous floor of nearest-neighbour grain.
pub(crate) fn bayer(p: Paint, strength: f32) -> El {
    let grain = rune::el().key("grain").absolute(0., 0.).w_full().h_full().inert().a11y_hidden();
    if let Some(tile) = crate::material::tile(crate::material::Texture::Checker, 1.) {
        let edge = tile.size().0 as f32 * 2.5;
        grain.pixels_tile(&tile, [edge, edge]).image_filter(rune::ImageFilter::Nearest)
            .pixels_tint(p.spec.material.field.ink.alpha(strength))
    } else { grain }
}

/// Lays the direction's field print under `el`'s later children.
pub fn field_print(el: El, p: Paint, radius: f32) -> El {
    // The primary field wakes with the pointer or keyboard, with no idle clock.
    let mut field = p.spec.material.field;
    let el = if p.theme == crate::DirectionTheme::LiveDither {
        field = field.scaled(0.5);
        el.child(bayer(p, if p.dark() { 0.11 } else { 0.085 }).radius(radius))
    } else { el };
    if p.theme == crate::DirectionTheme::LiveDither && !p.reduced_motion
        && let Some(key) = el.key_ref()
        && let Some(print) = crate::material::overlay(field, p.hair, radius)
    {
        let (enter, leave) = crate::interact::hover_curves(p);
        let print = print.group_focus_within(key.to_owned()).group_opacity(0.66, 1.).group_motion(enter, leave);
        return el.hover_group_pointer().child(print);
    }
    crate::material::printed(el, field, p.hair, radius)
}

pub fn callout_rim(p: Paint, base_border: Color) -> (Color, Color) {
    let (lift, settle) = if p.dark() { (0.12, 0.10) } else { (0.30, 0.06) };
    (mix_srgb(base_border, Color::WHITE, lift), mix_srgb(base_border, Color::BLACK, settle))
}

const MINI_CAP_SMALL: f32 = 20.0;

pub fn tint(p: Paint, dark: f32, light: f32) -> Color {
    if p.dark() { p.spec.ink.alpha(dark) } else { p.spec.ink.alpha(light) }
}

/// How a direction draws a key legend beside a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyLook {
    /// A tinted cap with a hairline rim and a lip under it: a key seen from above.
    Cap,
    /// A cap standing off the page on a two-step bevel.
    Bevelled,
    /// A lit gel key: a gradient, a glint, a contact shadow.
    Gel,
    /// A ruled outline and nothing else.
    Outlined,
    /// A white key with a black frame and a hard shadow.
    Hard,
    /// A box drawn by hand.
    Drawn,
    /// No key at all: the chord as it is typed, `` `ctrl+k` `` or `[CTRL+K]`.
    Written,
}

impl KeyLook {
    pub fn of(p: Paint) -> Self {
        use crate::theme::{BadgeStyle, LabelStyle};
        let s = p.spec;
        if s.sketch {
            return Self::Drawn;
        }
        if s.idiom.label == LabelStyle::Markdown || s.idiom.badge == BadgeStyle::Bracket {
            return Self::Written;
        }
        match s.surface_style {
            SurfaceStyle::BevelClassic => Self::Bevelled,
            SurfaceStyle::AquaGloss => Self::Gel,
            SurfaceStyle::HardOffset => Self::Hard,
            SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline | SurfaceStyle::PixelStep => Self::Outlined,
            SurfaceStyle::StudioLit | SurfaceStyle::SoftBloom => Self::Cap,
        }
    }
}

/// The chord as a direction that writes its keys sets it: `` `ctrl+k` `` in markdown,
/// `[CTRL+K]` on a receipt.
pub fn written_chord<K: AsRef<str>>(p: Paint, keys: &[K]) -> String {
    // Letters side by side are alternatives (J or K); anything with a modifier is a chord.
    let alternatives = keys.len() > 1 && keys.iter().all(|k| k.as_ref().chars().count() == 1);
    let joined = keys.iter().map(|k| k.as_ref().to_lowercase()).collect::<Vec<_>>().join(if alternatives { "/" } else { "+" });
    if p.spec.idiom.label == crate::theme::LabelStyle::Markdown { format!("`{joined}`") } else { format!("[{}]", joined.to_uppercase()) }
}

pub fn mini_caps<K: AsRef<str>>(p: Paint, key: &str, keys: &[K], h: f32) -> El {
    let small = h < MINI_CAP_SMALL;
    let s = p.spec;
    let look = KeyLook::of(p);
    // A key legend is the mono face, upright, whatever the direction does to its labels.
    let font = TextStyle {
        line_height: 12.0,
        family: s.type_voice.mono_family,
        size: p.k.ty.small.size,
        weight: 500.0,
        italic: false,
        tracking: 0.0,
        ..p.k.ty.small_medium
    };
    let font = if small { TextStyle { size: 10.5, ..font } } else { font };
    if p.theme == crate::DirectionTheme::TufteDataInk {
        let legend = keys.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(" ");
        return row().key(key.to_owned()).h(h).center_y().a11y_hidden().child(text(legend).font(font).color(p.muted()).nowrap());
    }
    if look == KeyLook::Written {
        return row().key(key.to_owned()).h(h).center_y().a11y_hidden().child(text(written_chord(p, keys)).font(font).color(p.faint()).nowrap());
    }
    let inset = (h * 0.25).floor();
    let cap_radius = if p.m.radii.sm == 0.0 { 0.0 } else { inset.min(p.m.radii.sm) };
    let edge = |y: f32, blur: f32, color: Color, inset: bool| Shadow { y, blur, color, inset, ..Shadow::default() };
    row().key(key.to_owned()).gap(if small { 2.0 } else { 3.0 }).center_y().a11y_hidden().children(
        keys.iter().enumerate().map(|(at, legend)| {
            let legend = legend.as_ref();
            let shown = if legend.chars().count() == 1 { legend.to_uppercase() } else { legend.to_owned() };
            let cap = row().key(format!("cap-{at}")).min_w(h).h(h).px(inset).center();
            let (cap, ink) = match look {
                KeyLook::Cap => (
                    p.corner(cap, cap_radius)
                        .fill(if p.dark() { tint(p, 0.09, 0.06) } else { s.bg_control })
                        .box_shadow(Shadow { spread: 0.5, color: s.border, inset: true, ..Shadow::default() })
                        // The lip: the key's front face, seen from above.
                        .box_shadow(edge(1.0, 0.0, s.ink.alpha(if p.dark() { 0.0 } else { 0.10 }), false)),
                    if p.dark() { mix_srgb(p.muted(), p.text(), 0.2) } else { p.muted() },
                ),
                KeyLook::Bevelled => (bevel(cap.fill(s.bg_panel), p, true), p.text()),
                KeyLook::Gel if key == "shortcut" => (
                    cap.radius(h / 2.).fill(sapphire(p).alpha(0.85)).border(p.hair, Color::WHITE.alpha(0.48)),
                    Color::WHITE,
                ),
                KeyLook::Gel => {
                    let base = mix_srgb(s.bg_control, s.ink, if p.dark() { 0.10 } else { 0.04 });
                    (
                        p.corner(cap, cap_radius.max(4.0))
                            .fill(base)
                            .gradient(mix_srgb(base, Color::WHITE, if p.dark() { 0.14 } else { 0.7 }), mix_srgb(base, Color::BLACK, 0.08))
                            .box_shadow(Shadow { spread: 0.5, color: s.border_strong, inset: true, ..Shadow::default() })
                            .box_shadow(edge(0.5, 0.0, Color::WHITE.alpha(if p.dark() { 0.18 } else { 0.9 }), true))
                            .box_shadow(edge(1.0, 1.5, s.shadow_color.alpha(0.28), false)),
                        p.text(),
                    )
                }
                KeyLook::Outlined => (p.corner(cap, cap_radius).border(s.border_width.clamp(1.0, 1.5), s.border_strong), p.muted()),
                KeyLook::Hard if p.theme == crate::DirectionTheme::KineticMenu =>
                    (cap.fill(s.bg_control).border(1., s.border_strong), p.text()),
                KeyLook::Hard => (
                    p.corner(cap, cap_radius)
                        .fill(s.bg_control)
                        .border(1.5, s.border_strong)
                        .box_shadow(Shadow { x: 1.5, y: 1.5, blur: 0.0, color: s.shadow_color, ..Shadow::default() }),
                    p.text(),
                ),
                KeyLook::Drawn => (cap.children(crate::sketch::frame(p, s.border)), p.muted()),
                KeyLook::Written => (cap, p.faint()),
            };
            cap.child(text(shown).font(font).color(ink))
        }),
    )
}

#[cfg(test)]
#[path = "surface_tests.rs"]
mod tests;

#[test]
fn blueprint_origin_is_a_redline_in_both_polarities() {
    for (dark, red) in [(false, 0xc9382b), (true, 0xff6b5a)] {
        let p = Paint::themed(crate::DirectionTheme::Blueprint, dark, crate::Density::Standard, 1.);
        let sheet = sheet_print(p).unwrap();
        let origin = &sheet.children[sheet.children.len() - 4];
        for arm in &origin.children {
            assert_eq!(arm.vis.fill, crate::color::srgb(red));
        }
    }
}
