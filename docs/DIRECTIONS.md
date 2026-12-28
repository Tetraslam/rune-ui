# Direction field guide

`DirectionTheme::ALL` is the switcher order. `WorkspaceState::set_theme` resets shell and density to the direction’s recommendations. Draw from `ws.paint(cx)` so built-in controls and app content share the same palette.

| `RUNE_THEME` | Surface | Type |
| --- | --- | --- |
| `studio` (default) | Floating sheets, fine rules, contact and ambient shadows | Inter, CommitMono figures |
| `editorial` | Archival paper or nocturnal ink, open sections | Source Serif 4 headlines and prose, Inter controls, CommitMono metadata |
| `specimen` | Technical panels with interchangeable grounds | Inter, CommitMono labels |
| `drafting` | Vellum or charcoal, physical-pixel grid and redlines | Inter, CommitMono |
| `computah` | Framed cards, dotted dividers, inverse selection | Inter, CommitMono |
| `dither` | Mineral or carbon, reactive Bayer warp | Inter, CommitMono |

## Specimen

Open Ctrl+K → Specimen palette, or call `ws.set_specimen_palette(palette)`. Both select Specimen and the palette’s native appearance. `WorkspaceState::from_env` accepts `RUNE_SPECIMEN_PALETTE` by ID, label or variant name. An explicit palette takes precedence over `RUNE_DARK` on launch in Specimen.

Light/dark switches use `palette.for_dark(dark)` without overwriting the preference. Switch back to recover the original choice. Without a preference, dark starts on Oxide Phosphor and light on Lab Alabaster. For custom renderers, `ThemeSpec::for_specimen_palette` returns the palette’s own cached spec.

See the [palette catalogue](../crates/rune-ui/src/theme/directions.rs) for IDs and the [recipes](../crates/rune-ui/src/theme/recipes.rs) for source colors. Run `cargo run --release -p rune-ui-lab -- specimen-palettes --out target/palettes` for a 5 × 4 sheet and individual plates.
