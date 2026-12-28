//! Long-form copy, and the title that leads a page of it.

use rune::{El, col, text};

use crate::theme::Paint;

/// Paragraphs of reading copy. Blank lines separate paragraphs.
pub struct Prose {
    key: String,
    copy: String,
    selectable: bool,
}

impl Prose {
    pub fn new(key: impl Into<String>, copy: impl Into<String>) -> Self {
        Self { key: key.into(), copy: copy.into(), selectable: true }
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn build(self, p: Paint) -> El {
        let font = p.reading();
        col().key(self.key).w_full().gap((font.line_height * 0.55).round()).children(
            self.copy
                .split("\n\n")
                .map(str::trim)
                .filter(|para| !para.is_empty())
                .enumerate()
                .map(|(i, copy)| {
                    text(copy.to_owned()).key(format!("p-{i}")).font(font).color(p.text()).wrap().w_full().selectable(self.selectable)
                }),
        )
    }
}

/// The leading title of a page: the headline face, wrapped to its column.
pub struct Headline {
    key: String,
    title: String,
    measure: Option<f32>,
}

impl Headline {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self { key: key.into(), title: title.into(), measure: None }
    }

    /// The widest the title may run, in points.
    pub fn measure(mut self, width: f32) -> Self {
        self.measure = Some(width.max(160.0));
        self
    }

    pub fn build(self, p: Paint) -> El {
        let title = text(p.format_title(&self.title))
            .key(self.key)
            .role("heading")
            .level(1)
            .font(p.headline())
            .color(p.text())
            .wrap()
            .w_full()
            .selectable(true);
        let title = if p.theme == crate::DirectionTheme::Editorial {
            let rule = |opacity| rune::el().w_full().h(p.hair).fill(p.text().alpha(opacity)).inert();
            col().w_full().child(title).child(col().w_full().pt(10.).gap(2.).child(rule(0.38)).child(rule(0.14)))
        } else { title };
        match self.measure {
            Some(width) => title.max_w(width),
            None => title,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn blank_lines_separate_paragraphs_in_every_direction() {
        for theme in DirectionTheme::ALL {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            assert_eq!(Prose::new("a", "First paragraph here.\n\n\n\nSecond one.").build(p).children.len(), 2);
            assert!(Prose::new("b", "").build(p).children.is_empty());
            let _ = Headline::new("h", "A title of several words to set").measure(420.0).build(p);
        }
    }
}
