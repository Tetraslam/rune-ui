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
use rune::{AppSpec, Cx, El, ScrollSpec, col, row, text};
use rune_ui::{
    AppShell, DirectionTheme, ListRow, ListSectionHeader, ListState, NavItem, Paint, SidebarState, SplitPane,
    SplitState, TabBar, TabItem, icons, list, tabs,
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

    let tabs = TabBar::new("tabs", vec![TabItem::new("all", "All"), TabItem::new("open", "Open").count(3)], &s.tab).build(p);
    let rows = col()
        .w_full()
        .child(ListSectionHeader::new("today", "Today").first(true).build(p))
        .child(
            ListRow::new("row-1", "Maya Okafor")
                .secondary("72-hour skill dropped after the bathymetry update")
                .snippet("Do that. I'll hold the tag until it's in.")
                .count(3)
                .attachment(true)
                .trailing("14:22")
                .unread(true)
                .selected(s.list.selected == 0)
                .glide("cursor")
                .build(p),
        );
    let list = col()
        .w_full()
        .h_full()
        // The first tab's label starts on the rows' copy rail.
        .child(row().h(48.0).pl(list::text_rail(p) - tabs::STRIP_PAD - tabs::lead_inset(p)).center_y().child(tabs))
        .child(p.divider())
        .child(rows.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0));

    let detail = col()
        .w_full()
        .h_full()
        .px(32.0)
        .pt(26.0)
        .gap(12.0)
        .child(text(p.format_title("72-hour skill dropped after the bathymetry update")).font(p.headline()).color(p.text()).wrap())
        .child(text("It is not spread evenly. The twelve estuary gauges account for nearly all of it.").font(p.reading()).color(p.text()).wrap());

    let body = SplitPane::new("split", list, detail, &s.split, |st: &mut State| &mut st.split).build(p);
    let shell = THEME.recommended_shell();
    let window = AppShell::new("Inbox", body)
        .fill_body(true)
        .style(shell)
        // The sidebar says where you are; a header is drawn only where it is the direction's own
        // caption bar (Windows 95, System 7).
        .header_idiomatic()
        .nav([NavItem::new("inbox", &icons::INBOX, "Inbox").selected(true).shell(shell).build(p)])
        .sidebar(&s.sidebar, |st: &mut State| &mut st.sidebar)
        .build(p);
    rune_kit::root(window, vec![])
}

fn spec() -> AppSpec<State> {
    AppSpec {
        fonts: THEME.fonts(), // or fonts::FONTS for every direction
        families: rune_ui::fonts::FAMILIES,
        ..AppSpec::new("My App", (1280.0, 800.0), State::default, view)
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
| Idiom | `Idiom` | `Selection`, `TabStyle`, `LabelStyle`, `BadgeStyle`, `Divider`, `Marker`, `HeaderStyle`, and the anatomy axes: `Lead` (how prose opens), `NavMark` (what stands before a place), `ChartStyle`, row leaders, quiet unread marks. |
| Material | `Material`, `Texture` | What the window ground, panels and input surfaces are printed with; a backdrop gradient and a light. |
| Physics | `SurfaceStyle`, `Radii`, `lift` | Studio light, hard offset, two-step bevel, gel, hairline, pixel step, print outline, bloom. |
| Motion | `MotionProfile` | Overlay and disclosure springs, press travel, hover decay, whether selections glide or cut, and how a surface arrives (`motion::arrival`). |
| Form | `open_forms`, `tight`, `sketch`, `one_live_field`, `reading_sheet` | Ruled forms with no cards, close rows, hand-drawn strokes, one printed input, the reader as one sheet on an open ground. |
| Fit | `recommended_shell()`, `recommended_density()` | The shell and density the direction was drawn for. |

### Idioms

| Selection | Looks like | Used by |
| --- | --- | --- |
| `Wash` | Tinted rounded fill | Warm Paper, Bento, Lens |
| `Invert` | Solid block, copy knocked out | Raw Text, Win95, Classic Mac, Transit, Title Card, Braun (a black key), Y2K (a readout strip) |
| `Bar` | Accent bar on the leading edge | Swiss, Hardware, Magazine, Manuscript |
| `Outline` | Key line round a tint | Ukiyo-e, Blueprint, NERV, Neobrutalism |
| `Slab` | Leaning solid slab | Kinetic Menu |
| `Rules` | Hairlines above and below | Tufte, Editorial Grandeur, Art Deco |
| `Cursor` | A pointing marker | Game Boy |
| `Marker` | Highlighter stroke | Riso, Scrapbook, Hand-Drawn |
| `Brackets` | Four reticle corners | FUI |
| `Gloss` | Lit gel | Aero, Skeuomorphism |

Labels, tabs, badges, dividers, row marks and the pane header have the same kind of vocabulary (`[ LABEL ]`, `## label`, a ruled field cell, dotted leaders, a sign band; folder tabs, brackets, slabs; stamps, solid bullets, bare signal dots). Read `theme/spec.rs` for the full lists.

### Hover, press, focus, arrival

`interact` draws each state in the direction's material, so no two directions answer the hand the same way.

| State | Rule | Examples |
| --- | --- | --- |
| Hover | A mark of its own, never the selection at half strength, standing a point clear of its neighbours (`interact::hover_row`). | A hairline ring (Wash), a tint inside where the key line would be (Outline), a margin tick (Invert), a dab of the marker in the margin (Marker), two inner reticle corners (Brackets), a hollow pointer (Cursor), a catchlight on clear glass (Gloss). Win95 and System 7 rows have none. |
| Press | The material giving (`button::dress`, `motion::tactile_press`). | Print, instruments and pixels reverse ink for paper; a hard-shadowed face travels the depth of its shadow and the shadow goes; a 1995 bevel reverses; gels darken; studio controls squeeze. |
| Focus | The direction's own line, standing off the control (`interact::ring`). | Accent halo, second black frame, the dotted inner rectangle of 1995. |
| Arrival | `motion::arrival(p)`: `Cut` or `Travel { scale, rise, springs }`, used by sheets, popovers, menus and toasts. | Studio surfaces grow and rise, paper is laid down without growing, instruments slide a short way, hard slabs overshoot, glass takes its time, old machines cut. |
| Selection | Every mark cuts to the new row or tab with its inks, in one frame; only the pointing cursor of a pixel list travels. | A block that flew down a list would blot out every row it crossed. |
| Switch | Each tradition's own control (`settings.rs`). | Pill in studio, gel and bloom; a square slide in print, instruments and hard shadows; a check box before its label in bevels, pixels and drawings; `[x]` where controls are written. |

Reduce Motion lands every state at once. Mid-flight frames are captured by `scripts/render.sh OUT interact`.

### Anatomy

| Piece | Where | What it does |
| --- | --- | --- |
| `Prose` | `prose.rs` | Reading copy; `.lead(true)` opens the first paragraph with the direction's `Lead`: a raised initial on the first baseline, or an illuminated one. |
| `surface::mini_caps`, `KeyLook` | `surface.rs` | A key legend as the direction draws one: cap, bevel, gel, outline, hard, hand-drawn, or written (`[CTRL+K]`). |
| `chart::style_of` | `chart.rs` | Line, stepped pixels, Tufte's range frame, a reticle, lit cells, a drafting grid, two passes of a pen. |
| `sketch` | `sketch.rs` | Pen-stroke frames and rules for a direction that is drawn. |
| `Headline` | `prose.rs` | The leading title of a page: the headline face wrapped, or composed where the direction composes its titles: a title card (reversed, squeezed, three unequal lines each scaled to the measure), a station sign band, or a rising diagonal over two bars. |
| `surface::block`, `Block` | `surface.rs` | How one piece of content is set apart from the next: a rule on a continuous page, a tile of its own span, or a taped paper clipping on its own stock. Settings pages follow (a grid of tiles, taped slips). |
| `atmosphere::layer`, `Atmosphere` | `atmosphere.rs` | What lies behind the whole window: watercolour washes with tide lines, blooms and granulation, or daylight through a four-pane window. With `reading_sheet` the list lies on the ground and the reader is the one crisp sheet over it. |
| `segmented::SegLook` | `segmented.rs`, `picker.rs` | Choices and dropdowns in the tradition's own anatomy: a groove with a sliding pill, a bank of moulded or bevelled keys, outlined blocks on hard shadows, marks standing on the page (rule, key line, reticle, marker), or `(*) a ( ) b`; a combo field with its arrow button, a ruled value, `[value v]`. |
| `ornament::register` | `ornament.rs` | A ruled register of labelled fields for directions that catalogue. |
| `leaf_corners`, `block_caret` | `theme/spec.rs` | Mismatched leaf-form corners on every piece; a block cursor the width of a character cell. |
| `SplitPane`, `Seam`, `GUTTER` | `split_pane.rs` | One gutter everywhere; the seam takes only its own width and the reader gives way before the list. |

## Drawing with `Paint`

Never hard-code a font, a radius or a rule. Ask the paint.

**Type roles**

| Call | Use |
| --- | --- |
| `p.title()` | Pane and sheet titles, in the display face |
| `p.display()`, `p.headline()` | Content titles (18 and 22 points before the direction's scale) |
| `p.label()`, `p.section_label("Today")` | Section labels; the second draws the direction's own form |
| `p.row_title()`, `p.strong()` | UI copy and its emphasis |
| `p.description()`, `p.meta()`, `p.tag()` | Secondary copy, captions and timestamps (always upright), chip text |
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

`surface::apply(el, p, SurfaceLevel::Card, radius)` gives a panel, card, popover or overlay the direction's rim, bevel and lift. `surface::control_field(..)` is for anything that takes input. `surface::well(scrolling_content, p)` sinks a list or a document into the chrome where the direction has a content well (the white, bevelled list of a 1995 window) and does nothing anywhere else. `p.corner(el, r)` and `el.rounded_for(p, r)` round the way the direction rounds: square directions stay square.

**Motion**

`motion::tactile_press(el, p)` squeezes in studio directions, sinks into the shadow in hard-offset ones and into the bevel in 1995. Tab indicators and list selections glide with shared-element motion unless the direction cuts (`MotionProfile::Instant`) or the reader asked for reduced motion.

## What the kit will not do for you

The defaults are quiet on purpose. Keep them that way in an app:

- **A row carries one mark.** `ListRow` draws a marker for unread and nothing for read. Files and message counts recede to the trailing edge as a glyph and a figure. `.tag(word, tone)` is plain toned copy for the rare row whose state changes what you do next; there is no capsule.
- **Colour means one thing.** The accent is for what is live, unread or yours. A switch that is on takes the primary action's fill, not the accent. Status colour appears only where something failed.
- **Captions are upright.** `p.meta()` never italicises. Two directions keep an italic because their sources do (Tufte's heads, Persona's slanted condensed labels); nothing else does.
- **A header is not a habit.** `AppShell::header_idiomatic()` leaves the pane header out unless the direction's header is an operating system's caption bar. Use `.header(true)` for a page that needs its title (settings).
- **Pre-switch systems get check boxes.** `SettingsRow::switch` draws a check box in the bevelled and pixel directions.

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

`theme.summary()` says in a line what each one is built from. The specimen app draws any of them.

## Fonts

27 files, about 5.8 MB. The core trio is Inter, CommitMono and Source Serif 4. Display faces, each subset to Latin: Shippori Mincho B1, Barlow Condensed, Jost, EB Garamond, Playfair Display, Cinzel, Caveat, Shantell Sans, Michroma, Syne, Fraunces, ET Book, Departure Mono, ChicagoFLF, W95FA. Licences are in `crates/rune-ui/assets/fonts/LICENSES.md`.

`fonts::FONTS` registers everything. `DirectionTheme::fonts()` returns the core trio plus what one direction sets type in.

## Components

- **Shell**: `AppShell` (`SettingsShell`), `NavItem`, `nav_group`, `SidebarState`, three `ShellStyle`s, a compact top bar under 800 points.
- **Workspace**: `SplitPane`, `ListState`, `ListRow`, `ListSectionHeader`, `SelectionBar`, `TabBar`, `SearchBar`, `TextField`, `Composer` (`.footer(false)` for the editor alone), `Badge`, `AttachmentChip`, `StatusBar`, `KeyHintBar`, `ChordState`, `ChordBar`.
- **Figures**: `sparkline`, `sparkline_about` (with a datum rule), `LineChart` with `Series` (labels at the ends of the lines, no legend).
- **Controls**: `Button`, `ConfirmButton`, `CopyButton`, `Segmented`, `Picker`, `ActionMenu`, `Callout`, `StatusPill`, `EmptyState`.
- **Overlays**: `ModalPanel`, `ModalSheet`, `CommandPalette`, `ToastHost`, `ToastOverlay`.
- **Settings and facts**: `SettingsSection`, `SettingsRow`, `SettingsSearch`, `ShortcutRecorder`, keycaps, `FactRow`, `SecretRow`, `OtpRow`, `DecisionCard`, `PermissionChecklist`, `StepIndicator`, `DropZone`, `AboutPane`.

## The specimen app

`apps/showcase` is one small working app drawn in whichever direction you pick: a forecasting lab's mail, the training runs that mail is about, and its settings. It is how a direction is judged, at full size, on prose, figures, a chart, a form and the overlays, with content that belongs together.

```sh
cargo run -p rune-ui-showcase
```

| Key | Does |
| --- | --- |
| `[` `]` | Previous, next direction (`Ctrl Alt [` and `]` work with a sheet or the palette open) |
| `T` | Light or dark |
| `Ctrl K` | Commands (every view, every direction, every action) |
| `J` `K`, `R`, `E`, `U`, `/`, `V`, `C` | Next and previous, reply, archive, read or unread, search, show or hide the reader, new message |
| `G` then `I` `D` `S` `R` | Go to inbox, drafts, sent, runs |
| `,` `?` `Ctrl B` | Settings, every key, hide the sidebar |

The direction switcher at the top of the sidebar opens the same list as `Ctrl K`.

### Rendering it

Renders are headless, one full-size PNG per frame (2560 by 1600 at the default window and scale). Look at them at 1:1; a contact sheet hides exactly what matters.

```sh
scripts/render.sh out                              # all 43: inbox in light, runs in dark
scripts/render.sh out settings light               # all 43 in one view and appearance
scripts/render.sh out inbox dark compose           # all 43 in one state
scripts/render.sh out runs dark running fui        # one frame
scripts/render.sh out interact                     # hover, press, focus and mid-flight frames, all 43
scripts/render.sh out interact fui                 # the same for one direction
```

Views: `inbox`, `drafts`, `sent`, `archive`, `runs`, `settings`. States (`--scene`): `view`, `list`, `reply`, `picked`, `search-empty`, `palette`, `directions`, `compose`, `stop-run`, `running`, `diverged`, `shortcuts`, `toast`.

Directly, for one frame:

```sh
RUNE_THEME=ukiyo-e-woodblock RUNE_DARK=1 RUNE_VIEW=runs \
  ./target/debug/rune-ui-showcase --scene view --start 0.8 --fps 60 --frames 1 --out dir
./target/debug/rune-ui-showcase --directions       # every direction id
```

Always pass `--out` (or `--snap`) when you mean a render: the bare binary opens the window. Prefer `--out`: it writes a frame in a fraction of a second where `--snap` takes about twenty. The sweep steps through the directions from one process with a key script; all five views and every interaction frame for 43 directions render in under a minute.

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
  motion.rs                Springs, popover origins, tactile press, arrival per direction
  interact.rs              Hover, press and focus in each direction's material
  atmosphere.rs            Washes and window light behind the whole window
  prose.rs                 Reading copy and its opening
  sketch.rs                Hand-drawn strokes
  settings/                Shell, sidebar, navigation, settings rows
  list.rs, tabs.rs, search_bar.rs, input.rs, badge.rs, status_bar.rs, split_pane.rs, keyboard.rs
  chart.rs                 Sparkline and line chart
  button.rs, segmented.rs, picker.rs, menu.rs, modal.rs, palette.rs, toast.rs, callout.rs, ...
apps/showcase/src/
  data.rs                  The lab's mail and runs
  frame.rs                 The window: direction switcher, navigation, overlays
  views/                   mail.rs, runs.rs, settings.rs
  overlays.rs, commands.rs New message, confirmations, keys; the command palette
scripts/render.sh          Full-size headless renders of every direction
```

## Verification

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Tests hold every direction in both appearances to WCAG floors (ink, muted, faint, accent, primary, status, and the ink on a selection), check that every texture tiles and prints, and that every ornament builds. `#![forbid(unsafe_code)]`, no `unwrap` or `expect` outside tests, no runtime layout or accessibility warnings.
