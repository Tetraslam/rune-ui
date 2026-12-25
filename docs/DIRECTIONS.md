# Direction field guide

Pick the structure that fits the work. A graph needs a legible scale; a reader needs a stable measure; a control room needs an unmistakable alarm. Start with `DirectionTheme::VANGUARD` (17 systems, 34 Light/Dark themes). The 10 opt-in systems bring the total to 54 themes.

`theme.spec(false)` resolves Light, `theme.spec(true)` Dark. `WorkspaceState::set_theme` also resets shell and density to the direction's recommendations. Persist `theme.id()`, then load with `DirectionTheme::from_id`. Use the [catalogue](../crates/rune-ui/src/theme/directions.rs) for picker order and legacy IDs.

## Flagship Vanguard

Each entry names the Rust variant and `MotionProfile`. The [atmosphere layer](../crates/rune-ui/src/atmosphere.rs) maps named stocks to [WGSL families](../crates/rune-ui/src/reactive_field.rs). Grain on paper can be a printed texture alone. Only entries marked WGSL use a stock shader for the window ground.

### BraunFunctionalism · Snappy

For device settings or a mixer. Group controls on a floating `StudioLit` panel. A leading bar marks selection; only the action key reverses. Light pairs black keys with an off-white chassis and orange signal. Dark uses pale keys on charcoal and a yellow signal.

### WarmPaper · Studio

For mail or a notebook. Serif headings and reading text sit on stepped `StudioLit` sheets, with grain confined to the ground. Use the bar for the current row. Light uses viridian on cream; Dark warms the accent to amber on brown-black.

### HardwareSpecimen · Snappy

For a fleet inventory or hardware monitor. Align mono field names with square markers and cell charts. A dotted ground and flush hairlines divide compact panels. Light uses cool grey and black; Dark lifts readouts off graphite. Reserve green for live state.

### EvangelionNerv · Instant

For incident response. Condensed labels, bracket selections and reticle charts share square hairline frames. Light puts burnt orange on pale grey; Dark adds scanlines, amber structure and warm text on black. Reserve the red action band for intervention.

### TufteDataInk · Snappy

For a research report or profiler. ET Book, compact range plots and rules above and below the selected row keep data aligned. Leave the hairline surface unprinted. Light uses near-white paper and deep red; Dark uses warm charcoal and coral.

### SwissTypographic · Snappy

For schedules or an asset index. Align headings, rows and leading bars on common axes. Use weight and white space on flat, square hairline panels. Light uses black on white; Dark reverses the values and brightens the red accent. Focus follows the text ink.

### RawText · Instant

For a log viewer or plain-text editor. Use one mono measure, Markdown headings, bracket tabs, a block caret and inverse selection. Keep the sheet flat and unprinted. Blue links deepen on white in Light and lighten on near-black in Dark.

### LiveDither · Studio

For a signal editor or import desk. Tile the work area, mark selection with a stroke and give one input the warp field. `SoftBloom` sits over `GrainField` (WGSL grain gradient). Light uses green on mist grey; Dark strengthens the warp and shifts green toward mint on blue-black.

### Lens · Dreamy

For a film library or photo reader. Float a roomy sidebar beside a sharp reading surface. Ring markers replace heavy separators. `WindowLight` (WGSL lens atmosphere) lights `SoftBloom` panels. Light grades sky into cream; Dark uses deep blue with amber highlights.

### Painterly · Dreamy

For sketch archives or field journals. Underline tabs and mark the active row on a crisp `StudioLit` sheet. Rag texture sits above `Wash` (WGSL watercolor). Light uses rust ink accents over pale stock; Dark uses orange against pooled dark pigment.

### UkiyoeWoodblock · Studio

For a print collection or illustrated reader. Frame the title in a cartouche and outline selections. Flat `PrintOutline` planes combine woodgrain, fiber and a `Bokashi` gradient drawn without a stock shader. Light uses indigo on straw; Dark uses gold on midnight blue. Keep the red title distinct.

### FrutigerAero · Dreamy

For a media player or weather station. Translucent panels expose `Aurora` (WGSL sky and water); `AquaGloss` gives tabs and selections a lit edge. Light uses blue against pale sky; Dark raises cyan against deep water. Keep text on the panels.

### RisographZine · Snappy

For a poster browser or publishing queue. Square print outlines and marker selections sit over `Risograph` (WGSL halftone), grain and overprinted fields. Light pairs blue type with pink on stock; Dark lifts type to cream and the spot ink to bright pink.

### Blueprint · Instant

For CAD inspection or schematics. Put names in ruled cells, titles in a drawing block and selection inside a key line. `Cyanotype` (WGSL drafting grid) surrounds the compact sheet. Light draws blue on white; Dark draws white on Prussian blue.

### IlluminatedManuscript · Dreamy

For a long-form reader or annotated edition. Set Garamond in a roomy frame, open prose with an illuminated initial and use red for beginnings. `VellumGold` (WGSL gold) and fine panel grain frame dark ink on vellum in Light, parchment ink on deep brown in Dark.

### RetroClassicMac · Instant

For a file manager or resource editor. Chicago, a pinstriped title, inverse rows and a stepped edge define the floating window. Light uses a full checker ground behind white windows. Dark attenuates the checker and uses dark selection text on a pale fill.

### RetroWin95 · Instant

For a configuration utility or database browser. Use a caption bar, raised buttons, sunken wells and inverse selection. `BevelClassic` draws the edges without a texture. Light uses grey controls and navy; Dark keeps the bevel hierarchy with white type and pale blue accents.

## Experimental index

Expose `DirectionTheme::EXPERIMENTAL` separately. `theme.tier()` returns `surface::ThemeTier::Vanguard` or `surface::ThemeTier::Experimental`.

| Variant | Best fit and distinguishing detail | Motion |
| --- | --- | --- |
| `EditorialGrandeur` | Magazine reader: Didone masthead, generous margins, hairline rules | Studio |
| `MuseumArchive` | Collection records: ruled labels on laid paper over linen | Studio |
| `HandDrawnSketch` | Whiteboard: marker selections and hatched fields | Lively |
| `ReceiptThermal` | Transaction journal: narrow mono roll, dotted rules, inverse rows | Instant |
| `TransitSignage` | Route planner: sign bands and line colours | Instant |
| `KineticMenu` | Launcher: diagonal selection slabs and hard shadows | Lively |
| `Neobrutalism` | Shortcut deck: thick outlines and offset keys | Lively |
| `ArtDeco` | Programme catalogue: bronze lettering and double rules | Studio |
| `GameBoyDmg` | Handheld inspector: LCD grid and pointing cursor | Instant |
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
