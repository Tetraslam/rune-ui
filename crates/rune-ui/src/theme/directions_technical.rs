//! Technical, modernist and systems directions: instruments, documents, drawings and signs.

use rune::tok::Family;

use crate::color::{Role, StatusPalette, srgb};
use crate::fonts::CONDENSED;
use crate::material::Texture;
use crate::settings::ShellStyle;
use crate::theme::directions::DirectionTheme;
use crate::theme::spec::{
    BadgeStyle, ChartStyle, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Marker, MotionProfile, NavMark, RADII_CRISP, RADII_SQUARE,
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
            d.surfaces(0x101315, 0x141819, 0x181c1e, 0x1d2224, 0x212729)
                .inks(0xe7e9e8, 0x48d597)
                .primary(0x48d597)
                .status(StatusPalette {
                    success: role(0xbadc75, 0xbadc75),
                    info: role(0x76caff, 0x58baff),
                    ..StatusPalette::for_appearance(true)
                })
                .borders(0x42494c, 0x2c3235)
        } else {
            d.surfaces(0xe3e6e4, 0xe9ebea, 0xf4f5f4, 0xfcfdfc, 0xffffff)
                .inks(0x0b1416, 0x0b7a50)
                .primary(0x0b1416)
                .status(StatusPalette {
                    success: role(0x486811, 0x567918),
                    info: role(0x145c9a, 0x126eb2),
                    ..StatusPalette::for_appearance(false)
                })
                .borders(0xb3bcb8, 0xd5dad7)
        })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_CRISP, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 480.0, -0.3)
                .display_scale(1.08)
                .body(Family::Sans, 420.0, 540.0)
                .label(Family::Mono, 600.0, 0.85)
                .label_upper()
                .label_scale(0.88)
                .meta(Family::Mono)
                .scale(0.98),
        )
        .idiom(
            Idiom::new().chart(ChartStyle::Cells)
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
                .quiet_inks(0x50504c, 0x5d5d59)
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
        // A selection sits one step above the chassis. Only the action key reverses.
        .select(if dark { 0x373734 } else { 0xdeddd7 })
        .idiom(Idiom::new().badge(BadgeStyle::Dot).selection(Selection::Bar))
        .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Standard),

        // Pierre: the page is a plain-text document. Markdown is the chrome; links are blue.
        DirectionTheme::RawText => (if dark {
            d.surfaces(0x0b0b0b, 0x0d0d0d, 0x0d0d0d, 0x121212, 0x171717)
                .inks(0xe6e6e6, 0x8ab4ff)
                .status(StatusPalette {
                    success: role(0xb5dba0, 0x98c379),
                    warning: role(0xefd29b, 0xe5c07b),
                    danger: role(0xf0a1a8, 0xe06c75),
                    info: role(0x9ccbf5, 0x61afef),
                })
        } else {
            d.surfaces(0xf6f6f6, 0xfbfbfb, 0xffffff, 0xffffff, 0xffffff)
                .inks(0x111111, 0x0a3dd6)
                .status(StatusPalette {
                    success: role(0x2f6b1f, 0x50a14f),
                    warning: role(0x7a5200, 0xc18401),
                    danger: role(0x9c2f2a, 0xe45649),
                    info: role(0x1f5fae, 0x4078f2),
                })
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

        // A drawing sheet: white line on Prussian blue (blue line on white by day), a drafting
        // grid outside the sheet, field names in ruled cells, the title in a title block.
        DirectionTheme::Blueprint => (if dark {
            d.surfaces(0x0a2a54, 0x0b2f5c, 0x0e3a70, 0x114480, 0x154c8c)
                .inks(0xeef5ff, 0x9fdcff)
                .borders(0x9cc4ee, 0x4f7fb8)
                .print_ink(0x9cc4ee)
        } else {
            d.surfaces(0xdfe9f3, 0xe6eef6, 0xf4f8fc, 0xfbfdff, 0xffffff)
                .inks(0x0d3a73, 0x0a4fa8)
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
        .atmosphere(crate::theme::Atmosphere::Cyanotype)
        .feel(MotionProfile::Instant, ShellStyle::FloatingPanel, Density::Compact),

        // NERV: a restrained operational screen so that a warning can take it over. Warm white
        // for reading, signal orange for structure, alarm red for intervention.
        DirectionTheme::EvangelionNerv => (if dark {
            d.surfaces(0x000000, 0, 0, 0, 0)
                .inks(0xf6e3cc, 0xff8a1f)
                .quiet_inks(0xcb935a, 0xb77d47)
                .select(0x1f0e03)
                .print_ink(0x281204)
                .ground(Texture::Scanline, 0.04)
                .panel(Texture::Scanline, 0.04)
                .borders(0xc8701f, 0x4a2306)
                .status(StatusPalette {
                    success: role(0x4dffbe, 0x4dffbe),
                    warning: role(0xff8a1f, 0xff8a1f),
                    danger: role(0xff2a1a, 0xff2a1a),
                    info: role(0xffb27a, 0xff8a1f),
                })
        } else {
            d.surfaces(0xdde4e4, 0xe5ebea, 0xedf2f1, 0xfafcfc, 0xffffff)
                .inks(0x0e0f10, 0xd84600)
                .select(0xd6e0df)
                .borders(0x1a1c1e, 0xc7cac6)
                .status(StatusPalette {
                    success: role(0x007a52, 0x007a52),
                    warning: role(0xd84600, 0xd84600),
                    danger: role(0xcf1610, 0xcf1610),
                    info: role(0x0e4f78, 0x0e4f78),
                })
        })
        .primary(if dark { 0xff8a1f } else { 0xc83e00 })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(CONDENSED, 800.0, -0.35)
                .display_scale(1.08)
                .body(Family::Sans, 440.0, 620.0)
                .label(CONDENSED, 800.0, -0.12)
                .label_upper()
                .label_scale(1.16)
                .meta(Family::Mono)
                .scale(0.98),
        )
        .idiom(
            Idiom::new().chart(ChartStyle::Reticle)
                .selection(Selection::Brackets)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Tag, LabelInk::Accent)
                .badge(BadgeStyle::Solid)
                .marker(Marker::Bar)
                .header(HeaderStyle::Plain),
        )
        .accent_selection()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Compact),

        // A till roll lying on the counter: one narrow mono measure, perforated rules, inverse print.
        DirectionTheme::ReceiptThermal => (if dark {
            d.surfaces(0x141413, 0x1d1d1b, 0x1d1d1b, 0x242421, 0x292925).inks(0xeae6da, 0xd49a45)
        } else {
            d.surfaces(0xefece3, 0xefece3, 0xf8f6f0, 0xf8f6f0, 0xefece3).inks(0x161614, 0x763919)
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
                // Keep a single printed frame. Written radio prefixes crowd short bank keys.
                .badge(BadgeStyle::Outline)
                .divider(Divider::Dashed)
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
        .borders(if dark { 0x8a8a86 } else { 0x000000 }, if dark { 0x2c2c2c } else { 0xd9d9d6 })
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
            d.surfaces(0x111316, 0x111316, 0x1a1d22, 0x20242a, 0x24282f)
                .inks(0xf4f4f0, 0xf2b705)
                .select(0xffffff)
                .header(0xf2b705)
                .status(StatusPalette {
                    success: role(0x6fdc9a, 0x00a651),
                    warning: role(0xffd95a, 0xfccc0a),
                    danger: role(0xff8d87, 0xee352e),
                    info: role(0x8db4ff, 0x2f6fe0),
                })
        } else {
            d.surfaces(0xeeeeea, 0xeeeeea, 0xf7f7f5, 0xffffff, 0xffffff)
                .inks(0x111111, 0x0039a6)
                .select(0x0039a6)
                .header(0x111111)
                .status(StatusPalette {
                    success: role(0x00642a, 0x00933c),
                    warning: role(0x7a5a00, 0xd9a800),
                    danger: role(0xa81c17, 0xee352e),
                    info: role(0x0039a6, 0x0039a6),
                })
        })
        .borders(if dark { 0xffffff } else { 0x111111 }, if dark { 0x45494e } else { 0xbdbebc })
        .build_of(SurfaceStyle::TechnicalHairline, 2.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 720.0, -0.35)
                .display_scale(1.08)
                .body(Family::Sans, 500.0, 700.0)
                .label(Family::Sans, 700.0, 0.0)
                .reading(Family::Sans, 14.0, 23.0),
        )
        .idiom(
            Idiom::new().band_titles()
                .quiet_marks().nav(NavMark::Bullet)
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Band, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .header(HeaderStyle::Overline),
        )
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Standard),

        _ => d,
    };
    let mut spec = draft.build();
    if theme == DirectionTheme::EvangelionNerv && !dark {
        spec.primary_ink = rune::Color::WHITE;
    }
    if theme == DirectionTheme::TransitSignage && !dark {
        spec.select_ink = spec.bg_card;
    }
    if matches!(theme, DirectionTheme::SwissTypographic | DirectionTheme::BraunFunctionalism) {
        spec.status.info.signal = srgb(if dark { 0x80b6ff } else { 0x2856a1 });
    }
    if theme == DirectionTheme::SwissTypographic {
        spec.focus = spec.ink;
        if dark {
            spec.accent_ink = spec.accent;
        }
    }
    spec
}
