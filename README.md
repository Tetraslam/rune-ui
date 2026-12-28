# rune-ui

A native Rust desktop UI kit for [Rune](https://github.com/anomalyco/rune). Keep navigation, focus and playback in one window while changing the way it draws. The same selection can be a bar on paper, brackets on an instrument panel or inverse type in a Computah card.

[Agent playbook](docs/AGENT_GUIDE.md) · [Direction field guide](docs/DIRECTIONS.md) · [Benchmarks](docs/BENCHMARKS.md)

## One-shot desktop app

For a Rust 2024 binary next to this checkout, use the [workspace's Rune revision](Cargo.toml):

```toml
[dependencies]
rune-ui = { path = "../rune-ui/crates/rune-ui" }
rune = { git = "https://github.com/anomalyco/rune", rev = "080b6271e3f0d3e15b2d7c0a718265217a6a8084" }
```

This 15-line `src/main.rs` opens a Studio window with a working appearance switch. The same example compiles as a [crate doctest](crates/rune-ui/src/lib.rs).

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
    let init = || Desk { ws: WorkspaceState::new(DirectionTheme::Studio, false) };
    let mut spec = AppSpec::new("Desk", (960., 640.), init, view);
    (spec.fonts, spec.families) = (fonts::FONTS, fonts::FAMILIES);
    spec.poll = Some(|s, t, tx| s.ws.tick(t, tx, &mut []) | s.ws.layers.tick(t, tx));
    App::new(spec).run();
}
```

`lens!` creates a typed `Lens` into the host. The `Tickable` layer stack has its own deadlines, so `|` polls both clocks on every call. Use `fonts::FONTS` when switching directions, or `theme.fonts()` for a single direction. See [font licences](crates/rune-ui/assets/fonts/LICENSES.md).

Two runnable starters include headless interaction tests. [starter_workspace.rs](crates/rune-ui/examples/starter_workspace.rs) filters recordings, previews notes and saves the theme. [starter_instrument.rs](crates/rune-ui/examples/starter_instrument.rs) plots a waveform and records one undo step per gain drag.

```sh
cargo test -p rune-ui --example starter_workspace --example starter_instrument
```

## Four layers

| Layer | Responsibility |
| --- | --- |
| [Behavior](crates/rune-ui/src/behaviors.rs), [physics](crates/rune-ui/src/physics.rs) and [preferences](crates/rune-ui/src/prefs.rs) | Route commands, move focus, resolve drag thresholds and validate saved values. Controllers use host time. |
| Native Vulkan [reactive fields](crates/rune-ui/src/reactive_field.rs) and [atmospheres](crates/rune-ui/src/atmosphere.rs) | WGSL renders materials behind content. Live uniforms drive pointer light and ink without rebuilding the view. CPU rendering uses source artwork. |
| [Desktop](crates/rune-ui/src/workspace.rs) and [direct manipulation](crates/rune-ui/src/controls_extra.rs) | `WorkspaceState` owns the sidebar, commands, layers and toasts. `AppFrame` mounts the shell. Bind grids, scrubbers and editors to app state. |
| [Trial directions](docs/DIRECTIONS.md) | `Paint` resolves type, geometry, selection, materials and motion for the current direction and appearance. |

`DirectionTheme::ALL` lists Studio, Editorial, Specimen, Drafting, Computah and Dither. Choose **Specimen palette** in Ctrl+K to apply one of 20 palettes, or start with `RUNE_THEME=specimen RUNE_SPECIMEN_PALETTE=graphite-mint`. The [V2 contract](docs/VISION_V2.md) describes the current trial. The old catalogue and its apps are tagged `archive/v1-24-themes-10-apps`.

## Reference apps

| App | Study it for |
| --- | --- |
| [showcase](apps/showcase) | Mail, training runs, settings and command routing |
| [telemetry](apps/telemetry) | Synthetic write-path replay and instrument readouts |
| [atelier](apps/atelier) | Parametric modelling, viewport selection and undoable scrubbing |

## Headless lab

[rune-ui-lab](tools/rune-ui-lab) replays inputs across **3 apps × 6 directions × 2 appearances**. Run `--help` for the registered case names. `APP/CASE` isolates a failure; omit the case for a full run of the selected app.

```sh
cargo run --release -p rune-ui-lab -- --help
cargo run --release -p rune-ui-lab -- gate --app all --theme all --appearance both
cargo run --release -p rune-ui-lab -- gallery --app showcase --out target/gallery --contact-sheet
cargo run --release -p rune-ui-lab -- specimen-palettes --out target/palettes
```

- `gate` checks layout, accessibility, motion and idle work across 36 cells per scale. `fuzz` explores event sequences and replays failing traces.
- `audit-gpu` checks rendered pixels. `shader-proof` checks readiness, clipping and live changes across warp and grid.
- `loupe` enlarges a region. `filmstrip` records a sequence with timestamps. `gallery` makes a 3 × 2 contact sheet per appearance. Inspect individual plates at native scale.
- `bench` enforces warm release timing budgets. See the [headless workflow](docs/AGENT_GUIDE.md#headless-verification) for exact commands.

## Development

```sh
cargo test --doc -p rune-ui
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
