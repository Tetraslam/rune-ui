//! Technical, modernist and systems directions: instruments, documents, drawings and signs.

use rune::tok::Family;

use crate::color::{Role, StatusPalette, srgb};
use crate::fonts::{CONDENSED, MINCHO, SQUARE};
use crate::material::Texture;
use crate::settings::ShellStyle;
use crate::theme::directions::DirectionTheme;
use crate::theme::spec::{
    BadgeStyle, ChartStyle, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Marker, NavMark, MotionProfile, RADII_CRISP, RADII_SQUARE,
    Selection, SurfaceStyle, TabStyle, ThemeDraft, ThemeSpec, TypeVoice,
};
use crate::theme::{Density, Radii};

fn role(ink: u32, signal: u32) -> Role {
    Role::new(srgb(ink), srgb(signal))
}

/// Every role in CommitMono: the document, the terminal, the till.
const MONO: TypeVoice = TypeVoice::new()
    .display(Family::Mono, 500.0, 0.0)
    .body(Family::Mono, 400.0, 500.0)
    .body_tracking(0.0)
    .label(Family::Mono, 500.0, 0.0)
    .meta(Family::Mono)
    .reading(Family::Mono, 13.0, 21.0)
    .scale(0.96);

pub(super) fn build(theme: DirectionTheme, dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    let draft = match theme {
        // Oxide: a documented machine. Light type, mono capitals for field names, a cell grid in
        // the ground, and green only where something is live.
        DirectionTheme::HardwareSpecimen => (if dark {
            d.surfaces(0x080f11, 0x0a1214, 0x0d1618, 0x121c1f, 0x182326)
                .inks(0xe7e9e8, 0x48d597)
                .primary(0x48d597)
                .borders(0x2e3b3e, 0x1c2729)
        } else {
            d.surfaces(0xe3e6e4, 0xe9ebea, 0xf4f5f4, 0xfcfdfc, 0xffffff)
                .inks(0x0b1416, 0x0b7a50)
                .primary(0x0b1416)
                .borders(0xb3bcb8, 0xd5dad7)
        })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_CRISP, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 480.0, -0.3)
                .display_scale(1.08)
                .body(Family::Sans, 420.0, 540.0)
                .label(Family::Mono, 500.0, 0.6)
                .label_upper()
                .label_scale(0.88)
                .meta(Family::Mono)
                .scale(0.98),
        )
        .idiom(
            Idiom::new().quiet_marks().chart(ChartStyle::Cells)
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Square),
        )
        .accent_selection()
        .ground(Texture::Dots, if dark { 0.20 } else { 0.22 })
        .sidebar_fade(0.5)
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Compact),

        // Rams: off-white and grey, black keys, one signal. The T3's orange by day, the ET55's
        // yellow equals key by night.
        DirectionTheme::BraunFunctionalism => (if dark {
            d.surfaces(0x111110, 0x151514, 0x1a1a18, 0x222220, 0x2e2e2b).inks(0xf0efe9, 0xf2a41c).primary(0xf0efe9)
        } else {
            d.surfaces(0xe6e5e0, 0xebeae4, 0xf2f1ec, 0xfaf9f5, 0xffffff).inks(0x181816, 0xd94f04).primary(0x1c1c1a)
        })
        .shadow(0x10100e)
        .build_of(SurfaceStyle::StudioLit, 0.5, Radii { xs: 2.0, sm: 3.0, md: 5.0, lg: 7.0, xl: 9.0 }, true)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 560.0, -0.15)
                .body(Family::Sans, 430.0, 560.0)
                .label(Family::Sans, 500.0, 0.1)
                .label_scale(0.94),
        )
        // What is chosen is a black key, as the ET55's are; orange stays the one signal.
        .select(if dark { 0xf0efe9 } else { 0x1c1c1a })
        .idiom(Idiom::new().badge(BadgeStyle::Dot).selection(Selection::Invert))
        .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Standard),

        // Pierre: the page is a plain-text document. Markdown is the chrome; links are blue.
        DirectionTheme::RawText => (if dark {
            d.surfaces(0x0b0b0b, 0x0d0d0d, 0x0d0d0d, 0x121212, 0x171717).inks(0xe6e6e6, 0x8ab4ff)
        } else {
            d.surfaces(0xf6f6f6, 0xfbfbfb, 0xffffff, 0xffffff, 0xffffff).inks(0x111111, 0x0a3dd6)
        })
        .borders(if dark { 0x4a4a4a } else { 0x9a9a9a }, if dark { 0x2a2a2a } else { 0xdcdcdc })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(MONO.label_upper())
        .idiom(
            Idiom::new().nav(NavMark::Dash)
                .selection(Selection::Invert)
                .tab(TabStyle::Bracket)
                .label(LabelStyle::Markdown, LabelInk::Ink)
                .badge(BadgeStyle::Bracket)
                .divider(Divider::Dashed)
                .marker(Marker::Glyph("*"))
                .header(HeaderStyle::Markdown),
        )
        .tight()
        .open_forms()
        .block_caret()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Compact),

        // Ghostty: the interface is made of terminal cells. A real window on a desk, an ANSI
        // palette for state, a block cursor for what is live.
        DirectionTheme::NativeMaterial => (if dark {
            d.surfaces(0x121418, 0x15171c, 0x1b1e24, 0x22262d, 0x2a2f38)
                .inks(0xd7dae0, 0xe5c07b)
                .select(0xd7dae0)
                .status(StatusPalette {
                    success: role(0xb5dba0, 0x98c379),
                    warning: role(0xefd29b, 0xe5c07b),
                    danger: role(0xf0a1a8, 0xe06c75),
                    info: role(0x9ccbf5, 0x61afef),
                })
        } else {
            d.surfaces(0xe5e2da, 0xe9e6de, 0xf7f5ef, 0xfdfcf8, 0xffffff)
                .inks(0x2b2e36, 0x9a6700)
                .select(0x2b2e36)
                .status(StatusPalette {
                    success: role(0x2f6b1f, 0x50a14f),
                    warning: role(0x7a5200, 0xc18401),
                    danger: role(0x9c2f2a, 0xe45649),
                    info: role(0x1f5fae, 0x4078f2),
                })
        })
        .shadow(0x06080d)
        // A character grid has no curves: every corner is a cell's corner.
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(MONO.display(Family::Mono, 500.0, 0.0))
        .idiom(
            Idiom::new()
                .selection(Selection::Invert)
                .tab(TabStyle::Bracket)
                .nav(NavMark::Dash)
                .chart(ChartStyle::Stepped)
                .label(LabelStyle::BoxRule, LabelInk::Accent)
                .badge(BadgeStyle::Bracket)
                .marker(Marker::Glyph("\u{258d}")),
        )
        .tight()
        .block_caret()
        .open_forms()
        .feel(MotionProfile::Instant, ShellStyle::FloatingPanel, Density::Compact),

        // A drawing sheet: white line on Prussian blue (blue line on white by day), a drafting
        // grid outside the sheet, field names in ruled cells, the title in a title block.
        DirectionTheme::Blueprint => (if dark {
            d.surfaces(0x0a2a54, 0x0b2f5c, 0x0e3a70, 0x114480, 0x154c8c)
                .inks(0xeef5ff, 0x9fdcff)
                .borders(0x9cc4ee, 0x4f7fb8)
                .print_ink(0x9cc4ee)
        } else {
            d.surfaces(0xdfe9f3, 0xe6eef6, 0xf4f8fc, 0xfbfdff, 0xffffff)
                .inks(0x0d3a73, 0x0a56b8)
                .borders(0x2d68a8, 0x9dbbd9)
                .print_ink(0x2d68a8)
        })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(
            MONO.display(CONDENSED, 500.0, 1.4)
                .display_upper()
                .display_scale(1.32)
                .label(Family::Mono, 500.0, 0.8)
                .label_upper()
                .label_scale(0.88),
        )
        .idiom(
            Idiom::new().chart(ChartStyle::Drafting)
                .selection(Selection::Outline)
                .tab(TabStyle::Boxed)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Square)
                .header(HeaderStyle::TitleBlock),
        )
        .ground(Texture::Grid, if dark { 0.30 } else { 0.26 })
        .sidebar_fade(0.45)
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Compact),

        // A control-panel schematic: fine linework on charcoal, cream fields, cadmium yellow for
        // the one thing you operate.
        DirectionTheme::Schematic => (if dark {
            d.surfaces(0x191a17, 0x1c1d1a, 0x232420, 0x2b2c27, 0x34352f)
                .inks(0xf1ecdc, 0xf5c518)
                .borders(0x6b6a5e, 0x3c3d36)
        } else {
            d.surfaces(0xe3decd, 0xe8e3d3, 0xf2eedf, 0xf9f6ea, 0xfdfbf2)
                .inks(0x1e1f1b, 0xa67c00)
                .borders(0x4b4a40, 0xc9c4b0)
        })
        .primary(0xf5c518)
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_CRISP, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 600.0, -0.15)
                .label(CONDENSED, 700.0, 1.0)
                .label_upper()
                .label_scale(1.14)
                .meta(Family::Mono)
                .scale(0.98),
        )
        .idiom(
            Idiom::new().block(crate::theme::Block::Tile).quiet_marks().chart(ChartStyle::Drafting)
                .selection(Selection::Bar)
                .tab(TabStyle::Boxed)
                .label(LabelStyle::Bullet, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .marker(Marker::Dot),
        )
        .accent_selection()
        .ground(Texture::Grid, if dark { 0.14 } else { 0.12 })
        .sidebar_fade(0.5)
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Compact),

        // Film HUD: one dot grid under everything, thin cold structure, condensed labels, and
        // amber only for what is operational.
        DirectionTheme::Fui => (if dark {
            d.surfaces(0x04070a, 0x060a0e, 0x080d12, 0x0c131a, 0x111a23)
                .inks(0xcfe3ea, 0xffb347)
                .borders(0x3c5a68, 0x1d2f39)
                .print_ink(0x6f9fb3)
        } else {
            d.surfaces(0xdce3e6, 0xe3e9ec, 0xeef2f4, 0xf8fafb, 0xffffff)
                .inks(0x0f1c22, 0xb85a00)
                .borders(0x6f8791, 0xbfcbd0)
                .print_ink(0x44606c)
        })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(SQUARE, 400.0, 1.2)
                .display_upper()
                .display_scale(0.82)
                .body(CONDENSED, 500.0, 700.0)
                .body_tracking(0.25)
                .label(CONDENSED, 500.0, 1.5)
                .label_upper()
                .label_scale(1.08)
                .meta(Family::Mono)
                .meta_scale(0.94)
                .reading(Family::Sans, 14.0, 22.0)
                .scale(1.14),
        )
        .idiom(
            Idiom::new().quiet_marks().chart(ChartStyle::Reticle)
                .selection(Selection::Brackets)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Rule, LabelInk::Muted)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Diamond),
        )
        .accent_selection()
        .ground(Texture::Dots, if dark { 0.34 } else { 0.30 })
        .panel(Texture::Dots, if dark { 0.10 } else { 0.08 })
        .sidebar_fade(0.7)
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Compact),

        // NERV: a restrained operational screen so that a warning can take it over. Warm white
        // for reading, emergency orange for structure, a heavy mincho for what is named.
        DirectionTheme::EvangelionNerv => (if dark {
            d.surfaces(0x000000, 0x030302, 0x070605, 0x0f0c0a, 0x17120e)
                .inks(0xf3ead9, 0xff7a1a)
                .quiet_inks(0xc8ad88, 0x9b7a55)
                .borders(0xa8500f, 0x3d2410)
                .status(StatusPalette {
                    success: role(0x7dffb9, 0x2fe08a),
                    warning: role(0xffc46b, 0xffa51f),
                    danger: role(0xff8a80, 0xff3b30),
                    info: role(0xffb27a, 0xff7a1a),
                })
        } else {
            d.surfaces(0xe6e3dc, 0xebe8e2, 0xf6f4ef, 0xffffff, 0xffffff)
                .inks(0x15110d, 0xd94a00)
                .borders(0x8f8779, 0xd6cfc2)
        })
        .primary(if dark { 0xff7a1a } else { 0xd94a00 })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(MINCHO, 800.0, -0.2)
                .display_scale(1.2)
                .body(Family::Sans, 440.0, 620.0)
                .label(CONDENSED, 700.0, 1.2)
                .label_upper()
                .label_scale(1.16)
                .meta(Family::Mono)
                .scale(0.98),
        )
        .idiom(
            Idiom::new().stacked_titles().quiet_marks()
                .selection(Selection::Outline)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Rule, LabelInk::Muted)
                .badge(BadgeStyle::Solid)
                .marker(Marker::Bar)
                .header(HeaderStyle::Overline),
        )
        .accent_selection()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Compact),

        // A till roll lying on the counter: one narrow mono measure, dotted rules, inverse print
        // for what is selected, a second ribbon in red.
        DirectionTheme::ReceiptThermal => (if dark {
            d.surfaces(0x0c0c0e, 0x101012, 0x17171a, 0x1c1c20, 0x232328).inks(0xe9e7df, 0xff6b5e)
        } else {
            d.surfaces(0xc9c6bf, 0xcfccc5, 0xfbfaf6, 0xfbfaf6, 0xffffff).inks(0x1d1d22, 0xc22a22)
        })
        .borders(if dark { 0x8a8880 } else { 0x55555c }, if dark { 0x3a3a40 } else { 0xb9b7b0 })
        .shadow(0x1a1a1a)
        // Everything is printed on the one sheet: nothing stands off it.
        .build_of(SurfaceStyle::PrintOutline, 1.0, RADII_SQUARE, false)
        .voice(MONO.display(Family::Mono, 500.0, 1.6).display_upper().display_scale(1.12).label_upper())
        .idiom(
            Idiom::new().nav(NavMark::Text).leaders()
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Leaders, LabelInk::Ink)
                .badge(BadgeStyle::Bracket)
                .divider(Divider::Dotted)
                .marker(Marker::Glyph("*"))
                .header(HeaderStyle::Masthead),
        )
        .panel(Texture::Grain, 0.06)
        .field(Texture::Dither, 0.10)
        .tight()
        .open_forms()
        .feel(MotionProfile::Instant, ShellStyle::FloatingPanel, Density::Compact),

        // Müller-Brockmann: a flat white field, one grotesque in two weights, shared axes, and
        // red used once.
        DirectionTheme::SwissTypographic => (if dark {
            d.surfaces(0x0a0a0a, 0x0d0d0d, 0x111111, 0x191919, 0x222222).inks(0xf5f5f2, 0xff3b30)
        } else {
            d.surfaces(0xe7e7e4, 0xf2f2f0, 0xffffff, 0xf6f6f4, 0xffffff).inks(0x0a0a0a, 0xe30613)
        })
        .borders(if dark { 0xf5f5f2 } else { 0x0a0a0a }, if dark { 0x2c2c2c } else { 0xd9d9d6 })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 750.0, -0.5)
                .display_scale(1.16)
                .body(Family::Sans, 430.0, 660.0)
                .label(Family::Sans, 660.0, 0.0),
        )
        .idiom(
            Idiom::new().quiet_marks().nav(NavMark::Text)
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Plain)
                .marker(Marker::Square)
                .header(HeaderStyle::Overline),
        )
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Standard),

        // Vignelli's sign bands: black bands with white lettering, and colour reserved for
        // identifying a line.
        DirectionTheme::TransitSignage => (if dark {
            d.surfaces(0x000000, 0x0a0a0a, 0x121212, 0x1c1c1c, 0x262626)
                .inks(0xffffff, 0xfccc0a)
                .select(0xffffff)
                .header(0xfccc0a)
                .status(StatusPalette {
                    success: role(0x6fdc9a, 0x00a651),
                    warning: role(0xffd95a, 0xfccc0a),
                    danger: role(0xff8d87, 0xee352e),
                    info: role(0x8db4ff, 0x2f6fe0),
                })
        } else {
            d.surfaces(0xd9d9d7, 0xe4e4e2, 0xf7f7f5, 0xffffff, 0xffffff)
                .inks(0x111111, 0x0039a6)
                .select(0x111111)
                .header(0x111111)
                .status(StatusPalette {
                    success: role(0x00642a, 0x00933c),
                    warning: role(0x7a5a00, 0xd9a800),
                    danger: role(0xa81c17, 0xee352e),
                    info: role(0x0039a6, 0x0039a6),
                })
        })
        .borders(if dark { 0xffffff } else { 0x111111 }, if dark { 0x333333 } else { 0xcfcfcc })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 720.0, -0.35)
                .display_scale(1.08)
                .body(Family::Sans, 500.0, 700.0)
                .label(Family::Sans, 700.0, 0.0),
        )
        .idiom(
            Idiom::new().band_titles().quiet_marks().nav(NavMark::Bullet)
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .header(HeaderStyle::Band),
        )
        .open_forms()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Standard),

        // Tiles: a pale ground, white tiles on generous corners, each a self-contained idea.
        DirectionTheme::BentoGrid => (if dark {
            d.surfaces(0x000000, 0x0e0e10, 0x0a0a0c, 0x1c1c1f, 0x2a2a2e).inks(0xf5f5f7, 0x2997ff)
        } else {
            d.surfaces(0xe5e5ea, 0xfbfbfd, 0xf2f2f5, 0xffffff, 0xffffff).inks(0x1d1d1f, 0x0066cc)
        })
        .build_of(SurfaceStyle::StudioLit, 0.5, Radii { xs: 5.0, sm: 8.0, md: 11.0, lg: 16.0, xl: 20.0 }, true)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 650.0, -0.4)
                .display_scale(1.1)
                .body(Family::Sans, 430.0, 590.0)
                .label(Family::Sans, 590.0, -0.05),
        )
        .idiom(Idiom::new().block(crate::theme::Block::Tile).divider(Divider::None))
        .tiled()
        .feel(MotionProfile::Studio, ShellStyle::FloatingSidebar, Density::Roomy),

        _ => d,
    };
    draft.build()
}
