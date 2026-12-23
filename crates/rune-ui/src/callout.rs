//! A quiet status note: a few percent of the role's colour over the card, a top-lit rim, a
//! line icon in the role's ink, a medium title and a muted description. It sits on the card
//! edge and its words on the rows' title rail, so a note under a card reads as part of the page.

use rune::{El, Icon, TextStyle, col, el, icon, row, text};

use crate::theme::Corners as _;
use crate::surface::{self, SurfaceLevel};
use crate::theme::{Paint, Tone};

/// A callout's title: the row title's size at a true medium weight.
const TITLE_WEIGHT: f32 = 500.0;
/// A callout's description: regular, never bold.
const DESCRIPTION_WEIGHT: f32 = 400.0;
/// Between the title and the description.
const COPY_GAP: f32 = 3.0;
/// Clear space above and below the copy.
const PY: f32 = 12.0;

/// A status note for a page or a modal. Build one per tone:
///
/// ```ignore
/// Callout::warning("beta", "Beta channel").description("Builds arrive a week early.").build(p)
/// ```
pub struct Callout {
    key: String,
    tone: Tone,
    title: String,
    description: Option<String>,
    icon: Option<&'static Icon>,
    role: &'static str,
}

impl Callout {
    /// A callout in `tone`. Accent reads as Info; Muted and Neutral draw on the card's own layer.
    pub fn new(key: impl Into<String>, tone: Tone, title: impl Into<String>) -> Self {
        Self { key: key.into(), tone, title: title.into(), description: None, icon: None, role: "note" }
    }

    pub fn info(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self::new(key, Tone::Accent, title)
    }

    pub fn success(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self::new(key, Tone::Success, title)
    }

    pub fn warning(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self::new(key, Tone::Warning, title)
    }

    pub fn danger(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self::new(key, Tone::Danger, title)
    }

    /// One short paragraph under the title, in muted copy.
    pub fn description(mut self, copy: impl Into<String>) -> Self {
        self.description = Some(copy.into());
        self
    }

    /// Replaces the tone's glyph.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// `"status"` for a note that changes in place and should be announced politely; `"note"`
    /// (the default) for one that is just there.
    pub fn role(mut self, role: &'static str) -> Self {
        self.role = role;
        self
    }

    pub fn build(self, p: Paint) -> El {
        let c = &p.k.c;
        let m = p.m;
        let (fill, (top, bottom), ink) = match p.state(self.tone) {
            Some(state) => (state.bg, surface::callout_rim(p, state.border), state.fg),
            None => (c.layer_01, SurfaceLevel::Card.rim(p), c.icon_muted),
        };
        // One outline family for every tone, so no note shouts louder by its glyph.
        let glyph = self.icon.unwrap_or(match self.tone {
            Tone::Success => &rune_kit::glyphs::CIRCLE_CHECK,
            Tone::Warning => &rune_kit::glyphs::WARNING,
            Tone::Danger => &rune_kit::glyphs::CIRCLE_X,
            Tone::Accent | Tone::Muted | Tone::Neutral => &rune_kit::glyphs::INFO,
        });
        let title_style = TextStyle { weight: TITLE_WEIGHT, ..p.row_title() };
        let description_style = TextStyle { weight: DESCRIPTION_WEIGHT, ..p.description() };
        // The glyph sits in a box as tall as the title's line, so it centres on the title's words.
        let lead = el()
            .key("icon")
            .size(m.icon, title_style.line_height)
            .center()
            .child(icon(glyph, m.icon).color(ink))
            .a11y_hidden();
        let copy = col()
            .key("copy")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .gap(COPY_GAP)
            .child(text(self.title.clone()).key("title").font(title_style).color(p.text()).wrap().w_full())
            .children(self.description.map(|copy| {
                text(copy).key("description").font(description_style).color(p.muted()).wrap().w_full()
            }));
        use crate::theme::{DirectionTheme, SurfaceStyle};
        let signal = p.state(self.tone).map_or(p.spec.border_strong, |state| state.icon);
        let base = row()
            .key(self.key)
            .role(self.role)
            .label(self.title)
            .w_full()
            .items_start()
            .px(m.row_px)
            .py(PY)
            // Icon to copy as in a settings row, so the title lands on the rows' title rail.
            .gap(m.icon_lead - m.icon);
        let style = p.spec.surface_style;
        let urgent = matches!(self.tone, Tone::Danger | Tone::Warning);
        let note = match style {
            // Hard-edged directions cut a note from the same stock as a card: their own line,
            // their own lift, the tone as a wash.
            SurfaceStyle::HardOffset | SurfaceStyle::PixelStep | SurfaceStyle::PrintOutline | SurfaceStyle::BevelClassic => {
                surface::apply_fill(base, p, SurfaceLevel::Card, m.radii.lg, rune_kit::over(fill, p.spec.bg_card))
            }
            SurfaceStyle::TechnicalHairline => {
                // A ruled note with its tone on the leading edge. On an operations screen an
                // urgent one earns a warning band there, and only there.
                let band = if p.theme == DirectionTheme::EvangelionNerv && urgent {
                    el().key("band").absolute(0.0, 0.0).w(10.0).h_full().inert().a11y_hidden().children(
                        crate::material::overlay(
                            crate::material::Print::new(crate::material::Texture::Hazard, signal, 1.0),
                            p.hair,
                            0.0,
                        ),
                    )
                } else {
                    el().key("band").absolute(0.0, 0.0).w(3.0).h_full().fill(signal).inert().a11y_hidden()
                };
                p.corner(base, m.radii.lg).fill(fill).border(p.spec.border_width.max(surface::RIM), top).child(band)
            }
            _ => base
                .rounded_for(p, m.radii.lg)
                .fill(fill)
                // The same overhead light as the cards around it, in the note's own hue.
                .border_gradient(surface::RIM, top, bottom),
        };
        note.child(lead).child(copy)
    }
}