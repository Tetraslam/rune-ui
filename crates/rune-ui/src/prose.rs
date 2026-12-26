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
        let mut body = col().key(self.key.clone()).w_full().gap((font.line_height * 0.55).round());
        let mut paragraphs = self.copy.split("\n\n").map(str::trim).filter(|para| !para.is_empty());
        let style = if self.lead { p.spec.idiom.lead } else { Lead::Plain };
        if let (Some(first), true) = (paragraphs.clone().next(), style != Lead::Plain) {
            paragraphs.next();
            body = body.child(opening(p, style, &self.key, first, para));
        }
        for (i, copy) in paragraphs.enumerate() {
            body = body.child(para(format!("p-{}", i + 1), copy.to_owned()));
        }
        body
    }
}

/// How many lines of the reading face an initial stands.
const INITIAL_LINES: f32 = 2.0;

/// An illuminated initial occupies a three-line square beside the opening
/// paragraph. A plain raised initial hangs from the first baseline only.
fn opening(p: Paint, style: Lead, key: &str, first: &str, para: impl Fn(String, String) -> El) -> El {
    let mut chars = first.chars();
    let Some(initial) = chars.next().filter(|c| c.is_alphanumeric()) else {
        return para("p-0".to_owned(), first.to_owned());
    };
    let initial = initial.to_uppercase().next().unwrap_or(initial);
    let rest = chars.as_str().to_owned();
    let s = p.spec;
    if style == Lead::Illuminated {
        let side = 3. * p.reading().line_height;
        let size = (side * 0.79).round();
        let face = rune::TextStyle::new(size, s.type_voice.display_weight).family(s.type_voice.display_family).lh(size);
        let point = rune::Live::new([0.34, 0.22]);
        let mut cell = row()
            .key("initial-cell")
            .size(side, side)
            .offset(0., 3.)
            .min_w(side)
            .center()
            .a11y_hidden()
            .child(crate::atmosphere::gold(p, true, &point))
            .child(text(initial.to_string()).key("initial").font(face).color(s.accent).nowrap());
        if !p.reduced_motion {
            cell = cell.bind_path(move |_, patch| {
                let point = point.clone();
                patch.on_pointer_move_any(move |ev, tx| {
                    point.set([(ev.x / side).clamp(0., 1.), (ev.y / side).clamp(0., 1.)]);
                    tx.live_only();
                });
            });
        }
        // Shape at the actual column measure. The fourth line's byte offset is
        // a cluster boundary even when the paragraph has no space delimiters.
        let gap = 4.;
        let width = rune::memo::layout_with(&format!("{key}/opening"), |r| r[2].floor());
        if width.is_some_and(|w| w < side + gap + p.reading().size * 3.) {
            return col().key("opening").w_full().child(para("p-0".to_owned(), first.to_owned()));
        }
        let split = width.and_then(|w| {
            let measure = (w - side - gap).max(1.);
            rune::text::measure_lines(&rest, p.reading(), Some(measure)).get(3).map(|(range, _)| range.start)
        }).unwrap_or(rest.len());
        let (beside, below) = rest.split_at(split);
        let lines = row().key("illuminated-lines").w_full().gap(gap).child(cell)
            .child(para("p-0".to_owned(), beside.trim_end().to_owned()).grow(1.).shrink().min_w(0.).a11y_hidden());
        return col().key("opening").w_full().label(first.to_owned()).child(lines)
            .children((!below.is_empty()).then(|| para("continuation".to_owned(), below.to_owned()).a11y_hidden()));
    }
    let size = (INITIAL_LINES * p.reading().line_height * 0.9).round();
    let face = rune::TextStyle::new(size, s.type_voice.display_weight).family(s.type_voice.display_family).lh(size);
    let letter = text(initial.to_string()).key("initial").font(face).nowrap().a11y_hidden();
    // Measured, not guessed: the first line starts exactly where the letter ends.
    // (Less the letter's own right-hand bearing, which at this size is a visible gap.)
    let wide = (crate::fonts::measure_cached(face, &initial.to_string()) - size * 0.07).ceil();
    let cell = row().key("initial-cell").items_baseline().child(letter.color(p.text()));
    let room = wide + 1.;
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

/// How far a title card squeezes its lettering sideways.
const SQUEEZE: f32 = 0.74;

/// The leading title of a page. In most directions it is the headline face, wrapped. Where
/// the direction composes its titles ([`crate::theme::Idiom::stacked_titles`]) it is a title
/// card: a reversed block, the lettering heavy and squeezed, broken into lines of unequal
/// length and each line scaled until it fills the measure, so short lines stand huge over
/// long ones. `kicker` is the small line a card carries in its corner (an episode number, a
/// count).
pub struct Headline {
    key: String,
    title: String,
    kicker: Option<String>,
    line: Option<String>,
    measure: f32,
}

impl Headline {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self { key: key.into(), title: title.into(), kicker: None, line: None, measure: 480.0 }
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
        self
    }

    /// The place this title belongs to (a mailbox, a section). A direction that signs its
    /// titles shows that place's own bullet beside it, the same one its navigation shows.
    pub fn line(mut self, place: impl Into<String>) -> Self {
        self.line = Some(place.into());
        self
    }

    /// The width the title has to fill, in points.
    pub fn measure(mut self, width: f32) -> Self {
        self.measure = width.max(160.0);
        self
    }

    pub fn build(self, p: Paint) -> El {
        let s = p.spec;
        if s.idiom.band_titles {
            // A station sign: the band, the thin stripe a hand's breadth from its top, the line's
            // bullet, then where you are.
            let kicker = self.kicker.clone().unwrap_or_default();
            let (top, bottom) = if self.line.is_some() { (9., 10.) } else { (12., 14.) };
            let (plate, stripe, ink) = if p.dark() {
                (crate::color::srgb(0x0a0c0e), s.accent, s.ink)
            } else {
                (s.header_fill, s.header_ink, s.header_ink)
            };
            return col()
                .key(self.key)
                .w_full()
                .fill(plate)
                .child(rune::el().key("stripe").w_full().h(2.0).mt(7.0).fill(stripe).a11y_hidden())
                .child(
                    row()
                        .key("sign")
                        .w_full()
                        .px(14.0)
                        .pt(top)
                        .pb(bottom)
                        .gap(12.0)
                        .items_start()
                        .children(self.line.as_deref().map(|place| crate::ornament::route_bullet(p, place, 30.0).mt(2.0)))
                        .child(
                            col()
                                .grow(1.0)
                                .shrink()
                                .min_w(0.0)
                                .gap(4.0)
                                .child(text(p.format_title(&self.title)).role("heading").level(1).font(p.headline()).color(ink).wrap().w_full().selectable(true))
                                .children((!kicker.is_empty()).then(|| text(kicker).key("kicker").font(p.meta()).color(ink.alpha(0.72)).nowrap())),
                        ),
                );
        }
        if s.idiom.slanted_titles {
            // The poster's axis: the title rises to the right over a bar of the accent, and the
            // page under it stays level.
            return col()
                .key(self.key)
                .w_full()
                .gap(6.0)
                .pt(18.0)
                .pb(14.0)
                .origin(0.0, 1.0)
                .rotate(-0.045)
                .child(text(p.format_title(&self.title)).role("heading").level(1).font(p.headline()).color(p.text()).wrap().w_full().selectable(true))
                .child(rune::el().key("bar").w(self.measure * 0.62).h(6.0).fill(s.accent).a11y_hidden())
                .child(rune::el().key("bar-2").w(self.measure * 0.28).h(2.0).fill(s.ink).a11y_hidden());
        }
        if !s.idiom.stacked_titles {
            return text(p.format_title(&self.title))
                .key(self.key)
                .role("heading")
                .level(1)
                .font(p.headline())
                .color(p.text())
                .wrap()
                .w_full()
                .selectable(true);
        }
        const PAD: f32 = 16.0;
        let room = self.measure - 2.0 * PAD;
        let words: Vec<String> = self.title.to_uppercase().split_whitespace().map(str::to_owned).collect();
        let lines = stack(&words);
        let probe = rune::TextStyle::new(100.0, s.type_voice.display_weight).family(s.type_voice.display_family).lh(100.0);
        let mut card = col().key(self.key).role("heading").level(1).label(self.title.clone()).w_full().padding(PAD).gap(2.0).fill(s.ink);
        if let Some(kicker) = self.kicker {
            card = card.child(
                text(p.format_label(&kicker)).key("kicker").font(p.label()).color(s.bg_panel.alpha(0.72)).nowrap().a11y_hidden(),
            );
        }
        for (i, line) in lines.iter().enumerate() {
            // Sized so the squeezed line is exactly the measure wide, within what still reads.
            let natural = crate::fonts::measure_cached(probe, line).max(1.0) / 100.0;
            let size = (room / (natural * SQUEEZE)).clamp(20.0, 76.0).floor();
            let face = rune::TextStyle::new(size, s.type_voice.display_weight).family(s.type_voice.display_family).lh((size * 0.96).round());
            let drawn = natural * size;
            card = card.child(
                // The box is as wide as the squeezed line; the lettering is drawn at its own
                // width and squeezed about its left edge into it.
                rune::el().key(format!("line-{i}")).w((drawn * SQUEEZE).ceil()).h((size * 0.96).round()).a11y_hidden().child(
                    text(line.clone()).font(face).color(s.bg_panel).nowrap().w(drawn.ceil() + 2.0).origin(0.0, 0.5).scale_xy(SQUEEZE, 1.0),
                ),
            );
        }
        card
    }
}

/// Breaks a title into the lines of a card: one for a few words, two or three for more, the
/// break placed so the lines are deliberately unequal (a short line is set huge).
fn stack(words: &[String]) -> Vec<String> {
    let total: usize = words.iter().map(|w| w.chars().count() + 1).sum();
    let lines = match total {
        0..=13 => 1,
        14..=30 => 2,
        _ => 3,
    };
    if lines == 1 || words.len() < lines {
        return vec![words.join(" ")];
    }
    // The first line takes about a quarter of the letters, the last the largest share.
    let shares: &[f32] = if lines == 2 { &[0.38, 1.0] } else { &[0.24, 0.58, 1.0] };
    let mut out = vec![String::new(); lines];
    let (mut seen, mut at) = (0usize, 0usize);
    for (i, word) in words.iter().enumerate() {
        let left = words.len() - i;
        // Move on once this line has its share, while every later line can still have a word.
        if !out[at].is_empty() && at + 1 < lines && (seen as f32 / total as f32 >= shares[at] || left <= lines - 1 - at) {
            at += 1;
        }
        if !out[at].is_empty() {
            out[at].push(' ');
        }
        out[at].push_str(word);
        seen += word.chars().count() + 1;
    }
    out.retain(|line| !line.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn a_title_card_breaks_into_unequal_lines_and_keeps_every_word() {
        let words: Vec<String> = "72-HOUR SKILL DROPPED AFTER THE BATHYMETRY UPDATE".split(' ').map(str::to_owned).collect();
        let lines = stack(&words);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert_eq!(lines.join(" "), words.join(" "));
        assert!(lines[0].len() < lines[2].len(), "the first line is the short one: {lines:?}");
        assert_eq!(stack(&["RUNS".to_owned()]), vec!["RUNS".to_owned()]);
        for theme in DirectionTheme::ALL {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = Headline::new("h", "A title of several words to set").kicker("3 messages").measure(420.0).build(p);
        }
    }

    #[test]
    fn illuminated_initial_releases_the_fourth_line() {
        for width in [280., 480.] {
            let p = Paint::themed(DirectionTheme::IlluminatedManuscript, false, Density::Standard, 2.);
            let mut rt = rune::Runtime::new(p, |p, _| {
                Prose::new("essay", "The river widened below the bridge. ".repeat(12)).lead(true).build(*p)
            }, (width, 900.), rune::Env::new(false, 2.));
            rt.frame(0.);
            rt.frame(0.02);
            let cap = rt.presented("initial-cell").unwrap().0;
            let lines = rt.presented("p-0").unwrap().0;
            let tail = rt.presented("continuation").unwrap().0;
            assert_eq!(lines[0] - cap[0] - cap[2], 4.);
            assert_eq!(tail[0], cap[0]);
            assert_eq!(tail[1] - lines[1], 3. * p.reading().line_height);
        }
    }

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
