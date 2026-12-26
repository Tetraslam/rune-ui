//! Editorial and print directions: paper, ink, and the page as an object.

use rune::tok::Family;

use crate::fonts::{DIDONE, ET_BOOK, GARAMOND, MINCHO, SERIF, SYNE_FAMILY};
use crate::material::Texture;
use crate::settings::ShellStyle;
use crate::theme::directions::DirectionTheme;
use crate::theme::spec::{
    BadgeStyle, ChartStyle, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Lead, Marker, MotionProfile, NavMark, RADII_CRISP, RADII_SQUARE,
    Selection, SurfaceStyle, TabStyle, ThemeDraft, ThemeSpec, TypeVoice,
};
use crate::theme::{Density, Radii};

pub(super) fn build(theme: DirectionTheme, dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    let draft = match theme {
        // Warm stepped paper, states as ink overlays, one accent that means "yours", and quiet unprinted fields.
        DirectionTheme::WarmPaper => (if dark {
            d.surfaces(0x140f0d, 0x1c1612, 0x241e19, 0x2d251f, 0x362d26).inks(0xece5d8, 0xd8a15d)
        } else {
            d.surfaces(0xede9e1, 0xf2efe8, 0xfcfaf5, 0xfffdf9, 0xfffffc).inks(0x1f1b16, 0x0f6b5c)
        })
        .shadow(0x1a140c)
        .select(if dark { 0x393028 } else { 0xdce5da })
        .build_of(SurfaceStyle::StudioLit, 0.5, Radii { xs: 2.0, sm: 5.0, md: 7.0, lg: 10.0, xl: 13.0 }, true)
        .voice(
            TypeVoice::new()
                .display(SERIF, 600.0, -0.18)
                .label(SERIF, 400.0, 0.0)
                .label_scale(1.1)
                .reading(SERIF, 15.5, 24.0),
        )
        .idiom(Idiom::new().selection(Selection::Bar))
        .ground(Texture::Grain, if dark { 0.035 } else { 0.03 })
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard),

        // Palladium: a monumental didone over a great deal of unprinted page. No ornament.
        DirectionTheme::EditorialGrandeur => (if dark {
            d.surfaces(0x121011, 0x1b1819, 0x1b1819, 0x211d1f, 0x292426).inks(0xf2ece1, 0xd45c6c)
        } else {
            d.surfaces(0xeee8dc, 0xeee8dc, 0xf7f3eb, 0xfbf8f1, 0xf7f3eb).inks(0x21191a, 0x7a1f2b)
        })
        .borders(if dark { 0xaa9994 } else { 0x55443f }, if dark { 0x56494a } else { 0xc8bbae })
        .build_of(SurfaceStyle::TechnicalHairline, 0.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(DIDONE, 500.0, -0.1)
                .display_scale(1.3)
                .body(SERIF, 400.0, 620.0)
                .body_tracking(0.0)
                .label(Family::Sans, 560.0, 1.1)
                .label_upper()
                .label_scale(0.86)
                .meta(SERIF)
                .meta_scale(1.08)
                .reading(SERIF, 15.5, 25.0)
                .scale(1.04),
        )
        .idiom(
            Idiom::new().nav(NavMark::Text)
                .selection(Selection::Rules)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Rule, LabelInk::Accent)
                .badge(BadgeStyle::Plain)
                .divider(Divider::Double)
                .header(HeaderStyle::Masthead),
        )
        .accent_selection()
        .open_forms()
        .feel(MotionProfile::Studio, ShellStyle::FlushHairline, Density::Roomy),

        // Tufte: ET Book on its own near-white, rules instead of boxes, nothing that is not data.
        DirectionTheme::TufteDataInk => (if dark {
            d.surfaces(0x121211, 0x141413, 0x151514, 0x1a1a18, 0x20201e).inks(0xddddd0, 0xe0795e)
        } else {
            d.surfaces(0xf5f5ea, 0xfafaf0, 0xfffff8, 0xfffff8, 0xfffffb).inks(0x111111, 0xa00000)
        })
        .borders(if dark { 0x55554c } else { 0x77776c }, if dark { 0x2c2c28 } else { 0xdcdccc })
        .build_of(SurfaceStyle::TechnicalHairline, 0.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(ET_BOOK, 400.0, 0.0)
                .display_italic()
                .display_scale(1.3)
                .body(ET_BOOK, 400.0, 700.0)
                .body_tracking(0.0)
                .label(ET_BOOK, 400.0, 0.0)
                .label_scale(1.22)
                .meta(ET_BOOK)
                .meta_scale(1.06)
                .reading(ET_BOOK, 17.0, 25.0)
                .scale(1.12),
        )
        .idiom(
            Idiom::new().chart(ChartStyle::RangeFrame).nav(NavMark::Text)
                .selection(Selection::Rules)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Plain),
        )
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Compact),

        // A museum record: laid paper, a serif object title, catalogue facts in ruled field labels.
        DirectionTheme::MuseumArchive => (if dark {
            d.surfaces(0x13171d, 0x171c23, 0x1b2129, 0x202731, 0x272f3a)
                .inks(0xe7ebef, 0x7fa7d4)
                .quiet_inks(0xbac4cf, 0x9daaba)
                .border_strong(0x5e6a78)
                .select(0x233449)
        } else {
            d.surfaces(0xe7eaee, 0xeaeef3, 0xf2f4f7, 0xf9fbfc, 0xffffff)
                .inks(0x171716, 0x25466b)
                .border_strong(0x898c8f)
        })
        .build_of(SurfaceStyle::TechnicalHairline, 0.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(SERIF, 500.0, 0.0)
                .display_scale(1.28)
                .body(SERIF, 400.0, 650.0)
                .body_tracking(0.0)
                .label(Family::Mono, 500.0, 0.7)
                .label_upper()
                .label_scale(0.84)
                .meta(Family::Mono)
                .meta_scale(0.94)
                .reading(SERIF, 17.5, 26.0)
                .scale(1.02),
        )
        .idiom(
            Idiom::new().quiet_marks().nav(NavMark::Text).catalogue()
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Rule, LabelInk::Accent)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Ring),
        )
        .accent_selection()
        .reading_sheet()
        .ground(Texture::Linen, if dark { 0.10 } else { 0.07 })
        .panel(Texture::Laid, if dark { 0.05 } else { 0.045 })
        .open_forms()
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard),

        // Vellum, iron-gall ink, rubrication for what begins something, gold leaf for the frame.
        DirectionTheme::IlluminatedManuscript => (if dark {
            d.surfaces(0x14100b, 0x17120c, 0x1e1811, 0x241c14, 0x2d2419)
                .inks(0xefe2c6, 0xef725a)
                .border_strong(0xa8853a)
        } else {
            d.surfaces(0xe6d5af, 0xe7dabb, 0xf6ecd4, 0xf8f0da, 0xfcf6e4)
                .inks(0x2b1d12, 0xa3201d)
                .border_strong(0x9a7b2c)
        })
        .primary(if dark { 0xe0584a } else { 0xa3201d })
        .shadow(0x2b1d12)
        .build_of(SurfaceStyle::PrintOutline, 1.0, RADII_CRISP, false)
        .voice(
            TypeVoice::new()
                .display(GARAMOND, 600.0, 0.0)
                .display_scale(1.34)
                .body(GARAMOND, 400.0, 680.0)
                .body_tracking(0.0)
                .label(GARAMOND, 600.0, 1.3)
                .label_upper()
                .meta(GARAMOND)
                .meta_scale(1.2)
                .reading(GARAMOND, 18.0, 27.0)
                .scale(1.16),
        )
        .idiom(
            Idiom::new().lead(Lead::Illuminated).nav(NavMark::Text)
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Rubric, LabelInk::Accent)
                .badge(BadgeStyle::Plain)
                .divider(Divider::Double)
                .marker(Marker::Diamond)
                .header(HeaderStyle::Masthead),
        )
        .accent_selection()
        .atmosphere(crate::theme::Atmosphere::VellumGold)
        .panel(Texture::Grain, 0.06)
        .open_forms()
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingPanel, Density::Roomy),

        // A woodblock print: flat pigment planes, a sumi key line, a bokashi across the sky, and
        // the title in a rectangular cartouche. Night is Hiroshige's: greys, never black.
        DirectionTheme::UkiyoeWoodblock => (if dark {
            d.surfaces(0x0f1621, 0x151e2c, 0x192434, 0x202d40, 0x28374d)
                .inks(0xf3ede0, 0xd9a44a)
                .border_strong(0x6d839b)
                .backdrop(0x060a12, 0x183556)
                .header(0xe04f3a)
                .primary(0xe04f3a)
        } else {
            d.surfaces(0xece2ca, 0xefe6d0, 0xf5eedc, 0xf9f4e6, 0xfdf9ee)
                .inks(0x1b1a1c, 0x1f4e79)
                .quiet_inks(0x343333, 0x403e3a)
                .border_strong(0x1b1a1c)
                .backdrop(0xbad0db, 0xefe6d0)
                .header(0xb23a2b)
                .primary(0xb23a2b)
        })
        .lift(0.0)
        .select(if dark { 0x403832 } else { 0xd4dfe2 })
        .atmosphere(crate::theme::Atmosphere::Bokashi)
        .build_of(
            SurfaceStyle::PrintOutline,
            1.5,
            Radii {
                xs: 0.0,
                sm: 1.0,
                md: 1.0,
                lg: 2.0,
                xl: 2.0,
            },
            false,
        )
        .voice(
            TypeVoice::new()
                .display(MINCHO, 800.0, 0.0)
                .display_scale(1.12)
                .label(MINCHO, 500.0, 0.2)
                .label_scale(1.06)
                .reading(SERIF, 15.5, 25.0),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Outline)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .marker(Marker::Square)
                .header(HeaderStyle::Cartouche),
        )
        .accent_selection()
        .ground(Texture::Woodgrain, if dark { 0.10 } else { 0.07 })
        .panel(Texture::Fiber, if dark { 0.035 } else { 0.05 })
        .sidebar_fade(0.8)
        .open_forms()
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard),

        // Two spot inks on uncoated stock: medium blue and fluorescent pink, the second printed a
        // point out of register under everything raised. Typed body, loud display.
        DirectionTheme::RisographZine => (if dark {
            d.surfaces(0x131118, 0x14121b, 0x18161f, 0x201d29, 0x292534)
                .inks(0xf2ede1, 0xff85bd)
                .border_strong(0xf2ede1)
                .print_ink(0x36d6e7)
                .shadow(0x36d6e7)
        } else {
            d.surfaces(0xf4efe2, 0xeae4d5, 0xf4efe2, 0xf8f4ea, 0xfdfaf2)
                .inks(0x14227a, 0xe446a2)
                .border_strong(0x14227a)
                .print_ink(0x0078bf)
                .shadow(0xe446a2)
        })
        .build_of(SurfaceStyle::PrintOutline, 1.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(SYNE_FAMILY, 740.0, -0.3)
                .display_scale(1.1)
                .body(Family::Mono, 400.0, 500.0)
                .body_tracking(0.0)
                .label(SYNE_FAMILY, 700.0, 0.6)
                .label_upper()
                .meta(Family::Mono)
                .reading(Family::Mono, 12.0, 16.0)
                .scale(0.96),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Marker)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Plain, LabelInk::Accent)
                .badge(BadgeStyle::Stamp)
                .divider(Divider::Dashed)
                .marker(Marker::Square),
        )
        .atmosphere(crate::theme::Atmosphere::Risograph)
        .ground(Texture::Grain, 0.06)
        .panel(Texture::Grain, 0.08)
        .field(Texture::Overprint { dark }, 0.055)
        .sidebar_fade(0.6)
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Standard),

        // Archival paper and drafting slate. Keep the hatch quieter than the pen.
        DirectionTheme::HandDrawnSketch => (if dark {
            d.surfaces(0x111d22, 0x15252b, 0x1b2b31, 0x203239, 0x263a41)
                .inks(0xfaf5df, 0xffda72)
                .quiet_inks(0xd5ddda, 0xb4c1c1)
                .select(0x345662)
        } else {
            d.surfaces(0xf4ead4, 0xf8efd9, 0xfff8e8, 0xfffcf2, 0xfffdf7)
                .inks(0x262421, 0x124f89)
                .quiet_inks(0x524c42, 0x686154)
        })
        .borders(if dark { 0xecece4 } else { 0x1e1e1e }, if dark { 0x819993 } else { 0x958875 })
        .shadow(if dark { 0x0c100e } else { 0x1e1e1e })
        .build_of(SurfaceStyle::PrintOutline, 1.5, RADII_SQUARE, false)
        .lift(0.0)
        .sketched()
        // The hand is in the lines, not the letters: plain grotesque type, as a diagram is
        // labelled. A handwriting face here would be the comic costume the direction avoids.
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 680.0, -0.3)
                .display_scale(1.06)
                .body(Family::Sans, 450.0, 620.0)
                .label(Family::Sans, 620.0, 0.1)
                .meta(Family::Mono)
                .reading(Family::Sans, 14.5, 23.0),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Marker)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Ring),
        )
        .ground(Texture::Dots, if dark { 0.16 } else { 0.18 })
        .field(Texture::Hatch, if dark { 0.065 } else { 0.05 })
        .sidebar_fade(1.0)
        .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Standard),

        _ => d,
    };
    let mut spec = draft.build();
    if theme == DirectionTheme::EditorialGrandeur && dark {
        // A lighter printing of the ruby, without bleaching the kickers to salmon.
        spec.accent_ink = crate::color::srgb(0xfd8495);
    }
    spec
}
