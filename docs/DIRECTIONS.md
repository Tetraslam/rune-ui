# Direction field guide

Pick the structure that fits the work. A graph needs a legible scale; a reader needs a stable measure; a control room needs an unmistakable alarm. `DirectionTheme::VANGUARD` offers 24 flagship systems (48 Light/Dark skins). Three Experimental systems bring the total to 27 directions and 54 themes.

`theme.spec(false)` resolves Light, `theme.spec(true)` Dark. `WorkspaceState::set_theme` also resets shell and density to the direction's recommendations. Persist `theme.id()`, then load with `DirectionTheme::from_id`. Use the [catalogue](../crates/rune-ui/src/theme/directions.rs) for picker order and legacy IDs.

## Flagship Vanguard

Headings pair the Rust variant with its `MotionProfile`. Each entry identifies the `SurfaceStyle`, type and row `Selection`. The [window ground](../crates/rune-ui/src/atmosphere.rs) uses a [WGSL shader](../crates/rune-ui/src/reactive_field.rs) only where named. Printed textures such as linen work without one. The default sans and mono faces are Inter and CommitMono.

### BraunFunctionalism · Snappy

For a mixer, group Inter labels and dials on a floating `StudioLit` panel. Use `Bar` for the active row. Light pairs black keys with an off-white chassis and orange signal. Dark uses pale keys on charcoal and a yellow signal.

### WarmPaper · Studio

For mail, set headings and reading text in Source Serif 4 on stepped `StudioLit` sheets. Keep grain on the ground. A two-point `Bar` marks the current row in viridian on cream or amber on brown-black.

### HardwareSpecimen · Snappy

For fleet inventory, align mono field names with square markers and cell charts. `TechnicalHairline` panels sit on a dotted ground. Use `Bar` for selection and reserve green for live state on cool grey or graphite.

### EvangelionNerv · Instant

For incident response, frame Barlow Condensed labels and reticle charts with `TechnicalHairline` edges. `Brackets` mark selection. Light puts burnt orange on pale grey; Dark adds scanlines and amber structure on black. Reserve the red action band for intervention.

### TufteDataInk · Snappy

For a research report, set ET Book (ETBembo) on unprinted `TechnicalHairline` panels. `Rules` above and below the selected row preserve column alignment. Use deep red on near-white or coral on charcoal.

### SwissTypographic · Snappy

For an asset index, align heavy Inter headings, rows and `Bar` selections on common axes. Keep `TechnicalHairline` panels square. Light uses black on white; Dark reverses the values and brightens the red accent.

### RawText · Instant

For a log viewer, use one mono measure, Markdown headings, bracket tabs and a block caret. `Invert` marks the current line on an unprinted `TechnicalHairline` sheet. Blue links deepen on white and lighten on near-black.

### LiveDither · Studio

For an import desk, tile `SoftBloom` panels over `GrainField` (WGSL `grain_gradient`). Pair sans headings with uppercase mono labels and `Marker` selection. Give one input the `warp` field. Dark strengthens the warp and shifts green toward mint.

### Lens · Dreamy

For a film library, set Jost headings over `SoftBloom` panels. Use `Wash` for the selected row and rings for markers. `WindowLight` (WGSL `lens_atmosphere`) grades sky into cream in Light and adds amber highlights to deep blue in Dark.

### Painterly · Dreamy

For field journals, pair EB Garamond titles with mono labels on a `StudioLit` sheet. Underline tabs and use `Marker` for rows. Rag texture sits over `Wash` (WGSL `watercolor_wash`), with rust on pale stock or orange on pooled dark pigment.

### UkiyoeWoodblock · Studio

For a print collection, set Shippori Mincho B1 titles in a cartouche. Use `Outline` around selections. Flat `PrintOutline` planes combine woodgrain, fibre and a `Bokashi` gradient. Light uses indigo on straw; Dark uses gold on midnight blue.

### FrutigerAero · Dreamy

For a media player, keep Inter text on translucent `AquaGloss` panels. `Gloss` marks interactive tabs and selected rows. `Aurora` (WGSL `aero_aurora`) puts blue against pale sky or cyan against deep water.

### RisographZine · Snappy

For a publishing queue, pair Syne headings with mono copy. Square `PrintOutline` panels and `Marker` selections sit over `Risograph` (WGSL `riso`), grain and overprinted fields. Dark lifts the blue type to cream and brightens the pink spot ink.

### Blueprint · Instant

For CAD inspection, set Barlow Condensed titles in a drawing block and mono names in ruled cells. `Outline` marks selection on `TechnicalHairline` panels. `Cyanotype` (WGSL `cyanotype`) draws a drafting grid in blue on white or white on Prussian blue.

### IlluminatedManuscript · Dreamy

For an annotated edition, open EB Garamond prose with an illuminated initial. Use `Bar` for selection. `VellumGold` (WGSL `vellum_gold`) frames grain on `PrintOutline` panels, with dark ink on vellum or parchment ink on deep brown.

### ArtDeco · Studio

For a programme directory, set spaced Jost capitals above leader lines. `Rules` frame a tinted selection on flat `PrintOutline` panels. `Cornice` (WGSL `art_deco`) draws a fan behind fine stone grain, bronze on cream in Light and gold on charcoal in Dark.

### MuseumArchive · Studio

For collection records, pair Source Serif 4 object titles with uppercase mono accession labels. Mount laid paper on linen and separate fields with `TechnicalHairline` rules. A blue `Bar` marks the current record on cool grey or slate.

### KineticMenu · Snappy

For a launcher, set italic Barlow Condensed capitals above upright Inter rows. Slant the vermilion `Slab` selection, keeping the hit target square. `HardOffset` panels cast black shadows on white or yellow shadows on near-black.

### RetroClassicMac · Instant

For a file manager, pair ChicagoFLF with a pinstriped title and `PixelStep` edges. `Invert` reverses rows. Light puts white windows over a checker ground. Dark attenuates the checker and uses dark selection text on a pale fill.

### RetroWin95 · Instant

For a configuration utility, use W95FA, a caption bar and `Invert` selection. `BevelClassic` raises buttons and sinks input wells. Light uses grey controls and navy; Dark keeps the bevels with white type and pale blue accents.

### GameBoyDmg · Instant

For a handheld inspector, snap Departure Mono to an 11-point grid. `Invert` reverses cells beside a block caret. `PixelStep` panels carry a faint LCD texture over `DmgLcd` (WGSL `dmg_lcd`), olive in Light and backlit green in Dark.

### TransitSignage · Snappy

For a route planner, pair bold Inter sign bands with route discs and two-point `TechnicalHairline` edges. `Invert` selects white text on transit blue in Light and dark text on white beneath amber headers in Dark.

### ReceiptThermal · Instant

For a transaction journal, align amounts with leaders in a single mono measure. Dashed rules divide a grainy `PrintOutline` roll with dithered fields. `Invert` reverses the active row. Use brown accents on cream or amber on charcoal.

### EditorialGrandeur · Studio

For a magazine reader, set a Playfair Display masthead over Source Serif 4 copy and uppercase Inter labels. Leave the roomy `TechnicalHairline` page unprinted. `Rules` pair a wash with an accent edge, claret on cream or rose on near-black.

## Experimental index

Expose `DirectionTheme::EXPERIMENTAL` separately. `theme.tier()` returns `surface::ThemeTier::Vanguard` or `surface::ThemeTier::Experimental`.

| Variant | Best fit and distinguishing detail | Motion |
| --- | --- | --- |
| `HandDrawnSketch` | Whiteboard: marker selections and hatched fields | Lively |
| `Neobrutalism` | Shortcut deck: thick outlines and offset keys | Lively |
| `Pico8` | Sprite editor: fixed palette, red caption and solid fills | Instant |

## Make a product variant

Keep palette literals in the theme definition. Build both appearances from the same anatomy. `surfaces` takes window, sidebar, panel, card and control in that order; `inks` takes text and accent.

```rust
use rune_ui::{Density, Idiom, MotionProfile, Selection, ShellStyle, ThemeDraft, ThemeSpec};

fn ledger(dark: bool) -> ThemeSpec {
    let d = ThemeDraft::new(dark);
    let stock = if dark {
        d.surfaces(0x121618, 0x151a1c, 0x1a1f21, 0x21272a, 0x293033)
            .inks(0xe6e2d6, 0x9fbf8f)
    } else {
        d.surfaces(0xe1dccd, 0xe6e1d3, 0xf2eee3, 0xf9f6ee, 0xfdfbf5)
            .inks(0x23221d, 0x3f5a3a)
    };
    stock.idiom(Idiom::new().selection(Selection::Rules))
        .feel(MotionProfile::Snappy, ShellStyle::FlushHairline, Density::Compact)
        .build()
}
```

`build()` resolves a `ThemeSpec`. `rune_ui::theme::build_kit(&ledger(false), Density::Compact)` builds Rune tokens. The workspace picker takes `DirectionTheme`; a standalone draft does not register a variant. For a catalogue change, follow the [editorial builders](../crates/rune-ui/src/theme/directions_editorial.rs) and [verify both appearances](AGENT_GUIDE.md#headless-verification) against actual composited pixels.
