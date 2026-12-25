# rune-ui

A native Rust desktop UI kit for [Rune](https://github.com/anomalyco/rune). Keep navigation, focus and playback in one window while changing the way it draws. The same selection can be a bar on paper, brackets on an instrument panel or inverse type in a System 7 window.

[Agent playbook](docs/AGENT_GUIDE.md) · [Direction field guide](docs/DIRECTIONS.md) · [Benchmarks](#benchmarks)

## One-shot desktop app

For a Rust 2024 binary next to this checkout, use the [workspace's Rune revision](Cargo.toml):

```toml
[dependencies]
rune-ui = { path = "../rune-ui/crates/rune-ui" }
rune = { git = "https://github.com/anomalyco/rune", rev = "080b6271e3f0d3e15b2d7c0a718265217a6a8084" }
```

This 15-line `src/main.rs` opens a Warm Paper window with a working appearance switch. The same example compiles as a [crate doctest](crates/rune-ui/src/lib.rs).

```rust
use rune::{App, AppSpec, Cx, El};
use rune_ui::{AppFrame, Button, DirectionTheme, Tickable, WorkspaceState, fonts, lens};
struct Desk { ws: WorkspaceState }
fn view(s: &Desk, cx: &mut Cx<Desk>) -> El {
    let body = Button::new("Toggle appearance").key("appearance")
        .on_press_tx(|s: &mut Desk, tx| s.ws.toggle_dark(tx)).build(s.ws.paint(cx));
    AppFrame::new("Desk", s, lens!(Desk => ws), body).no_sidebar().build(cx)
}
fn main() {
    let init = || Desk { ws: WorkspaceState::new(DirectionTheme::WarmPaper, false) };
    let mut spec = AppSpec::new("Desk", (960., 640.), init, view);
    (spec.fonts, spec.families) = (fonts::FONTS, fonts::FAMILIES);
    spec.poll = Some(|s, t, tx| s.ws.tick(t, tx, &mut []) | s.ws.layers.tick(t, tx));
    App::new(spec).run();
}
```

`lens!` creates a typed `Lens` into the host. The `Tickable` layer stack has its own deadlines, so `|` polls both clocks on every call. Use `fonts::FONTS` when switching directions, or `theme.fonts()` for a single direction. See [font licences](crates/rune-ui/assets/fonts/LICENSES.md).

## Four layers

| Layer | Responsibility |
| --- | --- |
| [Behavior](crates/rune-ui/src/behaviors.rs), [physics](crates/rune-ui/src/physics.rs) and [preferences](crates/rune-ui/src/prefs.rs) | Route commands, move focus, resolve drag thresholds and validate saved values. Controllers use host time. |
| Native Vulkan [reactive fields](crates/rune-ui/src/reactive_field.rs) and [atmospheres](crates/rune-ui/src/atmosphere.rs) | WGSL renders materials behind content. Live uniforms drive pointer light and ink without rebuilding the view. CPU rendering uses source artwork. |
| [Desktop](crates/rune-ui/src/workspace.rs) and [direct manipulation](crates/rune-ui/src/controls_extra.rs) | `WorkspaceState` owns the sidebar, commands, layers and toasts. `AppFrame` mounts the shell. Bind grids, scrubbers and editors to app state. |
| [Vanguard design systems](docs/DIRECTIONS.md) | `Paint` resolves type, geometry, selection, materials and motion for the current direction and appearance. |

`DirectionTheme::VANGUARD` contains 17 flagship directions (34 Light/Dark themes). `DirectionTheme::EXPERIMENTAL` adds 10 directions for **54 themes total**. `DirectionTheme::tier()` distinguishes `ThemeTier::Vanguard` from `ThemeTier::Experimental` (`rune_ui::surface::ThemeTier`). The workspace switcher cycles Vanguard.

## Reference apps

| App | Study it for |
| --- | --- |
| [showcase](apps/showcase) | Mail, training runs, settings and command routing |
| [kaleidoscope](apps/kaleidoscope) | Poster navigation, queue management and playback controls |
| [telemetry](apps/telemetry) | Synthetic write-path replay and instrument readouts |
| [folio](apps/folio) | Document navigation, nested citations, file intake and optical fields |
| [meridian](apps/meridian) | Pull request diffs, inline replies and guarded merge |
| [atelier](apps/atelier) | Parametric modelling, viewport selection and undoable scrubbing |

## Headless lab

[rune-ui-lab](tools/rune-ui-lab) replays inputs against the reference apps. Run `--help` for the registered case names. `APP/CASE` isolates a failure; omit the case for a full run of the selected app.

```sh
cargo run --release -p rune-ui-lab -- --help
cargo run --release -p rune-ui-lab -- gate --app showcase --theme vanguard --appearance both
cargo run --release -p rune-ui-lab -- gallery --app showcase --out target/gallery --contact-sheet
```

- `gate` checks layout, accessibility, motion and idle work. `fuzz` explores event sequences and replays failing traces.
- `audit-gpu` checks rendered pixels. `shader-proof` tests shader readiness, clipping and live changes.
- `loupe` enlarges a region. `filmstrip` records a sequence with timestamps. Inspect `gallery` plates at native scale for typography and alignment.
- `bench` enforces warm release timing budgets. See the [headless workflow](docs/AGENT_GUIDE.md#headless-verification) for exact commands.

## Benchmarks

Intel(R) Graphics (ARL), Vulkan, `--release`, Showcase in Lens Light at 1280 × 800 logical points. Three runs per scale, 2,865 warm frames each. CPU and GPU p99 each met the **120 Hz budget of < 8.33 ms**. Individual CPU frames exceeded it.

| DPI scale | Warm CPU p99 | Warm GPU p99 | First frame CPU | CPU frames over 1/120 s |
| --- | ---: | ---: | ---: | ---: |
| 1.25× | 7.397 ms | 4.147 ms | 77.674 ms | 24 |
| 1.5× | 8.174 ms | 5.470 ms | 47.294 ms | 25 |

At both scales, `shader-proof` changed pixels with **0 rebuilds and 0 relayouts** for warp, ink, pointer light and Folio's optical surface. Structural actions in the full benchmark still rebuild the view.

```sh
cargo run --release -p rune-ui-lab -- bench --app showcase --theme lens --runs 3 --jobs 1
cargo run --release -p rune-ui-lab -- shader-proof --scale 1.25
cargo run --release -p rune-ui-lab -- shader-proof --scale 1.5
```

## Development

```sh
cargo test --doc -p rune-ui
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
