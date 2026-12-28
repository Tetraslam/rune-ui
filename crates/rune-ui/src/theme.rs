//! The theme engine: [`DirectionTheme`], [`ThemeSpec`], [`Density`], cached [`Kit`] per
//! `(DirectionTheme, dark, Density, blend_mode)`, and [`Paint`] passed to every component.

mod directions;
mod profiles;
mod spec;

use std::sync::OnceLock;

use rune::tok::Family;
use rune::{Anim, Color, Curve, Easing, El, TextStyle};
use rune_kit::{Kit, PaletteFocus, PaletteSeed, Radius, StateColors};

use crate::color::{mix_srgb, srgb};

use crate::motion;
use crate::surface::{self, SurfaceLevel};

pub use directions::{ComputahAccent, DirectionTheme, SpecimenPalette, THEME_COUNT};
pub use profiles::{COMPACT, ROOMY, STANDARD};
pub use spec::{
    Atmosphere, BadgeStyle, Block, ChartStyle, DirectionCategory, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Lead, Marker, Material, MotionProfile, NavMark,
    Selection, SurfaceStyle, TabStyle, ThemeDraft, ThemeSpec, TypeVoice,
};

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
    resolve(theme, dark, density, SpecimenPalette::default(), ComputahAccent::default()).1
}

// A specimen is a complete appearance. Index both caches by the same recipe so a
// palette change cannot leave kit controls in the previous palette's colors.
fn resolve(theme: DirectionTheme, dark: bool, density: Density, palette: SpecimenPalette, accent: ComputahAccent) -> (&'static ThemeSpec, &'static Kit) {
    const fn empty_slot() -> KitSlot { [const { [const { OnceLock::new() }; 2] }; 3] }
    static DIRECTIONS: [[KitSlot; 2]; THEME_COUNT] = [const { [const { empty_slot() }; 2] }; THEME_COUNT];
    static PALETTES: [KitSlot; SpecimenPalette::ALL.len()] = [const { empty_slot() }; SpecimenPalette::ALL.len()];
    static HIGHLIGHTS: [[KitSlot; 2]; ComputahAccent::ALL.len()] = [const { [const { empty_slot() }; 2] }; ComputahAccent::ALL.len()];
    let (spec, slots) = if theme == DirectionTheme::Computah {
        (accent.spec(dark), &HIGHLIGHTS[accent as usize][usize::from(dark)])
    } else if theme == DirectionTheme::Specimen {
        let palette = palette.for_dark(dark);
        (ThemeSpec::for_specimen_palette(palette), &PALETTES[palette.index()])
    } else {
        (theme.spec(dark), &DIRECTIONS[theme.index()][usize::from(dark)])
    };
    let slot = &slots[density.index()][usize::from(rune::theme::blends_srgb())];
    (spec, slot.get_or_init(|| Box::new(build_kit(spec, density))).as_ref())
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
    // A veil of the field's paper quiets the pattern without turning mineral
    // white into gray or the deep blue ground into dead black.
    if spec.atmosphere == Atmosphere::Warp {
        k.c.scrim = spec.bg_window.alpha(if spec.dark { 0.55 } else { 0.32 });
    }
    k.c.layer_01 = spec.bg_card;
    k.c.layer_02 = spec.bg_control;
    k.c.layer_03 = mix_srgb(spec.bg_control, spec.ink, 0.06);
    // The off track of a switch is drawn in this layer. It has to be seen as a track against
    // the card it sits on in every direction, so it goes toward the ink until it is.
    k.c.layer_04 = [0.12, 0.18, 0.24, 0.30, 0.38]
        .into_iter()
        .map(|t| mix_srgb(spec.bg_control, spec.ink, t))
        .find(|&c| crate::color::wcag(c, spec.bg_card) >= 1.55)
        .unwrap_or_else(|| mix_srgb(spec.bg_control, spec.ink, 0.38));
    k.c.bg_button_neutral = spec.bg_control;
    k.c.bg_contrast = spec.primary_fill;
    k.c.bg_inverse = spec.primary_fill;
    k.c.bg_icon_button_contrast = spec.primary_fill;
    // A switch that is on is a control in use, not a signal: it takes the primary action's
    // fill. The accent stays for what is live, unread or yours.
    // Where the primary fill would not show against the page (a grey push button on grey), the
    // accent says it instead.
    let on_fill = if crate::color::wcag(spec.primary_fill, spec.bg_card) >= 3.0 { spec.primary_fill } else { spec.accent };
    k.c.bg_accent = on_fill;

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
    // A switch's knob stays the knob's own white unless it would vanish against the accent.
    k.c.knob_on = if crate::color::wcag(k.c.knob, on_fill) >= 1.6 { k.c.knob } else { spec.primary_ink };

    k.c.border_muted = mix_srgb(spec.bg_panel, spec.border, 0.7);
    k.c.border_base = spec.border;
    k.c.border_strong = spec.border_strong;
    k.c.border_focus = spec.focus;

    let ink_hover = rune::theme::for_blend(spec.ink.alpha(if spec.dark { 0.08 } else { 0.055 }), spec.bg_panel);
    let ink_press = rune::theme::for_blend(spec.ink.alpha(if spec.dark { 0.14 } else { 0.12 }), spec.bg_panel);
    k.c.hover = ink_hover;
    k.c.pressed = ink_press;

    k.c.success = spec.status.success.over(card);
    k.c.warning = spec.status.warning.over(card);
    k.c.danger = spec.status.danger.over(card);
    k.c.info = spec.status.info.over(card);

    // Apply direction's own radii & typography families onto the kit.
    k.radius = spec.radii.kit();
    let tv = spec.type_voice;
    let body = |base: TextStyle, points: f32, weight: f32| TextStyle {
        family: tv.body_family,
        size: tv.size(points),
        weight,
        tracking: tv.body_tracking,
        features: features(tv.body_family),
        ..base
    };
    k.ty.ui = body(k.ty.ui, 13.0, tv.body_weight);
    k.ty.ui_medium = body(k.ty.ui_medium, 13.0, tv.strong_weight);
    k.ty.ui_compact = body(k.ty.ui_compact, 13.0, tv.body_weight);
    k.ty.small = body(k.ty.small, 11.0, tv.body_weight);
    k.ty.small_medium = body(k.ty.small_medium, 11.0, tv.strong_weight);
    k.ty.body = body(k.ty.body, 14.0, tv.body_weight);
    k.ty.body_medium = body(k.ty.body_medium, 14.0, tv.strong_weight);
    k.ty.mono = TextStyle { family: tv.mono_family, features: "'tnum' 1", size: tv.size(12.0), ..k.ty.mono };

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
    buttons.large.radius = spec.button_radius.unwrap_or(spec.radii.md);
    k.metrics.button = Some(buttons);

    crate::button::retune_kit(&mut k, spec);

    k.popover_escape = true;
    let overlay = spec.motion.overlay_springs();
    let disclosure = spec.motion.disclosure_springs();
    k.motion.control = overlay.enter;
    k.motion.overlay = overlay.enter;
    k.motion.disclosure = disclosure.enter;
    let hover_out = spec.motion.hover_out();
    k.motion = if hover_out > 0.0 {
        k.motion.hover_motion(Anim::INSTANT, Curve::tween(hover_out, Easing::EASE_OUT))
    } else {
        k.motion.hover_motion(Anim::INSTANT, Anim::INSTANT)
    };
    let press = if spec.motion == MotionProfile::Instant { overlay } else { motion::POP_PRESS };
    k.motion = k.motion.press_motion(press.enter, press.exit);
    k
}

/// Chains [`Paint::corner`]: `el.rounded_for(p, radius)` rounds `el` the way the direction does.
pub trait Corners {
    fn rounded_for(self, p: Paint, radius: f32) -> El;
}

impl Corners for El {
    fn rounded_for(self, p: Paint, radius: f32) -> El {
        p.corner(self, radius)
    }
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

fn features(family: Family) -> &'static str {
    match family {
        Family::Sans => "'calt' 1, 'ss03' 1",
        Family::Mono => "'tnum' 1",
        _ => "",
    }
}
const MICRO_TRACKING: f32 = 0.04;
/// Captions sit a size under the body; a hair of tracking keeps them open.
const META_TRACKING: f32 = 0.01;
pub const SECTION_LABEL_LINE: f32 = 16.0;

/// Everything a component needs to paint itself in the active [`DirectionTheme`], appearance,
/// density, display scale, responsive breakpoint, and motion preference.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub(crate) field_clock: Option<(u64, bool)>,
    /// Active backend for renderer-specific fallback art. Context-free paints assume GPU.
    pub renderer: rune::RendererKind,
    pub theme: DirectionTheme,
    pub spec: &'static ThemeSpec,
    pub k: &'static Kit,
    pub ink2: Color,
    pub ink3: Color,
    /// Decorative ink, never for reading text.
    pub ink4: Color,
    pub line: Color,
    pub edge: Color,
    pub shadow: Color,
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
        Self::themed_with_palette(theme, dark, density, scale, SpecimenPalette::default())
    }

    /// Use the preferred specimen or its nearest relative in the requested appearance.
    pub fn themed_with_palette(theme: DirectionTheme, dark: bool, density: Density, scale: f32, palette: SpecimenPalette) -> Self {
        Self::themed_with_inks(theme, dark, density, scale, palette, ComputahAccent::default())
    }

    fn themed_with_inks(theme: DirectionTheme, dark: bool, density: Density, scale: f32, palette: SpecimenPalette, accent: ComputahAccent) -> Self {
        let scale = if scale > 0.0 { scale } else { 1.0 };
        let (spec, k) = resolve(theme, dark, density, palette, accent);
        let mut m = density.metrics();
        m.radii = spec.radii;
        Self {
            field_clock: None,
            theme,
            spec,
            k,
            ink2: spec.ink_muted,
            ink3: if theme == DirectionTheme::Studio { srgb(if dark { 0x8b8881 } else { 0x7b7e87 }) } else { spec.ink_faint },
            ink4: spec.ink_ghost,
            line: if theme == DirectionTheme::Editorial { spec.ink.alpha(0.11) } else if theme == DirectionTheme::Studio { spec.ink.alpha(if dark { 0.07 } else { 0.075 }) } else { spec.border },
            edge: if theme == DirectionTheme::Studio { spec.ink.alpha(if dark { 0.09 } else { 0.10 }) } else { spec.border_strong },
            shadow: spec.shadow_color,
            renderer: rune::RendererKind::Gpu,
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
        Self::from_cx_with_palette(cx, theme, Some(dark), density, SpecimenPalette::default())
    }

    pub fn from_cx_with_palette<S>(cx: &rune::Cx<S>, theme: DirectionTheme, dark: Option<bool>, density: Density, palette: SpecimenPalette) -> Self {
        Self::from_cx_with_inks(cx, theme, dark, density, palette, ComputahAccent::default())
    }

    pub(crate) fn from_cx_with_inks<S>(cx: &rune::Cx<S>, theme: DirectionTheme, dark: Option<bool>, density: Density, palette: SpecimenPalette, accent: ComputahAccent) -> Self {
        let mut p = Self::themed_with_inks(theme, dark.unwrap_or_else(|| cx.system_dark()), density, cx.env().scale, palette, accent);
        p.layout = ShellLayout::measure(cx);
        p.renderer = cx.renderer_kind();
        p.reduced_motion = cx.is_reduced_motion();
        p
    }

    /// Entry point using the default direction theme.
    pub fn from_cx<S>(cx: &rune::Cx<S>, dark: Option<bool>, density: Density) -> Self {
        Self::from_cx_themed(cx, DirectionTheme::default(), dark, density)
    }

    /// Stable category ink, independent of which command or row is highlighted.
    pub fn categorical_ink(self, index: usize) -> Color {
        let inks = ComputahAccent::ALL;
        srgb(inks[index % inks.len()].rgb(self.dark()))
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

    /// `radius` as this direction rounds it: nothing in a square direction, capped a little
    /// past the direction's largest corner otherwise, so a control cut for a soft theme never
    /// arrives rounder than the surfaces around it.
    pub fn round(self, radius: f32) -> f32 {
        if matches!(self.theme, DirectionTheme::Drafting | DirectionTheme::Editorial) { return radius.clamp(0., 2.); }
        let xl = self.spec.radii.xl;
        if xl <= 0.0 || radius <= 0.0 { 0.0 } else { radius.min((xl * 1.25).max(xl + 2.0)) }
    }

    /// Applies the active direction’s continuous or geometric corners.
    pub fn corner(self, el: El, radius: f32) -> El {
        let radius = self.round(radius);
        let el = el.radius(radius);
        if self.spec.continuous_corners && radius > 0.0 { el.continuous_corners() } else { el }
    }

    fn display_face(self, points: f32, line: f32) -> TextStyle {
        let tv = self.spec.type_voice;
        let size = tv.display_size(points);
        TextStyle {
            features: features(tv.display_family),
            italic: tv.display_italic,
            variations: if self.theme == DirectionTheme::Editorial && tv.display_variations.is_empty() {
                if size > 22. { "'opsz' 28" } else { "'opsz' 18" }
            } else { tv.display_variations },
            ..TextStyle::new(size, tv.display_weight)
                .family(tv.display_family)
                .lh((line * size / points).round().max(size + 2.0))
                .tracking(tv.display_tracking * size / 18.0)
        }
    }

    /// The display face's casing applied to `raw` (capitals for directions that title in them).
    pub fn format_title(self, raw: &str) -> String {
        let cased = if self.spec.type_voice.display_upper { raw.to_uppercase() } else { raw.to_owned() };
        // A plain-text document titles itself the way it heads everything else.
        if self.spec.idiom.label == LabelStyle::Markdown { format!("# {cased}") } else { cased }
    }

    /// Pane title and modal title, in the direction's display face.
    pub fn title(self) -> TextStyle {
        self.display_face(15.0, 21.0)
    }

    /// Section label above a card, and a row's value.
    pub fn label(self) -> TextStyle {
        let tv = self.spec.type_voice;
        let base = if tv.label_uppercase { 11.0 } else { 12.5 };
        let size = if tv.snap > 0.0 { tv.size(base) } else { (base * tv.scale * tv.label_scale).round() };
        TextStyle {
            features: features(tv.label_family),
            italic: tv.label_italic,
            ..TextStyle::new(size, tv.label_weight)
                .family(tv.label_family)
                .lh(SECTION_LABEL_LINE.max(size + 3.0))
                .tracking(tv.label_tracking)
        }
    }

    /// Row title, sidebar item and pressable row.
    pub fn row_title(self) -> TextStyle {
        self.k.ty.ui
    }

    /// Button label, tile figure, emphasized copy.
    pub fn strong(self) -> TextStyle {
        self.k.ty.ui_medium
    }

    /// Row description, note, and secondary copy.
    pub fn description(self) -> TextStyle {
        if self.theme == DirectionTheme::Editorial {
            return TextStyle { italic: true, variations: "'opsz' 14", ..TextStyle::new(14., 430.).family(crate::fonts::SERIF).lh(18.) };
        }
        let tv = self.spec.type_voice;
        let size = tv.size(12.0);
        TextStyle::new(size, tv.body_weight).features(features(tv.body_family)).family(tv.body_family).lh((size * 1.36).round()).tracking(0.0)
    }

    /// Label accessory, sidebar foot, timestamps, and captions.
    pub fn meta(self) -> TextStyle {
        let tv = self.spec.type_voice;
        let size = if tv.snap > 0.0 { tv.size(11.0) } else { (11.0 * tv.scale * tv.meta_scale).round() };
        TextStyle::new(size, tv.body_weight).features(features(tv.meta_family)).family(tv.meta_family).lh((size * 1.36).round()).tracking(META_TRACKING)
    }

    /// Count or tag inside a chip or badge.
    pub fn tag(self) -> TextStyle {
        let tv = self.spec.type_voice;
        if !tv.label_uppercase {
            return TextStyle { tracking: MICRO_TRACKING, ..self.k.ty.small_medium };
        }
        // Directions that label in capitals tag in the same face, a size under the label.
        let size = if tv.snap > 0.0 { tv.size(11.0) } else { (10.5 * tv.scale * tv.label_scale).round().max(9.0) };
        TextStyle {
            family: tv.label_family,
            size,
            weight: tv.label_weight.max(500.0),
            italic: tv.label_italic,
            tracking: tv.label_tracking * 0.6,
            ..self.k.ty.small_medium
        }
    }

    /// User-content title and headline number.
    pub fn display(self) -> TextStyle {
        self.display_face(18.0, 24.0)
    }

    /// Document or hero headline leading its own column.
    pub fn headline(self) -> TextStyle {
        let face = self.display_face(22.0, 28.0);
        if self.theme == DirectionTheme::Editorial { face.tracking(-0.45) } else { face }
    }

    /// Long-form content: the face, size and leading the direction reads in.
    pub fn reading(self) -> TextStyle {
        let tv = self.spec.type_voice;
        TextStyle {
            features: features(tv.reading_family),
            variations: if self.theme == DirectionTheme::Editorial { "'opsz' 16" } else { "" },
            ..TextStyle::new(tv.reading_size, tv.body_weight.min(440.0)).family(tv.reading_family).lh(tv.reading_leading)
        }
    }

    /// Monospace copy (code, timestamps, IDs).
    pub fn mono(self) -> TextStyle {
        self.k.ty.mono
    }

    /// Tabular figures, for numbers that change in place or align in columns.
    pub fn tabular(self, style: TextStyle) -> TextStyle {
        style.features(if style.family == Family::Sans { "'tnum' 1, 'calt' 1, 'ss03' 1" } else { "'tnum' 1" })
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

    /// Four luminance- and chroma-separated data-series colors for charts, stacked bars, and
    /// diagrams across every direction.
    pub fn data_ramp(self) -> [Color; 4] {
        use crate::color::luminance;
        let colors = [self.accent(), self.spec.status.warning.signal, self.text(), self.spec.status.success.signal];
        let levels = if self.dark() {
            [0.40, 0.62, 0.87, 0.16]
        } else {
            [0.13, 0.47, 0.022, 0.275]
        };
        std::array::from_fn(|i| {
            let c = colors[i];
            let y = levels[i];
            let src = luminance(c);
            let (base, t) = if y > src {
                (1.0, (y - src) / (1.0 - src))
            } else {
                (0.0, (src - y) / src.max(f32::EPSILON))
            };
            Color {
                r: c.r + (base - c.r) * t,
                g: c.g + (base - c.g) * t,
                b: c.b + (base - c.b) * t,
                a: 1.0,
            }
        })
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

    /// The ink a section label takes in this direction.
    pub fn label_ink(self) -> Color {
        match self.spec.idiom.label_ink {
            LabelInk::Muted => self.muted(),
            LabelInk::Ink => self.text(),
            LabelInk::Accent => self.accent(),
        }
    }

    /// A section label in the direction's own form: plain, ruled, bracketed, banded, boxed.
    pub fn section_label(self, title: &str) -> El {
        crate::ornament::section_label(self, "section-label", title, 2)
    }

    /// A divider across its parent, ruled the way the direction rules things.
    pub fn divider(self) -> El {
        crate::ornament::divider(self, "divider")
    }

    pub fn surface(self, element: El) -> El {
        surface::apply(element, self, SurfaceLevel::Card, self.m.radii.lg)
    }

    pub fn dot(self, tone: Tone) -> El {
        let r = if self.m.radii.md == 0.0 && !matches!(self.spec.idiom.marker, Marker::Dot | Marker::Ring) {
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

}

#[cfg(test)]
#[path = "theme_tests.rs"]
mod tests;
