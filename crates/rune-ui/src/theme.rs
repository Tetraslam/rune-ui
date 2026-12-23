//! The theme engine: [`DirectionTheme`], [`ThemeSpec`], [`Density`], cached [`Kit`] per
//! `(DirectionTheme, dark, Density, blend_mode)`, and [`Paint`] passed to every component.

mod directions;
mod profiles;
mod spec;

use std::sync::OnceLock;

use rune::{Anim, Color, Curve, Easing, El, TextStyle, text};
use rune_kit::{Kit, PaletteFocus, PaletteSeed, Radius, StateColors};

use crate::color::{mix_srgb, srgb};
use crate::fonts::SERIF;
use crate::motion;
use crate::surface::{self, SurfaceLevel};

pub use directions::{DirectionTheme, THEME_COUNT};
pub use profiles::{COMPACT, ROOMY, STANDARD};
pub use spec::{DirectionCategory, MotionProfile, SurfaceStyle, ThemeDraft, ThemeSpec, TypeVoice};

pub use crate::color::wcag as contrast;
pub use crate::layout::ShellLayout;

/// How dense a window's rails and rows are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Density {
    /// Dense tool/inbox/data layout: 40pt rows, 24pt gutter.
    Compact,
    /// Balanced desktop utility layout: 48pt rows, 32pt gutter.
    #[default]
    Standard,
    /// Editorial / spacious workspace layout: 52pt rows, 40pt gutter.
    Roomy,
}

impl Density {
    pub const ALL: [Density; 3] = [Self::Compact, Self::Standard, Self::Roomy];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Standard => "Standard",
            Self::Roomy => "Roomy",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Compact => 0,
            Self::Standard => 1,
            Self::Roomy => 2,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Compact,
            2 => Self::Roomy,
            _ => Self::Standard,
        }
    }

    pub const fn metrics(self) -> Metrics {
        match self {
            Self::Compact => COMPACT,
            Self::Standard => STANDARD,
            Self::Roomy => ROOMY,
        }
    }
}

/// Corner radii, smallest to largest. Square themes use `0.0` across all tiers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radii {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
}

impl Radii {
    pub const fn kit(self) -> Radius {
        Radius { xs: self.xs, sm: self.sm, md: self.md, lg: self.lg, xl: self.xl }
    }

    pub const fn non_decreasing(self) -> bool {
        self.xs >= 0.0
            && self.xs <= self.sm
            && self.sm <= self.md
            && self.md <= self.lg
            && self.lg <= self.xl
    }
}

/// Page measurements for one [`Density`] combined with the active theme's [`Radii`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub gutter: f32,
    pub section_gap: f32,
    pub label_gap: f32,
    pub row_px: f32,
    pub row_py: f32,
    pub row_gap: f32,
    pub row_h: f32,
    pub row_h_described: f32,
    pub row_h_compact: f32,
    pub header_h: f32,
    pub icon: f32,
    pub icon_lead: f32,
    pub dot: f32,
    pub sidebar_w: f32,
    pub sidebar_px: f32,
    pub segment_px: f32,
    pub nav_gap: f32,
    pub content_max: f32,
    pub panel_inset: f32,
    pub radii: Radii,
}

impl Metrics {
    pub const fn card_edge(self) -> f32 {
        self.gutter - self.row_px
    }

    pub const fn title_rail(self) -> f32 {
        self.row_px + self.icon_lead
    }

    pub const fn card_w(self, width: f32) -> f32 {
        let room = width - self.sidebar_w - 2.0 * self.panel_inset - 2.0 * self.card_edge();
        if room > self.content_max { self.content_max } else { room }
    }

    pub const fn compact_card_w(self, width: f32) -> f32 {
        let room = width - 2.0 * self.panel_inset - 2.0 * self.card_edge();
        if room > self.content_max { self.content_max } else { room }
    }
}

pub const HEADER_H: f32 = 48.0;
pub const PANEL_INSET: f32 = 8.0;
pub const PANEL_RADIUS: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub size: (f32, f32),
    pub min: (f32, f32),
}

pub const WINDOW: Window = Window { size: (1160.0, 740.0), min: (520.0, 480.0) };

const DESKTOP_REF_W: f32 = 860.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModalWidth {
    Narrow = 460,
    Medium = 560,
    Wide = 640,
}

impl ModalWidth {
    pub const fn px(self) -> f32 {
        self as u16 as f32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModalRhythm {
    pub top: f32,
    pub bottom: f32,
    pub gap: f32,
    pub margin: f32,
}

pub const MODAL: ModalRhythm = ModalRhythm { top: 20.0, bottom: 16.0, gap: 16.0, margin: 24.0 };

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keys {
    pub rim: f32,
    pub gap: f32,
    pub tray_pad: f32,
    pub focus_pad: f32,
}

pub const KEYS: Keys = Keys { rim: 0.5, gap: 3.0, tray_pad: 3.0, focus_pad: 2.0 };

const fn profile_holds(m: Metrics) -> bool {
    m.card_edge() > 0.0
        && m.icon_lead > m.icon
        && m.row_h_described > m.row_h
        && m.row_h > m.row_h_compact
        && m.radii.non_decreasing()
        && ModalWidth::Medium.px() + 2.0 * MODAL.margin <= DESKTOP_REF_W - m.sidebar_w - 2.0 * m.panel_inset
        && ModalWidth::Narrow.px() + 2.0 * MODAL.margin <= WINDOW.min.0
        && m.compact_card_w(WINDOW.min.0) >= 440.0
        && crate::keycaps::KeySize::Small.tray_h() <= m.row_h
        && m.card_w(1600.0) == m.content_max
}
const _: () = assert!(profile_holds(COMPACT));
const _: () = assert!(profile_holds(STANDARD));
const _: () = assert!(profile_holds(ROOMY));
const _: () = assert!(WINDOW.size.0 >= WINDOW.min.0 && WINDOW.size.1 >= WINDOW.min.1);

type KitSlot = [[OnceLock<Box<Kit>>; 2]; 3];

/// Cached [`Kit`] for a `(DirectionTheme, dark, Density)` tuple and the active blend mode.
pub fn kit_for(theme: DirectionTheme, dark: bool, density: Density) -> &'static Kit {
    static KITS: [[KitSlot; 2]; THEME_COUNT] =
        [const { [const { [const { [const { OnceLock::new() }; 2] }; 3] }; 2] }; THEME_COUNT];
    let srgb = rune::theme::blends_srgb();
    KITS[theme.index()][usize::from(dark)][density.index()][usize::from(srgb)]
        .get_or_init(|| Box::new(build_kit(theme.spec(dark), density)))
        .as_ref()
}

/// Convenience wrapper for the default direction theme.
pub fn kit(dark: bool, density: Density) -> &'static Kit {
    kit_for(DirectionTheme::default(), dark, density)
}

/// Builds a [`rune_kit::Kit`] from a [`ThemeSpec`] and [`Density`].
pub fn build_kit(spec: &ThemeSpec, density: Density) -> Kit {
    let mut k = Kit::from_palette_focus(
        PaletteSeed { bg: spec.bg_panel, fg: spec.ink, accent: spec.accent },
        PaletteFocus::Custom(spec.focus),
    );
    k.dark = spec.dark;
    k.blend_over = Some(spec.bg_panel);

    let card = spec.bg_card;
    k.c.page = spec.bg_window;
    k.c.bg_deep = spec.bg_window;
    k.c.bg_base = spec.bg_panel;
    k.c.layer_01 = spec.bg_card;
    k.c.layer_02 = spec.bg_control;
    k.c.layer_03 = mix_srgb(spec.bg_control, spec.ink, 0.06);
    k.c.layer_04 = mix_srgb(spec.bg_control, spec.ink, 0.12);
    k.c.bg_button_neutral = spec.bg_control;
    k.c.bg_contrast = spec.primary_fill;
    k.c.bg_inverse = spec.primary_fill;
    k.c.bg_icon_button_contrast = spec.primary_fill;
    k.c.bg_accent = spec.accent;

    k.c.text_base = spec.ink;
    k.c.text_muted = spec.ink_muted;
    k.c.text_faint = spec.ink_faint;
    k.c.text_contrast = spec.primary_ink;
    k.c.text_inverse = spec.primary_ink;
    k.c.text_accent = spec.accent_ink;

    k.c.icon_base = spec.ink;
    k.c.icon_muted = spec.ink_muted;
    k.c.icon_faint = spec.ink_faint;
    k.c.icon_contrast = spec.primary_ink;
    k.c.icon_inverse = spec.primary_ink;
    k.c.icon_accent = spec.accent_ink;

    k.c.submit_fg = spec.accent_on;
    k.c.submit_icon = spec.accent_on;
    k.c.knob = if spec.dark { srgb(0xf4f4f6) } else { srgb(0xffffff) };
    k.c.knob_on = spec.accent_on;

    k.c.border_muted = mix_srgb(spec.bg_panel, spec.border, 0.7);
    k.c.border_base = spec.border;
    k.c.border_strong = spec.border_strong;
    k.c.border_focus = spec.focus;

    let ink_hover = rune::theme::for_blend(spec.ink.alpha(if spec.dark { 0.08 } else { 0.055 }), spec.bg_panel);
    let ink_press = rune::theme::for_blend(spec.ink.alpha(if spec.dark { 0.14 } else { 0.10 }), spec.bg_panel);
    k.c.hover = ink_hover;
    k.c.pressed = ink_press;

    k.c.success = spec.status.success.over(card);
    k.c.warning = spec.status.warning.over(card);
    k.c.danger = spec.status.danger.over(card);
    k.c.info = spec.status.info.over(card);

    // Apply direction's own radii & typography families onto the kit.
    k.radius = spec.radii.kit();
    let tv = spec.type_voice;
    let body_fam = tv.body_family;
    let sc = tv.scale;
    k.ty.ui = TextStyle { family: body_fam, size: (13.0 * sc).round(), ..k.ty.ui };
    k.ty.ui_medium = TextStyle { family: body_fam, size: (13.0 * sc).round(), ..k.ty.ui_medium };
    k.ty.ui_compact = TextStyle { family: body_fam, size: (13.0 * sc).round(), ..k.ty.ui_compact };
    k.ty.small = TextStyle { family: body_fam, size: (11.0 * sc).round(), ..k.ty.small };
    k.ty.small_medium = TextStyle { family: body_fam, size: (11.0 * sc).round(), ..k.ty.small_medium };
    k.ty.body = TextStyle { family: body_fam, size: (14.0 * sc).round(), ..k.ty.body };
    k.ty.body_medium = TextStyle { family: tv.display_family, size: (14.5 * sc).round(), weight: tv.display_weight.min(650.0), ..k.ty.body_medium };
    k.ty.mono = TextStyle { family: tv.mono_family, size: (12.0 * sc).round(), ..k.ty.mono };

    k.metrics.checkbox = Some(rune_kit::CheckboxColors {
        fill: spec.accent,
        border: spec.accent,
        mark: spec.accent_on,
        ..rune_kit::CheckboxColors::kit(&k)
    });

    let metrics = density.metrics();
    k.segments_fit_labels = true;
    let segmented = k.metrics.segmented.unwrap_or_else(|| rune_kit::SegmentedMetrics::kit(&k));
    k.metrics.segmented = Some(rune_kit::SegmentedMetrics { padding_x: metrics.segment_px, ..segmented });

    let mut buttons = k.metrics.button.unwrap_or_else(|| rune_kit::ButtonMetrics::kit(&k));
    buttons.large.padding_x = 12.0;
    buttons.large.radius = spec.radii.md;
    k.metrics.button = Some(buttons);

    crate::button::retune_kit(&mut k, spec);

    k.popover_escape = true;
    let overlay = spec.motion.overlay_springs();
    let disclosure = spec.motion.disclosure_springs();
    k.motion.control = overlay.enter;
    k.motion.overlay = overlay.enter;
    k.motion.disclosure = disclosure.enter;
    k.motion = k.motion.hover_motion(Anim::INSTANT, Curve::tween(0.10, Easing::EASE_OUT));
    k.motion = k.motion.press_motion(motion::POP_PRESS.enter, motion::POP_PRESS.exit);
    k
}

/// Semantic role for status copy, pills, callouts, and dots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tone {
    #[default]
    Muted,
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

const UI_TRACKING: f32 = -0.04;
const MICRO_TRACKING: f32 = 0.04;
pub const SECTION_LABEL_LINE: f32 = 16.0;

/// Everything a component needs to paint itself in the active [`DirectionTheme`], appearance,
/// density, display scale, responsive breakpoint, and motion preference.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub theme: DirectionTheme,
    pub spec: &'static ThemeSpec,
    pub k: &'static Kit,
    pub m: Metrics,
    pub density: Density,
    /// One device pixel, in points.
    pub hair: f32,
    pub layout: ShellLayout,
    pub reduced_motion: bool,
}

impl Paint {
    /// Constructs a [`Paint`] for a specific [`DirectionTheme`], appearance, density, and scale.
    pub fn themed(theme: DirectionTheme, dark: bool, density: Density, scale: f32) -> Self {
        let scale = if scale > 0.0 { scale } else { 1.0 };
        let spec = theme.spec(dark);
        let mut m = density.metrics();
        m.radii = spec.radii;
        Self {
            theme,
            spec,
            k: kit_for(theme, dark, density),
            m,
            density,
            hair: 1.0 / scale,
            layout: ShellLayout::default(),
            reduced_motion: false,
        }
    }

    /// Constructs a [`Paint`] using the default direction theme.
    pub fn new(dark: bool, density: Density, scale: f32) -> Self {
        Self::themed(DirectionTheme::default(), dark, density, scale)
    }

    /// Preferred entry point inside a Rune view with an explicit [`DirectionTheme`].
    pub fn from_cx_themed<S>(cx: &rune::Cx<S>, theme: DirectionTheme, dark: Option<bool>, density: Density) -> Self {
        let dark = dark.unwrap_or_else(|| cx.system_dark());
        let mut p = Self::themed(theme, dark, density, cx.env().scale);
        p.layout = ShellLayout::measure(cx);
        p.reduced_motion = cx.is_reduced_motion();
        p
    }

    /// Entry point using the default direction theme.
    pub fn from_cx<S>(cx: &rune::Cx<S>, dark: Option<bool>, density: Density) -> Self {
        Self::from_cx_themed(cx, DirectionTheme::default(), dark, density)
    }

    pub fn with_layout(mut self, layout: ShellLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn with_reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced_motion = reduced;
        self
    }

    pub fn dark(self) -> bool {
        self.spec.dark
    }

    /// Applies the active theme's corner curvature (`continuous_corners` for studio/glossy/organic
    /// themes, geometric sharp/circular corners for brutalist/retro/pixel/technical themes).
    pub fn corner(self, el: El, radius: f32) -> El {
        let el = el.radius(radius);
        if self.spec.continuous_corners && radius > 0.0 { el.continuous_corners() } else { el }
    }

    /// Pane title and modal title: respects the active direction's display font family, weight & tracking.
    pub fn title(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle {
            family: tv.display_family,
            size: (15.0 * tv.scale).round(),
            weight: tv.display_weight.min(680.0),
            line_height: 21.0,
            tracking: tv.display_tracking * 0.5,
            ..self.k.ty.body_medium
        }
    }

    /// Section label above a card, and a row's value.
    pub fn label(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle {
            family: tv.body_family,
            size: if tv.label_uppercase { (11.0 * tv.scale).round() } else { (12.5 * tv.scale).round() },
            weight: if tv.label_uppercase { 620.0 } else { 540.0 },
            line_height: SECTION_LABEL_LINE,
            tracking: tv.label_tracking,
            ..self.k.ty.ui_medium
        }
    }

    /// Row title, sidebar item and pressable row.
    pub fn row_title(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle { family: tv.body_family, tracking: UI_TRACKING, ..self.k.ty.ui }
    }

    /// Button label, tile figure, emphasized copy.
    pub fn strong(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle {
            family: tv.body_family,
            weight: if tv.display_weight >= 700.0 { 620.0 } else { 540.0 },
            tracking: UI_TRACKING,
            ..self.k.ty.ui_medium
        }
    }

    /// Row description, note, and secondary copy.
    pub fn description(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle::new((12.0 * tv.scale).round(), 440.0).family(tv.body_family).lh(16.0).tracking(0.0)
    }

    /// Label accessory, sidebar foot, timestamps, and captions.
    pub fn meta(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle {
            family: if tv.italic_meta { SERIF } else { tv.body_family },
            italic: tv.italic_meta,
            size: if tv.italic_meta { (12.0 * tv.scale).round() } else { self.k.ty.small.size },
            tracking: MICRO_TRACKING,
            ..self.k.ty.small
        }
    }

    /// Count or tag inside a chip or badge.
    pub fn tag(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle {
            family: if tv.label_uppercase { tv.mono_family } else { tv.body_family },
            tracking: if tv.label_uppercase { 0.45 } else { MICRO_TRACKING },
            ..self.k.ty.small_medium
        }
    }

    /// User-content title and headline number.
    pub fn display(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle::new((18.0 * tv.scale).round(), tv.display_weight)
            .family(tv.display_family)
            .lh(24.0)
            .tracking(tv.display_tracking)
    }

    /// Document or hero headline leading its own column.
    pub fn headline(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle::new((22.0 * tv.scale).round(), tv.display_weight)
            .family(tv.display_family)
            .lh(28.0)
            .tracking(tv.display_tracking * 1.4)
    }

    /// Monospace copy (code, timestamps, IDs).
    pub fn mono(self) -> TextStyle {
        self.k.ty.mono
    }

    /// Explicit serif reading style (always uses bundled Source Serif 4).
    pub fn serif(self, size: f32, weight: f32, lh: f32) -> TextStyle {
        TextStyle::new(size, weight).family(SERIF).lh(lh)
    }

    /// Explicit italic serif accent style (Source Serif 4 Italic).
    pub fn serif_italic(self, size: f32, lh: f32) -> TextStyle {
        TextStyle { italic: true, ..TextStyle::new(size, 400.0).family(SERIF).lh(lh) }
    }

    /// Tabular figures, for numbers that change in place or align in columns.
    pub fn tabular(self, style: TextStyle) -> TextStyle {
        style.features("'tnum' 1")
    }

    /// Transforms a section label string according to the active theme's casing preference.
    pub fn format_label(self, raw: &str) -> String {
        if self.spec.type_voice.label_uppercase { raw.to_uppercase() } else { raw.to_owned() }
    }

    pub fn text(self) -> Color {
        self.spec.ink
    }
    pub fn muted(self) -> Color {
        self.spec.ink_muted
    }
    pub fn faint(self) -> Color {
        self.spec.ink_faint
    }
    #[allow(clippy::misnamed_getters)]
    pub fn accent(self) -> Color {
        self.spec.accent_ink
    }
    pub fn accent_fill(self) -> Color {
        self.spec.accent
    }
    pub fn accent_on(self) -> Color {
        self.spec.accent_on
    }
    pub fn success(self) -> Color {
        self.k.c.success.fg
    }
    pub fn warning(self) -> Color {
        self.k.c.warning.fg
    }
    pub fn danger(self) -> Color {
        self.k.c.danger.fg
    }

    pub fn tone(self, tone: Tone) -> Color {
        match tone {
            Tone::Muted => self.muted(),
            Tone::Neutral => self.text(),
            Tone::Accent => self.accent(),
            Tone::Success => self.success(),
            Tone::Warning => self.warning(),
            Tone::Danger => self.danger(),
        }
    }

    pub fn tone_mark(self, tone: Tone) -> Color {
        let c = &self.k.c;
        match tone {
            Tone::Muted => c.icon_faint,
            Tone::Neutral => c.icon_base,
            Tone::Accent => self.spec.accent,
            Tone::Success => c.success.icon,
            Tone::Warning => c.warning.icon,
            Tone::Danger => c.danger.icon,
        }
    }

    pub fn state(self, tone: Tone) -> Option<StateColors> {
        let c = &self.k.c;
        match tone {
            Tone::Accent => Some(c.info),
            Tone::Success => Some(c.success),
            Tone::Warning => Some(c.warning),
            Tone::Danger => Some(c.danger),
            Tone::Muted | Tone::Neutral => None,
        }
    }

    pub fn panel_ring(self) -> Color {
        self.spec.border
    }

    pub fn panel_shadow(self) -> Color {
        self.spec.shadow_color.alpha(if self.dark() { 0.32 } else { 0.08 })
    }

    pub fn section_label(self, title: &str) -> El {
        text(self.format_label(title))
            .key("section-label")
            .role("heading")
            .level(2)
            .font(self.label())
            .color(self.muted())
    }

    pub fn surface(self, element: El) -> El {
        surface::apply(element, self, SurfaceLevel::Card, self.m.radii.lg)
    }

    pub fn dot(self, tone: Tone) -> El {
        let r = if self.m.radii.xs == 0.0 && matches!(self.spec.surface_style, SurfaceStyle::PixelStep) {
            0.0
        } else {
            self.m.dot / 2.0
        };
        rune::el()
            .key("dot")
            .size(self.m.dot, self.m.dot)
            .radius(r)
            .fill(self.tone_mark(tone))
            .a11y_hidden()
    }

    pub fn pulsing_dot(self, tone: Tone) -> El {
        self.dot(tone).looping(PULSE)
    }
}

const PULSE: rune::LoopSpec = rune::LoopSpec::opacity(2.0, 0.0, 1.0, 0.45);

#[cfg(test)]
#[path = "theme_tests.rs"]
mod tests;
