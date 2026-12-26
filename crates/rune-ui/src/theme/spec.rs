//! Theme token schema: surfaces, inks, borders, radii, elevation physics, typography voice,
//! and motion profile for every design direction in both Light and Dark appearances.

use rune::tok::Family;
use rune::{Color, Spring, SpringPair};

use crate::color::{Role, StatusPalette, mix_srgb, srgb};
use crate::material::{Print, Texture};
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

    /// One word, for a caption beside a direction's name.
    pub const fn short(self) -> &'static str {
        match self {
            Self::Editorial => "Editorial",
            Self::Technical => "Technical",
            Self::Modernist => "Modernist",
            Self::Atmospheric => "Atmospheric",
            Self::Expressive => "Expressive",
            Self::Retro => "Retro",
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
    /// A quick arrival with a little overshoot, and a clean exit (Kinetic Menu, Memphis,
    /// Neobrutalism): the one profile whose enter and exit differ in character.
    Lively,
}

impl MotionProfile {
    pub const fn overlay_springs(self) -> SpringPair {
        match self {
            Self::Studio => SpringPair::new(Spring::new(0.22, 0.0), Spring::new(0.15, 0.0)),
            Self::Snappy => SpringPair::new(Spring::new(0.14, 0.0), Spring::new(0.10, 0.0)),
            Self::Instant => SpringPair::new(Spring::NONE, Spring::NONE),
            Self::Dreamy => SpringPair::new(Spring::new(0.32, 0.0), Spring::new(0.24, 0.0)),
            Self::Lively => SpringPair::new(Spring::new(0.26, 0.22), Spring::new(0.12, 0.0)),
        }
    }

    pub const fn disclosure_springs(self) -> SpringPair {
        match self {
            Self::Studio => SpringPair::new(Spring::new(0.20, 0.0), Spring::new(0.15, 0.0)),
            Self::Snappy => SpringPair::new(Spring::new(0.14, 0.0), Spring::new(0.10, 0.0)),
            Self::Instant => SpringPair::new(Spring::NONE, Spring::NONE),
            Self::Dreamy => SpringPair::new(Spring::new(0.28, 0.0), Spring::new(0.22, 0.0)),
            Self::Lively => SpringPair::new(Spring::new(0.24, 0.18), Spring::new(0.12, 0.0)),
        }
    }

    /// How far a pressed control gives. Hard-cut directions do not scale; their press is a
    /// change of state (a sunken bevel, a shadow closing), not a squeeze.
    pub const fn press_scale(self) -> f32 {
        match self {
            Self::Studio => 0.97,
            Self::Snappy => 0.96,
            Self::Instant => 1.0,
            Self::Dreamy => 0.975,
            Self::Lively => 0.95,
        }
    }

    /// How long a hover takes to leave, in seconds.
    pub const fn hover_out(self) -> f32 {
        match self {
            Self::Studio => 0.10,
            Self::Snappy => 0.07,
            Self::Instant => 0.0,
            Self::Dreamy => 0.18,
            Self::Lively => 0.08,
        }
    }
}

/// Typographic personality for a direction: which faces set titles, body, labels, captions and
/// long reading, at what weight, case and spacing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeVoice {
    pub display_family: Family,
    pub display_weight: f32,
    /// Tracking in points at the 18-point display size; other display sizes scale it.
    pub display_tracking: f32,
    pub display_italic: bool,
    /// Titles set in capitals.
    pub display_upper: bool,
    /// Size multiplier for titles and headlines (condensed and inscriptional faces set larger).
    pub display_scale: f32,
    pub display_variations: &'static str,
    pub body_family: Family,
    pub body_weight: f32,
    pub strong_weight: f32,
    pub body_tracking: f32,
    pub mono_family: Family,
    pub label_family: Family,
    pub label_weight: f32,
    pub label_uppercase: bool,
    pub label_tracking: f32,
    pub label_italic: bool,
    /// Size multiplier for labels (script and square faces need their own).
    pub label_scale: f32,
    pub meta_family: Family,
    pub meta_scale: f32,
    /// The face long-form content reads in, its size and its line height.
    pub reading_family: Family,
    pub reading_size: f32,
    pub reading_leading: f32,
    /// Size multiplier for every UI role.
    pub scale: f32,
    /// A pixel face's native size: every role snaps to this or twice this. `0.0` for outlines.
    pub snap: f32,
}

impl TypeVoice {
    /// Inter throughout, CommitMono for figures: the neutral base every other voice edits.
    pub const fn new() -> Self {
        Self {
            display_family: Family::Sans,
            display_weight: 620.0,
            display_tracking: -0.22,
            display_italic: false,
            display_upper: false,
            display_scale: 1.0,
            display_variations: "",
            body_family: Family::Sans,
            body_weight: 440.0,
            strong_weight: 560.0,
            body_tracking: -0.04,
            mono_family: Family::Mono,
            label_family: Family::Sans,
            label_weight: 540.0,
            label_uppercase: false,
            label_tracking: 0.02,
            label_italic: false,
            label_scale: 1.0,
            meta_family: Family::Sans,
            meta_scale: 1.0,
            reading_family: Family::Sans,
            reading_size: 14.0,
            reading_leading: 22.0,
            scale: 1.0,
            snap: 0.0,
        }
    }

    /// Titles in `family` at `weight`, tracked `tracking` points at 18.
    pub const fn display(self, family: Family, weight: f32, tracking: f32) -> Self {
        Self { display_family: family, display_weight: weight, display_tracking: tracking, ..self }
    }

    pub const fn display_italic(self) -> Self {
        Self { display_italic: true, ..self }
    }

    pub const fn display_upper(self) -> Self {
        Self { display_upper: true, ..self }
    }

    pub const fn display_scale(self, scale: f32) -> Self {
        Self { display_scale: scale, ..self }
    }

    pub const fn display_variations(self, variations: &'static str) -> Self {
        Self { display_variations: variations, ..self }
    }

    /// UI copy in `family`, regular at `weight` and emphasised at `strong`.
    pub const fn body(self, family: Family, weight: f32, strong: f32) -> Self {
        Self { body_family: family, body_weight: weight, strong_weight: strong, ..self }
    }

    pub const fn body_tracking(self, tracking: f32) -> Self {
        Self { body_tracking: tracking, ..self }
    }

    pub const fn mono(self, family: Family) -> Self {
        Self { mono_family: family, ..self }
    }

    /// Section labels in `family` at `weight`, tracked `tracking` points.
    pub const fn label(self, family: Family, weight: f32, tracking: f32) -> Self {
        Self { label_family: family, label_weight: weight, label_tracking: tracking, ..self }
    }

    pub const fn label_upper(self) -> Self {
        Self { label_uppercase: true, ..self }
    }

    pub const fn label_italic(self) -> Self {
        Self { label_italic: true, ..self }
    }

    pub const fn label_scale(self, scale: f32) -> Self {
        Self { label_scale: scale, ..self }
    }

    pub const fn meta_scale(self, scale: f32) -> Self {
        Self { meta_scale: scale, ..self }
    }

    /// Captions and timestamps in `family`. They are always upright: figures and dates are
    /// data, and an italic there is decoration.
    pub const fn meta(self, family: Family) -> Self {
        Self { meta_family: family, ..self }
    }

    /// Long-form content in `family` at `size` on `leading`.
    pub const fn reading(self, family: Family, size: f32, leading: f32) -> Self {
        Self { reading_family: family, reading_size: size, reading_leading: leading, ..self }
    }

    pub const fn scale(self, scale: f32) -> Self {
        Self { scale, ..self }
    }

    pub const fn snap(self, unit: f32) -> Self {
        Self { snap: unit, ..self }
    }

    /// A UI size in this voice: scaled, then rounded to a whole point, or snapped to a pixel
    /// face's grid.
    pub fn size(self, points: f32) -> f32 {
        if self.snap > 0.0 {
            if points * self.scale >= self.snap * 1.45 { self.snap * 2.0 } else { self.snap }
        } else {
            (points * self.scale).round()
        }
    }

    /// A display size: [`Self::size`] times the display multiplier.
    pub fn display_size(self, points: f32) -> f32 {
        if self.snap > 0.0 { self.size(points) } else { (points * self.scale * self.display_scale).round() }
    }
}

impl Default for TypeVoice {
    fn default() -> Self {
        Self::new()
    }
}

/// How a selected row, navigation item or menu entry shows it is the one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Selection {
    /// A tinted rounded fill.
    #[default]
    Wash,
    /// The selection colour laid solid, the copy knocked out of it.
    Invert,
    /// A bar in the accent on the leading edge over a faint wash.
    Bar,
    /// A full outline in the strong border over a tint.
    Outline,
    /// A solid slab leaning forward, the copy knocked out.
    Slab,
    /// Hairline rules above and below; the copy keeps its ink.
    Rules,
    /// A pointing marker at the leading edge and nothing else.
    Cursor,
    /// A highlighter stroke behind the copy.
    Marker,
    /// A lit gel: a glossy vertical gradient of the selection colour.
    Gloss,
    /// Four corner brackets framing the row, as a targeting reticle holds its subject.
    Brackets,
}

/// How the active tab in a strip shows itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabStyle {
    /// A quiet filled pill.
    #[default]
    Pill,
    /// A rule under the label in the accent.
    Underline,
    /// A solid block, the label knocked out.
    Invert,
    /// A raised index tab joined to the page below.
    Folder,
    /// The label in square brackets.
    Bracket,
    /// A leaning solid slab.
    Slab,
    /// Weight and ink alone.
    Plain,
    /// A lit gel capsule.
    Gloss,
    /// An outlined box.
    Boxed,
}

/// How a section label is set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelStyle {
    /// The label alone, in the label face.
    #[default]
    Plain,
    /// The label, then a hairline running to the end of the row.
    Rule,
    /// `[ LABEL ]`.
    Bracket,
    /// `## label`, as written.
    Markdown,
    /// A solid band across the row, the label knocked out.
    Band,
    /// The label in a ruled box, as a drawing's field name.
    Tag,
    /// The label centred between dotted leaders.
    Leaders,
    /// A heavy rule above the label.
    Overline,
    /// A small filled square before the label.
    Bullet,
    /// A rubric: a pilcrow and the label, both in the red a scribe keeps for what begins.
    Rubric,
    /// `── label ──────`: a box-drawing rule with the label set into it, as a terminal
    /// program titles a region.
    BoxRule,
}

/// Which ink a section label takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelInk {
    #[default]
    Muted,
    Ink,
    Accent,
}

/// How a badge or status tag is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeStyle {
    /// A tinted capsule with a quiet rim.
    #[default]
    Pill,
    /// A rim alone.
    Outline,
    /// The signal laid solid, the label knocked out.
    Solid,
    /// `[label]` in the signal's ink.
    Bracket,
    /// A signal dot before plain copy.
    Dot,
    /// The label in the signal's ink and nothing else.
    Plain,
    /// A rubber stamp: outlined capitals a degree or two off level.
    Stamp,
}

/// How a divider between regions is ruled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Divider {
    #[default]
    Hair,
    Dotted,
    Dashed,
    Double,
    Thick,
    /// White space only.
    None,
}

/// The mark before an unread or live row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Marker {
    #[default]
    Dot,
    Square,
    /// A short upright bar.
    Bar,
    Diamond,
    Ring,
    /// A character in the body face.
    Glyph(&'static str),
}

/// How the pane header presents its title.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeaderStyle {
    /// The title at the leading edge.
    #[default]
    Plain,
    /// A filled caption bar, the title knocked out (Windows 95).
    TitleBar,
    /// The title centred between pinstripes (System 7).
    Striped,
    /// A solid sign band, the title knocked out (wayfinding).
    Band,
    /// The title centred over a double rule (mastheads).
    Masthead,
    /// A heavy rule over the title (Swiss posters, warning panels).
    Overline,
    /// The title in a solid rectangular cartouche (woodblock prints).
    Cartouche,
    /// The title on a leaning slab.
    Slab,
    /// `# title`, as written.
    Markdown,
    /// The title in a ruled cell, as a drawing's title block.
    TitleBlock,
}

/// How the first paragraph of a piece of prose begins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lead {
    /// As every other paragraph does.
    #[default]
    Plain,
    /// A large initial in the display face, standing three lines tall beside the opening.
    Initial,
    /// An illuminated initial: the letter in the rubric's red on a gilt ground, ruled round.
    Illuminated,
}

/// How a direction draws a line of data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartStyle {
    /// A line over hairline rules at the ticks.
    #[default]
    Line,
    /// A staircase on the pixel grid.
    Stepped,
    /// Tufte's range frame: no rules, ticks only where there is a figure, each line labelled
    /// with its last value.
    RangeFrame,
    /// A dotted grid with a crosshair held on the latest reading.
    Reticle,
    /// A matrix of lit cells, as an indicator panel shows a level.
    Cells,
    /// A dashed drafting grid, with the gap between the two latest readings dimensioned.
    Drafting,
    /// Two passes of a pen.
    Rough,
}

/// How a direction sets a self-contained piece of content (one message of a thread, one
/// section of a report, one group of settings) apart from the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Block {
    /// A rule between one and the next; the page is continuous.
    #[default]
    Plain,
    /// Each is a tile of its own, and tiles of different weight take different spans.
    Tile,
    /// Each is a piece of paper mounted on the page: its own stock, a slight tilt, tape.
    Clipping,
}

/// What lies behind everything, across the whole window ([`crate::atmosphere`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Atmosphere {
    Bokashi,
    /// A plain ground, or one that is only printed.
    #[default]
    None,
    /// Watercolour washes laid wet on wet, with their tide lines, blooms and granulation.
    Wash,
    /// Daylight through a window out of frame, falling across the ground in panes.
    WindowLight,
    GrainField,
    Aurora,
    Risograph,
    Cyanotype,
    VellumGold,
    Cornice,
    DmgLcd,
}

/// What stands before a navigation item's name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NavMark {
    /// A line icon.
    #[default]
    Icon,
    /// Nothing: the name alone, as a contents page lists its sections.
    Text,
    /// A route bullet: a disc in the destination's own colour carrying its initial.
    Bullet,
    /// `- name`, as a list is written.
    Dash,
}

/// The structural vocabulary of a direction: the shapes its states, labels and rules take.
/// Where [`SurfaceStyle`] says what things are made of, this says how they are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Idiom {
    pub selection: Selection,
    pub tab: TabStyle,
    pub label: LabelStyle,
    pub label_ink: LabelInk,
    pub badge: BadgeStyle,
    pub divider: Divider,
    pub marker: Marker,
    pub header: HeaderStyle,
    pub lead: Lead,
    pub nav: NavMark,
    pub chart: ChartStyle,
    pub block: Block,
    /// The leading title of a page is a composed block: reversed, compressed, each line
    /// scaled to fill the measure, as a title card is set.
    pub stacked_titles: bool,
    /// The leading title of a page is a sign: a band of the ink with a stripe along its top,
    /// the destination's bullet, and the title in white.
    pub band_titles: bool,
    /// Facts about a thing (who, when, which) are set as a ruled register of labelled
    /// fields, as a catalogue card sets them, not as a line of prose.
    pub catalogue: bool,
    /// The leading title of a page is set on a rising diagonal over a bar.
    pub slanted_titles: bool,
    /// Unread marks are set in the ink, leaving the accent for the one thing it means here.
    pub quiet_marks: bool,
    /// Dotted leaders run from a row's copy to its trailing figure, as on a receipt or a
    /// contents page.
    pub leaders: bool,
}

impl Idiom {
    pub const fn new() -> Self {
        Self {
            selection: Selection::Wash,
            tab: TabStyle::Pill,
            label: LabelStyle::Plain,
            label_ink: LabelInk::Muted,
            badge: BadgeStyle::Pill,
            divider: Divider::Hair,
            marker: Marker::Dot,
            header: HeaderStyle::Plain,
            lead: Lead::Plain,
            nav: NavMark::Icon,
            chart: ChartStyle::Line,
            block: Block::Plain,
            stacked_titles: false,
            band_titles: false,
            catalogue: false,
            slanted_titles: false,
            quiet_marks: false,
            leaders: false,
        }
    }

    pub const fn selection(self, selection: Selection) -> Self {
        Self { selection, ..self }
    }
    pub const fn tab(self, tab: TabStyle) -> Self {
        Self { tab, ..self }
    }
    pub const fn label(self, label: LabelStyle, ink: LabelInk) -> Self {
        Self { label, label_ink: ink, ..self }
    }
    pub const fn badge(self, badge: BadgeStyle) -> Self {
        Self { badge, ..self }
    }
    pub const fn divider(self, divider: Divider) -> Self {
        Self { divider, ..self }
    }
    pub const fn marker(self, marker: Marker) -> Self {
        Self { marker, ..self }
    }
    pub const fn header(self, header: HeaderStyle) -> Self {
        Self { header, ..self }
    }
    pub const fn lead(self, lead: Lead) -> Self {
        Self { lead, ..self }
    }
    pub const fn nav(self, nav: NavMark) -> Self {
        Self { nav, ..self }
    }
    pub const fn block(self, block: Block) -> Self {
        Self { block, ..self }
    }
    pub const fn slanted_titles(self) -> Self {
        Self { slanted_titles: true, ..self }
    }
    pub const fn catalogue(self) -> Self {
        Self { catalogue: true, ..self }
    }
    pub const fn band_titles(self) -> Self {
        Self { band_titles: true, ..self }
    }
    pub const fn stacked_titles(self) -> Self {
        Self { stacked_titles: true, ..self }
    }
    pub const fn chart(self, chart: ChartStyle) -> Self {
        Self { chart, ..self }
    }
    pub const fn quiet_marks(self) -> Self {
        Self { quiet_marks: true, ..self }
    }
    pub const fn leaders(self) -> Self {
        Self { leaders: true, ..self }
    }
}

/// What a direction's surfaces are printed with.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Material {
    /// The window's own ground, where nothing is written.
    pub ground: Print,
    /// The same print behind the sidebar's copy, quietened.
    pub sidebar: Print,
    /// Content panels and cards.
    pub panel: Print,
    /// Surfaces that take something from the reader: fields, composers, drop zones.
    pub field: Print,
    /// A vertical gradient over the window ground, top to bottom (a sky, a bokashi).
    pub backdrop: Option<(Color, Color)>,
    /// A soft light blooming from the window's top trailing corner.
    pub glow: Option<Color>,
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
    /// What content lies in where the direction sets it apart from the chrome round it: a
    /// white list in a grey 1995 window. `None` where content sits on the panel itself.
    pub bg_well: Option<Color>,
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
    // Selection: what the chosen row, item or tab is filled with, and the ink that reads on it.
    pub select_fill: Color,
    pub select_ink: Color,
    /// The quieter ink for secondary copy on a selected row.
    pub select_muted: Color,
    // The pane header's own fill and ink, for header styles that fill it.
    pub header_fill: Color,
    pub header_ink: Color,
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
    /// A push button's own corner, where it differs from the surface scale (System 7).
    pub button_radius: Option<f32>,
    /// Multiplier on hard offset shadows: how far a raised thing stands off the page.
    pub lift: f32,
    /// Panes stand apart as separate tiles instead of sharing one sheet (Bento).
    pub tiled_panes: bool,
    /// Boxes and rules are drawn by hand ([`crate::sketch`]) instead of ruled.
    pub sketch: bool,
    /// Rows stand close, as a terminal's lines or a 1995 list's do: no modern air.
    pub tight: bool,
    /// Forms are ruled sections on the open page, not boxes.
    pub open_forms: bool,
    /// The insertion point is a block the width of a character cell.
    pub block_caret: bool,
    pub atmosphere: Atmosphere,
    /// Only the detail pane of a split is a sheet; the list beside it lies on the ground.
    pub detail_sheet: bool,
    /// Corners are a leaf's: two opposite ones full, the other two nearly square.
    pub leaf_corners: bool,
    /// The field print belongs to the one input that leads the window; every other field is plain.
    pub one_live_field: bool,
    pub type_voice: TypeVoice,
    pub idiom: Idiom,
    pub material: Material,
    pub motion: MotionProfile,
    pub recommended_shell: ShellStyle,
    pub recommended_density: Density,
}

/// Compact author input for building a contrast-verified [`ThemeSpec`]. Start from
/// [`ThemeDraft::new`] and set what the direction decides; everything else derives.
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
    /// Explicit secondary and tertiary inks; otherwise mixed from ink and panel.
    pub ink_muted: Option<u32>,
    pub ink_faint: Option<u32>,
    /// Optional explicit primary button fill; defaults to `ink` (or `accent` for loud/glossy styles).
    pub primary_fill: Option<u32>,
    /// Optional explicit strong border color; defaults to ink-derived rim.
    pub border_strong: Option<u32>,
    /// Optional explicit quiet border; defaults to a lighter mix of the strong one.
    pub border: Option<u32>,
    /// Optional explicit status roles (otherwise contrast-calibrated defaults for this ground).
    pub status_override: Option<StatusPalette>,
    /// Optional explicit shadow/bloom color; defaults to deep ink or accent bloom.
    pub shadow_rgb: Option<u32>,
    /// Optional explicit `(light, dark)` bevel edges.
    pub bevel: Option<(u32, u32)>,
    /// The selection's solid colour, for idioms that lay it solid; a tint is mixed otherwise.
    pub select_fill: Option<u32>,
    /// Tint washes with the accent instead of the ink.
    pub accent_selection: bool,
    /// The pane header's fill, for header styles that fill it; defaults to the selection's.
    pub header_fill: Option<u32>,
    /// A separate ground for content (lists, documents), sunk into the chrome.
    pub well: Option<u32>,
    pub surface_style: SurfaceStyle,
    pub border_width: f32,
    pub radii: Radii,
    pub continuous_corners: bool,
    pub button_radius: Option<f32>,
    pub lift: f32,
    pub tiled_panes: bool,
    pub sketch: bool,
    pub tight: bool,
    /// Forms are ruled sections on the open page, not boxes.
    pub open_forms: bool,
    /// The insertion point is a block the width of a character cell.
    pub block_caret: bool,
    pub atmosphere: Atmosphere,
    /// Only the detail pane of a split is a sheet; the list beside it lies on the ground.
    pub detail_sheet: bool,
    /// Corners are a leaf's: two opposite ones full, the other two nearly square.
    pub leaf_corners: bool,
    /// The field print belongs to the one input that leads the window; every other field is plain.
    pub one_live_field: bool,
    pub type_voice: TypeVoice,
    pub idiom: Idiom,
    /// `(texture, strength)` printed on the window ground, on panels, and on input surfaces.
    pub ground: (Texture, f32),
    pub panel: (Texture, f32),
    pub field: (Texture, f32),
    /// How much of the ground's print shows behind the sidebar's copy.
    pub sidebar_fade: f32,
    /// The ink textures print in; defaults to the theme's ink.
    pub print_ink: Option<u32>,
    /// A vertical gradient over the window ground, top to bottom.
    pub backdrop: Option<(u32, u32)>,
    /// A soft bloom from the window's top trailing corner.
    pub glow: Option<u32>,
    pub motion: MotionProfile,
    pub recommended_shell: ShellStyle,
    pub recommended_density: Density,
}

impl ThemeDraft {
    /// A neutral studio draft in `dark` or light, to be overwritten field by field.
    pub const fn new(dark: bool) -> Self {
        Self {
            dark,
            bg_window: if dark { 0x121212 } else { 0xe9e9e7 },
            bg_panel: if dark { 0x1a1a1a } else { 0xf5f5f3 },
            bg_card: if dark { 0x212121 } else { 0xfcfcfb },
            bg_sidebar: if dark { 0x161616 } else { 0xededeb },
            bg_control: if dark { 0x2a2a2a } else { 0xffffff },
            ink: if dark { 0xededed } else { 0x171717 },
            accent: if dark { 0x8ab4ff } else { 0x1f5fd0 },
            ink_muted: None,
            ink_faint: None,
            primary_fill: None,
            border_strong: None,
            border: None,
            status_override: None,
            shadow_rgb: None,
            bevel: None,
            select_fill: None,
            accent_selection: false,
            header_fill: None,
            well: None,
            surface_style: SurfaceStyle::StudioLit,
            border_width: 0.5,
            radii: RADII_STUDIO,
            continuous_corners: true,
            button_radius: None,
            lift: 1.0,
            tiled_panes: false,
            sketch: false,
            tight: false,
            open_forms: false,
            block_caret: false,
            atmosphere: Atmosphere::None,
            detail_sheet: false,
            leaf_corners: false,
            one_live_field: false,
            type_voice: TypeVoice::new(),
            idiom: Idiom::new(),
            ground: (Texture::None, 0.0),
            panel: (Texture::None, 0.0),
            field: (Texture::None, 0.0),
            sidebar_fade: 0.45,
            print_ink: None,
            backdrop: None,
            glow: None,
            motion: MotionProfile::Studio,
            recommended_shell: ShellStyle::FloatingPanel,
            recommended_density: Density::Standard,
        }
    }

    /// The five surfaces, deepest to nearest: window ground, sidebar, panel, card, control.
    pub const fn surfaces(self, window: u32, sidebar: u32, panel: u32, card: u32, control: u32) -> Self {
        Self { bg_window: window, bg_sidebar: sidebar, bg_panel: panel, bg_card: card, bg_control: control, ..self }
    }

    pub const fn inks(self, ink: u32, accent: u32) -> Self {
        Self { ink, accent, ..self }
    }

    pub const fn quiet_inks(self, muted: u32, faint: u32) -> Self {
        Self { ink_muted: Some(muted), ink_faint: Some(faint), ..self }
    }

    pub const fn primary(self, fill: u32) -> Self {
        Self { primary_fill: Some(fill), ..self }
    }

    pub const fn borders(self, strong: u32, quiet: u32) -> Self {
        Self { border_strong: Some(strong), border: Some(quiet), ..self }
    }

    pub const fn border_strong(self, strong: u32) -> Self {
        Self { border_strong: Some(strong), ..self }
    }

    pub const fn shadow(self, rgb: u32) -> Self {
        Self { shadow_rgb: Some(rgb), ..self }
    }

    pub const fn bevel(self, light: u32, dark: u32) -> Self {
        Self { bevel: Some((light, dark)), ..self }
    }

    pub const fn select(self, fill: u32) -> Self {
        Self { select_fill: Some(fill), ..self }
    }

    pub const fn accent_selection(self) -> Self {
        Self { accent_selection: true, ..self }
    }

    pub const fn header(self, fill: u32) -> Self {
        Self { header_fill: Some(fill), ..self }
    }

    /// Content (a list, a document) lies in a well of this colour, sunk into the chrome.
    pub const fn well(self, fill: u32) -> Self {
        Self { well: Some(fill), ..self }
    }

    pub const fn status(self, palette: StatusPalette) -> Self {
        Self { status_override: Some(palette), ..self }
    }

    /// Surface physics, border weight, radii and whether corners are continuous.
    pub const fn build_of(self, style: SurfaceStyle, border_width: f32, radii: Radii, continuous: bool) -> Self {
        Self { surface_style: style, border_width, radii, continuous_corners: continuous, ..self }
    }

    pub const fn button_radius(self, radius: f32) -> Self {
        Self { button_radius: Some(radius), ..self }
    }

    pub const fn lift(self, lift: f32) -> Self {
        Self { lift, ..self }
    }

    /// Split panes stand apart as separate tiles.
    pub const fn tiled(self) -> Self {
        Self { tiled_panes: true, ..self }
    }

    /// Forms are ruled off on the open page: no card is drawn round a group of settings.
    pub const fn open_forms(self) -> Self {
        Self { open_forms: true, ..self }
    }

    /// The field print is kept for the one input that leads the window.
    pub const fn one_live_field(self) -> Self {
        Self { one_live_field: true, ..self }
    }

    /// The insertion point is a block cursor, as a terminal's is.
    pub const fn block_caret(self) -> Self {
        Self { block_caret: true, ..self }
    }

    /// The ground is an atmosphere, and the reading pane the one sheet laid over it.
    pub const fn atmosphere(self, atmosphere: Atmosphere) -> Self {
        Self { atmosphere, detail_sheet: true, ..self }
    }

    /// The reading pane of a split is a sheet of its own on the ground.
    pub const fn reading_sheet(self) -> Self {
        Self { detail_sheet: true, ..self }
    }

    /// Corners take a leaf's form.
    pub const fn leaf_corners(self) -> Self {
        Self { leaf_corners: true, ..self }
    }

    /// Rows stand close together.
    pub const fn tight(self) -> Self {
        Self { tight: true, ..self }
    }

    /// Boxes and rules are drawn by hand.
    pub const fn sketched(self) -> Self {
        Self { sketch: true, ..self }
    }

    pub const fn voice(self, voice: TypeVoice) -> Self {
        Self { type_voice: voice, ..self }
    }

    pub const fn idiom(self, idiom: Idiom) -> Self {
        Self { idiom, ..self }
    }

    pub const fn ground(self, texture: Texture, strength: f32) -> Self {
        Self { ground: (texture, strength), ..self }
    }

    pub const fn panel(self, texture: Texture, strength: f32) -> Self {
        Self { panel: (texture, strength), ..self }
    }

    pub const fn field(self, texture: Texture, strength: f32) -> Self {
        Self { field: (texture, strength), ..self }
    }

    pub const fn sidebar_fade(self, fade: f32) -> Self {
        Self { sidebar_fade: fade, ..self }
    }

    pub const fn print_ink(self, rgb: u32) -> Self {
        Self { print_ink: Some(rgb), ..self }
    }

    pub const fn backdrop(self, top: u32, bottom: u32) -> Self {
        Self { backdrop: Some((top, bottom)), ..self }
    }

    pub const fn glow(self, rgb: u32) -> Self {
        Self { glow: Some(rgb), ..self }
    }

    /// Motion, the shell the direction is drawn for, and its natural density.
    pub const fn feel(self, motion: MotionProfile, shell: ShellStyle, density: Density) -> Self {
        Self { motion, recommended_shell: shell, recommended_density: density, ..self }
    }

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

        let well = self.well.map(srgb).unwrap_or(bg_panel);
        let surfaces = [bg_panel, bg_card, bg_sidebar, bg_window, well];
        let ink = rune_kit::legible_on_all(raw_ink, &surfaces, 7.0);
        let raw_muted = self.ink_muted.map(srgb).unwrap_or_else(|| mix_srgb(bg_panel, ink, if dark { 0.72 } else { 0.64 }));
        // Faint is still small text. Keep a separate, stronger step for secondary copy.
        let ink_muted = rune_kit::legible_on_all(raw_muted, &surfaces, 5.6);
        let raw_faint = self.ink_faint.map(srgb).unwrap_or_else(|| mix_srgb(bg_panel, ink, if dark { 0.54 } else { 0.48 }));
        let ink_faint = rune_kit::legible_on_all(raw_faint, &surfaces, 4.65);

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
        let border = self.border.map(srgb).unwrap_or_else(|| match self.surface_style {
            SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => border_strong,
            SurfaceStyle::PrintOutline => mix_srgb(bg_panel, border_strong, 0.75),
            SurfaceStyle::TechnicalHairline => mix_srgb(bg_panel, ink, if dark { 0.18 } else { 0.16 }),
            SurfaceStyle::BevelClassic => mix_srgb(bg_panel, ink, if dark { 0.24 } else { 0.26 }),
            _ => mix_srgb(bg_panel, ink, if dark { 0.12 } else { 0.11 }),
        });

        let glass = matches!(
            self.surface_style,
            SurfaceStyle::StudioLit | SurfaceStyle::AquaGloss | SurfaceStyle::SoftBloom
        );
        let solid_chrome = self.surface_style == SurfaceStyle::BevelClassic || (bg_card == Color::BLACK && bg_panel == Color::BLACK);
        let bg_floating = if solid_chrome {
            bg_panel
        } else if glass {
            let lifted = if dark {
                mix_srgb(bg_card, Color::WHITE, 0.04)
            } else {
                mix_srgb(bg_card, Color::WHITE, 0.55)
            };
            lifted.alpha(if dark { 0.95 } else { 0.93 })
        } else {
            if dark { mix_srgb(bg_card, Color::WHITE, 0.04) } else { bg_card }
        };
        let bg_overlay = if solid_chrome {
            bg_panel
        } else if glass {
            let lifted = if dark {
                mix_srgb(bg_card, Color::WHITE, 0.06)
            } else {
                mix_srgb(bg_card, Color::WHITE, 0.70)
            };
            lifted.alpha(if dark { 0.97 } else { 0.96 })
        } else {
            if dark { mix_srgb(bg_card, Color::WHITE, 0.05) } else { bg_panel }
        };

        let shadow_color = self.shadow_rgb.map(srgb).unwrap_or_else(|| match self.surface_style {
            SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => border_strong,
            SurfaceStyle::SoftBloom => mix_srgb(Color::BLACK, accent, 0.35),
            _ => Color::BLACK,
        });

        let (bevel_light, bevel_dark) = match self.bevel {
            Some((light, shade)) => (srgb(light), srgb(shade)),
            None if dark => (mix_srgb(bg_card, Color::WHITE, 0.28), mix_srgb(bg_card, Color::BLACK, 0.55)),
            None => (mix_srgb(bg_card, Color::WHITE, 0.85), mix_srgb(bg_card, Color::BLACK, 0.45)),
        };

        // Selection: solid for the idioms that knock copy out of it, a tint for the rest.
        let solid = matches!(self.idiom.selection, Selection::Invert | Selection::Slab | Selection::Gloss);
        let (select_fill, select_ink, select_muted) = if solid {
            let fill = self.select_fill.map(srgb).unwrap_or(match self.idiom.selection {
                Selection::Invert => ink,
                _ => accent,
            });
            // Budget for the gel's highlight and shade, not just its flat middle.
            let gloss = self.idiom.selection == Selection::Gloss;
            let on = if gloss { Color::WHITE } else { pick_on_color(fill, bg_panel, ink) };
            let fill = if gloss { rune_kit::legible_on_all(fill, &[on], 6.5) } else { fill };
            let floor = if gloss { 5.8 } else { 4.5 };
            (fill, on, rune_kit::legible_on_all(mix_srgb(fill, on, 0.86), &[fill], floor))
        } else {
            let fill = match self.select_fill {
                Some(rgb) => srgb(rgb),
                None => {
                    let (tint, amount) = match (self.idiom.selection, self.accent_selection) {
                        (Selection::Marker, _) => (accent, if dark { 0.34 } else { 0.30 }),
                        (Selection::Rules, true) => (accent, 0.11),
                        (Selection::Rules | Selection::Cursor, _) => (ink, 0.0),
                        (Selection::Brackets, _) => (accent, if dark { 0.10 } else { 0.07 }),
                        (_, true) => (accent, if dark { 0.18 } else { 0.12 }),
                        (_, false) => (ink, if dark { 0.11 } else { 0.075 }),
                    };
                    mix_srgb(bg_panel, tint, amount)
                }
            };
            let on = rune_kit::legible_on_all(ink, &[fill], 7.0);
            (fill, on, rune_kit::legible_on_all(ink_muted, &[fill], 4.5))
        };

        let header_fill = self.header_fill.map(srgb).unwrap_or(match self.idiom.header {
            HeaderStyle::TitleBar | HeaderStyle::Band | HeaderStyle::Cartouche | HeaderStyle::Slab => {
                if solid { select_fill } else { primary_fill }
            }
            _ => bg_panel,
        });
        // A filled header knocks its title out in the cleanest paper or ink the direction has, never
        // a mid-grey panel tone.
        let header_ink = pick_on_color(header_fill, bg_card, ink);

        let mut raw_status = self.status_override.unwrap_or_else(|| StatusPalette::for_appearance(dark));
        if self.status_override.is_none() {
            raw_status.info = Role { ink: accent_ink, signal: accent_signal };
        }
        let status = calibrate_status(raw_status, bg_card, bg_panel, dark);

        let print_ink = self.print_ink.map(srgb).unwrap_or(ink);
        let print = |(texture, strength): (Texture, f32)| Print::new(texture, print_ink, strength);
        let ground = print(self.ground);
        let material = Material {
            ground,
            sidebar: ground.scaled(self.sidebar_fade),
            panel: print(self.panel),
            field: print(self.field),
            backdrop: self.backdrop.map(|(top, bottom)| (srgb(top), srgb(bottom))),
            glow: self.glow.map(srgb),
        };

        ThemeSpec {
            dark,
            bg_window,
            bg_panel,
            bg_card,
            bg_sidebar,
            bg_control,
            bg_floating,
            bg_overlay,
            bg_well: self.well.map(srgb),
            ink,
            ink_muted,
            ink_faint,
            accent,
            accent_ink,
            accent_on,
            primary_fill,
            primary_ink,
            focus,
            select_fill,
            select_ink,
            select_muted,
            header_fill,
            header_ink,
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
            button_radius: self.button_radius,
            lift: self.lift,
            tiled_panes: self.tiled_panes,
            sketch: self.sketch,
            tight: self.tight,
            open_forms: self.open_forms,
            block_caret: self.block_caret,
            atmosphere: self.atmosphere,
            detail_sheet: self.detail_sheet,
            leaf_corners: self.leaf_corners,
            one_live_field: self.one_live_field,
            type_voice: self.type_voice,
            idiom: self.idiom,
            material,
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
    let white = srgb(0xffffff);
    let black = srgb(0x000000);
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
pub const RADII_LUSH: Radii = Radii { xs: 4.0, sm: 8.0, md: 12.0, lg: 16.0, xl: 20.0 };
