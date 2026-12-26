//! Expressive, atmospheric and retro directions: posters, light, and remembered machines.

use rune::tok::Family;

use crate::color::{Role, StatusPalette, srgb};
use crate::fonts::{CHICAGO, CONDENSED, GARAMOND, GEOMETRIC, PIXEL, SERIF, WIN95};
use crate::material::Texture;
use crate::settings::ShellStyle;
use crate::theme::directions::DirectionTheme;
use crate::theme::spec::{
    BadgeStyle, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Marker, MotionProfile, NavMark, RADII_CRISP, RADII_LUSH, RADII_SQUARE,
    RADII_STUDIO, Selection, SurfaceStyle, TabStyle, ThemeDraft, ThemeSpec, TypeVoice,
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
        // Only the plate leans. Keep the type baseline and hit target square.
        DirectionTheme::KineticMenu => (if dark {
            d.surfaces(0x0c0c0e, 0x101013, 0x141418, 0x19191e, 0x202026)
                .inks(0xf6f6f4, 0xff3b28)
                .borders(0xf6f6f4, 0x484852)
                .shadow(0xf5c518)
        } else {
            d.surfaces(0xf4f4f0, 0xf4f4f0, 0xffffff, 0xffffff, 0xffffff)
                .inks(0x0c0c0e, 0xd62415)
                .borders(0x0c0c0e, 0xc6c6c3)
                .shadow(0x0c0c0e)
        })
        .build_of(SurfaceStyle::HardOffset, 2.0, RADII_SQUARE, false)
        .lift(1. / 3.) // Two-point overlay shadow; a shorter throw on controls.
        .voice(
            TypeVoice::new()
                .display(CONDENSED, 800.0, 0.2)
                .display_italic()
                .display_upper()
                .display_scale(1.22)
                .body(Family::Sans, 500.0, 760.0)
                .label(CONDENSED, 800.0, 0.8)
                .label_upper()
                .label_scale(1.08),
        )
        .idiom(
            Idiom::new()
                .selection(Selection::Slab)
                .tab(TabStyle::Slab)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Solid)
                .divider(Divider::Thick)
                .marker(Marker::Glyph("\u{2605}"))
                .header(HeaderStyle::TitleBlock),
        )
        .feel(MotionProfile::Snappy, ShellStyle::FloatingPanel, Density::Standard),

        // Yellow action stock, blue and coral spot inks. A short press throw keeps the face registered.
        DirectionTheme::Neobrutalism => (if dark {
            d.surfaces(0x252532, 0x2c2c3a, 0x323241, 0x3c3c4d, 0x48485d)
                .inks(0xfffdf4, 0xffb5a3)
                .quiet_inks(0xe1deeb, 0xc8c5d4)
                .select(0x3149aa)
        } else {
            d.surfaces(0xf5edda, 0xfff1ce, 0xfffdf5, 0xffffff, 0xffffff)
                .inks(0x000000, 0x163bdb)
                .quiet_inks(0x424048, 0x5e5b63)
                .select(0xff8268)
        })
        .primary(0xffda20)
        .borders(0x000000, if dark { 0x888895 } else { 0x000000 })
        .shadow(0x000000)
        .build_of(SurfaceStyle::HardOffset, 2.0, RADII_SQUARE, false)
        .lift(0.5)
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

        // Dark and grainy, with an ordered-dither field on the one surface that takes
        // something from you: dormant deep blue until it wakes green.
        DirectionTheme::LiveDither => (if dark {
            d.surfaces(0x080c10, 0x0b1015, 0x0f161d, 0x141d26, 0x0f1a24)
                .inks(0xe6ecef, 0x4fd6a0)
                .print_ink(0x3fb88a)
        } else {
            d.surfaces(0xe6ecea, 0xecf1ef, 0xf6f9f8, 0xfcfefd, 0xffffff)
                .inks(0x0b1f1c, 0x0c7a5c)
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
                .selection(Selection::Marker)
                .tab(TabStyle::Underline)
                .badge(BadgeStyle::Dot)
                .marker(Marker::Square),
        )
        .ground(Texture::Grain, if dark { 0.08 } else { 0.045 })
        .field(Texture::Warp, if dark { 0.26 } else { 0.20 })
        .atmosphere(crate::theme::Atmosphere::GrainField)
        .one_live_field()
        .tiled()
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Standard),

        // Kyoto Animation: light through a window, a pale ground, one sharp reading surface in
        // front of soft atmosphere.
        DirectionTheme::Lens => (if dark {
            d.surfaces(0x091728, 0x102638, 0x102130, 0x192f42, 0x203b51)
                .inks(0xe9ebf5, 0xf2b880)
                .quiet_inks(0xcbd4e4, 0xbac8db)
                .select(0x1e3c59)
                .backdrop(0x132f49, 0x090f20)
                .glow(0xffc98a)
        } else {
            d.surfaces(0xe6ebf4, 0xeaeef6, 0xfcfbf9, 0xffffff, 0xffffff)
                .inks(0x2c3140, 0x4f79c7)
                .quiet_inks(0x505666, 0x5c6271)
                .backdrop(0xbadcf4, 0xffefd1)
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
            d.surfaces(0x161412, 0x1c1916, 0x110f0e, 0x1a1714, 0x24201c)
                .inks(0xefe6d5, 0xe28a46)
                .backdrop(0x1f1b17, 0x12100e)
                .print_ink(0x090605)
        } else {
            d.surfaces(0xf1e7d3, 0xf1e7d3, 0xfdfbf6, 0xffffff, 0xffffff)
                .inks(0x1d1a16, 0xa8431a)
                .backdrop(0xf4ecdb, 0xecdfc6)
                .print_ink(0x7a2f0c)
        })
        .shadow(if dark { 0x090605 } else { 0x5a2408 })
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
        .idiom(Idiom::new().selection(Selection::Marker).tab(TabStyle::Underline).badge(BadgeStyle::Outline))
        // Cold-pressed paper's tooth under the washes; the washes themselves are drawn.
        .ground(Texture::Rag, 0.12)
        .panel(Texture::Rag, if dark { 0.09 } else { 0.065 })
        .sidebar_fade(0.75)
        .accent_selection()
        .atmosphere(crate::theme::Atmosphere::Wash)
        .open_forms()
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingSidebar, Density::Standard),

        // A San Francisco lobby: cream stone for surfaces, old bronze for fine borders and
        // directory lettering, a double rule where a cornice would step.
        DirectionTheme::ArtDeco => (if dark {
            d.surfaces(0x0e1013, 0x121519, 0x15181d, 0x1b1f25, 0x24282e)
                .inks(0xf2e8d4, 0xd8b05c)
                .borders(0xd8b05c, 0x514531)
                .print_ink(0xd8b05c)
        } else {
            d.surfaces(0xf4efe4, 0xf7f2e8, 0xfbf8f0, 0xfffcf5, 0xfffdf8)
                .inks(0x1c1610, 0x906113)
                .borders(0xa67421, 0xd8cba9)
                .print_ink(0xa67421)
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
        .atmosphere(crate::theme::Atmosphere::Cornice)
        .accent_selection()
        // Carry the stone grain onto the ground so the sidebar veil also quiets the fan.
        .ground(Texture::Grain, 0.025)
        .panel(Texture::Grain, 0.04)
        .sidebar_fade(0.4)
        .open_forms()
        .feel(MotionProfile::Studio, ShellStyle::FloatingPanel, Density::Roomy),

        // System 7: white windows with a one-point black line and a one-point shadow, a
        // pinstriped title, Chicago for anything the system says.
        DirectionTheme::RetroClassicMac => (if dark {
            d.surfaces(0x14161a, 0x1c2026, 0x1c2026, 0x14161a, 0x1c2026)
                .inks(0xe8edf5, 0xbed3ff)
                .quiet_inks(0xc8cfd9, 0xaab4c3)
                .select(0xf0f4fa)
                .borders(0xe8edf5, 0x808995)
                .shadow(0x000000)
                .print_ink(0xe8edf5)
        } else {
            d.surfaces(0xffffff, 0xffffff, 0xffffff, 0xffffff, 0xffffff)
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
                .body(CHICAGO, 400.0, 400.0)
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
        .ground(Texture::Checker, if dark { 0.10 } else { 1.0 })
        .sidebar_fade(0.0)
        .tight()
        .feel(MotionProfile::Instant, ShellStyle::FloatingPanel, Density::Compact),

        // Windows 95: grey control surfaces, white where you edit, raised for what you press
        // and sunken for what you fill, a solid navy caption.
        DirectionTheme::RetroWin95 => (if dark {
            d.surfaces(0x4f5864, 0x4f5864, 0x4f5864, 0x4f5864, 0x4f5864)
                .inks(0xffffff, 0xb0d6ff)
                .select(0x193c80)
                .header(0x244a8a)
                .bevel(0x828d9a, 0x39404a)
                .borders(0x0b0e11, 0x5a5a5a)
                .well(0x1b2028)
        } else {
            d.surfaces(0xc0c0c0, 0xc0c0c0, 0xc0c0c0, 0xc0c0c0, 0xc0c0c0)
                .inks(0x000000, 0x000080)
                .quiet_inks(0x303030, 0x3b3b3b)
                .bevel(0xffffff, 0x808080)
                .borders(0x000000, 0x808080)
                .well(0xffffff)
                .select(0x000080)
                .header(0x000080)
        })
        .primary(if dark { 0x4f5864 } else { 0xc0c0c0 })
        .build_of(SurfaceStyle::BevelClassic, 0.0, RADII_SQUARE, false)
        .voice(
            TypeVoice::new()
                // Keep the dialog face on controls. Its stepped outlines and narrow
                // spaces don't scale cleanly to headlines, prose or tiny captions.
                .display(Family::Sans, 600.0, 0.0)
                .display_scale(0.86)
                .body(WIN95, 400.0, 400.0)
                .body_tracking(0.0)
                .label(WIN95, 400.0, 0.0)
                .meta(Family::Sans)
                .reading(Family::Sans, 13.0, 19.0)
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
            d.surfaces(0x041c28, 0x062b34, 0x071e29, 0x0a333d, 0x10404b)
                .inks(0xe8faff, 0x5ce1ff)
                .quiet_inks(0xc0e2e4, 0xadd3d9)
                .backdrop(0x041c28, 0x06443f)
                .glow(0x5ce1ff)
        } else {
            d.surfaces(0xa9d8f4, 0xe0f4ff, 0xf7fcff, 0xeefaff, 0xf7fcff)
                .inks(0x0f2a3d, 0x0f6fb0)
                .backdrop(0x86c8f2, 0xdff2e2)
                .glow(0xffffff)
        })
        .select(if dark { 0x074382 } else { 0x0756a6 })
        .shadow(if dark { 0x01121c } else { 0x1d5f8a })
        .build_of(SurfaceStyle::AquaGloss, 0.75, Radii { xs: 4.0, sm: 6.0, md: 9.0, lg: 12.0, xl: 16.0 }, true)
        .voice(
            TypeVoice::new()
                .display(Family::Sans, 600.0, -0.2)
                .body(Family::Sans, 440.0, 600.0)
                .label(Family::Sans, 580.0, 0.0),
        )
        .idiom(Idiom::new().selection(Selection::Gloss).tab(TabStyle::Gloss))
        .atmosphere(crate::theme::Atmosphere::Aurora)
        .reading_sheet()
        .feel(MotionProfile::Dreamy, ShellStyle::FloatingSidebar, Density::Standard),

        // Keep the bezel tones out of reading surfaces. Reverse the cells for selection.
        DirectionTheme::GameBoyDmg => (if dark {
            d.surfaces(0x0b1a16, 0x112620, 0x0b1a16, 0x112620, 0x112620)
                .inks(0xb6f0d0, 0x78c8a0)
                .quiet_inks(0x78c8a0, 0x78c8a0)
                .borders(0x78c8a0, 0x3d8c68)
                .print_ink(0x78c8a0)
                .status(shades(0xb6f0d0, 0x78c8a0))
        } else {
            d.surfaces(0xc4cfa1, 0xb4c28e, 0xc4cfa1, 0xc4cfa1, 0xb4c28e)
                .inks(0x0f380f, 0x306230)
                .quiet_inks(0x0f380f, 0x306230)
                .borders(0x0f380f, 0x8b956d)
                .print_ink(0x306230)
                .status(shades(0x0f380f, 0x306230))
        })
        .primary(if dark { 0x78c8a0 } else { 0x0f380f })
        .select(if dark { 0x78c8a0 } else { 0x0f380f })
        .shadow(if dark { 0x3d8c68 } else { 0x6f7a53 })
        .build_of(SurfaceStyle::PixelStep, 1.0, RADII_SQUARE, false)
        .lift(0.5)
        .voice(PIXELS)
        .idiom(
            Idiom::new().nav(NavMark::Text)
                .selection(Selection::Invert)
                .tab(TabStyle::Invert)
                .label(LabelStyle::Plain, LabelInk::Ink)
                .badge(BadgeStyle::Outline)
                .divider(Divider::Thick)
                .marker(Marker::Square),
        )
        .atmosphere(crate::theme::Atmosphere::DmgLcd)
        .panel(Texture::Lcd, if dark { 0.025 } else { 0.045 })
        .sidebar_fade(1.0)
        .tight()
        .block_caret()
        .feel(MotionProfile::Instant, ShellStyle::FlushHairline, Density::Compact),

        // Reserve red for the light caption and danger signals. Plum holds cream type at night.
        DirectionTheme::Pico8 => (if dark {
            d.surfaces(0x1d2b53, 0x000000, 0x1d2b53, 0x000000, 0x000000)
                .inks(0xfff1e8, 0x29adff)
                .quiet_inks(0xc2c3c7, 0xc2c3c7)
                .select(0xffec27)
                .borders(0x83769c, 0x5f574f)
                .primary(0xffec27)
                .status(StatusPalette {
                    success: role(0x00e436, 0x00e436),
                    warning: role(0xffec27, 0xffec27),
                    danger: role(0xff77a8, 0xff004d),
                    info: role(0x29adff, 0x29adff),
                })
        } else {
            d.surfaces(0xfff1e8, 0xfff1e8, 0xfff1e8, 0xfff1e8, 0xfff1e8)
                .inks(0x1d2b53, 0x7e2553)
                .quiet_inks(0x5f574f, 0x5f574f)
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
        .header(if dark { 0x7e2553 } else { 0xff004d })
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
    let mut spec = draft.build();
    if theme == DirectionTheme::RetroClassicMac && dark {
        spec.select_ink = srgb(0x101216);
    }
    if theme == DirectionTheme::KineticMenu && dark {
        spec.select_ink = spec.bg_window;
        spec.select_muted = spec.select_ink;
        // A little more light for small type above the lifted modal ground.
        spec.accent_ink = srgb(0xff513f);
    }
    if matches!(theme, DirectionTheme::RetroWin95 | DirectionTheme::Pico8) && dark {
        spec.accent_ink = spec.accent;
    }
    if theme == DirectionTheme::FrutigerAero {
        if !dark {
            spec.status.success.ink = srgb(0x0e4d30);
        }
        spec.bg_panel = spec.bg_panel.alpha(if dark { 0.82 } else { 0.88 });
        spec.bg_sidebar = spec.bg_sidebar.alpha(if dark { 0.76 } else { 0.72 });
    }
    spec
}
