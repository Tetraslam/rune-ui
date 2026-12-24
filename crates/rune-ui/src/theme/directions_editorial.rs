//! Editorial and print directions: paper, ink, and the page as an object.

use rune::tok::Family;

use crate::fonts::{DIDONE, ET_BOOK, GARAMOND, MINCHO, SCRIPT, SERIF, SYNE_FAMILY};
use crate::material::Texture;
use crate::settings::ShellStyle;
use crate::theme::directions::DirectionTheme;
use crate::theme::spec::{
    BadgeStyle, ChartStyle, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Lead, Marker, NavMark, MotionProfile, RADII_CRISP,
    RADII_SQUARE, Selection, SurfaceStyle, TabStyle, ThemeDraft, ThemeSpec, TypeVoice,
};
use crate::theme::{Density, Radii};

pub(super) fn build(theme: DirectionTheme, dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    let draft = match theme {
        // Warm stepped paper, states as ink overlays, one accent that means "yours", and an
        // ordered-dither field on whatever takes input. The accent is viridian, not ember.
        DirectionTheme::WarmPaper => (if dark {
            d.surfaces(0x151310, 0x181613, 0x1d1a17, 0x24211d, 0x2c2824).inks(0xece5d8, 0x63cbb3)
        } else {
            d.surfaces(0xe9e4d9, 0xece8de, 0xf5f1e8, 0xfbf8f1, 0xfffdf8).inks(0x1f1b16, 0x0f6b5c)
        })
        .shadow(0x1a140c)
        .build_of(SurfaceStyle::StudioLit, 0.5, Radii { xs: 2.0, sm: 5.0, md: 7.0, lg: 10.0, xl: 13.0 }, true)
        .voice(
            TypeVoice::new()
                .display(SERIF, 600.0, -0.18)
                .label(SERIF, 400.0, 0.0)
                .label_scale(1.1)
                .reading(SERIF, 15.5, 24.0),
        )
        .idiom(Idiom::new())
        .ground(Texture::Grain, if dark { 0.10 } else { 0.07 })
        .field(Texture::Dither, if dark { 0.10 } else { 0.07 })
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard),

        // A serif site with a sense of place: a sunlit terrace by day, lantern light by night.
        DirectionTheme::IllustratedSerif => (if dark {
            d.surfaces(0x11141e, 0x141824, 0x181c29, 0x1f2433, 0x272d3f)
                .inks(0xe9e4d6, 0xf0b563)
                .backdrop(0x0b0e1a, 0x1a1c2b)
                .glow(0xf0b563)
        } else {
            d.surfaces(0xe6dfce, 0xe9e3d3, 0xf7f1e4, 0xfcf8ee, 0xfffcf4)
                .inks(0x2a2118, 0xb4532a)
                .backdrop(0xd7e2e2, 0xeadfc8)
                .glow(0xffe9b5)
        })
        // A book, not an app: its controls are printed, its page one sheet under the sky.
        .build_of(SurfaceStyle::PrintOutline, 1.0, RADII_CRISP, false)
        .voice(
            TypeVoice::new()
                .display(SERIF, 600.0, -0.2)
                .display_scale(1.1)
                .body(SERIF, 400.0, 620.0)
                .body_tracking(0.0)
                .label(SERIF, 400.0, 0.0)
                .label_scale(1.1)
                .meta(SERIF)
                .meta_scale(1.08)
                .reading(SERIF, 16.0, 26.0)
                .scale(1.04),
        )
        .idiom(
            Idiom::new().lead(Lead::Initial).nav(NavMark::Text)
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .badge(BadgeStyle::Plain)
                .marker(Marker::Diamond),
        )
        .accent_selection()
        .panel(Texture::Grain, 0.05)
        .reading_sheet()
        .open_forms()
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingSidebar, Density::Roomy),

        // Palladium: a monumental didone over a great deal of unprinted page. No ornament.
        DirectionTheme::EditorialGrandeur => (if dark {
            d.surfaces(0x0a0a0b, 0x0d0d0f, 0x111113, 0x18181b, 0x202024).inks(0xeceae4, 0xd3b277)
        } else {
            d.surfaces(0xeceae3, 0xf1efe9, 0xf8f6f1, 0xfdfcf9, 0xffffff).inks(0x121212, 0x6e1423)
        })
        .borders(if dark { 0x3a3a3e } else { 0x1c1c1c }, if dark { 0x26262a } else { 0xd9d6cd })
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
                .reading(SERIF, 16.5, 27.0)
                .scale(1.04),
        )
        .idiom(
            Idiom::new().lead(Lead::Initial).nav(NavMark::Text)
                .selection(Selection::Rules)
                .tab(TabStyle::Plain)
                .label(LabelStyle::Rule, LabelInk::Muted)
                .badge(BadgeStyle::Plain)
                .header(HeaderStyle::Masthead),
        )
        .open_forms()
        .feel(MotionProfile::Studio, ShellStyle::FlushHairline, Density::Roomy),

        // A magazine: a hard grid, heavy serif headlines, condensed kickers in one section colour.
        DirectionTheme::EditorialMagazine => (if dark {
            d.surfaces(0x0a0a0a, 0x0e0e0e, 0x131313, 0x1b1b1b, 0x242424).inks(0xf4f2ec, 0xff5a3c)
        } else {
            d.surfaces(0xe6e4de, 0xf3f2ee, 0xffffff, 0xf8f7f4, 0xffffff).inks(0x0c0c0c, 0xe2341d)
        })
        .borders(if dark { 0xf4f2ec } else { 0x0c0c0c }, if dark { 0x2e2e2e } else { 0xd8d6cf })
        .build_of(SurfaceStyle::TechnicalHairline, 1.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(DIDONE, 800.0, -0.3)
                .display_scale(1.25)
                .body(Family::Sans, 440.0, 640.0)
                .label(crate::fonts::CONDENSED, 700.0, 0.9)
                .label_upper()
                .label_scale(1.12)
                .reading(SERIF, 16.0, 25.0),
        )
        .idiom(
            Idiom::new().quiet_marks().lead(Lead::Initial).nav(NavMark::Text)
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Overline, LabelInk::Accent)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .marker(Marker::Square)
                .header(HeaderStyle::Overline),
        )
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Standard),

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
                .label_italic()
                .label_scale(1.22)
                .meta(ET_BOOK)
                .meta_scale(1.2)
                .reading(ET_BOOK, 17.0, 25.0)
                .scale(1.12),
        )
        .idiom(
            Idiom::new().chart(ChartStyle::RangeFrame).nav(NavMark::Text)
                .selection(Selection::Rules)
                .tab(TabStyle::Plain)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Plain),
        )
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Compact),

        // A museum record: laid paper, a serif object title, catalogue facts in ruled field labels.
        DirectionTheme::MuseumArchive => (if dark {
            d.surfaces(0x121618, 0x151a1c, 0x1a1f21, 0x21272a, 0x293033).inks(0xe6e2d6, 0x9fbf8f)
        } else {
            d.surfaces(0xe1dccd, 0xe6e1d3, 0xf2eee3, 0xf9f6ee, 0xfdfbf5).inks(0x23221d, 0x3f5a3a)
        })
        .border_strong(if dark { 0x5c6659 } else { 0x8b8672 })
        .build_of(SurfaceStyle::TechnicalHairline, 0.75, RADII_CRISP, false)
        .voice(
            TypeVoice::new()
                .display(GARAMOND, 500.0, 0.0)
                .display_scale(1.28)
                .body(GARAMOND, 400.0, 650.0)
                .body_tracking(0.0)
                .label(Family::Mono, 500.0, 0.7)
                .label_upper()
                .label_scale(0.84)
                .meta(GARAMOND)
                .meta_scale(1.2)
                .reading(GARAMOND, 17.5, 26.0)
                .scale(1.14),
        )
        .idiom(
            Idiom::new().quiet_marks().nav(NavMark::Text).catalogue()
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .label(LabelStyle::Plain, LabelInk::Muted)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Ring),
        )
        .accent_selection()
        .ground(Texture::Linen, if dark { 0.10 } else { 0.07 })
        .panel(Texture::Laid, if dark { 0.05 } else { 0.045 })
        .open_forms()
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard),

        // Vellum, iron-gall ink, rubrication for what begins something, gold leaf for the frame.
        DirectionTheme::IlluminatedManuscript => (if dark {
            d.surfaces(0x130f0a, 0x17120c, 0x1c1610, 0x241c14, 0x2d2419)
                .inks(0xeadcbd, 0xe0584a)
                .border_strong(0xa8853a)
        } else {
            d.surfaces(0xe2d4b3, 0xe7dabb, 0xf3e9cf, 0xf8f0da, 0xfcf6e4)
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
        .ground(Texture::Fiber, if dark { 0.12 } else { 0.09 })
        .panel(Texture::Grain, 0.06)
        .open_forms()
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingPanel, Density::Roomy),

        // A woodblock print: flat pigment planes, a sumi key line, a bokashi across the sky, and
        // the title in a rectangular cartouche. Night is Hiroshige's: greys, never black.
        DirectionTheme::UkiyoeWoodblock => (if dark {
            d.surfaces(0x1c232e, 0x202834, 0x252d3a, 0x2c3543, 0x343e4e)
                .inks(0xe9e3d2, 0x8fb8d8)
                .border_strong(0x0d1118)
                .backdrop(0x0f131a, 0x232c39)
                .header(0xc04a3a)
                .primary(0xc04a3a)
        } else {
            d.surfaces(0xece2ca, 0xefe6d0, 0xf5eedc, 0xf9f4e6, 0xfdf9ee)
                .inks(0x1b1a1c, 0x1f4e79)
                .border_strong(0x1b1a1c)
                .backdrop(0x9db7c9, 0xefe6d0)
                .header(0xb23a2b)
                .primary(0x1f4e79)
        })
        .shadow(0x1b1a1c)
        .build_of(SurfaceStyle::PrintOutline, 1.5, Radii { xs: 0.0, sm: 1.0, md: 1.0, lg: 2.0, xl: 2.0 }, false)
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
            d.surfaces(0x100e16, 0x14121b, 0x18161f, 0x201d29, 0x292534)
                .inks(0xf2ede1, 0xff5fb8)
                .border_strong(0xf2ede1)
                .print_ink(0x5aa9ff)
                .shadow(0x3f7fe0)
        } else {
            d.surfaces(0xe6dfce, 0xeae4d5, 0xf2ede1, 0xf8f4ea, 0xfdfaf2)
                .inks(0x14227a, 0xf0308f)
                .border_strong(0x14227a)
                .print_ink(0x0078bf)
                .shadow(0xff48b0)
        })
        .build_of(SurfaceStyle::PrintOutline, 1.5, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                .display(SYNE_FAMILY, 800.0, -0.3)
                .display_scale(1.1)
                .body(Family::Mono, 400.0, 500.0)
                .body_tracking(0.0)
                .label(SYNE_FAMILY, 700.0, 0.6)
                .label_upper()
                .meta(Family::Mono)
                .reading(Family::Mono, 13.0, 21.0)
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
        .ground(Texture::Stipple, if dark { 0.22 } else { 0.16 })
        .panel(Texture::Grain, 0.08)
        .field(Texture::Halftone, 0.16)
        .sidebar_fade(0.6)
        .open_forms()
        .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Standard),

        // An album page: a quiet kraft backing, white clippings lying on it, captions in a quick
        // hand, one decisive orange.
        DirectionTheme::Scrapbook => (if dark {
            d.surfaces(0x14110d, 0x17140f, 0x1d1a15, 0x27231c, 0x312c24).inks(0xefe8d8, 0xff7a3d)
        } else {
            d.surfaces(0xd6c9b0, 0xdbcfb8, 0xf4eee0, 0xfdfaf2, 0xffffff).inks(0x2a2520, 0xe5531a)
        })
        .shadow(0x2a1c0c)
        .build_of(SurfaceStyle::StudioLit, 0.5, Radii { xs: 0.0, sm: 1.0, md: 2.0, lg: 2.0, xl: 3.0 }, false)
        .voice(
            TypeVoice::new()
                .display(SERIF, 700.0, -0.2)
                .display_scale(1.08)
                .label(SCRIPT, 600.0, 0.0)
                .label_scale(1.5)
                .reading(SERIF, 15.5, 25.0),
        )
        .idiom(
            Idiom::new().block(crate::theme::Block::Clipping)
                .selection(Selection::Marker)
                .tab(TabStyle::Folder)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Stamp)
                .divider(Divider::Dashed),
        )
        .ground(Texture::Linen, if dark { 0.16 } else { 0.12 })
        .panel(Texture::Grain, 0.06)
        .sidebar_fade(0.7)
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Roomy),

        // A whiteboard by day, a chalkboard by night: a marker hand, hachure where you write,
        // and chrome that keeps its geometry.
        DirectionTheme::HandDrawnSketch => (if dark {
            d.surfaces(0x18201c, 0x18201c, 0x1c2520, 0x1c2520, 0x222c27).inks(0xecece4, 0xffd43b)
        } else {
            d.surfaces(0xf4f3ee, 0xf4f3ee, 0xfdfdfb, 0xfdfdfb, 0xffffff).inks(0x1e1e1e, 0x1864ab)
        })
        .borders(if dark { 0xecece4 } else { 0x1e1e1e }, if dark { 0x8d968f } else { 0x8a8a86 })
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
        .field(Texture::Hatch, if dark { 0.10 } else { 0.08 })
        .sidebar_fade(1.0)
        .feel(MotionProfile::Lively, ShellStyle::FloatingPanel, Density::Standard),

        _ => d,
    };
    draft.build()
}
