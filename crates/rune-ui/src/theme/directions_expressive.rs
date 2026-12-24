//! Expressive, atmospheric and retro directions: posters, light, and remembered machines.

use rune::tok::Family;

use crate::color::{Role, StatusPalette, srgb};
use crate::fonts::{
    CHICAGO, CONDENSED, GARAMOND, GEOMETRIC, INSCRIPTION, MINCHO, PIXEL, SERIF, SOFT_SERIF, SQUARE, SYNE_FAMILY, WIN95,
};
use crate::material::Texture;
use crate::settings::ShellStyle;
use crate::theme::directions::DirectionTheme;
use crate::theme::spec::{
    BadgeStyle, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Marker, NavMark, MotionProfile, RADII_CRISP, RADII_LUSH,
    RADII_SQUARE, RADII_STUDIO, Selection, SurfaceStyle, TabStyle, ThemeDraft, ThemeSpec, TypeVoice,
};
use crate::theme::{Density, Radii};

fn role(ink: u32, signal: u32) -> Role {
    Role::new(srgb(ink), srgb(signal))
}

/// A pixel face on its 11-point grid, capitals for anything that names something.
const PIXELS: TypeVoice = TypeVoice::new()
    .display(PIXEL, 400.0, 0.0)
    .display_upper()
    .body(PIXEL, 400.0, 400.0)
    .body_tracking(0.0)
    .mono(PIXEL)
    .label(PIXEL, 400.0, 0.0)
    .label_upper()
    .meta(PIXEL)
    .reading(PIXEL, 11.0, 18.0)
    .snap(11.0);

/// A status palette for a direction with no colour to spend on status: every role takes the
/// same ink and the same signal shade.
fn shades(ink: u32, signal: u32) -> StatusPalette {
    let role = role(ink, signal);
    StatusPalette { success: role, warning: role, danger: role, info: role }
}

pub(super) fn build(theme: DirectionTheme, dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    let draft = match theme {
        // An episode title card: black, white, a heavy mincho set large, hard cuts. The only
        // accent is inversion.
        DirectionTheme::TitleCard => (if dark {
            d.surfaces(0x000000, 0x000000, 0x000000, 0x0b0b0b, 0x141414).inks(0xffffff, 0xffffff)
        } else {
            d.surfaces(0xffffff, 0xffffff, 0xffffff, 0xf3f3f3, 0xffffff).inks(0x000000, 0x000000)
        })
        // Nothing is coloured: a failure is said in the same ink, by weight and reversal.
        .status(if dark { shades(0xffffff, 0xffffff) } else { shades(0x000000, 0x000000) })
        .borders(if dark { 0xffffff } else { 0x000000 }, if dark { 0x3a3a3a } else { 0xc4c4c4 })
        .build_of(SurfaceStyle::TechnicalHairline, 1.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(MINCHO, 800.0, -0.5)
                .display_scale(1.6)
                .body(Family::Sans, 500.0, 720.0)
                .label(Family::Sans, 720.0, 0.5)
                .label_upper()
                .label_scale(0.9)
                .reading(Family::Sans, 14.5, 23.0),
        )
        .idiom(
            Idiom::new().stacked_titles().nav(NavMark::Text)
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Outline)
                .divider(Divider::Thick)
                .marker(Marker::Square),
        )
        .open_forms()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Roomy),

        // Persona 5: a red ground, black shapes, white for what you read and what you choose.
        // One family of angles, kept for selection and titles.
        DirectionTheme::KineticMenu => (if dark {
            d.surfaces(0xd40019, 0x0a0a0a, 0x0a0a0a, 0x151515, 0x1f1f1f)
                .inks(0xffffff, 0xff1a3c)
                .select(0xffffff)
                .primary(0xffffff)
                .header(0xffffff)
                .borders(0xffffff, 0x3a3a3a)
                .shadow(0xd40019)
        } else {
            d.surfaces(0xe6e1d8, 0xece8df, 0xfffdf8, 0xffffff, 0xffffff)
                .inks(0x0a0a0a, 0xd40019)
                .select(0xd40019)
                .primary(0x0a0a0a)
                .header(0x0a0a0a)
                .borders(0x0a0a0a, 0xcfc9bd)
                .shadow(0xd40019)
        })
        .build_of(SurfaceStyle::HardOffset, 2.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(CONDENSED, 800.0, 0.2)
                .display_italic()
                .display_upper()
                .display_scale(1.6)
                .body(Family::Sans, 500.0, 760.0)
                .label(CONDENSED, 800.0, 0.8)
                .label_italic()
                .label_upper()
                .label_scale(1.3),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Slab)
                .tab(TabStyle::Slab)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .marker(Marker::Glyph("\u{2605}"))
                .header(HeaderStyle::Slab),
        )
        .feel(MotionProfile::Lively, ShellStyle::FloatingPanel, Density::Standard),

        // Flat colour, a two-point black line round everything you can press, a hard shadow
        // that closes when you do. Pink for selection, yellow for the action.
        DirectionTheme::Neobrutalism => (if dark {
            d.surfaces(0x18181b, 0x1d1d21, 0x232327, 0x2d2d33, 0x38383f).inks(0xffffff, 0xff90e8)
        } else {
            d.surfaces(0xf1ebdb, 0xf5f0e2, 0xfffdf5, 0xffffff, 0xffffff).inks(0x000000, 0x000000).primary(0xffd43b)
        })
        .select(if dark { 0x8a3d78 } else { 0xffd43b })
        // On charcoal a black frame and a black shadow are nothing at all: by night the frame
        // is paper-white and the shadow is the pink.
        .borders(if dark { 0xf4f4f5 } else { 0x000000 }, if dark { 0xf4f4f5 } else { 0x000000 })
        .shadow(if dark { 0xff90e8 } else { 0x000000 })
        .build_of(SurfaceStyle::HardOffset, 2.0, Radii { xs: 3.0, sm: 5.0, md: 5.0, lg: 6.0, xl: 8.0 }, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 850.0, -0.6)
                .display_scale(1.14)
                .body(Family::Sans, 500.0, 760.0)
                .label(Family::Sans, 800.0, 0.3)
                .label_upper()
                .label_scale(0.9),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Outline)
                .tab(TabStyle::Boxed)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .marker(Marker::Square),
        )
        .feel(MotionProfile::Lively, ShellStyle::FloatingPanel, Density::Standard),

        // Bauhaus: colour assigned to zones, not scattered. A yellow navigation plane, a blue
        // header band, red for the active thing, Jost throughout.
        DirectionTheme::Bauhaus => (if dark {
            d.surfaces(0x0c0c0c, 0x1a3f8a, 0x131313, 0x1c1c1c, 0x262626)
                .inks(0xf5f1e6, 0xf0c020)
                .header(0xc8261a)
                .select(0xf5f1e6)
        } else {
            d.surfaces(0xe4dfd0, 0xf0c020, 0xf5f1e6, 0xfcfaf3, 0xffffff)
                .inks(0x111111, 0xd62718)
                .header(0x1d4ea0)
                .select(0x111111)
        })
        .borders(if dark { 0xf5f1e6 } else { 0x111111 }, if dark { 0x333333 } else { 0xcfc9b8 })
        .build_of(SurfaceStyle::TechnicalHairline, 1.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(GEOMETRIC, 700.0, 0.0)
                .display_scale(1.2)
                .body(GEOMETRIC, 450.0, 680.0)
                .body_tracking(0.0)
                .label(GEOMETRIC, 700.0, 0.4)
                .meta(GEOMETRIC)
                .reading(GEOMETRIC, 15.5, 24.0)
                .scale(1.08),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Invert)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Bullet, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .header(HeaderStyle::Band),
        )
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Standard),

        // A poster on stock: soot black, one red that is the active force, condensed capitals,
        // and the diagonal kept for the title.
        DirectionTheme::Constructivism => (if dark {
            d.surfaces(0x0b0a09, 0x0f0e0c, 0x141210, 0x1d1a17, 0x26221e).inks(0xeee6d3, 0xe8291f)
        } else {
            d.surfaces(0xd6cdb8, 0xdbd2be, 0xeee6d3, 0xf5eedd, 0xfbf6e8).inks(0x121110, 0xd4201a)
        })
        .select(if dark { 0xc81d18 } else { 0xd4201a })
        .borders(if dark { 0xeee6d3 } else { 0x121110 }, if dark { 0x3a352e } else { 0xbdb39c })
        .build_of(SurfaceStyle::TechnicalHairline, 1.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(CONDENSED, 700.0, 0.6)
                .display_upper()
                .display_scale(1.6)
                .body(Family::Sans, 500.0, 720.0)
                .label(CONDENSED, 700.0, 1.3)
                .label_upper()
                .label_scale(1.2),
        )
        .idiom(
            Idiom::new().slanted_titles()
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Overline, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .marker(Marker::Bar)
                .header(HeaderStyle::Slab),
        )
        .ground(Texture::Grain, 0.12)
        .panel(Texture::Grain, 0.07)
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Standard),

        // Memphis: a stable silhouette in laminate colours, with the dense pattern confined to
        // the ground between the pieces.
        DirectionTheme::Memphis => (if dark {
            d.surfaces(0x14141b, 0x18181f, 0x1e1e27, 0x282833, 0x33333f)
                .inks(0xfffaf0, 0x2fd6c9)
                .select(0x245c8f)
                .print_ink(0xff8fa3)
                .borders(0x000000, 0x000000)
        } else {
            d.surfaces(0xf6d3d6, 0xf6d3d6, 0xfffaf0, 0xffffff, 0xffffff)
                .inks(0x111111, 0x00a6a6)
                .select(0xffd23f)
                .print_ink(0x111111)
                .borders(0x111111, 0x111111)
        })
        // The shadow is a second piece of laminate, never black: teal under pink by day, pink
        // under charcoal by night.
        .shadow(if dark { 0xff6fa8 } else { 0x00a6a6 })
        .build_of(SurfaceStyle::HardOffset, 2.0, RADII_LUSH, false)
        .voice(
            TypeVoice::new()
                .display(SYNE_FAMILY, 800.0, -0.2)
                .display_scale(1.12)
                .body(Family::Sans, 480.0, 700.0)
                .label(SYNE_FAMILY, 700.0, 0.5)
                .label_upper()
                .label_scale(0.92),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Outline)
                .tab(TabStyle::Boxed)
                .label(LabelStyle::Bullet, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .marker(Marker::Diamond),
        )
        // Mismatched corners on every piece, and the laminate's pattern as the surface the
        // list lies on: the reader is one plain sheet set down on it.
        .leaf_corners()
        .reading_sheet()
        .ground(Texture::Terrazzo, if dark { 0.20 } else { 0.17 })
        .sidebar_fade(0.0)
        .feel(MotionProfile::Lively, ShellStyle::FloatingSidebar, Density::Roomy),

        // A rave flyer: fluorescent yellow-green against violet, one heavy wide face for the
        // headline, compact mono for the logistics.
        DirectionTheme::AcidGraphics => (if dark {
            d.surfaces(0x24104f, 0x1b0b3d, 0x0d0716, 0x160d24, 0x21143a)
                .inks(0xf1ecff, 0xd7ff3a)
                .select(0xd7ff3a)
                .primary(0xd7ff3a)
                .borders(0xd7ff3a, 0x3a2670)
                .shadow(0x7a3cff)
                .backdrop(0x3d188c, 0x150830)
                .print_ink(0x000000)
        } else {
            d.surfaces(0xd3d7dd, 0xdadde3, 0xf6f6f4, 0xffffff, 0xffffff)
                .inks(0x0c0c10, 0x5b1fd0)
                .select(0xcdf53c)
                .primary(0x0c0c10)
                .borders(0x0c0c10, 0xc4c8cf)
                .shadow(0x0c0c10)
                .backdrop(0xeceef1, 0xbfc5ce)
                .print_ink(0x0c0c10)
        })
        .build_of(SurfaceStyle::PrintOutline, 1.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(SYNE_FAMILY, 800.0, -0.4)
                .display_upper()
                .display_scale(1.2)
                .body(Family::Sans, 480.0, 700.0)
                .label(Family::Mono, 500.0, 0.6)
                .label_upper()
                .label_scale(0.9)
                .meta(Family::Mono),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Bracket, LabelInk::Accent)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .marker(Marker::Glyph("\u{2605}")),
        )
        .ground(Texture::Stipple, if dark { 0.34 } else { 0.14 })
        .sidebar_fade(0.5)
        .open_forms()
        .feel(MotionProfile::Lively, ShellStyle::FloatingPanel, Density::Standard),

        // Dark and grainy, with an ordered-dither field on the one surface that takes
        // something from you: dormant deep blue until it wakes green.
        DirectionTheme::LiveDither => (if dark {
            d.surfaces(0x080c10, 0x0b1015, 0x0f161d, 0x141d26, 0x0f1a24)
                .inks(0xe6ecef, 0x4fd6a0)
                .print_ink(0x3fb88a)
        } else {
            d.surfaces(0xe3e0d3, 0xe8e5d9, 0xf2efe4, 0xf8f6ee, 0xfcfbf5)
                .inks(0x10201c, 0x1a6b50)
                .print_ink(0x1a4a3a)
        })
        .build_of(SurfaceStyle::SoftBloom, 0.5, RADII_STUDIO, true)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 560.0, -0.3)
                .label(Family::Mono, 500.0, 0.7)
                .label_upper()
                .label_scale(0.86)
                .meta(Family::Mono),
        )
        .idiom(
            Idiom::new()
                .tab(TabStyle::Underline)
                .badge(BadgeStyle::Dot)
                .marker(Marker::Square),
        )
        .ground(Texture::Grain, if dark { 0.08 } else { 0.045 })
        .field(Texture::Dither, if dark { 0.36 } else { 0.28 })
        .one_live_field()
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard),

        // Kyoto Animation: light through a window, a pale ground, one sharp reading surface in
        // front of soft atmosphere.
        DirectionTheme::Lens => (if dark {
            d.surfaces(0x171c33, 0x1a1f38, 0x1b2036, 0x222843, 0x2a3150)
                .inks(0xe9ebf5, 0xf2b880)
                .backdrop(0x121731, 0x2d2140)
                .glow(0xffc98a)
        } else {
            d.surfaces(0xe6ebf4, 0xeaeef6, 0xfcfbf9, 0xffffff, 0xffffff)
                .inks(0x2c3140, 0x4f79c7)
                .backdrop(0xd9e6f6, 0xf8e8e2)
                .glow(0xfff6dc)
        })
        .shadow(if dark { 0x0a0c1c } else { 0x6a7fb0 })
        .build_of(SurfaceStyle::SoftBloom, 0.5, RADII_LUSH, true)
        .voice(
            TypeVoice::new()
                .display(GEOMETRIC, 400.0, 0.3)
                .display_scale(1.2)
                .body(Family::Sans, 420.0, 560.0)
                .label(GEOMETRIC, 500.0, 1.1)
                .label_upper()
                .label_scale(0.94)
                .reading(SERIF, 15.5, 26.0),
        )
        .idiom(Idiom::new().divider(Divider::None).marker(Marker::Ring))
        .accent_selection()
        .atmosphere(crate::theme::Atmosphere::WindowLight)
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingSidebar, Density::Roomy),

        // Paint as atmosphere behind a precise artifact: pigment pooling in the ground, a crisp
        // hairlined sheet lying on it.
        DirectionTheme::Painterly => (if dark {
            d.surfaces(0x1b2937, 0x1f2f3f, 0x12161c, 0x191e26, 0x212731)
                .inks(0xebe6da, 0xe8a25c)
                .backdrop(0x26405a, 0x131b27)
                .print_ink(0x05080d)
        } else {
            d.surfaces(0xf1e7d3, 0xf1e7d3, 0xfdfbf6, 0xffffff, 0xffffff)
                .inks(0x1d1a16, 0xa8431a)
                .backdrop(0xf4ecdb, 0xecdfc6)
                .print_ink(0x7a2f0c)
        })
        .shadow(if dark { 0x04060a } else { 0x5a2408 })
        .build_of(SurfaceStyle::StudioLit, 0.5, RADII_CRISP, false)
        .voice(
            TypeVoice::new()
                .display(GARAMOND, 500.0, 0.0)
                .display_scale(1.34)
                .body(Family::Sans, 430.0, 580.0)
                .label(Family::Mono, 500.0, 0.6)
                .label_upper()
                .label_scale(0.86)
                .meta(GARAMOND)
                .meta_scale(1.22)
                .reading(SERIF, 15.5, 25.0),
        )
        .idiom(Idiom::new().tab(TabStyle::Underline).badge(BadgeStyle::Outline))
        // Cold-pressed paper's tooth under the washes; the washes themselves are drawn.
        .ground(Texture::Grain, if dark { 0.10 } else { 0.07 })
        .atmosphere(crate::theme::Atmosphere::Wash)
        .open_forms()
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingSidebar, Density::Standard),

        // Sky and stone: an open ground, slabs of pale marble, inscriptional capitals over a
        // fine rule.
        DirectionTheme::GrecoFuturism => (if dark {
            d.surfaces(0x0f1828, 0x121c2e, 0x161b24, 0x1d232e, 0x252c39)
                .inks(0xe9e6dc, 0x8fbaf0)
                .backdrop(0x0a1322, 0x1c273b)
        } else {
            d.surfaces(0xd3e2f0, 0xdae7f2, 0xf4f1ea, 0xfbf9f4, 0xffffff)
                .inks(0x1c2430, 0x1f5fa8)
                .backdrop(0xb4d0ea, 0xe8edf0)
        })
        .shadow(if dark { 0x040810 } else { 0x40566e })
        .build_of(SurfaceStyle::StudioLit, 0.5, Radii { xs: 0.0, sm: 1.0, md: 2.0, lg: 2.0, xl: 3.0 }, false)
        .voice(
            TypeVoice::new()
                .display(INSCRIPTION, 500.0, 1.6)
                .display_upper()
                .display_scale(1.02)
                .body(Family::Sans, 420.0, 560.0)
                .label(INSCRIPTION, 600.0, 1.4)
                .label_upper()
                .label_scale(0.9)
                .meta(SERIF)
                .meta_scale(1.06)
                .reading(SERIF, 15.5, 26.0),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Rule, LabelInk::Muted)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Diamond)
                .header(HeaderStyle::Masthead),
        )
        .accent_selection()
        .panel(Texture::Grain, 0.05)
        // The list lies in the open; what is read is the one slab laid over it.
        .reading_sheet()
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingSidebar, Density::Roomy),

        // A San Francisco lobby: cream stone for surfaces, old bronze for fine borders and
        // directory lettering, a double rule where a cornice would step.
        DirectionTheme::ArtDeco => (if dark {
            d.surfaces(0x130f0b, 0x17130e, 0x1d1812, 0x262019, 0x302921)
                .inks(0xf0e6cf, 0xcfa655)
                .borders(0x8c6f37, 0x3f3421)
                .print_ink(0xcfa655)
        } else {
            d.surfaces(0xdad0b9, 0xdfd6c0, 0xf3ecdb, 0xf9f4e7, 0xfdf9ee)
                .inks(0x2a2118, 0x8c6a2a)
                .borders(0xa8853f, 0xd8cba9)
                .print_ink(0x8c6a2a)
        })
        .shadow(0x2a2118)
        .build_of(SurfaceStyle::PrintOutline, 1.0, RADII_SQUARE, false)
        .lift(0.0)
        .voice(
            TypeVoice::new()
                .display(GEOMETRIC, 400.0, 1.6)
                .display_upper()
                .display_scale(1.0)
                .body(Family::Sans, 430.0, 580.0)
                .label(GEOMETRIC, 500.0, 1.4)
                .label_upper()
                .label_scale(0.92)
                .reading(SERIF, 15.5, 25.0),
        )
        .idiom(
            Idiom::new().nav(NavMark::Text).leaders()
                .selection(Selection::Rules)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Rule, LabelInk::Accent)
                .badge(BadgeStyle::Outline)
                .divider(Divider::Double)
                .marker(Marker::Diamond)
                .header(HeaderStyle::Masthead),
        )
        .ground(Texture::Linen, if dark { 0.14 } else { 0.16 })
        .panel(Texture::Grain, 0.04)
        .sidebar_fade(0.5)
        .open_forms()
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Roomy),

        // Morning on a working farm: sage linen, leaf green for what grows, the sun as the
        // one warm light, a soft old-style with nouveau curves.
        DirectionTheme::Solarpunk => (if dark {
            d.surfaces(0x0e1812, 0x111d16, 0x15221a, 0x1c2b21, 0x243529)
                .inks(0xeef0dc, 0x8fd694)
                .backdrop(0x18281b, 0x0b130f)
                .glow(0xf2b64a)
                .primary(0x8fd694)
        } else {
            d.surfaces(0xf4efdc, 0xf6f2e2, 0xfdfbf2, 0xffffff, 0xffffff)
                .inks(0x15241a, 0x0b7a47)
                .backdrop(0xfbf3d4, 0xf1edd9)
                .glow(0xffe9a3)
                .primary(0x2c6a33)
        })
        .shadow(if dark { 0x050a07 } else { 0x4a5a2c })
        .build_of(SurfaceStyle::SoftBloom, 0.5, Radii { xs: 5.0, sm: 9.0, md: 13.0, lg: 18.0, xl: 22.0 }, true)
        .voice(
            TypeVoice::new()
                .display(SOFT_SERIF, 600.0, -0.2)
                .display_variations("'SOFT' 100, 'WONK' 1")
                .display_scale(1.14)
                .body(Family::Sans, 440.0, 600.0)
                .label(Family::Sans, 580.0, 0.0)
                .meta(SERIF)
                .meta_scale(1.06)
                .reading(SERIF, 15.5, 25.0),
        )
        .idiom(Idiom::new().marker(Marker::Ring))
        .accent_selection()
        .leaf_corners()
        .reading_sheet()
        // Linen is the housing; what is read lies on clean sheets, so the weave never runs
        // under copy or a chart.
        .ground(Texture::Linen, 0.05)
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingSidebar, Density::Roomy),

        // Early iPhone OS by day (pinstriped ground, white grouped cards, a gel bar), a
        // brushed-metal instrument with an amber lamp by night. One light, from above.
        DirectionTheme::Skeuomorphism => (if dark {
            d.surfaces(0x1a1b1d, 0x1e2022, 0x26282b, 0x2f3236, 0x3a3d42)
                .inks(0xeceef0, 0xff9f0a)
                .header(0x3f434a)
                .select(0xc77700)
                .ground(Texture::Brushed, 0.30)
                .print_ink(0x000000)
        } else {
            d.surfaces(0xc5ccd4, 0xcbd2d9, 0xe4e7ec, 0xffffff, 0xffffff)
                .inks(0x1c1c1e, 0x2f62b8)
                .quiet_inks(0x4c566c, 0x6d7790)
                .header(0x6d84a2)
                .select(0x2f6fdb)
                .ground(Texture::Pinstripe, 0.07)
                .print_ink(0x5b6b80)
        })
        .build_of(SurfaceStyle::AquaGloss, 1.0, Radii { xs: 3.0, sm: 5.0, md: 7.0, lg: 10.0, xl: 12.0 }, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 700.0, -0.2)
                .body(Family::Sans, 450.0, 660.0)
                .label(Family::Sans, 660.0, 0.0),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Gloss)
                .tab(TabStyle::Gloss)
                .header(HeaderStyle::TitleBar),
        )
        .sidebar_fade(1.0)
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard),

        // System 7: white windows with a one-point black line and a one-point shadow, a
        // pinstriped title, Chicago for anything the system says.
        DirectionTheme::RetroClassicMac => (if dark {
            d.surfaces(0x242424, 0x2a2a2a, 0x000000, 0x0c0c0c, 0x000000)
                .inks(0xffffff, 0xccccff)
                .select(0xffffff)
                .borders(0xffffff, 0x6a6a6a)
                .shadow(0xffffff)
                .print_ink(0xffffff)
        } else {
            d.surfaces(0xd6d6d6, 0xdddddd, 0xffffff, 0xffffff, 0xffffff)
                .inks(0x000000, 0x3f3fa6)
                .select(0x000000)
                .borders(0x000000, 0x8c8c8c)
                .shadow(0x000000)
                .print_ink(0x000000)
        })
        .build_of(SurfaceStyle::PixelStep, 1.0, RADII_SQUARE, false)
        .button_radius(6.0)
        .lift(0.5)
        .voice(
            TypeVoice::new()
                .display(CHICAGO, 400.0, 0.0)
                .display_scale(0.8)
                .body(Family::Sans, 460.0, 680.0)
                .body_tracking(0.0)
                .label(CHICAGO, 400.0, 0.0)
                .label_scale(0.96)
                .meta(Family::Sans)
                .scale(0.94),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Diamond)
                .header(HeaderStyle::Striped),
        )
        .ground(Texture::Checker, if dark { 0.16 } else { 0.14 })
        .sidebar_fade(0.55)
        .tight()
        .feel(MotionProfile::Instant, ShellStyle::FloatingPanel, Density::Compact),

        // Windows 95: grey control surfaces, white where you edit, raised for what you press
        // and sunken for what you fill, a solid navy caption.
        DirectionTheme::RetroWin95 => (if dark {
            d.surfaces(0x3a3a3a, 0x404040, 0x404040, 0x1c1c1c, 0x1c1c1c)
                .inks(0xffffff, 0x9cc4ff)
                .bevel(0x8a8a8a, 0x000000)
                .borders(0x000000, 0x5a5a5a)
                .well(0x1c1c1c)
        } else {
            d.surfaces(0xc0c0c0, 0xc0c0c0, 0xc0c0c0, 0xffffff, 0xffffff)
                .inks(0x000000, 0x000080)
                .bevel(0xffffff, 0x808080)
                .borders(0x000000, 0x808080)
                .well(0xffffff)
        })
        .select(0x000080)
        .header(0x000080)
        .primary(if dark { 0x404040 } else { 0xc0c0c0 })
        .build_of(SurfaceStyle::BevelClassic, 0.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(WIN95, 400.0, 0.0)
                .display_scale(0.86)
                .body(WIN95, 400.0, 400.0)
                .body_tracking(0.0)
                .label(WIN95, 400.0, 0.0)
                .meta(WIN95)
                .reading(WIN95, 13.0, 19.0)
                .scale(0.96),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Invert)
                .tab(TabStyle::Folder)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Square)
                .header(HeaderStyle::TitleBar),
        )
        .tight()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Compact),

        // Aero: sky and water behind glass. Gloss is kept for what you can press.
        DirectionTheme::FrutigerAero => (if dark {
            d.surfaces(0x06283f, 0x082d46, 0x0c2233, 0x12304a, 0x1a3e5c)
                .inks(0xe8f6ff, 0x4fc3ff)
                .backdrop(0x04263f, 0x0a4450)
                .glow(0x7fe3ff)
                .select(0x1b7fc4)
        } else {
            d.surfaces(0xa9d8f4, 0xb4ddf5, 0xf2f9fd, 0xffffff, 0xffffff)
                .inks(0x0f2a3d, 0x0f6fb0)
                .backdrop(0x86c8f2, 0xdff2e2)
                .glow(0xffffff)
                .select(0x1876bd)
        })
        .shadow(if dark { 0x01121c } else { 0x1d5f8a })
        .build_of(SurfaceStyle::AquaGloss, 0.75, Radii { xs: 4.0, sm: 6.0, md: 9.0, lg: 12.0, xl: 16.0 }, true)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 600.0, -0.2)
                .body(Family::Sans, 440.0, 600.0)
                .label(Family::Sans, 580.0, 0.0),
        )
        .idiom(Idiom::new().selection(Selection::Gloss).tab(TabStyle::Gloss))
        // The list lies in the open; what is read is the one slab laid over it.
        .reading_sheet()
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingSidebar, Density::Standard),

        // Y2K: brushed silver and lozenge controls by day, a gunmetal player with a luminous
        // green readout by night. Square compact lettering for what the machine names.
        DirectionTheme::Y2kChrome => (if dark {
            d.surfaces(0x1a1d28, 0x1e2230, 0x232736, 0x2b3042, 0x0a0d14)
                .inks(0xdfe6f2, 0x35ff6b)
                .header(0x3a4157)
                .select(0x0b3b1c)
                .print_ink(0x000000)
        } else {
            d.surfaces(0xcfd5dd, 0xd6dbe3, 0xeceff3, 0xf7f9fb, 0xffffff)
                .inks(0x15202b, 0x2a5bff)
                .header(0x8f9bad)
                .select(0x1b2333)
                .print_ink(0x55606e)
        })
        .build_of(SurfaceStyle::AquaGloss, 1.0, Radii { xs: 3.0, sm: 6.0, md: 9.0, lg: 11.0, xl: 14.0 }, true)
        .voice(
            TypeVoice::new()
                .display(SQUARE, 400.0, 0.5)
                .display_upper()
                .display_scale(0.78)
                .body(Family::Sans, 450.0, 620.0)
                .label(SQUARE, 400.0, 0.9)
                .label_upper()
                .label_scale(0.84)
                .meta(Family::Mono)
                .scale(0.98),
        )
        .idiom(
            Idiom::new()
                // What is chosen is a readout: a dark display strip set into the chrome.
                .selection(Selection::Invert)
                .tab(TabStyle::Gloss)
                .badge(BadgeStyle::Solid)
                .marker(Marker::Diamond)
                .header(HeaderStyle::TitleBar),
        )
        .ground(Texture::Brushed, if dark { 0.26 } else { 0.16 })
        .sidebar_fade(1.0)
        .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Compact),

        // The DMG's four shades and its cell grid. Selection is a pointing marker, as in a
        // menu box; hierarchy comes from framing, not size.
        DirectionTheme::GameBoyDmg => (if dark {
            d.surfaces(0x1f1f1f, 0x1f1f1f, 0x1f1f1f, 0x1f1f1f, 0x1f1f1f)
                .inks(0xc4cfa1, 0x8b956d)
                .borders(0xc4cfa1, 0x4d533c)
                .print_ink(0x000000)
                // Four shades and no fifth: a fault is said in words and the lightest ink.
                .status(shades(0xc4cfa1, 0x8b956d))
        } else {
            d.surfaces(0xc4cfa1, 0xc4cfa1, 0xc4cfa1, 0xc4cfa1, 0xc4cfa1)
                .inks(0x1f1f1f, 0x4d533c)
                .borders(0x1f1f1f, 0x8b956d)
                .print_ink(0x4d533c)
                .status(shades(0x1f1f1f, 0x4d533c))
        })
        .primary(if dark { 0xc4cfa1 } else { 0x1f1f1f })
        .shadow(0x4d533c)
        .build_of(SurfaceStyle::PixelStep, 2.0, RADII_SQUARE, false)
        .voice(PIXELS)
        .idiom(
            Idiom::new().nav(NavMark::Text)
                .selection(Selection::Cursor)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Outline)
                .divider(Divider::Thick)
                .marker(Marker::Square),
        )
        .ground(Texture::Lcd, if dark { 0.18 } else { 0.10 })
        .panel(Texture::Lcd, if dark { 0.16 } else { 0.08 })
        .sidebar_fade(1.0)
        .tight()
        .block_caret()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Compact),

        // PICO-8: sixteen fixed colours and nothing mixed between them, a red caption bar, flat
        // fills with no rims.
        DirectionTheme::Pico8 => (if dark {
            d.surfaces(0x1d2b53, 0x1d2b53, 0x000000, 0x1d2b53, 0x000000)
                .inks(0xfff1e8, 0xff004d)
                .quiet_inks(0xc2c3c7, 0x83769c)
                .select(0xffec27)
                .borders(0x5f574f, 0x1d2b53)
                .primary(0xffec27)
                .status(StatusPalette {
                    success: role(0x00e436, 0x00e436),
                    warning: role(0xffec27, 0xffa300),
                    danger: role(0xff77a8, 0xff004d),
                    info: role(0x29adff, 0x29adff),
                })
        } else {
            d.surfaces(0xc2c3c7, 0xc2c3c7, 0xfff1e8, 0xfff1e8, 0xfff1e8)
                .inks(0x1d2b53, 0xff004d)
                .quiet_inks(0x5f574f, 0x83769c)
                .select(0x1d2b53)
                .borders(0x1d2b53, 0xc2c3c7)
                .primary(0x1d2b53)
                .status(StatusPalette {
                    success: role(0x008751, 0x008751),
                    warning: role(0xab5236, 0xffa300),
                    danger: role(0x7e2553, 0xff004d),
                    info: role(0x1d2b53, 0x29adff),
                })
        })
        .header(0xff004d)
        .shadow(0x000000)
        .build_of(SurfaceStyle::PixelStep, 1.0, RADII_SQUARE, false)
        .lift(0.5)
        .voice(PIXELS)
        .idiom(
            Idiom::new().nav(NavMark::Text)
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Plain, LabelInk::Muted)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .marker(Marker::Square)
                .header(HeaderStyle::TitleBar),
        )
        .tight()
        .block_caret()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Compact),

        _ => d,
    };
    draft.build()
}
