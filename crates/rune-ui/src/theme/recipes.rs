//! What each direction decides. Everything it leaves alone derives in [`ThemeDraft::build`].

use rune::tok::Family;

use super::SpecimenPalette;
use crate::color::{Role, StatusPalette, srgb};
use crate::fonts::SERIF;
use crate::settings::ShellStyle;
use crate::theme::spec::{
    Atmosphere, BadgeStyle, ChartStyle, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Marker, MotionProfile, NavMark, RADII_CRISP,
    RADII_SQUARE, RADII_STUDIO, Selection, SurfaceStyle, TabStyle, ThemeDraft, ThemeSpec, TypeVoice,
};
use crate::theme::{Density, Radii};

/// `post`, token for token: one stock, one sheet, four inks. Its accents belong to accounts, so
/// the blue here is this kit's own.
pub(super) fn studio(dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    (if dark {
        d.surfaces(0x0e0d0c, 0x0e0d0c, 0x1a1917, 0x1a1917, 0x222120)
            .inks(0xeceae4, 0xa9c1ee)
            .quiet_inks(0xbdbab3, 0x8b8881)
            .ghost_ink(0x5f5c57)
            .borders(0x2d2c29, 0x292825)
            .shadow(0x000000)
    } else {
        d.surfaces(0xf5f5f3, 0xf5f5f3, 0xfefefc, 0xfefefc, 0xfefefc)
            .inks(0x17181c, 0x2b4c8c)
            .quiet_inks(0x464850, 0x7b7e87)
            .ghost_ink(0xa9acb3)
            .borders(0xe7e7e6, 0xededeb)
            .shadow(0x1b2030)
    })
    .build_of(SurfaceStyle::StudioLit, 0.5, Radii { xs: 3.0, sm: 5.0, md: 8.0, lg: 10.0, xl: 12.0 }, true)
    .voice(TypeVoice::new().display(Family::Sans, 600.0, -0.2).body(Family::Sans, 420.0, 560.0))
    .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Standard)
    .build()
}

/// The one direction with a serif: titles and prose in Source Serif 4, chrome in Inter, figures
/// and dates in CommitMono.
pub(super) fn editorial(dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    (if dark {
        d.surfaces(0x12100e, 0x12100e, 0x1a1714, 0x1a1714, 0x24221e)
            .inks(0xefeae0, 0xd87266)
            .quiet_inks(0x9e9589, 0x8c867b)
            .borders(0x544941, 0x322e2a)
    } else {
        d.surfaces(0xf4f0e6, 0xf4f0e6, 0xfcfbf7, 0xfcfbf7, 0xfcfbf7)
            .inks(0x1a1715, 0x7e222b)
            .quiet_inks(0x514b45, 0x6f6a63)
            .borders(0xb6aea2, 0xe3e2de)
    })
    .shadow(if dark { 0x000000 } else { 0x2a2118 })
    .select(if dark { 0x31221e } else { 0xf4eeeb })
    .primary(if dark { 0xd87266 } else { 0x7e222b })
    .build_of(SurfaceStyle::TechnicalHairline, 0.5, RADII_CRISP, false)
    .voice(
        TypeVoice::new()
            .display(SERIF, 560.0, -0.31)
            .display_scale(1.18)
            .body(Family::Sans, 420.0, 560.0)
            .label(Family::Sans, 560.0, 0.88)
            .label_upper()
            .meta(Family::Mono)
            .meta_scale(0.96)
            .reading(SERIF, 16.5, 26.0),
    )
    .idiom(
        Idiom::new()
            .nav(NavMark::Text)
            .selection(Selection::Bar)
            .tab(TabStyle::Underline)
            .badge(BadgeStyle::Plain)
            .chart(ChartStyle::RangeFrame),
    )
    .open_forms()
    .feel(MotionProfile::Studio, ShellStyle::FlushHairline, Density::Roomy)
    .build()
}

/// One specimen palette's own colours: five grounds, three inks, two rules.
struct Swatch {
    window: u32,
    sidebar: u32,
    panel: u32,
    card: u32,
    control: u32,
    ink: u32,
    muted: u32,
    accent: u32,
    strong: u32,
    quiet: u32,
}

const fn swatch(grounds: [u32; 5], [ink, muted, accent]: [u32; 3], [strong, quiet]: [u32; 2]) -> Swatch {
    let [window, sidebar, panel, card, control] = grounds;
    Swatch { window, sidebar, panel, card, control, ink, muted, accent, strong, quiet }
}

const fn swatch_of(palette: SpecimenPalette) -> Swatch {
    use SpecimenPalette::*;
    match palette {
        OxidePhosphor => swatch([0x101315, 0x14181a, 0x181c1e, 0x1d2224, 0x292e30], [0xe7e9e8, 0xa9b1b0, 0x48d597], [0x525557, 0x373b3c]),
        TungstenAmber => swatch([0x13100b, 0x17140e, 0x1b1711, 0x221d16, 0x2e2921], [0xf0e6d4, 0xb8ab94, 0xffb454], [0x575148, 0x3b362e]),
        AerospaceCobalt => swatch([0x1a2230, 0x1e2736, 0x222c3c, 0x293547, 0x344051], [0xe8edf5, 0xb0bccd, 0x8dbbff], [0x596270, 0x404958]),
        BraunPutty => swatch([0xd6d1c4, 0xdbd6ca, 0xe0dccf, 0xe8e4d9, 0xf4f2ec], [0x1b1a17, 0x4b483f, 0x9c3a08], [0xa5a298, 0xc2bfb3]),
        OscilloscopeMono => swatch([0x090a0a, 0x0c0e0e, 0x101111, 0x161818, 0x222424], [0xe4e7e5, 0xa0a5a2, 0xf4f7f5], [0x4b4d4c, 0x303131]),
        TektronixCyan => swatch([0x15262a, 0x182b30, 0x1c3035, 0x23393f, 0x2f444a], [0xe3eff0, 0xa8bfc2, 0x62d8e8], [0x546569, 0x3a4d51]),
        CopperLab => swatch([0x18110e, 0x1c1412, 0x211815, 0x291f1b, 0x352b27], [0xf1e5de, 0xb9a59b, 0xf09a6e], [0x5b514d, 0x403733]),
        CeramicIvory => swatch([0xf1ecdf, 0xf4f0e6, 0xf8f5ec, 0xfdfbf5, 0xfefdfa], [0x1c1b18, 0x55524a, 0x2746a3], [0xb6b4ac, 0xd7d4cc]),
        AnodizedSlate => swatch([0x2e353e, 0x323a44, 0x37404a, 0x3e4853, 0x49525d], [0xf1f4f7, 0xc3ccd5, 0x9ed2ff], [0x6b727a, 0x535b64]),
        SwissRed => swatch([0xefefed, 0xf4f4f2, 0xf8f8f7, 0xffffff, 0xffffff], [0x111111, 0x505050, 0xc4101b], [0xb3b3b2, 0xd5d5d4]),
        SaffronCarbon => swatch([0x0f0f10, 0x131314, 0x171718, 0x1e1e20, 0x2a2a2c], [0xecebe7, 0xabaaa5, 0xf5c02e], [0x535252, 0x373737]),
        TitaniumOlive => swatch([0x2e3027, 0x32352b, 0x373a2f, 0x3f4236, 0x4a4c41], [0xf0f1e6, 0xc4c7b3, 0xd2dd78], [0x6b6d62, 0x53554a]),
        LabAlabaster => swatch([0xe9eceb, 0xeef0f0, 0xf4f5f4, 0xfcfdfc, 0xfefefe], [0x0b1416, 0x47524f, 0x0b7048], [0xaeb2b1, 0xd1d3d3]),
        SignalCrimson => swatch([0x150e10, 0x1a1214, 0x1e1517, 0x261b1e, 0x32272a], [0xf2e5e6, 0xb9a3a6, 0xff7d86], [0x594f51, 0x3e3436]),
        GraphiteMint => swatch([0x25292a, 0x292e2e, 0x2d3233, 0x353b3c, 0x404647], [0xecf1ef, 0xb7c2be, 0x8cefc6], [0x626768, 0x4a4f4f]),
        ParchmentUmber => swatch([0xe6dbc3, 0xeae0ca, 0xefe6d2, 0xf6efdf, 0xfaf7ef], [0x211a12, 0x56493a, 0x7a4214], [0xb1a998, 0xd0c7b5]),
        CobaltNight => swatch([0x0a0e1c, 0x0e1222, 0x111728, 0x182034, 0x242c40], [0xe4e9f7, 0xa3aecb, 0x92a8ff], [0x4c5262, 0x313647]),
        SandstoneTeal => swatch([0xcbbda3, 0xd0c3aa, 0xd6c9b2, 0xdfd4c0, 0xefeae0], [0x1c1812, 0x463e31, 0x07504f], [0x9e9482, 0xbaae9a]),
        VolcanicOchre => swatch([0x1f1816, 0x241c1a, 0x28201d, 0x302724, 0x3c322f], [0xf0e6df, 0xbbaaa0, 0xe5a742], [0x605753, 0x463e3a]),
        SilverAnode => swatch([0xc2c6ca, 0xc8ccd0, 0xced2d5, 0xd9dcdf, 0xeceeef], [0x14171a, 0x3d444b, 0x1f3f80], [0x969a9d, 0xb2b6b9]),
    }
}

/// A documented machine: light type, mono capitals for field names, and
/// the accent only where something is live.
pub(super) fn specimen(palette: SpecimenPalette) -> ThemeSpec {
    let dark = palette.dark();
    let s = swatch_of(palette);
    // Lime and blue keep success and info apart from the green, amber and cyan accents.
    let status = if dark {
        StatusPalette {
            success: role(0xbadc75, 0xbadc75),
            info: role(0x76caff, 0x58baff),
            ..StatusPalette::for_appearance(true)
        }
    } else {
        StatusPalette {
            success: role(0x486811, 0x567918),
            info: role(0x145c9a, 0x126eb2),
            ..StatusPalette::for_appearance(false)
        }
    };
    let draft = ThemeDraft::new(dark)
        .surfaces(s.window, s.sidebar, s.panel, s.card, s.control)
        .inks(s.ink, s.accent)
        .primary(if dark { s.accent } else { s.ink })
        .borders(s.strong, s.quiet)
        .status(status);
    ThemeDraft { ink_muted: Some(s.muted), ..draft }
        .build_of(SurfaceStyle::TechnicalHairline, 0.5, RADII_CRISP, false)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 500.0, -0.3)
                .display_scale(1.08)
                .body(Family::Sans, 420.0, 540.0)
                .label(Family::Mono, 500.0, 0.7)
                .label_upper()
                .label_scale(0.92)
                .meta(Family::Mono),
        )
        .idiom(
            Idiom::new()
                .chart(ChartStyle::Cells)
                .selection(Selection::Bar)
                .tab(TabStyle::Underline)
                .badge(BadgeStyle::Outline)
                .marker(Marker::Square),
        )
        .accent_selection()
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Compact)
        .build()
}

/// Blueprint, but not blue: a graphite grid on vellum or chalk on charcoal, redlines for the
/// accent, the title in a title block.
pub(super) fn drafting(dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    (if dark {
        d.surfaces(0x141514, 0x141514, 0x1b1c1b, 0x1b1c1b, 0x232523)
            .inks(0xe8e5dc, 0xe58a3c)
            .quiet_inks(0x96938a, 0x8a877f)
            .borders(0x65645e, 0x353633)
    } else {
        d.surfaces(0xf4f1e8, 0xf4f1e8, 0xfbf9f4, 0xfbf9f4, 0xfffefa)
            .inks(0x1e1d1a, 0xc43c24)
            .quiet_inks(0x5e5b54, 0x6d6a62)
            .borders(0x8d8a81, 0xd3cfc4)
    })
    .build_of(SurfaceStyle::TechnicalHairline, 0.5, RADII_SQUARE, false)
    .voice(
        TypeVoice::new()
            .display(Family::Sans, 560.0, -0.2)
            .display_scale(1.06)
            .body(Family::Sans, 420.0, 560.0)
            .label(Family::Mono, 500.0, 0.6)
            .label_upper()
            .label_scale(0.92)
            .meta(Family::Mono),
    )
    .idiom(
        Idiom::new()
            .chart(ChartStyle::Drafting)
            .selection(Selection::Bar)
            .tab(TabStyle::Underline)
            .label(LabelStyle::Plain, LabelInk::Ink)
            .badge(BadgeStyle::Outline)
            .marker(Marker::Square)
            .header(HeaderStyle::TitleBlock),
    )
    .open_forms()
    .atmosphere(Atmosphere::Grid)
    .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Compact)
    .build()
}

/// `computah.sh`: framed cards on desk stone with hard two-point shadows and inverted states. By
/// night the same mono measure is a thermal receipt.
pub(super) fn computah(dark: bool, accent: u32) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    (if dark {
        d.surfaces(0x101110, 0x101110, 0x171817, 0x171817, 0x1e201e)
            .inks(0xdfddd6, accent)
            .quiet_inks(0x8e8c85, 0x85837c)
            .borders(0x5a5852, 0x343530)
            .shadow(0x050505)
    } else {
        d.surfaces(0xdcdad4, 0xdcdad4, 0xfbfbf9, 0xfbfbf9, 0xfbfbf9)
            .inks(0x1a1a18, accent)
            .quiet_inks(0x55534d, 0x5f5d56)
            .borders(0x1a1a18, 0xb5b3ac)
            .shadow(0x1a1a18)
    })
    .primary(if dark { 0xdfddd6 } else { 0x1a1a18 })
    .build_of(SurfaceStyle::HardOffset, 1.0, RADII_SQUARE, false)
    // Menus stand off by two points.
    .lift(0.5)
    .voice(
        TypeVoice::new()
            .display(Family::Mono, 500.0, 0.0)
            .body(Family::Mono, 400.0, 500.0)
            .body_tracking(0.0)
            .label(Family::Mono, 500.0, 0.0)
            .meta(Family::Mono)
            .reading(Family::Mono, 13.0, 21.0),
    )
    .idiom(
        Idiom::new()
            .nav(NavMark::Text)
            .leaders()
            .selection(Selection::Invert)
            .tab(TabStyle::Invert)
            .label(LabelStyle::Plain, LabelInk::Ink)
            .badge(BadgeStyle::Outline)
            .divider(Divider::Dotted)
            .marker(Marker::Square),
    )
    .tight()
    .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Compact)
    .build()
}

/// `delve-onsite`: clean copy on a quiet ground, and an ordered dither kept for what is live.
/// The control colour is the dither's substrate and the print ink its foreground.
pub(super) fn dither(dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    (if dark {
        d.surfaces(0x07090d, 0x07090d, 0x0b1016, 0x0f151d, 0x132634)
            .inks(0xe4ebe6, 0xa3d9a5)
            .quiet_inks(0xa9b5af, 0x86938d)
            .print_ink(0xa3d9a5)
    } else {
        d.surfaces(0xf2f4f3, 0xf2f4f3, 0xfafbfa, 0xffffff, 0xdce4e0)
            .inks(0x10201a, 0x13795b)
            .quiet_inks(0x46544d, 0x5b6962)
            .print_ink(0x13795b)
    })
    .build_of(SurfaceStyle::SoftBloom, 0.5, RADII_STUDIO, true)
    .voice(
        TypeVoice::new()
            .display(Family::Sans, 560.0, -0.25)
            .body(Family::Sans, 420.0, 560.0)
            .label(Family::Mono, 500.0, 0.0)
            .meta(Family::Mono),
    )
    .idiom(Idiom::new().selection(Selection::Outline).tab(TabStyle::Boxed).badge(BadgeStyle::Outline).marker(Marker::Square))
    .accent_selection()
    .atmosphere(Atmosphere::Warp)
    .one_live_field()
    .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard)
    .build()
}

fn role(ink: u32, signal: u32) -> Role {
    Role::new(srgb(ink), srgb(signal))
}
