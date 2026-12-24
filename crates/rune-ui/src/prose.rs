//! Long-form copy set the way the direction opens a text: plainly, behind a large initial, or
//! behind an illuminated one. The opening is used once per piece, on its first paragraph.

use rune::{El, col, row, text};

use crate::theme::{Lead, Paint};

/// Paragraphs of reading copy. Blank lines separate paragraphs.
pub struct Prose {
    key: String,
    copy: String,
    lead: bool,
    selectable: bool,
}

impl Prose {
    pub fn new(key: impl Into<String>, copy: impl Into<String>) -> Self {
        Self { key: key.into(), copy: copy.into(), lead: false, selectable: true }
    }

    /// Opens the first paragraph the way the direction opens a text. Ask for it on the piece
    /// that leads the page, not on every block.
    pub fn lead(mut self, lead: bool) -> Self {
        self.lead = lead;
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn build(self, p: Paint) -> El {
        let font = p.reading();
        let para = |key: String, copy: String| text(copy).key(key).font(font).color(p.text()).wrap().w_full().selectable(self.selectable);
        let mut body = col().key(self.key).w_full().gap((font.line_height * 0.55).round());
        let mut paragraphs = self.copy.split("\n\n").map(str::trim).filter(|para| !para.is_empty());
        let style = if self.lead { p.spec.idiom.lead } else { Lead::Plain };
        if let (Some(first), true) = (paragraphs.clone().next(), style != Lead::Plain) {
            paragraphs.next();
            body = body.child(opening(p, style, first, para));
        }
        for (i, copy) in paragraphs.enumerate() {
            body = body.child(para(format!("p-{}", i + 1), copy.to_owned()));
        }
        body
    }
}

/// How many lines of the reading face an initial stands.
const INITIAL_LINES: f32 = 2.0;

/// How wide a capital sets, in ems of a display face: enough to clear it, no more.
fn advance(c: char) -> f32 {
    match c {
        'I' | 'J' => 0.44,
        'M' | 'W' => 0.96,
        'A' | 'O' | 'Q' | 'G' | 'D' | 'H' | 'N' | 'U' | 'V' | 'K' | 'X' => 0.78,
        _ => 0.68,
    }
}

/// A raised initial: the letter stands on the first line's own baseline and rises above the
/// paragraph, and only that first line makes room for it. Every later line runs from the
/// margin, so nothing is left indented under a letter that has already ended.
fn opening(p: Paint, style: Lead, first: &str, para: impl Fn(String, String) -> El) -> El {
    let mut chars = first.chars();
    let Some(initial) = chars.next().filter(|c| c.is_alphanumeric()) else {
        return para("p-0".to_owned(), first.to_owned());
    };
    let initial = initial.to_uppercase().next().unwrap_or(initial);
    let rest = chars.as_str().to_owned();
    let s = p.spec;
    let size = (INITIAL_LINES * p.reading().line_height * 0.9).round();
    let face = rune::TextStyle::new(size, s.type_voice.display_weight).family(s.type_voice.display_family).lh(size);
    let letter = text(initial.to_string()).key("initial").font(face).nowrap().a11y_hidden();
    let wide = (advance(initial) * size).round();
    let (cell, room) = match style {
        Lead::Illuminated => {
            // The letter in the rubric's red on a gilt ground, ruled round twice.
            let gilt = crate::color::mix_srgb(s.bg_card, s.border_strong, if p.dark() { 0.34 } else { 0.26 });
            let side = wide + 12.0;
            (
                row()
                    .key("initial-cell")
                    .w(side)
                    .px(6.0)
                    .items_baseline()
                    .fill(gilt)
                    .border(1.0, s.border_strong)
                    .outline(p.hair.max(0.5), 2.0, s.border_strong)
                    .child(letter.color(s.accent_ink)),
                side + 7.0,
            )
        }
        _ => (row().key("initial-cell").items_baseline().child(letter.color(p.text())), wide + 2.0),
    };
    // The cell takes no width of its own: it hangs into the room the first line leaves it.
    // The whole paragraph is still read out as one; the initial is decoration over its letter.
    row()
        .key("opening")
        .w_full()
        .items_baseline()
        .label(first.to_owned())
        .child(row().key("initial-hang").w(0.0).items_baseline().child(cell))
        .child(para("p-0".to_owned(), rest).text_indent(room).grow(1.0).shrink().min_w(0.0).a11y_hidden())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn prose_builds_with_and_without_a_lead_in_every_direction() {
        for theme in DirectionTheme::ALL {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = Prose::new("a", "First paragraph here.\n\nSecond one.").lead(true).build(p);
            let _ = Prose::new("b", "\u{201c}Quoted\u{201d} opening has no initial.").lead(true).build(p);
            let _ = Prose::new("c", "").build(p);
        }
    }
}
