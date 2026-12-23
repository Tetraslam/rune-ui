# rune-ui

Personal reusable desktop UI kit built on [Rune](https://github.com/anomalyco/rune).

- **43 curated design-direction themes** (Light and Dark = **86 complete themes**) covering every direction in `~/Programming/tetrastack/directions/`. Each direction defines its own surfaces, inks, accents, border geometry, elevation physics (`SurfaceStyle`), corner radii, bundled typography (`Inter`, `CommitMono`, `Source Serif 4`), and motion curves (`MotionProfile`), and passes automated WCAG 2.1 contrast and polarity tests.
- **Desktop workspace primitives** extracted from real Rune desktop apps: `AppShell` (`SettingsShell`), `SplitPane`, `ListState` / `ListRow` / `ListSectionHeader` / `SelectionBar`, `TabBar`, `SearchBar`, `TextField`, `Composer`, `Badge`, `AttachmentChip`, `StatusBar`, `KeyHintBar`, and `ChordState` / `ChordBar`.
- **Core UI & chrome**: `Button`, `ConfirmButton`, `CopyButton`, `Callout`, `StatusPill`, `EmptyState`, `ActionMenu`, `Picker`, `Segmented`, `ModalPanel` / `ModalSheet`, `CommandPalette`, `ToastHost` / `ToastOverlay`, 3D `keycap`s, `ShortcutRecorder`, `FactRow` / `SecretRow` / `OtpRow`, `DecisionCard`, `PermissionChecklist`, `StepIndicator` / `DropZone`, and `AboutPane`.

## Quick start for an app

Add `rune-ui` (path or local git) alongside the matching Rune rev in `Cargo.toml`:

```toml
[dependencies]
rune-ui = { path = "../rune-ui/crates/rune-ui" }
rune = { git = "https://github.com/anomalyco/rune", rev = "080b6271e3f0d3e15b2d7c0a718265217a6a8084" }
rune-kit = { git = "https://github.com/anomalyco/rune", rev = "080b6271e3f0d3e15b2d7c0a718265217a6a8084", default-features = false, features = ["extra-widgets"] }
```

Wire the bundled font trio (`Inter`, `CommitMono`, `Source Serif 4`) in `AppSpec`, pick a `DirectionTheme`, and build your view from one `Paint`:

```rust
use rune::{AppSpec, Cx, El, col};
use rune_ui::{
    AppShell, Density, DirectionTheme, KeyHintBar, ListRow, ListState, NavItem, Paint, SearchBar,
    SearchBarState, SidebarState, SplitPane, SplitState, TabBar, TabItem, fonts, icons,
};

struct State {
    theme: DirectionTheme,
    dark: Option<bool>,
    sidebar: SidebarState,
    split: SplitState,
    list: ListState,
    search: SearchBarState,
    tab: String,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let p = Paint::from_cx_themed(cx, s.theme, s.dark, s.theme.recommended_density());

    let list_pane = col()
        .w_full()
        .h_full()
        .child(TabBar::new("tabs", vec![TabItem::new("all", "All"), TabItem::new("open", "Open").count(3)], &s.tab).build(p))
        .child(SearchBar::new("search", &s.search, |st: &mut State| &mut st.search).build(p))
        .child(ListRow::new("row-1", "Ada Lovelace").secondary("Kernel timings").trailing("14:22").unread(true).selected(true).build(p))
        .child(KeyHintBar::new("hints").hint(&["J", "K"], "move").hint(&["/"], "filter").build(p));

    let detail_pane = col().w_full().h_full().fill(p.spec.bg_card);
    let body = SplitPane::new("split", list_pane, detail_pane, &s.split, |st: &mut State| &mut st.split).build(p);

    let window = AppShell::new("Inbox", body)
        .fill_body(true)
        .style(s.theme.recommended_shell())
        .nav([NavItem::new("inbox", &icons::INBOX, "Inbox").selected(true).shell(s.theme.recommended_shell()).build(p)])
        .sidebar(&s.sidebar, |st: &mut State| &mut st.sidebar)
        .build(p);

    rune_kit::root(window, vec![])
}

fn spec() -> AppSpec<State> {
    AppSpec {
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        ..AppSpec::new("My App", (1160.0, 740.0), State::default, view)
    }
}
```

## Choosing a direction theme

Pick a `DirectionTheme` that fits the product instead of defaulting to generic gray. Every direction includes both **Light** and **Dark** appearances, a `SurfaceStyle` (top-lit studio glass, hard-offset brutalist shadows, 3D classic bevels, aqua gloss, technical hairlines, pixel steps, print outlines, or soft optical bloom), a `TypeVoice`, a `MotionProfile`, and `recommended_shell()` / `recommended_density()` defaults.

| Category | Themes (`DirectionTheme`) |
| --- | --- |
| **Editorial & Print** | `WarmPaper`, `IllustratedSerif`, `EditorialGrandeur`, `EditorialMagazine`, `TufteDataInk`, `MuseumArchive`, `IlluminatedManuscript`, `UkiyoeWoodblock`, `RisographZine`, `Scrapbook`, `HandDrawnSketch` |
| **Technical & Ops** | `HardwareSpecimen`, `RawText`, `NativeMaterial`, `Blueprint`, `Schematic`, `Fui`, `EvangelionNerv`, `ReceiptThermal` |
| **Modernist & Grid** | `BraunFunctionalism`, `SwissTypographic`, `TransitSignage`, `BentoGrid`, `Bauhaus`, `ArtDeco` |
| **Atmospheric & Craft** | `LiveDither`, `Lens`, `Painterly`, `GrecoFuturism`, `Solarpunk` |
| **Expressive & Bold** | `TitleCard`, `KineticMenu`, `Neobrutalism`, `Constructivism`, `Memphis`, `AcidGraphics` |
| **Retro & Tactile** | `Skeuomorphism`, `RetroClassicMac`, `RetroWin95`, `FrutigerAero`, `Y2kChrome`, `GameBoyDmg`, `Pico8` |

## Showcase & headless snapshots

Run the interactive studio:

```sh
cargo run -p rune-ui-showcase
```

- **⌘K / Ctrl+K**: open Command Palette (drill into **Switch direction theme…** to fuzzy-search all 43 directions).
- **⌘1–⌘7**: switch panes (`Workspace`, `Themes`, `Controls`, `Settings`, `Shortcuts`, `Modals`, `About`).
- **⌘B / ⌘\\**: collapse or expand the sidebar; drag the divider to resize it.
- **Workspace keys**: `j`/`k` or `↑`/`↓` navigate, `Shift+click` / `Cmd+click` multi-select, `/` focuses filter, `v` toggles the split detail pane, `g` arms the two-key go-to chord bar.

Render any direction (Light or Dark) headlessly without a display:

```sh
cargo build -p rune-ui-showcase
./target/debug/rune-ui-showcase --list-scenes
./target/debug/rune-ui-showcase --snap out.png --scene braun-light --settle

# Or render any of the 43 directions × light/dark × any pane via env vars:
RUNE_THEME=ukiyo-e-woodblock RUNE_DARK=1 RUNE_PANE=workspace \
  ./target/debug/rune-ui-showcase --snap ukiyoe-dark.png --scene custom --settle
```

## Architecture

```
crates/rune-ui/src/
  theme.rs                     Paint, Density (Compact/Standard/Roomy), Metrics, Radii, cached Kit
  theme/spec.rs                ThemeSpec, SurfaceStyle, TypeVoice, MotionProfile, WCAG calibration
  theme/directions.rs          DirectionTheme (43 directions × Light & Dark = 86 themes)
  fonts.rs                     Bundled Inter, CommitMono (400/500), Source Serif 4 (Regular/Italic)
  icons.rs                     24×24 currentColor geometric stroke icon set
  surface.rs                   SurfaceLevel & 8 SurfaceStyle renderers, control_field, mini_caps
  motion.rs                    Critically damped springs, origin-aware popovers, tactile press
  split_pane.rs                SplitState & draggable responsive SplitPane
  list.rs                      ListState, ListRow, ListSectionHeader, SelectionBar
  tabs.rs                      TabBar & TabItem with direction-aware active indicators
  search_bar.rs                SearchBar & SearchBarState (/ focus, Esc clear, syntax hints)
  input.rs                     TextField & multi-line rich Composer with formatting toolbar
  badge.rs                     Badge & removable AttachmentChip
  status_bar.rs                StatusBar (live freshness strip) & KeyHintBar
  keyboard.rs                  ChordState, ChordBar, typing-safe list navigation dispatcher
  button.rs, confirm_button.rs, copy.rs, callout.rs, status_pill.rs, empty_state.rs
  menu.rs, picker.rs, segmented.rs, modal.rs, palette.rs, toast.rs
  settings.rs, settings/*, settings_search.rs, keycaps.rs, shortcut_recorder.rs
  fact_row.rs, decision.rs, permissions.rs, wizard.rs, about.rs
apps/showcase/                 Rune UI Studio (binary `rune-ui-showcase`)
```

## Verification

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Rules: `#![forbid(unsafe_code)]`, no `unwrap`/`expect` outside tests, zero runtime layout/a11y warnings.
