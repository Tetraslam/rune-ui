# rune-ui v2 — Trial Spec & Non-Negotiable Bar (2026-12-29)

v1 (`archive/v1-24-themes-10-apps`) proved the runtime, GPU shaders, and headless lab, but 24 themes forced lowest-common-denominator geometry and compromised readability on nonstandard skins. v2 puts **every theme on strict pixel-perfect trial**: nothing enters unless it is genuinely readable, physically weighted, and feels better than `~/Programming/post` in a real window.

## 1. The 6 Trial Directions (Only These 6)

Zero serif fonts anywhere except `Editorial` (and even there, only with rigorous optical tuning).

1. **`Studio`** (`studio`) — Everyday flagship (`post`-plus Light & Dark). Warm alabaster/obsidian stock, floating crisp paper/carbon sheets, 4 surgical ink tiers (`ink / ink2 / ink3 / ink4`), two-layer contact + ambient shadows, `Inter` (`'calt' 1, 'ss03' 1`, `'tnum' 1`) + `CommitMono`, rapid tactile springs.
2. **`Editorial`** (`editorial`) — LessWrong × Palladium × Asterisk × Paradigm (`paradigm.xyz/writing/swarm-scaling-laws`). The **only** serif direction: optically tuned `Source Serif 4` prose/display paired with clean `Inter` UI chrome & `CommitMono` metadata, warm archival paper Light / ink-black Dark, restrained editorial accent.
3. **`Specimen`** (`specimen`) — Oxide-inspired Hardware Specimen backed by an **interchangeable palette engine (`SpecimenPalette`, 20 curated, interface-tested palettes)** across dark, light, and mid-tone grounds — not just Oxide green.
4. **`Drafting`** (`drafting`) — **Blueprint, but not blue**: technical architectural drafting on warm cotton vellum / graphite Light and matte charcoal / chalk Dark, 1 physical pixel grid hairlines, crisp vermilion/ochre drafting redlines.
5. **`Computah`** (`computah`) — `computah.sh` HyperCard card-stack clarity × clean dark-mode thermal receipt × softer, lower-glare raw text. Light: calm desk stone, warm-white framed cards, 1px solid borders, 1px dotted inner rules, 2px hard menu/card shadows, crisp inverted hover/active (never harsh `#000`/`#fff` glare). Dark: ultra-clean dark thermal receipt (`#101110` / `#171817`, soft `#DFDDD6` off-white ink, dotted tear-lines, tabular mono).
6. **`Dither`** (`dither`) — True `delve-onsite`-grade reactive 8×8 Bayer warp dither (`file-upload.tsx`): calmly flowing at rest (`speed 0.2`, deep legible substrate), and on hover/focus physically expanding inside its clip (`1.0 → 1.05`), smoothly accelerating phase (`0.2 → 0.6`, integrated with zero jump), shifting into higher-contrast luminous foreground ink, igniting the rim + soft halo, and lifting glyphs. Translated thoughtfully to every small control (buttons: origin-left `scaleX(0→1)` curtain + glyph travel; rows/tabs: clean text at rest with live swept underlay; inputs/hex: dead-clean character ground with dither strictly in focus rim / active fill / range selection).

## 2. The 4 Torture-Test Apps

1. **`apps/showcase`** — Mail, lists, reading, command palette, settings (direct side-by-side bar against `~/Programming/post`).
2. **`apps/atelier`** — Parametric CAD & direct manipulation (viewport, outliner, live scrubbers, blueprint sheet, single-step undo).
3. **`apps/hex`** — **ImHex-class binary reverse-engineering workbench** (virtualized 16-byte hex + ASCII grid, synced multi-byte selection, live Data Inspector `u8..f64`/UTF-8/IPv4/POSIX with LE/BE toggle, ELF64/GGUF pattern/struct tree with region coloring, hex search, bookmarks, byte entropy histogram, undoable byte edit).
4. **`apps/telemetry`** — **Deep GPU cluster telemetry console** (64-node / 512× H200/GB200 topology & thermal/HBM heatmap, NVLink/IB AllReduce straggler waterfall, 10k-event filterable Xid/NCCL log stream with copyable IDs, guarded node drain/cordon).

## 3. Hard Bans ("Show, Don't Tell")

- **BANNED**: Blinking, pulsing, or breathing dots anywhere (including waiting/live indicators).
- **BANNED**: Static non-moving indicator/fill bars or redundant gauges that restate a printed number.
- **BANNED**: `ONLINE` / `HEALTHY` / `OK` status pills on normal rows (quiet normality, loud exceptions).
- **BANNED**: Fake SaaS KPI summary cards (`+12% ↑`), icon-before-every-label clutter, tutorial hint subtitles, nested box-in-box borders, toast spam for actions the originating control can confirm in place.
- **BANNED**: Serif fonts outside `Editorial`.
- **BANNED**: Sacrificing readability for theme gimmickry.

## 4. Non-Negotiable Craft Principles

- **Weight, depth & rapid haptic motion**: fast enough to never block input (`~110–180ms`), physically weighted with velocity-preserving interruption, coyote time, hover corridors, and micro-hitstops (inspired by Torque / Plasticity / `delve-onsite`).
- **Seamless component melding**: zero misaligned baselines, zero uneven padding, 1 physical pixel hairlines at `1.25×`/`1.5×`/`2×`, tabular figures on all live/numeric readouts.
- **Floor craft parity**: scrollbars, carets, selection highlights, tooltips, context menus, disabled states, empty states, and dividers get the same craft as hero widgets.
- **Keyboard-first at `post` level and above**: one Escape owner, zero click-through leaks, vim/chord nav, predictable focus return, real text selection/copy.
- **Perfect information hierarchy**: nothing hidden behind mystery meat, nothing noisy on screen, crisp information scent.
