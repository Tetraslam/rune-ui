//! Bundled typography for `rune-ui`.
//!
//! The core trio carries most interfaces: **Inter** (UI), **CommitMono** (code and figures) and
//! **Source Serif 4** (reading). On top of it sit the display faces individual directions are
//! built on: a heavy mincho for title cards, a condensed grotesque for warning type, Chicago for
//! System 7, a pixel face for the handhelds, and so on. Every display face is subset to Latin;
//! see `assets/fonts/LICENSES.md`.
//!
//! Pass [`FONTS`] and [`FAMILIES`] to `rune::AppSpec` to make every direction available:
//! ```ignore
//! rune::AppSpec {
//!     fonts: rune_ui::fonts::FONTS,
//!     families: rune_ui::fonts::FAMILIES,
//!     ..rune::AppSpec::new("My App", (1200.0, 780.0), State::default, view)
//! }
//! ```
//! An app that commits to one direction can pass
//! [`DirectionTheme::fonts`](crate::DirectionTheme::fonts) instead and register only what that
//! direction sets type in.

use rune::tok::Family;
use std::{cell::RefCell, collections::{HashMap, VecDeque}, hash::{DefaultHasher, Hash, Hasher}};

#[derive(Default)]
struct Widths {
    entries: HashMap<u64, (rune::TextStyle, Box<str>, f32)>,
    order: VecDeque<u64>,
}

thread_local! {
    static WIDTHS: RefCell<Widths> = RefCell::default();
}

/// Natural, unwrapped advance. Hits borrow the label; FIFO eviction keeps a scrolling
/// list from flushing the entire cache. Check the full style and text even on a hash hit.
pub fn measure_cached(font: rune::TextStyle, text: &str) -> f32 {
    let measure = || rune::text::measure(text, &[], font, None).0;
    if text.len() > 1024 { return measure(); }
    let mut hash = DefaultHasher::new();
    (rune::text::font_epoch(), font, text).hash(&mut hash);
    let key = hash.finish();
    WIDTHS.with_borrow_mut(|cache| {
        if let Some((style, label, width)) = cache.entries.get(&key) {
            return if font == *style && text == label.as_ref() { *width } else { measure() };
        }
        let width = measure();
        if cache.order.len() == 4096 && let Some(oldest) = cache.order.pop_front() {
            cache.entries.remove(&oldest);
        }
        cache.order.push_back(key);
        cache.entries.insert(key, (font, text.into(), width));
        width
    })
}

pub const INTER: &[u8] = include_bytes!("../assets/fonts/Inter.ttf");
pub const COMMIT_MONO_REGULAR: &[u8] = include_bytes!("../assets/fonts/CommitMono-400.ttf");
pub const COMMIT_MONO_MEDIUM: &[u8] = include_bytes!("../assets/fonts/CommitMono-500.ttf");
pub const SOURCE_SERIF_REGULAR: &[u8] = include_bytes!("../assets/fonts/SourceSerif4.ttf");
pub const SOURCE_SERIF_ITALIC: &[u8] = include_bytes!("../assets/fonts/SourceSerif4-Italic.ttf");

pub const SHIPPORI_MEDIUM: &[u8] = include_bytes!("../assets/fonts/ShipporiMinchoB1-500.ttf");
pub const SHIPPORI_EXTRABOLD: &[u8] = include_bytes!("../assets/fonts/ShipporiMinchoB1-800.ttf");
pub const BARLOW_CONDENSED_MEDIUM: &[u8] = include_bytes!("../assets/fonts/BarlowCondensed-500.ttf");
pub const BARLOW_CONDENSED_BOLD: &[u8] = include_bytes!("../assets/fonts/BarlowCondensed-700.ttf");
pub const BARLOW_CONDENSED_SLANT: &[u8] = include_bytes!("../assets/fonts/BarlowCondensed-800-Italic.ttf");
pub const JOST: &[u8] = include_bytes!("../assets/fonts/Jost.ttf");
pub const EB_GARAMOND: &[u8] = include_bytes!("../assets/fonts/EBGaramond.ttf");
pub const EB_GARAMOND_ITALIC: &[u8] = include_bytes!("../assets/fonts/EBGaramond-Italic.ttf");
pub const PLAYFAIR: &[u8] = include_bytes!("../assets/fonts/PlayfairDisplay.ttf");
pub const PLAYFAIR_ITALIC: &[u8] = include_bytes!("../assets/fonts/PlayfairDisplay-Italic.ttf");
pub const CINZEL: &[u8] = include_bytes!("../assets/fonts/Cinzel.ttf");
pub const CAVEAT: &[u8] = include_bytes!("../assets/fonts/Caveat.ttf");
pub const SHANTELL: &[u8] = include_bytes!("../assets/fonts/ShantellSans.ttf");
pub const MICHROMA: &[u8] = include_bytes!("../assets/fonts/Michroma.ttf");
pub const SYNE: &[u8] = include_bytes!("../assets/fonts/Syne.ttf");
pub const FRAUNCES: &[u8] = include_bytes!("../assets/fonts/Fraunces.ttf");
pub const ET_BOOK_ROMAN: &[u8] = include_bytes!("../assets/fonts/ETBook-Roman.ttf");
pub const ET_BOOK_ITALIC: &[u8] = include_bytes!("../assets/fonts/ETBook-Italic.ttf");
pub const ET_BOOK_BOLD: &[u8] = include_bytes!("../assets/fonts/ETBook-Bold.ttf");
pub const DEPARTURE_MONO: &[u8] = include_bytes!("../assets/fonts/DepartureMono.otf");
pub const CHICAGO_FLF: &[u8] = include_bytes!("../assets/fonts/ChicagoFLF.ttf");
pub const W95FA: &[u8] = include_bytes!("../assets/fonts/W95FA.otf");

/// The core trio every direction can fall back on.
pub const CORE: &[&[u8]] =
    &[INTER, COMMIT_MONO_REGULAR, COMMIT_MONO_MEDIUM, SOURCE_SERIF_REGULAR, SOURCE_SERIF_ITALIC];

/// Every bundled font file, for `AppSpec::fonts`.
pub const FONTS: &[&[u8]] = &[
    INTER,
    COMMIT_MONO_REGULAR,
    COMMIT_MONO_MEDIUM,
    SOURCE_SERIF_REGULAR,
    SOURCE_SERIF_ITALIC,
    SHIPPORI_MEDIUM,
    SHIPPORI_EXTRABOLD,
    BARLOW_CONDENSED_MEDIUM,
    BARLOW_CONDENSED_BOLD,
    BARLOW_CONDENSED_SLANT,
    JOST,
    EB_GARAMOND,
    EB_GARAMOND_ITALIC,
    PLAYFAIR,
    PLAYFAIR_ITALIC,
    CINZEL,
    CAVEAT,
    SHANTELL,
    MICHROMA,
    SYNE,
    FRAUNCES,
    ET_BOOK_ROMAN,
    ET_BOOK_ITALIC,
    ET_BOOK_BOLD,
    DEPARTURE_MONO,
    CHICAGO_FLF,
    W95FA,
];

/// Default `(sans, mono)` slot mapping for `AppSpec::families`.
pub const FAMILIES: (&str, &str) = ("Inter", "CommitMono");

/// Source Serif 4: the reading serif.
pub const SERIF: Family = Family::Named("Source Serif 4");
/// Shippori Mincho B1 (500, 800): a heavy mincho for title cards and woodblock cartouches.
pub const MINCHO: Family = Family::Named("Shippori Mincho B1");
/// Barlow Condensed (500, 700, 800 italic): warning type, posters, wayfinding.
pub const CONDENSED: Family = Family::Named("Barlow Condensed");
/// Jost (variable): a geometric sans in the Futura line, for Bauhaus and lobby lettering.
pub const GEOMETRIC: Family = Family::Named("Jost");
/// EB Garamond (variable, with italic): the book hand for manuscripts and catalogues.
pub const GARAMOND: Family = Family::Named("EB Garamond");
/// Playfair Display (variable, with italic): a high-contrast didone for mastheads.
pub const DIDONE: Family = Family::Named("Playfair Display");
/// Cinzel (variable): inscriptional Roman capitals.
pub const INSCRIPTION: Family = Family::Named("Cinzel");
/// Caveat (variable): quick handwriting for captions and margin notes.
pub const SCRIPT: Family = Family::Named("Caveat");
/// Shantell Sans (variable): a legible marker hand for whiteboards.
pub const MARKER: Family = Family::Named("Shantell Sans");
/// Michroma: a wide square sans for instrument readouts.
pub const SQUARE: Family = Family::Named("Michroma");
/// Syne (variable): an art-school grotesque that widens as it gets heavier.
pub const SYNE_FAMILY: Family = Family::Named("Syne");
/// Fraunces (variable, soft and wonky axes): a warm old-style with nouveau curves.
pub const SOFT_SERIF: Family = Family::Named("Fraunces");
/// ET Book (roman, italic, bold): Tufte's Bembo.
pub const ET_BOOK: Family = Family::Named("ETBembo");
/// Departure Mono: a pixel monospace cut for an 11-point grid.
pub const PIXEL: Family = Family::Named("Departure Mono");
/// ChicagoFLF: the System 7 menu face.
pub const CHICAGO: Family = Family::Named("ChicagoFLF");
/// W95FA: the Windows 95 dialog face, drawn as outlines.
pub const WIN95: Family = Family::Named("W95FA");

/// The font files that carry `family`, or none for the sans and mono slots (always in [`CORE`]).
pub fn files(family: Family) -> &'static [&'static [u8]] {
    let Family::Named(name) = family else { return &[] };
    match name {
        "Source Serif 4" => &[SOURCE_SERIF_REGULAR, SOURCE_SERIF_ITALIC],
        "Shippori Mincho B1" => &[SHIPPORI_MEDIUM, SHIPPORI_EXTRABOLD],
        "Barlow Condensed" => &[BARLOW_CONDENSED_MEDIUM, BARLOW_CONDENSED_BOLD, BARLOW_CONDENSED_SLANT],
        "Jost" => &[JOST],
        "EB Garamond" => &[EB_GARAMOND, EB_GARAMOND_ITALIC],
        "Playfair Display" => &[PLAYFAIR, PLAYFAIR_ITALIC],
        "Cinzel" => &[CINZEL],
        "Caveat" => &[CAVEAT],
        "Shantell Sans" => &[SHANTELL],
        "Michroma" => &[MICHROMA],
        "Syne" => &[SYNE],
        "Fraunces" => &[FRAUNCES],
        "ETBembo" => &[ET_BOOK_ROMAN, ET_BOOK_ITALIC, ET_BOOK_BOLD],
        "Departure Mono" => &[DEPARTURE_MONO],
        "ChicagoFLF" => &[CHICAGO_FLF],
        "W95FA" => &[W95FA],
        _ => &[],
    }
}
