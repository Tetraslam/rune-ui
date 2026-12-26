//! # rune-ui
//!
//! Native desktop components for [Rune](https://github.com/anomalyco/rune).
//! [`DirectionTheme::VANGUARD`] holds 24 flagship systems (48 Light/Dark skins).
//! [`DirectionTheme::EXPERIMENTAL`] adds 3 more, for 27 directions and 54 skins.
//! [`DirectionTheme::tier`] reports [`surface::ThemeTier::Vanguard`] or
//! [`surface::ThemeTier::Experimental`].
//!
//! ## One-shot desktop app
//!
//! [`lens!`] builds a [`Lens`] into host state. Poll both the workspace and its
//! [`Tickable`] layer stack so neither clock starves when the other changes.
//!
//! ```no_run
//! use rune::{App, AppSpec, Cx, El};
//! use rune_ui::{AppFrame, Button, DirectionTheme, Tickable, WorkspaceState, fonts, lens};
//! struct Desk { ws: WorkspaceState }
//! fn view(s: &Desk, cx: &mut Cx<Desk>) -> El {
//!     let body = Button::new("Toggle appearance").key("appearance")
//!         .on_press_tx(|s: &mut Desk, tx| s.ws.toggle_dark(tx)).build(s.ws.paint(cx));
//!     AppFrame::new("Desk", s, lens!(Desk => ws), body).no_sidebar().build(cx)
//! }
//! fn main() {
//!     let init = || Desk { ws: WorkspaceState::new(DirectionTheme::WarmPaper, false) };
//!     let mut spec = AppSpec::new("Desk", (960., 640.), init, view);
//!     (spec.fonts, spec.families) = (fonts::FONTS, fonts::FAMILIES);
//!     spec.poll = Some(|s, t, tx| s.ws.tick(t, tx, &mut []) | s.ws.layers.tick(t, tx));
//!     App::new(spec).run();
//! }
//! ```
//!
//! ## Four layers
//!
//! 1. [`behaviors`], [`physics`] and [`prefs`] own interaction rules, time and validated state.
//!    Drive disjoint controllers with [`TickGroup`].
//! 2. [`reactive_field`] and [`atmosphere`] assemble 13 WGSL sources into three Vulkan
//!    shader families. Keep CPU fallback art below content. Idle materials request no frames.
//! 3. [`WorkspaceState`] routes commands and overlays. [`AppFrame`] composes desktop chrome
//!    around views such as [`PosterGrid`], [`DataTable`] and [`TimeScrubber`].
//! 4. Each Vanguard system resolves a [`ThemeSpec`] for each appearance. Draw with
//!    [`Paint`] so typography, selection and [`MotionProfile`] change together.
//!
//! ## Workspace examples
//!
//! The 10 reference apps in `apps/` cover command routing (`showcase`), playback
//! (`kaleidoscope`), instruments (`telemetry`), reading (`folio`) and code review
//! (`meridian`). Study `atelier` for modelling, `synth` for [`StepMatrix`], `ledger`
//! for formulas, `loom` for graph navigation and `deck` for cross-column Kanban drag.
//!
//! The headless `rune-ui-lab` gate covers 10 apps × 54 skins (480 Vanguard cells
//! and 60 experimental cells per scale).
//! Use `fuzz` for input sequences, `audit-gpu` and `shader-proof` for pixels,
//! and `gallery`, `loupe` or `filmstrip` for headless inspection.
//!
//! ## Benchmarks
//!
//! `bench --app showcase --theme lens --runs 3 --jobs 1` in release mode on Intel ARL
//! Vulkan measured warm CPU/GPU p99 of 8.027/4.244 ms at 1.25× and 6.409/5.149 ms
//! at 1.5× (Light, 1280 × 800, commit `07e0af2`). See `docs/BENCHMARKS.md` for all 20 measured pairs.

#![forbid(unsafe_code)]

#[cfg(test)]
mod interaction_tests;

pub use lens::{Change, ChangeReason, Lens, TickGroup, Tickable};

pub mod about;
pub mod atmosphere;
pub mod audio_controls;
pub use audio_controls::{KnobState, LevelMeter, RotaryKnob, StepMatrix, Taper};
pub mod badge;
pub mod behaviors;
pub mod button;
pub mod callout;
pub mod chart;
pub mod color;
pub mod confirm_button;
pub mod controls_extra;
pub mod slider;
pub mod copy;
pub mod data_table;
pub mod decision;
pub mod editorial;
pub mod empty_state;
pub mod fact_row;
pub mod fonts;
pub mod icons;
pub mod inline_edit;
pub mod input;
pub mod interact;
pub mod keyboard;
pub mod keycaps;
pub mod layers;
pub mod layout;
pub mod lens;
pub mod list;
pub mod material;
pub mod menu;
pub mod modal;
pub mod motion;
pub mod nerv_instruments;
pub mod ornament;
pub mod palette;
pub mod permissions;
pub mod physics;
pub mod picker;
pub mod popover;
pub mod prefs;
pub mod progress;
pub mod prose;
pub mod quick_look;
pub mod reactive_field;
pub mod scrubber;
pub mod search_bar;
pub mod segmented;
pub mod settings;
pub mod sketch;
pub mod settings_search;
pub mod shortcut_recorder;
pub mod shortcut_sheet;
pub mod split_pane;
pub mod status_bar;
pub mod status_pill;
pub mod surface;
pub mod tabs;
pub mod theme;
pub mod toast;
pub mod tree;
pub mod wizard;
pub mod workspace;

pub use settings::SidebarSection;
pub use shortcut_sheet::ShortcutSheet;
pub use workspace::{AppFrame, WorkspaceState};

pub use about::AboutLink;
pub use about::AboutPane;
pub use about::Channel;
pub use about::DEFAULT_MARK;
pub use about::UpdateStatus;
pub use about::app_mark;
pub use badge::AttachmentChip;
pub use badge::Badge;
pub use button::Button;
pub use button::ButtonSize;
pub use button::ButtonTone;
pub use callout::Callout;
pub use chart::LineChart;
pub use chart::Series;
pub use chart::sparkline;
pub use chart::sparkline_about;
pub use color::Cvd;
pub use color::StatusPalette;
pub use confirm_button::ARMED_SECS;
pub use confirm_button::ConfirmButton;
pub use confirm_button::ConfirmState;
pub use confirm_button::{HoldButton, HoldState};
pub use controls_extra::{Aspect, ParamChange, ParamRow, ReorderList};
pub use controls_extra::GridOptions;
pub use controls_extra::MediaCard;
pub use controls_extra::PosterGrid;
pub use controls_extra::Rating;
pub use controls_extra::ScrubNumber;
pub use controls_extra::SegmentedToggle;
pub use controls_extra::Slider;
pub use copy::COPY_DURATION;
pub use copy::CopyButton;
pub use copy::CopyButtonState;
pub use data_table::{Cell, ColumnOptions, DataTable, SortDir, TableColumn, TableState};
pub use decision::CandidateOption;
pub use decision::DEFAULT_SETTLE_SECS;
pub use decision::DecisionCard;
pub use decision::SettleEffect;
pub use decision::SettleEvent;
pub use decision::SettleGuard;
pub use decision::SettlePhase;
pub use editorial::{BentoGrid, Marginalia, Metric, MetricStrip, TitlePlate};
pub use empty_state::EmptyState;
pub use fact_row::FactRow;
pub use fact_row::MASK;
pub use fact_row::OTP_WARNING_SECS;
pub use fact_row::OtpRow;
pub use fact_row::SECRET_CLEAR_AFTER;
pub use fact_row::SecretRow;
pub use fact_row::format_otp_code;
pub use fact_row::group_chars;
pub use inline_edit::{InlineEdit, TagInput};
pub use input::Composer;
pub use input::ComposerAttachment;
pub use input::ComposerState;
pub use input::TextField;
pub use input::rich_style;
pub use keyboard::ChordBar;
pub use keyboard::ChordHint;
pub use keyboard::ChordState;
pub use keyboard::ListKeyAction;
pub use keyboard::dispatch_list_key;
pub use keycaps::Held;
pub use keycaps::KeySize;
pub use keycaps::Material;
pub use keycaps::chord;
pub use keycaps::keycap;
pub use keycaps::keycaps;
pub use keycaps::tray;
pub use keycaps::tray_held;
pub use layers::{DismissReason, FocusReturn, Layer, LayerId, LayerKind, LayerStack, ModalScope};
pub use list::ListRow;
pub use list::ListSectionHeader;
pub use list::ListState;
pub use list::SelectionBar;
pub use menu::ActionMenu;
pub use menu::MenuEntry;
pub use menu::MenuItem;
pub use menu::MenuKey;
pub use menu::MenuState;
pub use modal::ModalPanel;
pub use modal::ModalSheet;
pub use modal::ScrimBounds;
pub use modal::field_error;
pub use nerv_instruments::ActionBand;
pub use nerv_instruments::SevenSeg;
pub use nerv_instruments::SharedEdgeStrip;
pub use nerv_instruments::VoteCells;
pub use palette::CommandPalette;
pub use palette::Hit;
pub use palette::PaletteItem;
pub use palette::PaletteKey;
pub use palette::PaletteState;
pub use palette::PaletteStep;
pub use palette::palette_trigger;
pub use permissions::PermissionChecklist;
pub use permissions::PermissionRow;
pub use permissions::PermissionStatus;
pub use physics::Detent;
pub use picker::Picker;
pub use picker::PickerOption;
pub use picker::PickerState;
pub use picker::PickerStyle;
pub use popover::ContextMenu;
pub use popover::HoverCard;
pub use popover::Popover;
pub use popover::Tooltip;
pub use popover::{ContextEntry, ContextItem, HoverPath, Placement, TooltipGroup};
pub use prefs::{Codec, FileBackend, History, Slot};
pub use progress::{ProgressRing, SegmentedTrack};
pub use prose::{Headline, Prose};
pub use quick_look::QuickLook;
pub use reactive_field::{DropMotion, ReactiveDropZone};
pub use scrubber::{ScrubberState, TimeScrubber};
pub use search_bar::SearchBar;
pub use search_bar::SearchBarState;
pub use segmented::Segmented;
pub use settings::DISCLOSURE_FEATHER;
pub use settings::DISCLOSURE_SPRING;
pub use settings::NavItem;
pub use settings::SIDEBAR_MAX;
pub use settings::SIDEBAR_MIN;
pub use settings::SIDEBAR_SPRING;
pub use settings::SettingsCard;
pub use settings::SettingsDisclosure;
pub use settings::SettingsRow;
pub use settings::SettingsSection;
pub use settings::SettingsSelect;
pub use settings::SettingsShell;
pub use settings::SettingsShell as AppShell;
pub use settings::ShellStyle;
pub use settings::SidebarState;
pub use settings::caption;
pub use settings::nav_group;
pub use settings::page;
pub use settings_search::FLASH_SECS;
pub use settings_search::SettingEntry;
pub use settings_search::SettingHit;
pub use settings_search::SettingsSearch;
pub use settings_search::SettingsSearchState;
pub use shortcut_recorder::RecorderLayout;
pub use shortcut_recorder::RecorderPhase;
pub use shortcut_recorder::Reserved;
pub use shortcut_recorder::ShortcutRecorder;
pub use shortcut_recorder::ShortcutRecorderState;
pub use shortcut_recorder::problem;
pub use split_pane::{Seam, SplitPane, SplitState};
pub use status_bar::KeyHint;
pub use status_bar::KeyHintBar;
pub use status_bar::StatusBar;
pub use status_pill::PillColors;
pub use status_pill::StatusPill;
pub use surface::SurfaceLevel;
pub use tabs::TabBar;
pub use tabs::TabItem;
pub use tabs::cycle_tab;
pub use theme::COMPACT;
pub use theme::Density;
pub use theme::DirectionCategory;
pub use theme::DirectionTheme;
pub use theme::HEADER_H;
pub use theme::KEYS;
pub use theme::MODAL;
pub use theme::Metrics;
pub use theme::ModalWidth;
pub use theme::MotionProfile;
pub use theme::PANEL_INSET;
pub use theme::PANEL_RADIUS;
pub use theme::Paint;
pub use theme::ROOMY;
pub use theme::Radii;
pub use theme::STANDARD;
pub use theme::ShellLayout;
pub use theme::SurfaceStyle;
pub use theme::THEME_COUNT;
pub use theme::ThemeDraft;
pub use theme::ThemeSpec;
pub use theme::Tone;
pub use theme::TypeVoice;
pub use theme::{BadgeStyle, Block, ChartStyle, Divider, HeaderStyle, Idiom, LabelInk, LabelStyle, Lead, Marker, NavMark, Selection, TabStyle};
pub use theme::Material as ThemeMaterial;
pub use material::{Print, Texture};
pub use theme::WINDOW;
pub use theme::kit;
pub use theme::kit_for;
pub use toast::DEFAULT_DURATION;
pub use toast::Toast;
pub use toast::ToastAction;
pub use toast::ToastHost;
pub use toast::ToastOverlay;
pub use tree::{Node as TreeNode, TreeItem, TreeModel, TreeRow, TreeView};
pub use wizard::DropZone;
pub use wizard::DropZoneColors;
pub use wizard::StepIndicator;
pub use wizard::StepState;
