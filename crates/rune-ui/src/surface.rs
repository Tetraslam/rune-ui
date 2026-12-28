//! Surfaces: what panels, cards, popovers, sheets, fields and key legends are made of in each of
//! the six directions.
//!
//! - **Studio** lays opaque paper on the stock: one hairline edge and exactly two shadows, a
//!   tight contact and a wide ambient ([`SHEET_LIGHT`], [`SHEET_DARK`]).
//! - **Editorial**, **Specimen** and **Dither** keep the page flat. Only what floats casts.
//! - **Drafting** rules everything in one physical pixel. A floating sheet keeps the contact
//!   shadow alone, so it lies on the drawing.
//! - **Computah** frames its cards in a solid line and gives a hard, unblurred [`HARD`] shadow to
//!   floating things only. Its inner rules are dotted ([`crate::ornament::divider`]).
//!
//! Every line is one device pixel ([`Paint::hair`]) at any display scale.

use rune::{Color, El, Shadow, TextStyle, el, row, text};

use crate::DirectionTheme;
use crate::color::mix_srgb;
use crate::theme::Paint;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SurfaceLevel {
    Panel,
    #[default]
    Card,
    Floating,
    Overlay,
}

/// A sheet's shadows as `(y, blur, alpha)`: contact, then ambient.
pub const SHEET_LIGHT: [(f32, f32, f32); 2] = [(1.0, 2.0, 0.05), (10.0, 30.0, 0.07)];
pub const SHEET_DARK: [(f32, f32, f32); 2] = [(1.0, 2.0, 0.40), (10.0, 30.0, 0.45)];
/// Computah's hard shadow: this far right and down, no blur.
pub const HARD: f32 = 2.0;
/// The hairline other components inset by. In a [`Paint`], prefer [`Paint::hair`].
pub const RIM: f32 = 0.5;
pub const SCROLL_RULE: (f32, f32) = (2.0, 18.0);

impl SurfaceLevel {
    pub const ALL: [SurfaceLevel; 4] = [Self::Panel, Self::Card, Self::Floating, Self::Overlay];

    /// Whether this level stands over the page instead of in it.
    pub const fn floats(self) -> bool {
        matches!(self, Self::Floating | Self::Overlay)
    }

    /// Always opaque: nothing is read through a sheet.
    pub fn fill(self, p: Paint) -> Color {
        let fill = match self {
            Self::Panel => p.spec.bg_panel,
            Self::Card => p.spec.bg_card,
            Self::Floating => p.spec.bg_floating,
            Self::Overlay => p.spec.bg_overlay,
        };
        fill.alpha(1.0)
    }

    /// The edge's `(top, bottom)`: one flat line in every direction.
    pub fn rim(self, p: Paint) -> (Color, Color) {
        self.rim_over(p, self.fill(p))
    }

    /// The one-pixel edge, solved for the `ground` it is drawn on.
    pub fn rim_over(self, p: Paint, ground: Color) -> (Color, Color) {
        let line = match p.theme {
            // `post`'s sheet edge: a tenth of the ink.
            DirectionTheme::Studio => p.spec.ink.alpha(if p.dark() { 0.09 } else { 0.10 }),
            DirectionTheme::Computah => p.edge,
            _ if self.floats() => p.edge,
            _ => p.line,
        };
        let line = blended(line, ground);
        (line, line)
    }

    /// The soft shadows this level casts as `(y, blur, alpha)`. Computah's hard one is not here.
    pub fn drops(self, p: Paint) -> &'static [(f32, f32, f32)] {
        let sheet = if p.dark() { &SHEET_DARK } else { &SHEET_LIGHT };
        match p.theme {
            DirectionTheme::Studio if self != Self::Card => sheet,
            DirectionTheme::Editorial | DirectionTheme::Specimen | DirectionTheme::Dither if self.floats() => sheet,
            DirectionTheme::Drafting if self.floats() => &sheet[..1],
            _ => &[],
        }
    }

    /// Everything this level casts, ready to paint.
    pub fn shadows(self, p: Paint) -> Vec<Shadow> {
        if p.theme == DirectionTheme::Computah {
            let hard = Shadow { x: HARD, y: HARD, blur: 0.0, color: p.shadow, ..Shadow::default() };
            return if self.floats() { vec![hard] } else { Vec::new() };
        }
        self.drops(p)
            .iter()
            .map(|&(y, blur, alpha)| Shadow { y, blur, color: blended(p.shadow.alpha(alpha), page(p)), ..Shadow::default() })
            .collect()
    }
}

pub fn scroll_rule_opacity(scroll_y: f32) -> f32 {
    let (from, to) = SCROLL_RULE;
    if scroll_y.is_finite() { ((scroll_y - from) / (to - from)).clamp(0.0, 1.0) } else { 0.0 }
}

fn page(p: Paint) -> Color {
    p.spec.bg_panel
}

fn blended(c: Color, ground: Color) -> Color {
    rune::theme::for_blend(c, ground)
}

pub fn apply(el: El, p: Paint, level: SurfaceLevel, radius: f32) -> El {
    apply_fill(el, p, level, radius, level.fill(p))
}

pub fn apply_fill(el: El, p: Paint, level: SurfaceLevel, radius: f32, fill: Color) -> El {
    let el = if level == SurfaceLevel::Card && el.key_ref() == Some("split-detail") {
        el.children(sheet_print(p))
    } else {
        el
    };
    let el = p.corner(el.fill(fill), radius).border(p.hair, level.rim_over(p, fill.alpha(1.0)).0);
    level.shadows(p).into_iter().fold(el, El::box_shadow)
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

/// How a scrolling page meets its edges: Studio, Editorial and Dither dissolve, the ruled
/// directions cut.
pub fn edge_fade(p: Paint) -> rune::ScrollFade {
    if matches!(p.theme, DirectionTheme::Specimen | DirectionTheme::Drafting | DirectionTheme::Computah) {
        return rune::ScrollFade::strength(0.0);
    }
    // Leave the last complete baseline at full contrast in line-snapped readers.
    rune::ScrollFade::strength(10.0).linear().with_end(rune::ScrollFade::feather(5.))
}

/// Drafting's sheet: a pixel grid, a crop mark in each corner, and the origin in redline.
pub(crate) fn sheet_print(p: Paint) -> Option<El> {
    use crate::material::{self, Print, Texture};
    if p.theme != DirectionTheme::Drafting {
        return None;
    }
    let sheet = el().key("sheet-print").absolute(0., 0.).w_full().h_full().inert().a11y_hidden();
    let mut sheet = material::printed(sheet, Print::new(Texture::Grid, p.text(), 0.075), p.hair, 0.);
    for (left, top) in [(true, true), (false, true), (true, false), (false, false)] {
        let ink = if left && top { p.spec.accent } else { p.ink4 };
        let at = |on: bool| on.then_some(2.);
        sheet = sheet.child(
            el().size(10., 10.)
                .pin(at(left), at(top), at(!left), at(!top))
                .child(el().absolute(0., 5.).size(10., p.hair).fill(ink))
                .child(el().absolute(5., 0.).size(p.hair, 10.).fill(ink)),
        );
    }
    Some(sheet)
}

pub fn control_rim(p: Paint) -> (Color, Color) {
    control_rim_over(p, page(p))
}

/// The edge of something you operate: a step firmer than the surface it sits on.
pub fn control_rim_over(p: Paint, ground: Color) -> (Color, Color) {
    let line = match p.theme {
        DirectionTheme::Specimen | DirectionTheme::Drafting | DirectionTheme::Computah => p.edge,
        _ => p.spec.ink.alpha(if p.dark() { 0.14 } else { 0.13 }),
    };
    let line = blended(line, ground);
    (line, line)
}

/// How far a well stands in from each side of its pane: half the window's gutter, so two wells
/// side by side stand a whole gutter apart.
pub const WELL_INSET: f32 = crate::theme::PANEL_INSET / 2.0;

/// Sets `el` (a scrolling list, a document) in a ruled frame where the direction keeps content
/// on a ground of its own. Anywhere else `el` comes back as it was.
pub fn well(el: El, p: Paint) -> El {
    let Some(fill) = p.spec.bg_well else { return el };
    // A full-width box with margins would overrun the neighbouring pane.
    let frame = rune::col().w_full().h_full().grow(1.).shrink().min_h(0.).px(WELL_INSET).pb(2. * WELL_INSET);
    let well = rune::col().key("well").w_full().h_full().grow(1.).min_h(0.).px(2.).py(2.);
    frame.child(well.fill(fill).border(p.hair, p.edge).child(el.w_full().h_full().min_h(0.)))
}

/// Whether this direction sets content in tiles of their own ([`block`]) and not on one
/// continuous page.
pub fn blocks(p: Paint) -> bool {
    p.spec.idiom.block != crate::theme::Block::Plain
}

/// Sets `el` (a piece of content, not yet padded) as the direction sets a block: left as it is
/// on a continuous page, or a tile a step off the pane it sits in.
pub fn block(el: El, p: Paint, _seed: usize) -> El {
    if !blocks(p) {
        return el;
    }
    let fill = mix_srgb(p.spec.bg_card, p.spec.ink, if p.dark() { 0.07 } else { 0.035 });
    p.corner(el.padding(14.0), p.m.radii.lg).fill(fill).border(p.hair, p.line)
}

pub fn control_fill(p: Paint, active: bool) -> Color {
    let base = p.spec.bg_control;
    if active { mix_srgb(base, p.spec.ink, if p.dark() { 0.08 } else { 0.05 }) } else { base }
}

pub fn control_contact(p: Paint) -> Color {
    blended(p.shadow.alpha(if p.dark() { 0.28 } else { 0.06 }), page(p))
}

/// A surface that takes something from the reader (a field, a search box). Characters always
/// stand on a clean ground; Dither keeps its grain in the focus rim.
pub fn control_field(el: El, p: Paint, radius: f32, active: bool) -> El {
    if p.theme == DirectionTheme::Drafting {
        let ink = if active { p.spec.accent } else { control_rim(p).0 };
        return el.border_sides([0., 0., p.hair, 0.], ink);
    }
    let key = el.key_ref().map(str::to_owned);
    let el = p.corner(el, radius).fill(control_fill(p, active)).border(p.hair, control_rim(p).0);
    match p.theme {
        DirectionTheme::Studio => el.shadow(1.0, 2.0, control_contact(p)),
        DirectionTheme::Dither => el.children(key.map(|key| dither_rim(p, key, radius))),
        _ => el,
    }
}

/// Grain along a field's four edges, lit while focus is inside the field.
fn dither_rim(p: Paint, key: String, radius: f32) -> El {
    const DEPTH: f32 = 3.0;
    let edge = |name: &'static str, l, t, r, b| el().key(name).pin(l, t, r, b).child(bayer(p, 0.55));
    let zero = Some(0.);
    let (enter, leave) = crate::interact::hover_curves(p);
    el().key("focus-grain")
        .pin(zero, zero, zero, zero)
        .clip_rounded(p.round(radius))
        .inert()
        .a11y_hidden()
        .group_focus_within(key)
        .group_opacity(0., 1.)
        .group_motion(enter, leave)
        .child(edge("t", zero, zero, zero, None).h(DEPTH))
        .child(edge("b", zero, None, zero, zero).h(DEPTH))
        .child(edge("l", zero, Some(DEPTH), None, Some(DEPTH)).w(DEPTH))
        .child(edge("r", None, Some(DEPTH), zero, Some(DEPTH)).w(DEPTH))
}

// Give sparse regions of the warp a continuous floor of nearest-neighbour grain.
pub(crate) fn bayer(p: Paint, strength: f32) -> El {
    let grain = el().key("grain").absolute(0., 0.).w_full().h_full().inert().a11y_hidden();
    match crate::material::tile(crate::material::Texture::Checker, 1.) {
        Some(tile) => {
            let edge = tile.size().0 as f32 * 2.5;
            grain
                .pixels_tile(&tile, [edge, edge])
                .image_filter(rune::ImageFilter::Nearest)
                .pixels_tint(p.spec.material.field.ink.alpha(strength))
        }
        None => grain,
    }
}

pub fn callout_rim(p: Paint, base_border: Color) -> (Color, Color) {
    let (lift, settle) = if p.dark() { (0.12, 0.10) } else { (0.30, 0.06) };
    (mix_srgb(base_border, Color::WHITE, lift), mix_srgb(base_border, Color::BLACK, settle))
}

pub fn tint(p: Paint, dark: f32, light: f32) -> Color {
    if p.dark() { p.spec.ink.alpha(dark) } else { p.spec.ink.alpha(light) }
}

/// A key legend's height, its corner and the inset beside its words.
pub const KBD_H: f32 = 18.0;
pub const KBD_RADIUS: f32 = 5.0;
const KBD_PX: f32 = 5.0;

/// How a direction draws a key legend beside a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyLook {
    /// A paper cap with a hairline edge and a one-point lip under it.
    Cap,
    /// A ruled outline and nothing else.
    Outlined,
    /// A flat card in a solid frame.
    Framed,
}

impl KeyLook {
    pub fn of(p: Paint) -> Self {
        match p.theme {
            DirectionTheme::Studio | DirectionTheme::Editorial | DirectionTheme::Dither => Self::Cap,
            DirectionTheme::Specimen | DirectionTheme::Drafting => Self::Outlined,
            DirectionTheme::Computah => Self::Framed,
        }
    }
}

/// Dresses `cap` as a key. The lip is the key's front face seen from above, so a held key
/// (`down`) has none left to show.
pub(crate) fn kbd(cap: El, p: Paint, radius: f32, down: bool) -> El {
    let cap = p.corner(cap, radius).border(p.hair, control_rim(p).0);
    match KeyLook::of(p) {
        KeyLook::Cap if p.dark() => cap.fill(p.spec.ink.alpha(if down { 0.10 } else { 0.06 })),
        KeyLook::Cap if down => cap.fill(control_fill(p, true)),
        KeyLook::Cap => cap.fill(p.spec.bg_card).shadow(1.0, 0.0, p.spec.ink.alpha(0.08)),
        KeyLook::Outlined | KeyLook::Framed if down => cap.fill(control_fill(p, true)),
        KeyLook::Outlined => cap,
        KeyLook::Framed => cap.fill(p.spec.bg_card),
    }
}

/// The legend on a key: upright mono, whatever the direction does to its labels.
pub(crate) fn kbd_font(p: Paint, size: f32) -> TextStyle {
    TextStyle::new(size, 500.0).family(p.spec.type_voice.mono_family).lh(14.0)
}

pub fn mini_caps<K: AsRef<str>>(p: Paint, key: &str, keys: &[K], h: f32) -> El {
    row().key(key.to_owned()).gap(3.0).center_y().a11y_hidden().children(keys.iter().enumerate().map(|(at, legend)| {
        let legend = legend.as_ref();
        let shown = if legend.chars().count() == 1 { legend.to_uppercase() } else { legend.to_owned() };
        let cap = row().key(format!("cap-{at}")).min_w(h).h(h).px(KBD_PX).center();
        kbd(cap, p, KBD_RADIUS, false).child(text(shown).font(kbd_font(p, 10.5)).color(p.ink2).nowrap())
    }))
}

#[cfg(test)]
#[path = "surface_tests.rs"]
mod tests;
