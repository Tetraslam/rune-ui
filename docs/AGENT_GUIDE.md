# Build a desktop app with rune-ui

Write the first acceptance test before drawing the window. For a Jellyfin client: filter the library, preview a film, start playback, seek, then return to the same poster. The player stays reachable while browsing. Disconnect the server during the seek. Show the last confirmed position and a retry action; never mark the film watched on a failed request.

Start from [Kaleidoscope](../apps/kaleidoscope/src/lib.rs) for the library and transport. Keep authentication, streaming and server state in the host. Use the server's item ID for selection, history and element keys. An index belongs only to the current filtered projection.

For a smaller starting point, use [starter_workspace.rs](../crates/rune-ui/examples/starter_workspace.rs) for a searchable table and Quick Look or [starter_instrument.rs](../crates/rune-ui/examples/starter_instrument.rs) for scrubbing and undo. Both include headless tests and use the crate-root re-exports (`rune_ui::*`).

## Wire the window

Use the [README dependencies](../README.md#one-shot-desktop-app). This shell displays a queue and a favourites filter. Populate `films` from the host; the empty state is valid before the first sync. The command palette already includes appearance controls.

```rust
use rune::{App, AppSpec, Cx, El, KeyEvent, Tx, text};
use rune_ui::{AppFrame, DirectionTheme, Lens, NavItem, ScrubberState, SidebarSection,
    TickGroup, Tickable, WorkspaceState, fonts, icons, lens, reactive_field};

struct Film { title: String, favourite: bool }
struct Library {
    ws: WorkspaceState,
    films: Vec<Film>,
    favourites_only: bool,
    scrub: ScrubberState,
    drop_motion: reactive_field::DropMotion,
}
fn init() -> Library {
    Library {
        ws: WorkspaceState::from_env(DirectionTheme::Lens, true),
        films: vec![], favourites_only: false,
        scrub: ScrubberState::default(), drop_motion: Default::default(),
    }
}
fn view(s: &Library, cx: &mut Cx<Library>) -> El {
    let ws: Lens<Library, WorkspaceState> = lens!(Library => ws);
    let p = s.ws.paint(cx);
    let primary = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };
    let nav = SidebarSection::new("library", "Library")
        .item(NavItem::new("queue", &icons::INBOX, "Queue")
            .count(s.films.len()).selected(!s.favourites_only)
            .on_press(|s: &mut Library| s.favourites_only = false))
        .item(NavItem::new("stars", &icons::STAR, "Favourites")
            .selected(s.favourites_only)
            .on_press(|s: &mut Library| s.favourites_only = true))
        .item(NavItem::new("commands", &icons::SEARCH, "Commands")
            .utility(true).shortcut(&[primary, "K"])
            .on_press(|s: &mut Library| s.ws.palette.open()));
    let next = s.films.iter().find(|f| !s.favourites_only || f.favourite);
    let title = match next {
        Some(f) => format!("Up next: {}", f.title),
        None if s.favourites_only => "No favourites in queue".into(),
        None => "Queue empty".into(),
    };
    let body = text(title).font(p.headline()).color(p.text()).wrap();
    AppFrame::new("Library", s, ws, body).header_idiomatic()
        .nav_sections([nav]).focus_return("commands").build(cx)
}
fn key(s: &mut Library, e: &KeyEvent, tx: &mut Tx) -> bool {
    s.ws.handle_key::<Library>(e, tx.text_focused(), tx, || "commands".into(), |_, _| {})
}
fn poll(s: &mut Library, now: f64, tx: &mut Tx) -> bool {
    let mut controls = TickGroup([&mut s.scrub, &mut s.drop_motion]);
    s.ws.tick(now, tx, &mut [&mut controls]) | s.ws.layers.tick(now, tx)
}
fn main() {
    let spec = AppSpec {
        fonts: fonts::FONTS, families: fonts::FAMILIES,
        poll: Some(poll), on_key: Some(key),
        ..AppSpec::new("Library", (1280., 800.), init, view)
    };
    App::new(spec).prewarm_shaders(reactive_field::shaders()).run();
}
```

`lens!` projects a field through two function pointers. Keep each controller in host state across builds. `WorkspaceState::tick` visits toasts, pending commands and the extra controllers. Tick the layer stack separately for timed locks. Use `|` so a change in one clock never skips another. `Tickable::deadline` takes the form of an absolute time in seconds; return `None` at rest.

`NavItem::shortcut` prints a hint. `handle_key` supplies the actual Ctrl/Cmd+K binding. For app actions, register shortcuts with `ws.commands`, supply palette items through `AppFrame::commands`, and route both paths to the same action. Replace the empty command callback when registering commands. Keep ordinary letter shortcuts away from focused editors and open overlays.

## Own dismissal once

1. Open a sheet with `s.ws.open_modal("details", "poster-42", ModalScope::ContentInset)` using `rune_ui::layers::ModalScope`. Check the return value. Mount it through `AppFrame::overlays` only while `s.ws.layers.hit("details").is_some()`. The stack is the visibility source.
2. Use `ModalScope::Window` to block ordinary chrome too. For `ContentInset`, match the scrim and hit region to the content bounds. Put transport outside scrolling content with `AppFrame::bottom_dock` (forwards to `AppShell::bottom_dock`). Register it as `LayerKind::Persistent` when routing hits through `LayerStack`; layout alone doesn't register ownership. Persistent targets are exempt from modal focus blocking.
3. Push a menu with the sheet's `LayerId` as parent. Paint back to front. Capture the opener with `push_capturing` or supply `FocusReturn::Key` or `FocusReturn::FallbackChain`. Restore focus after layout to a live key, falling back to the grid if filtering removed the poster.
4. Let composition finish first. Give Escape one owner. `handle_key` already pops a palette step, closes the palette or dispatches to the stack. Stop on `true`. With custom routing call `LayerStack::escape` once and honour `consumed`, including when a lock prevents closing. Use `close_modal::<Library>` for an explicit close action. Never replay the same event into the revealed view.

Test menu → sheet → poster with two Escapes. Press outside a menu and release over Play: playback must stay paused. See [layer transactions](../crates/rune-ui/src/layers.rs) and [workspace routing](../crates/rune-ui/src/workspace.rs).

## Choose by interaction

| Task | Primitive | Contract |
| --- | --- | --- |
| Recognise artwork | `PosterGrid` | Cursor indexes the projection; open by stable ID. Bump `GridOptions::revision` when data changes under an index. |
| Compare columns | `DataTable` | Keep rows identifiable through sort and filter. Align numeric values. |
| Navigate branches | `TreeView` | Preserve expansion and keyboard traversal. Use a flat sidebar for destinations. |
| Seek through time | `TimeScrubber` | Bind `live` to playback position, use `preview` for inspection and `on_seek` for the player request. |
| Set a bounded value | `Slider` | Show range and units. Use `ScrubNumber` for precise drag plus typed entry; tick it for single-click editing. |
| Adjust a bank of parameters | `RotaryKnob` | Label each dial with its units. Commit one undo step per gesture. See [Synth’s panel](../apps/synth/src/panel.rs). |
| Paint a sequence | `StepMatrix` | Store zero-based steps by row: 0 off, 1 normal, 2 accent. Keep the playhead separate. See [Synth](../apps/synth/src/lib.rs). |
| Monitor a signal | `LevelMeter` | Supply levels in dB (−60 to 0). The host owns peak decay. Stop ticking at silence. |
| Compare parts of a whole | `SegmentedTrack` | Pass positive, finite weights. Match the legend to the weights, as in [Ledger](../apps/ledger/src/report.rs) and [Loom](../apps/loom/src/inspector.rs). |
| Show keyboard bindings | `ShortcutSheet` | Use `from_registry` for dispatched commands and `section` for local keys. |
| Confirm a destructive action | `ConfirmButton` | Second press confirms in place. Poll `ConfirmState` for expiry. |
| Require sustained intent | `confirm_button::HoldButton` | Poll `HoldState`; abort on target change or deactivation. Early release and Escape cancel. |
| Annotate or inspect | `Marginalia` / `SplitPane` | Measure the available width for a note rail. Use a draggable split for two independent work areas. |
| Preview in place | `QuickLook` | Return to the initiating item. Use `gallery` for neighbours. |
| Rename or classify | `InlineEdit` / `TagInput` | Keep drafts local; persist a committed name or a set of tags. |
| Import files | `reactive_field::ReactiveDropZone` | Bind `DropMotion`, show rejected files and stage valid rows before committing. |
| Read a console | `nerv_instruments` | `SevenSeg` for digits, `SharedEdgeStrip` for adjacent channels, `VoteCells` for votes, `ActionBand` for an intervention. |

## Change pixels without rebuilding

Keep a `rune::Live<T>` in host state. For a light field, initialise `Live::new([0.42_f32, 0.34])` once and pass its handle to `reactive_field::light_in(p, cx.renderer_kind(), &s.point)`. In a pointer handler with local coordinates:

```rust
point.set([(ev.x / ev.w.max(1.)).clamp(0., 1.), (ev.y / ev.h.max(1.)).clamp(0., 1.)]);
tx.live_only();
```

Use `tx.live_only()` only when every change in the transaction is live-bound. Text, layout, focus and accessibility changes need normal updates. For the built-in binding see [`optical_surface_in`](../crates/rune-ui/src/reactive_field.rs). Use a fixed light at rest. Avoid a repeating timer for grain or gloss.

An element shader replaces its subtree's pixels. Put the inert art first and readable children above it as siblings. Supply CPU source art, prewarm WGSL once, and verify that changing the uniform changes pixels inside the clip only. Freeze decorative motion for `p.reduced_motion` and `MotionProfile::Instant`; preserve input and final state.

## Headless verification

From the workspace root, use the lab binary. Bare demo binaries open windows. The lab runs registered apps and recorded input sequences. For a new app implement `Demo` and cases in [tape.rs](../tools/rune-ui-lab/src/tape.rs), then register it in [APPS](../tools/rune-ui-lab/src/main.rs). Passing the reference app's tests covers only that app.

```sh
cargo run --release -p rune-ui-lab -- --help
cargo run --release -p rune-ui-lab -- gate --app kaleidoscope --theme lens --appearance both --scale 1.25 --jobs 1
cargo run --release -p rune-ui-lab -- gate --app kaleidoscope --theme raw-text --appearance both --scale 1.5
cargo run --release -p rune-ui-lab -- audit-gpu --app kaleidoscope --theme lens --appearance both --scale 1.5 --out target/audit
cargo run --release -p rune-ui-lab -- shader-proof --scale 1.25
cargo run --release -p rune-ui-lab -- shader-proof --scale 1.5
cargo run --release -p rune-ui-lab -- gallery --app kaleidoscope --out target/gallery --contact-sheet
```

Omit the case to include every tape and the gate's scene checks. For shared changes, run `gate --app all --theme vanguard --appearance both` (10 apps × 24 systems × 2 appearances = 480 cells per scale). Use `--theme all` to include experimental skins (540 cells). `gallery` makes a 6 × 4 Vanguard sheet for each appearance. Inspect individual plates at native scale. For failures, capture `loupe kaleidoscope/queue --out target/queue` or `filmstrip kaleidoscope/transport-scrub --out target/seek.png --diff` after the Cargo `--`.

Use `fuzz` to find unexpected input sequences. Run `shader-proof` for the 13 WGSL sources and `audit-gpu` for the composited scene. Compare release `bench` runs with the [measured app/scale pairs](BENCHMARKS.md).

## Release checklist

- [ ] Hit targets measure at least 24 × 24 pt, including compact chrome. Every action has a keyboard path, visible focus and an accessible name.
- [ ] Composited text reaches 4.5:1. Selected icons reach 3.5:1 (4.5:1 for `Selection::Invert`). Check the actual frame over textures and fades.
- [ ] Run the same actions with reduced motion and an Instant direction. Compare final selection, focus and content. No residual travel, wake deadlines, pending live updates or idle commits.
- [ ] Format values at the product's precision with units. No raw `f32` tails, non-finite readouts or clipped labels.
- [ ] Every visible action works. Verify empty, loading, error, retry and cancellation paths. Remove sample buttons and tutorial copy.
- [ ] Draw from `ws.paint(cx)`: `p.headline()` for titles, `p.meta()` for captions, `p.divider()` for rules. No direction-name branches or hardcoded widget colours. Check a narrow window and both appearances.
