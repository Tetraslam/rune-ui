//! Bundled typography for `rune-ui`.
//!
//! Inter and CommitMono carry the interface. Only Editorial adds Source Serif 4.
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

/// Interface fonts, sufficient for every direction except Editorial.
pub const CORE: &[&[u8]] = &[INTER, COMMIT_MONO_REGULAR, COMMIT_MONO_MEDIUM];
pub const FONTS: &[&[u8]] = &[INTER, COMMIT_MONO_REGULAR, COMMIT_MONO_MEDIUM, SOURCE_SERIF_REGULAR, SOURCE_SERIF_ITALIC];
pub const FAMILIES: (&str, &str) = ("Inter", "CommitMono");
pub const SERIF: Family = Family::Named("Source Serif 4");

pub fn files(family: Family) -> &'static [&'static [u8]] {
    if family == SERIF { &[SOURCE_SERIF_REGULAR, SOURCE_SERIF_ITALIC] } else { &[] }
}
