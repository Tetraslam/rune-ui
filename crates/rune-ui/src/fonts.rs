//! Bundled typography assets for `rune-ui`:
//! - **Inter** (variable sans) for crisp UI and modernist/Swiss/Braun/hardware directions
//! - **CommitMono** (400 & 500 monospace) for code, tabular numbers, technical/FUI/raw-text/receipt directions
//! - **Source Serif 4** (regular & italic) for editorial, literary, archive, and classic print directions
//!
//! Pass [`FONTS`] and [`FAMILIES`] directly to `rune::AppSpec`:
//! ```ignore
//! rune::AppSpec {
//!     fonts: rune_ui::fonts::FONTS,
//!     families: rune_ui::fonts::FAMILIES,
//!     ..rune::AppSpec::new("My App", (1200.0, 780.0), State::default, view)
//! }
//! ```

use rune::tok::Family;

pub const INTER: &[u8] = include_bytes!("../assets/fonts/Inter.ttf");
pub const COMMIT_MONO_REGULAR: &[u8] = include_bytes!("../assets/fonts/CommitMono-400.ttf");
pub const COMMIT_MONO_MEDIUM: &[u8] = include_bytes!("../assets/fonts/CommitMono-500.ttf");
pub const SOURCE_SERIF_REGULAR: &[u8] = include_bytes!("../assets/fonts/SourceSerif4.ttf");
pub const SOURCE_SERIF_ITALIC: &[u8] = include_bytes!("../assets/fonts/SourceSerif4-Italic.ttf");

/// All bundled font files for `AppSpec::fonts`.
pub const FONTS: &[&[u8]] = &[
    INTER,
    COMMIT_MONO_REGULAR,
    COMMIT_MONO_MEDIUM,
    SOURCE_SERIF_REGULAR,
    SOURCE_SERIF_ITALIC,
];

/// Default `(sans, mono)` slot mapping for `AppSpec::families`.
pub const FAMILIES: (&str, &str) = ("Inter", "CommitMono");

/// Named serif family matching [`SOURCE_SERIF_REGULAR`] / [`SOURCE_SERIF_ITALIC`].
pub const SERIF: Family = Family::Named("Source Serif 4");
