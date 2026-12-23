# rune-ui

A personal desktop UI kit on [Rune](https://github.com/anomalyco/rune): 43 design directions (86 themes with light and dark), each drawn from its primary sources in `~/Programming/tetrastack/directions/`, and the workspace components to build an app in any of them.

A direction here is more than a palette. It sets its own typefaces, the shape a selection takes, how a label and a rule are drawn, what its surfaces are printed with, and how it moves. System 7 gets Chicago, a pinstriped title and a one-point shadow. NERV gets warm white for reading, orange for structure, and a warning band only on a note that is actually urgent.

## Quick start

```toml
[dependencies]
rune-ui = { path = "../rune-ui/crates/rune-ui" }
rune = { git = "https://github.com/anomalyco/rune", rev = "080b6271e3f0d3e15b2d7c0a718265217a6a8084" }
rune-kit = { git = "https://github.com/anomalyco/rune", rev = "080b6271e3f0d3e15b2d7c0a718265217a6a8084", default-features = false, features = ["extra-widgets"] }
```

Register the fonts, pick one direction, and build every view from one `Paint`:

```rust
use rune::{AppSpec, Cx, El, col, text};
use rune_ui::{
    AppShell, DirectionTheme, KeyHintBar, ListRow, ListSectionHeader, ListState, NavItem, Paint, SidebarState,
    SplitPane, SplitState, TabBar, TabItem, Tone, icons,
};

const THEME: DirectionTheme = DirectionTheme::MuseumArchive;

struct State {
    dark: Option<bool>,
    sidebar: SidebarState,
    split: SplitState,
    list: ListState,
    tab: String,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let p = Paint::from_cx_themed(cx, THEME, s.dark, THEME.recommended_density());

    let list = col()
        .w_full()
        .h_full()
        .child(TabBar::new("tabs", vec![TabItem::new("all", "All"), TabItem::new("open", "Open").count(3)], &s.tab).build(p))
        .child(ListSectionHeader::new("today", "Today").first(true).build(p))
        .child(
            ListRow::new("row-1", "Ada Lovelace")
                .secondary("Kernel timings")
                .tag("Review", Tone::Accent)
                .trailing("14:22")
                .unread(true)
                .selected(s.list.selected == 0)
                .glide("cursor")
                .build(p),
        )
        .child(KeyHintBar::new("hints").hint(&["J", "K"], "move").hint(&["/"], "filter").build(p));

    let detail = col()
        .w_full()
        .h_full()
        .fill(p.spec.bg_card)
        .child(text(p.format_title("Kernel timings")).font(p.headline()).color(p.text()))
        .child(p.divider())
        .child(text("The new scheduler removes the stall on cold start.").font(p.reading()).color(p.text()).wrap());

    let body = SplitPane::new("split", list, detail, &s.split, |st: &mut State| &mut st.split).build(p);
    let shell = THEME.recommended_shell();
    let window = AppShell::new("Inbox", body)
        .fill_body(true)
        .style(shell)
        .nav([NavItem::new("inbox", &icons::INBOX, "Inbox").selected(true).shell(shell).build(p)])
        .sidebar(&s.sidebar, |st: &mut State| &mut st.sidebar)
        .build(p);
    rune_kit::root(window, vec![])
}

fn spec() -> AppSpec<State> {
    AppSpec {
        fonts: THEME.fonts(), // or fonts::FONTS for every direction
        families: rune_ui::fonts::FAMILIES,
        ..AppSpec::new("My App", (1160.0, 740.0), State::default, view)
    }
}
```

Write a brief and pick a direction before any UI code (see `tetrastack/brief.md`). The directions are starting points studied from sources. Tune the palette to the product in a `ThemeDraft` of your own; do not ship one unchanged and call it a design.

## What a direction decides

`DirectionTheme::spec(dark)` resolves to a `ThemeSpec`. Components read it through `Paint`.

| Part | Type | Decides |
| --- | --- | --- |
| Palette | `ThemeSpec` colours | Five surfaces, three inks, accent, selection, header, borders, status. Inks are corrected to WCAG floors at build. |
| Type | `TypeVoice` | Display, body, label, caption, reading and mono faces, with weight, case, tracking and scale per role. |
| Idiom | `Idiom` | `Selection`, `TabStyle`, `LabelStyle`, `BadgeStyle`, `Divider`, `Marker`, `HeaderStyle`. |
| Material | `Material`, `Texture` | What the window ground, panels and input surfaces are printed with; a backdrop gradient and a light. |
| Physics | `SurfaceStyle`, `Radii`, `lift` | Studio light, hard offset, two-step bevel, gel, hairline, pixel step, print outline, bloom. |
| Motion | `MotionProfile` | Overlay and disclosure springs, press travel, hover decay, whether selections glide or cut. |
| Fit | `recommended_shell()`, `recommended_density()` | The shell and density the direction was drawn for. |

### Idioms

| Selection | Looks like | Used by |
| --- | --- | --- |
| `Wash` | Tinted rounded fill | Warm Paper, Braun, Bento, Lens |
| `Invert` | Solid block, copy knocked out | Raw Text, Win95, Classic Mac, Transit, Title Card |
| `Bar` | Accent bar on the leading edge | Swiss, Hardware, Magazine, Manuscript |
| `Outline` | Key line round a tint | Ukiyo-e, Blueprint, NERV, Neobrutalism |
| `Slab` | Leaning solid slab | Kinetic Menu |
| `Rules` | Hairlines above and below | Tufte, Editorial Grandeur, Art Deco |
| `Cursor` | A pointing marker | Game Boy |
| `Marker` | Highlighter stroke | Riso, Scrapbook, Hand-Drawn |
| `Gloss` | Lit gel | Aero, Y2K, Skeuomorphism |

Labels, tabs, badges, dividers, row marks and the pane header have the same kind of vocabulary (`[ LABEL ]`, `## label`, a ruled field cell, dotted leaders, a sign band; folder tabs, brackets, slabs; stamps, solid bullets, bare signal dots). Read `theme/spec.rs` for the full lists.

## Drawing with `Paint`

Never hard-code a font, a radius or a rule. Ask the paint.

**Type roles**

| Call | Use |
| --- | --- |
| `p.title()` | Pane and sheet titles, in the display face |
| `p.display()`, `p.headline()` | Content titles (18 and 22 points before the direction's scale) |
| `p.label()`, `p.section_label("Today")` | Section labels; the second draws the direction's own form |
| `p.row_title()`, `p.strong()` | UI copy and its emphasis |
| `p.description()`, `p.meta()`, `p.tag()` | Secondary copy, captions and timestamps, chip text |
| `p.reading()` | Long-form content: face, size and leading |
| `p.mono()`, `p.tabular(style)` | Code and IDs; figures that change in place |
| `p.format_title(s)`, `p.format_label(s)` | The direction's casing |

**Ornament** (`rune_ui::ornament`)

| Call | Draws |
| --- | --- |
| `p.divider()` | A rule in the direction's weight: hair, dotted, dashed, double, thick |
| `ornament::selected(row, p, radius)` | The selection idiom under a row. Call before adding children. |
| `ornament::selected_gliding(row, p, radius, Some(id))` | The same, flying between rows that share `id` |
| `ornament::selected_inks(p)`, `selection_is_solid(p)` | Inks for copy on a selected row |
| `ornament::highlighted(row, p)` | A menu or palette highlight |
| `ornament::marker(p, color, live)` | The unread or live mark |
| `ornament::tag(p, colors, spec)` | A badge in the badge idiom (`Badge` and `StatusPill` use it) |
| `ornament::backdrop(p)` | The window ground's gradient, light and print |

**Material** (`rune_ui::material`)

`material::printed(el, print, p.hair, radius)` lays a texture under an element's children. `material::living(..)` does the same for the one surface that takes input and lets a dither field breathe (still under reduced motion). Textures are analytic coverage functions rendered into device pixels and cached: `Grain`, `Fiber`, `Laid`, `Linen`, `Dither`, `Grid`, `Dots`, `Scanline`, `Lcd`, `Pinstripe`, `Checker`, `Halftone`, `Hatch`, `Brushed`, `Stipple`, `Blotch`, `Woodgrain`, `Hazard`, `Terrazzo`, `DotRule`, `DashRule`.

**Surfaces and corners**

`surface::apply(el, p, SurfaceLevel::Card, radius)` gives a panel, card, popover or overlay the direction's rim, bevel and lift. `surface::control_field(..)` is for anything that takes input. `p.corner(el, r)` and `el.rounded_for(p, r)` round the way the direction rounds: square directions stay square.

**Motion**

`motion::tactile_press(el, p)` squeezes in studio directions, sinks into the shadow in hard-offset ones and into the bevel in 1995. Tab indicators and list selections glide with shared-element motion unless the direction cuts (`MotionProfile::Instant`) or the reader asked for reduced motion.

## Authoring a direction

```rust
use rune_ui::theme::{Density, Radii, ThemeDraft};
use rune_ui::{BadgeStyle, Idiom, LabelInk, LabelStyle, MotionProfile, Selection, ShellStyle, SurfaceStyle, TabStyle, Texture, TypeVoice, fonts};

let spec = ThemeDraft::new(dark)
    // window, sidebar, panel, card, control
    .surfaces(0xe6dfce, 0xe9e3d3, 0xf7f1e4, 0xfcf8ee, 0xfffcf4)
    .inks(0x2a2118, 0xb4532a)
    .build_of(SurfaceStyle::SoftBloom, 0.5, Radii { xs: 2.0, sm: 4.0, md: 6.0, lg: 9.0, xl: 12.0 }, true)
    .voice(TypeVoice::new().display(fonts::SERIF, 600.0, -0.2).reading(fonts::SERIF, 16.0, 26.0))
    .idiom(Idiom::new().selection(Selection::Bar).tab(TabStyle::Underline).label(LabelStyle::Rule, LabelInk::Muted).badge(BadgeStyle::Plain))
    .panel(Texture::Grain, 0.05)
    .feel(MotionProfile::Dreamy, ShellStyle::FloatingPanel, Density::Roomy)
    .build();
```

`build()` keeps the palette's character and pulls any ink that misses its contrast floor.

## Directions

| Category | `DirectionTheme` |
| --- | --- |
| Editorial and print | `WarmPaper`, `IllustratedSerif`, `EditorialGrandeur`, `EditorialMagazine`, `TufteDataInk`, `MuseumArchive`, `IlluminatedManuscript`, `UkiyoeWoodblock`, `RisographZine`, `Scrapbook`, `HandDrawnSketch` |
| Technical and ops | `HardwareSpecimen`, `RawText`, `NativeMaterial`, `Blueprint`, `Schematic`, `Fui`, `EvangelionNerv`, `ReceiptThermal` |
| Modernist and grid | `BraunFunctionalism`, `SwissTypographic`, `TransitSignage`, `BentoGrid`, `Bauhaus`, `ArtDeco` |
| Atmospheric and craft | `LiveDither`, `Lens`, `Painterly`, `GrecoFuturism`, `Solarpunk` |
| Expressive and bold | `TitleCard`, `KineticMenu`, `Neobrutalism`, `Constructivism`, `Memphis`, `AcidGraphics` |
| Retro and tactile | `Skeuomorphism`, `RetroClassicMac`, `RetroWin95`, `FrutigerAero`, `Y2kChrome`, `GameBoyDmg`, `Pico8` |

`theme.summary()` says in a line what each one is built from. The gallery shows them all.

## Fonts

27 files, about 5.8 MB. The core trio is Inter, CommitMono and Source Serif 4. Display faces, each subset to Latin: Shippori Mincho B1, Barlow Condensed, Jost, EB Garamond, Playfair Display, Cinzel, Caveat, Shantell Sans, Michroma, Syne, Fraunces, ET Book, Departure Mono, ChicagoFLF, W95FA. Licences are in `crates/rune-ui/assets/fonts/LICENSES.md`.

`fonts::FONTS` registers everything. `DirectionTheme::fonts()` returns the core trio plus what one direction sets type in.

## Components

- **Shell**: `AppShell` (`SettingsShell`), `NavItem`, `nav_group`, `SidebarState`, three `ShellStyle`s, a compact top bar under 800 points.
- **Workspace**: `SplitPane`, `ListState`, `ListRow`, `ListSectionHeader`, `SelectionBar`, `TabBar`, `SearchBar`, `TextField`, `Composer`, `Badge`, `AttachmentChip`, `StatusBar`, `KeyHintBar`, `ChordState`, `ChordBar`.
- **Controls**: `Button`, `ConfirmButton`, `CopyButton`, `Segmented`, `Picker`, `ActionMenu`, `Callout`, `StatusPill`, `EmptyState`.
- **Overlays**: `ModalPanel`, `ModalSheet`, `CommandPalette`, `ToastHost`, `ToastOverlay`.
- **Settings and facts**: `SettingsSection`, `SettingsRow`, `SettingsSearch`, `ShortcutRecorder`, keycaps, `FactRow`, `SecretRow`, `OtpRow`, `DecisionCard`, `PermissionChecklist`, `StepIndicator`, `DropZone`, `AboutPane`.

## Showcase and snapshots

```sh
cargo run -p rune-ui-showcase
```

- `Ctrl+K` opens the command palette (drill into "Switch direction theme" to search all 43).
- `Ctrl+1` to `Ctrl+7` switch panes. `Ctrl+B` collapses the sidebar.
- In the workspace: `j`/`k` move, `Shift`-click and `Ctrl`-click multi-select, `/` filters, `v` toggles the detail pane, `g` arms the go-to chord.

Headless renders need no display:

```sh
cargo build -p rune-ui-showcase
./target/debug/rune-ui-showcase --list-scenes

# any direction, appearance and pane
RUNE_THEME=ukiyo-e-woodblock RUNE_DARK=1 RUNE_PANE=workspace \
  ./target/debug/rune-ui-showcase --snap out.png --scene custom --settle

# all 43 specimens on one sheet
RUNE_THEME=braun-functionalism RUNE_PANE=themes \
  ./target/debug/rune-ui-showcase --snap gallery.png --scene custom --settle --size 1040x3700 --scale 1.5

# states: workspace-empty, workspace-picked, workspace-list, modal-form, palette-themes, toasts
./target/debug/rune-ui-showcase --snap empty.png --scene workspace-empty --settle

# replay input (hover, Tab, keys) and capture a frame
./target/debug/rune-ui-showcase --snap focus.png --scene custom --script keys.json --at 0.9
```

Panes: `workspace`, `themes`, `controls`, `settings`, `shortcuts`, `modals`, `about`.

## Layout

```
crates/rune-ui/src/
  theme.rs                 Paint, Density, Metrics, Radii, type roles, cached Kit
  theme/spec.rs            ThemeSpec, ThemeDraft, TypeVoice, Idiom, Material, SurfaceStyle, MotionProfile
  theme/directions*.rs     The 43 directions, light and dark
  fonts.rs                 Bundled faces and family constants
  material.rs              Analytic textures, tile cache, printed and living overlays
  ornament.rs              Labels, dividers, markers, selection shapes, tags, window backdrop
  surface.rs               Surface levels, rims, bevels, control fields
  motion.rs                Springs, popover origins, tactile press
  settings/                Shell, sidebar, navigation, settings rows
  list.rs, tabs.rs, search_bar.rs, input.rs, badge.rs, status_bar.rs, split_pane.rs, keyboard.rs
  button.rs, segmented.rs, picker.rs, menu.rs, modal.rs, palette.rs, toast.rs, callout.rs, ...
apps/showcase/             Rune UI Studio (binary rune-ui-showcase)
```

## Verification

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Tests hold every direction in both appearances to WCAG floors (ink, muted, faint, accent, primary, status, and the ink on a selection), check that every texture tiles and prints, and that every ornament builds. `#![forbid(unsafe_code)]`, no `unwrap` or `expect` outside tests, no runtime layout or accessibility warnings.
