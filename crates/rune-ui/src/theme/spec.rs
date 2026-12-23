//! Theme token schema: surfaces, inks, borders, radii, elevation physics, typography voice,
//! and motion profile for every design direction in both Light and Dark appearances.

use rune::tok::Family;
use rune::{Color, Spring, SpringPair};

use crate::color::{Role, StatusPalette, mix_srgb, srgb};
use crate::fonts::SERIF;
use crate::settings::ShellStyle;
use crate::theme::{Density, Radii};

/// High-level category for grouping and filtering directions in pickers and showcases.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DirectionCategory {
    Editorial,
    Technical,
    Modernist,
    Atmospheric,
    Expressive,
    Retro,
}

impl DirectionCategory {
    pub const ALL: [DirectionCategory; 6] = [
        Self::Editorial,
        Self::Technical,
        Self::Modernist,
        Self::Atmospheric,
        Self::Expressive,
        Self::Retro,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Editorial => "Editorial & Print",
            Self::Technical => "Technical & Ops",
            Self::Modernist => "Modernist & Grid",
            Self::Atmospheric => "Atmospheric & Craft",
            Self::Expressive => "Expressive & Bold",
            Self::Retro => "Retro & Tactile",
        }
    }
}

/// How surfaces, rims, shadows, and overlays render physically in a direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SurfaceStyle {
    /// Overhead softbox light: 0.5pt top-lit gradient rim, soft multi-layer drops, frosted glass overlays.
    #[default]
    StudioLit,
    /// Thick solid ink border with crisp 0-blur hard offset drop shadow (Neobrutalism, Memphis, Kinetic).
    HardOffset,
    /// Classic directional 3D bevels: raised chrome panels and sunken fields (Win95, Classic Mac, Skeuomorphism).
    BevelClassic,
    /// Glossy linear gradient fills, top specular sheen, translucent frosted glass (Frutiger Aero, Y2K).
    AquaGloss,
    /// Crisp 1pt architectural/instrument hairlines, flat disciplined fills, zero ornamental shadows.
    TechnicalHairline,
    /// Stepped 2pt pixel borders, zero corner radius, crisp hard 2px shadow (Game Boy, PICO-8).
    PixelStep,
    /// Carved ink outlines around flat pigment planes, subtle paper lift (Ukiyo-e, Risograph, Deco, Manuscript).
    PrintOutline,
    /// Atmospheric tinted ambient bloom shadows and gentle translucent layers (Lens, Painterly, Live Dither).
    SoftBloom,
}

/// How a direction moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MotionProfile {
    /// Critically damped studio springs (`0.22s` in / `0.15s` out).
    #[default]
    Studio,
    /// Mechanical, tight response (`0.14s` in / `0.10s` out).
    Snappy,
    /// Hard cuts and immediate landing (Retro OS, Game Boy, Raw Text, Title Card, NERV, Receipt).
    Instant,
    /// Gentle, optical settle (`0.32s` in / `0.24s` out) for Lens, Painterly, Solarpunk, Aero.
    Dreamy,
}

impl MotionProfile {
    pub const fn overlay_springs(self) -> SpringPair {
        match self {
            Self::Studio => SpringPair::new(Spring::new(0.22, 0.0), Spring::new(0.15, 0.0)),
            Self::Snappy => SpringPair::new(Spring::new(0.14, 0.0), Spring::new(0.10, 0.0)),
            Self::Instant => SpringPair::new(Spring::NONE, Spring::NONE),
            Self::Dreamy => SpringPair::new(Spring::new(0.32, 0.0), Spring::new(0.24, 0.0)),
        }
    }

    pub const fn disclosure_springs(self) -> SpringPair {
        match self {
            Self::Studio => SpringPair::new(Spring::new(0.20, 0.0), Spring::new(0.15, 0.0)),
            Self::Snappy => SpringPair::new(Spring::new(0.14, 0.0), Spring::new(0.10, 0.0)),
            Self::Instant => SpringPair::new(Spring::NONE, Spring::NONE),
            Self::Dreamy => SpringPair::new(Spring::new(0.28, 0.0), Spring::new(0.22, 0.0)),
        }
    }

    pub const fn press_scale(self) -> f32 {
        match self {
            Self::Studio => 0.97,
            Self::Snappy => 0.96,
            Self::Instant => 1.0,
            Self::Dreamy => 0.975,
        }
    }
}

/// Typographic personality for a direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeVoice {
    pub display_family: Family,
    pub body_family: Family,
    pub mono_family: Family,
    pub display_weight: f32,
    pub display_tracking: f32,
    pub label_uppercase: bool,
    pub label_tracking: f32,
    pub italic_meta: bool,
    pub scale: f32,
}

impl TypeVoice {
    pub const SANS_CLEAN: Self = Self {
        display_family: Family::Sans,
        body_family: Family::Sans,
        mono_family: Family::Mono,
        display_weight: 600.0,
        display_tracking: -0.22,
        label_uppercase: false,
        label_tracking: 0.04,
        italic_meta: false,
        scale: 1.0,
    };

    pub const SANS_BOLD_GRID: Self = Self {
        display_family: Family::Sans,
        body_family: Family::Sans,
        mono_family: Family::Mono,
        display_weight: 700.0,
        display_tracking: -0.35,
        label_uppercase: true,
        label_tracking: 0.75,
        italic_meta: false,
        scale: 1.0,
    };

    pub const SERIF_EDITORIAL: Self = Self {
        display_family: SERIF,
        body_family: Family::Sans,
        mono_family: Family::Mono,
        display_weight: 600.0,
        display_tracking: -0.15,
        label_uppercase: false,
        label_tracking: 0.08,
        italic_meta: true,
        scale: 1.02,
    };

    pub const SERIF_MONUMENTAL: Self = Self {
        display_family: SERIF,
        body_family: SERIF,
        mono_family: Family::Mono,
        display_weight: 600.0,
        display_tracking: -0.10,
        label_uppercase: true,
        label_tracking: 0.9,
        italic_meta: true,
        scale: 1.03,
    };

    pub const SERIF_TITLE_CARD: Self = Self {
        display_family: SERIF,
        body_family: Family::Sans,
        mono_family: Family::Mono,
        display_weight: 700.0,
        display_tracking: -0.45,
        label_uppercase: true,
        label_tracking: 1.1,
        italic_meta: false,
        scale: 1.04,
    };

    pub const MONO_TECHNICAL: Self = Self {
        display_family: Family::Mono,
        body_family: Family::Mono,
        mono_family: Family::Mono,
        display_weight: 500.0,
        display_tracking: -0.05,
        label_uppercase: true,
        label_tracking: 0.85,
        italic_meta: false,
        scale: 0.95,
    };

    pub const TECHNICAL_MIXED: Self = Self {
        display_family: Family::Sans,
        body_family: Family::Sans,
        mono_family: Family::Mono,
        display_weight: 600.0,
        display_tracking: -0.15,
        label_uppercase: true,
        label_tracking: 0.8,
        italic_meta: false,
        scale: 0.97,
    };

    pub const DECO_CLASSICAL: Self = Self {
        display_family: SERIF,
        body_family: Family::Sans,
        mono_family: Family::Mono,
        display_weight: 500.0,
        display_tracking: 0.65,
        label_uppercase: true,
        label_tracking: 1.2,
        italic_meta: false,
        scale: 1.01,
    };

    pub const RETRO_COMPACT: Self = Self {
        display_family: Family::Sans,
        body_family: Family::Sans,
        mono_family: Family::Mono,
        display_weight: 700.0,
        display_tracking: 0.0,
        label_uppercase: false,
        label_tracking: 0.0,
        italic_meta: false,
        scale: 0.95,
    };
}

/// Complete resolved theme specification for one direction and one appearance (Light or Dark).
#[derive(Clone, Copy, Debug)]
pub struct ThemeSpec {
    pub dark: bool,
    // Surfaces
    pub bg_window: Color,
    pub bg_panel: Color,
    pub bg_card: Color,
    pub bg_sidebar: Color,
    pub bg_control: Color,
    pub bg_floating: Color,
    pub bg_overlay: Color,
    // Inks
    pub ink: Color,
    pub ink_muted: Color,
    pub ink_faint: Color,
    // Accent & Primary action
    pub accent: Color,
    pub accent_ink: Color,
    pub accent_on: Color,
    pub primary_fill: Color,
    pub primary_ink: Color,
    pub focus: Color,
    // Borders & elevation accents
    pub border: Color,
    pub border_strong: Color,
    pub shadow_color: Color,
    pub bevel_light: Color,
    pub bevel_dark: Color,
    // Status palette
    pub status: StatusPalette,
    // Structural geometry & material physics
    pub surface_style: SurfaceStyle,
    pub border_width: f32,
    pub radii: Radii,
    pub continuous_corners: bool,
    pub type_voice: TypeVoice,
    pub motion: MotionProfile,
    pub recommended_shell: ShellStyle,
    pub recommended_density: Density,
}

/// Compact author input for building a contrast-verified [`ThemeSpec`].
#[derive(Clone, Copy, Debug)]
pub struct ThemeDraft {
    pub dark: bool,
    pub bg_window: u32,
    pub bg_panel: u32,
    pub bg_card: u32,
    pub bg_sidebar: u32,
    pub bg_control: u32,
    pub ink: u32,
    pub accent: u32,
    /// Optional explicit primary button fill; defaults to `ink` (or `accent` for loud/glossy styles).
    pub primary_fill: Option<u32>,
    /// Optional explicit strong border color; defaults to ink-derived rim.
    pub border_strong: Option<u32>,
    /// Optional explicit status roles (otherwise contrast-calibrated defaults for this ground).
    pub status_override: Option<StatusPalette>,
    /// Optional explicit shadow/bloom color; defaults to deep ink or accent bloom.
    pub shadow_rgb: Option<u32>,
    pub surface_style: SurfaceStyle,
    pub border_width: f32,
    pub radii: Radii,
    pub continuous_corners: bool,
    pub type_voice: TypeVoice,
    pub motion: MotionProfile,
    pub recommended_shell: ShellStyle,
    pub recommended_density: Density,
}

impl ThemeDraft {
    /// Resolves this draft into a complete [`ThemeSpec`], guaranteeing WCAG readability on all
    /// surfaces while preserving the direction's exact palette character.
    pub fn build(self) -> ThemeSpec {
        let dark = self.dark;
        let bg_window = srgb(self.bg_window);
        let bg_panel = srgb(self.bg_panel);
        let bg_card = srgb(self.bg_card);
        let bg_sidebar = srgb(self.bg_sidebar);
        let bg_control = srgb(self.bg_control);
        let raw_ink = srgb(self.ink);
        let accent = srgb(self.accent);

        let surfaces = [bg_panel, bg_card, bg_sidebar, bg_window];
        let ink = rune_kit::legible_on_all(raw_ink, &surfaces, 7.0);
        let raw_muted = mix_srgb(bg_panel, ink, if dark { 0.72 } else { 0.64 });
        let ink_muted = rune_kit::legible_on_all(raw_muted, &[bg_panel, bg_card, bg_sidebar], 4.5);
        let raw_faint = mix_srgb(bg_panel, ink, if dark { 0.54 } else { 0.48 });
        let ink_faint = rune_kit::legible_on_all(raw_faint, &[bg_panel, bg_card, bg_sidebar], 3.1);

        let accent_signal = rune_kit::legible_on_all(accent, &[bg_panel, bg_card, bg_sidebar], 3.1);
        let accent_wash = mix_srgb(bg_card, accent_signal, crate::color::WASH);
        let accent_ink = rune_kit::legible_on_all(
            accent,
            &[bg_panel, bg_card, bg_sidebar, accent_wash],
            if dark { 7.0 } else { 5.0 },
        );
        let accent_on = pick_on_color(accent, ink, bg_panel);

        let primary_fill = self.primary_fill.map(srgb).unwrap_or(match self.surface_style {
            SurfaceStyle::AquaGloss | SurfaceStyle::HardOffset => accent,
            _ => ink,
        });
        let primary_ink = pick_on_color(primary_fill, bg_panel, ink);
        let focus = rune_kit::legible_on_all(accent, &[bg_panel, bg_card], 3.2);

        let border_strong = self.border_strong.map(srgb).unwrap_or_else(|| match self.surface_style {
            SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => ink,
            SurfaceStyle::PrintOutline => mix_srgb(bg_panel, ink, if dark { 0.55 } else { 0.72 }),
            SurfaceStyle::TechnicalHairline => mix_srgb(bg_panel, ink, if dark { 0.28 } else { 0.26 }),
            SurfaceStyle::BevelClassic => mix_srgb(bg_panel, ink, if dark { 0.38 } else { 0.42 }),
            _ => mix_srgb(bg_panel, ink, if dark { 0.20 } else { 0.18 }),
        });
        let border = match self.surface_style {
            SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => border_strong,
            SurfaceStyle::PrintOutline => mix_srgb(bg_panel, border_strong, 0.75),
            SurfaceStyle::TechnicalHairline => mix_srgb(bg_panel, ink, if dark { 0.18 } else { 0.16 }),
            SurfaceStyle::BevelClassic => mix_srgb(bg_panel, ink, if dark { 0.24 } else { 0.26 }),
            _ => mix_srgb(bg_panel, ink, if dark { 0.12 } else { 0.11 }),
        };

        let glass = matches!(self.surface_style, SurfaceStyle::StudioLit | SurfaceStyle::AquaGloss | SurfaceStyle::SoftBloom);
        let bg_floating = if glass {
            let lifted = if dark { mix_srgb(bg_card, Color::WHITE, 0.04) } else { mix_srgb(bg_card, Color::WHITE, 0.55) };
            lifted.alpha(if dark { 0.95 } else { 0.93 })
        } else {
            if dark { mix_srgb(bg_card, Color::WHITE, 0.04) } else { bg_card }
        };
        let bg_overlay = if glass {
            let lifted = if dark { mix_srgb(bg_card, Color::WHITE, 0.06) } else { mix_srgb(bg_card, Color::WHITE, 0.70) };
            lifted.alpha(if dark { 0.97 } else { 0.96 })
        } else {
            if dark { mix_srgb(bg_card, Color::WHITE, 0.05) } else { bg_panel }
        };

        let shadow_color = self.shadow_rgb.map(srgb).unwrap_or_else(|| match self.surface_style {
            SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => border_strong,
            SurfaceStyle::SoftBloom => mix_srgb(Color::BLACK, accent, 0.35),
            _ => Color::BLACK,
        });

        let bevel_light = if dark {
            mix_srgb(bg_card, Color::WHITE, 0.28)
        } else {
            mix_srgb(bg_card, Color::WHITE, 0.85)
        };
        let bevel_dark = if dark {
            mix_srgb(bg_card, Color::BLACK, 0.55)
        } else {
            mix_srgb(bg_card, Color::BLACK, 0.45)
        };

        let mut raw_status = self.status_override.unwrap_or_else(|| StatusPalette::for_appearance(dark));
        if self.status_override.is_none() {
            raw_status.info = Role { ink: accent_ink, signal: accent_signal };
        }
        let status = calibrate_status(raw_status, bg_card, bg_panel, dark);

        ThemeSpec {
            dark,
            bg_window,
            bg_panel,
            bg_card,
            bg_sidebar,
            bg_control,
            bg_floating,
            bg_overlay,
            ink,
            ink_muted,
            ink_faint,
            accent,
            accent_ink,
            accent_on,
            primary_fill,
            primary_ink,
            focus,
            border,
            border_strong,
            shadow_color,
            bevel_light,
            bevel_dark,
            status,
            surface_style: self.surface_style,
            border_width: self.border_width,
            radii: self.radii,
            continuous_corners: self.continuous_corners,
            type_voice: self.type_voice,
            motion: self.motion,
            recommended_shell: self.recommended_shell,
            recommended_density: self.recommended_density,
        }
    }
}

/// Picks whichever pole (near-white or near-black, biased toward the theme's own paper/ink)
/// achieves >= 4.5:1 WCAG contrast on `bg`.
fn pick_on_color(bg: Color, prefer_a: Color, prefer_b: Color) -> Color {
    let ca = crate::color::wcag(prefer_a, bg);
    let cb = crate::color::wcag(prefer_b, bg);
    let best = if ca >= cb { prefer_a } else { prefer_b };
    if crate::color::wcag(best, bg) >= 4.5 {
        return best;
    }
    let white = srgb(0xfafafa);
    let black = srgb(0x111111);
    if crate::color::wcag(white, bg) >= crate::color::wcag(black, bg) { white } else { black }
}

/// Ensures every status ink reads cleanly on both the card and its own tinted wash, and dots clear 3:1.
fn calibrate_status(base: StatusPalette, card: Color, panel: Color, _dark: bool) -> StatusPalette {
    let fix = |role: Role| {
        let signal = rune_kit::legible_on_all(role.signal, &[card, panel], 3.05);
        let wash = mix_srgb(card, signal, crate::color::WASH);
        let ink = rune_kit::legible_on_all(role.ink, &[card, panel, wash], 4.5);
        Role { ink, signal }
    };
    StatusPalette {
        success: fix(base.success),
        warning: fix(base.warning),
        danger: fix(base.danger),
        info: fix(base.info),
    }
}

/// Common radius tables reused across direction families.
pub const RADII_SQUARE: Radii = Radii { xs: 0.0, sm: 0.0, md: 0.0, lg: 0.0, xl: 0.0 };
pub const RADII_CRISP: Radii = Radii { xs: 1.0, sm: 2.0, md: 3.0, lg: 4.0, xl: 6.0 };
pub const RADII_STUDIO: Radii = Radii { xs: 2.0, sm: 4.0, md: 6.0, lg: 9.0, xl: 12.0 };
pub const RADII_SOFT: Radii = Radii { xs: 3.0, sm: 6.0, md: 9.0, lg: 13.0, xl: 16.0 };
pub const RADII_LUSH: Radii = Radii { xs: 4.0, sm: 8.0, md: 12.0, lg: 16.0, xl: 20.0 };
