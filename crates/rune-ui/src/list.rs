//! Selectable desktop list primitives: [`ListState`] (cursor + multi-select + range selection),
//! [`ListRow`], [`ListSectionHeader`], and [`SelectionBar`].
//!
//! Designed for both regular `col()` lists and Rune's `.virtual_rows(...)` virtualized lists.

use std::collections::BTreeSet;

use rune::{Color, El, IntoPressHandler, Tx, TxHandler, icon, row, text};

use crate::icons;
use crate::ornament;
use crate::surface;
use crate::theme::{Paint, Selection};

/// Selection and cursor state for a keyboard-navigable, multi-selectable list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListState {
    pub selected: usize,
    pub picked: BTreeSet<String>,
    pub anchor: Option<usize>,
}

impl ListState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn move_by(&mut self, delta: isize, len: usize) {
        if len == 0 {
            self.selected = 0;
            return;
        }
        let next = (self.selected as isize + delta).clamp(0, (len - 1) as isize) as usize;
        self.selected = next;
    }

    pub fn jump(&mut self, index: usize, len: usize) {
        self.selected = if len == 0 { 0 } else { index.min(len - 1) };
    }

    pub fn is_picked(&self, id: &str) -> bool {
        self.picked.contains(id)
    }

    pub fn picked_count(&self) -> usize {
        self.picked.len()
    }

    pub fn has_picked(&self) -> bool {
        !self.picked.is_empty()
    }

    pub fn clear_picked(&mut self) {
        self.picked.clear();
        self.anchor = None;
    }

    pub fn toggle_pick(&mut self, index: usize, id: &str) {
        if !self.picked.remove(id) {
            self.picked.insert(id.to_owned());
        }
        self.anchor = Some(index);
        self.selected = index;
    }

    pub fn select_range_to(&mut self, index: usize, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        let to = index.min(ids.len() - 1);
        let from = self.anchor.unwrap_or(self.selected).min(ids.len() - 1);
        let (lo, hi) = if from <= to { (from, to) } else { (to, from) };
        for id in &ids[lo..=hi] {
            self.picked.insert(id.clone());
        }
        self.selected = to;
    }

    pub fn select_all(&mut self, ids: &[String]) {
        self.picked.extend(ids.iter().cloned());
    }

    /// Click handler helper: handles plain click, Shift+click range select, and Cmd/Ctrl+click toggle.
    pub fn handle_click(&mut self, index: usize, ids: &[String], shift: bool, toggle_mod: bool) {
        let Some(id) = ids.get(index) else {
            return;
        };
        if shift {
            self.select_range_to(index, ids);
        } else if toggle_mod {
            self.toggle_pick(index, id);
        } else {
            self.clear_picked();
            self.anchor = Some(index);
            self.selected = index;
        }
    }
}

/// Section or day-bucket header inside a list (`"Today"`, `"Yesterday"`, `"Active"`).
pub struct ListSectionHeader {
    key: String,
    title: String,
    trailing: Option<String>,
    first: bool,
}

impl ListSectionHeader {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self { key: key.into(), title: title.into(), trailing: None, first: false }
    }

    pub fn trailing(mut self, copy: impl Into<String>) -> Self {
        self.trailing = Some(copy.into());
        self
    }

    pub fn first(mut self, first: bool) -> Self {
        self.first = first;
        self
    }

    pub fn build(self, p: Paint) -> El {
        let inset = row_inset(p);
        // A ruled or banded label runs from the pane's edge; a plain one sits on the copy's rail.
        let lead = if ornament::label_spans(p) { inset.0 + inset.1 } else { text_rail(p) };
        let mut r = row()
            .key(self.key)
            .w_full()
            .h(match (self.first, p.spec.tight) {
                (true, false) => 30.0,
                (false, false) => 40.0,
                (true, true) => 26.0,
                (false, true) => 32.0,
            })
            .pl(lead)
            .pr(inset.0 + inset.1)
            .pb(7.0)
            .gap(10.0)
            .items_end()
            .child(ornament::section_label(p, "section-label", &self.title, 3).grow(1.0).shrink().min_w(0.0));
        if let Some(t) = self.trailing {
            r = r.child(text(t).font(p.tabular(p.meta())).color(p.faint()).nowrap());
        }
        r
    }
}

/// A row's `(outer margin, inner padding)`: rounded washes sit inset from the pane's edge;
/// bars, rules and solid blocks run the full width.
fn row_inset(p: Paint) -> (f32, f32) {
    let flush = p.m.radii.md == 0.0 || p.spec.idiom.selection == Selection::Bar;
    // Either way the row's content starts on the pane's text rail, under its title.
    let rail = p.m.row_px;
    if flush { (0.0, rail) } else { (6.0, (rail - 6.0).max(4.0)) }
}

/// A desktop list row (mail thread, issue, note, log entry, file) with unread/selected/picked
/// states, leading mark, primary/secondary copy, metadata slot, and right-aligned timestamp.
pub struct ListRow {
    key: String,
    primary: String,
    secondary: Option<String>,
    snippet: Option<String>,
    trailing: Option<String>,
    badge: Option<El>,
    tag: Option<(String, crate::theme::Tone)>,
    leading: Option<El>,
    unread: bool,
    selected: bool,
    picked: bool,
    accent: Option<Color>,
    compact: bool,
    attachment: bool,
    count: Option<usize>,
    lead_width: Option<f32>,
    trailing_width: Option<f32>,
    glide: Option<String>,
    on_press: Option<TxHandler>,
    on_double_press: Option<TxHandler>,
}

impl ListRow {
    pub fn new(key: impl Into<String>, primary: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            primary: primary.into(),
            secondary: None,
            snippet: None,
            trailing: None,
            badge: None,
            tag: None,
            leading: None,
            unread: false,
            selected: false,
            picked: false,
            accent: None,
            compact: false,
            attachment: false,
            count: None,
            lead_width: None,
            trailing_width: None,
            glide: None,
            on_press: None,
            on_double_press: None,
        }
    }

    pub fn secondary(mut self, copy: impl Into<String>) -> Self {
        self.secondary = Some(copy.into());
        self
    }

    pub fn snippet(mut self, copy: impl Into<String>) -> Self {
        self.snippet = Some(copy.into());
        self
    }

    pub fn trailing(mut self, copy: impl Into<String>) -> Self {
        self.trailing = Some(copy.into());
        self
    }

    pub fn badge(mut self, el: El) -> Self {
        self.badge = Some(el);
        self
    }

    /// A word before the trailing copy in the tone's ink, for the rare row whose state changes
    /// what the reader does next ("failed", "draft"). Plain copy, no capsule.
    pub fn tag(mut self, label: impl Into<String>, tone: crate::theme::Tone) -> Self {
        self.tag = Some((label.into(), tone));
        self
    }

    pub fn leading(mut self, el: El) -> Self {
        self.leading = Some(el);
        self
    }

    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn picked(mut self, picked: bool) -> Self {
        self.picked = picked;
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// A paperclip before the trailing copy: the item carries a file.
    pub fn attachment(mut self, has: bool) -> Self {
        self.attachment = has;
        self
    }

    /// How many items the row stands for (messages in a thread). One is not worth saying.
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }

    /// The primary column's width, where the default 136 points does not suit the content.
    pub fn lead_width(mut self, width: f32) -> Self {
        self.lead_width = Some(width);
        self
    }

    /// The trailing slot's width (52 points holds a time or a weekday).
    pub fn trailing_width(mut self, width: f32) -> Self {
        self.trailing_width = Some(width);
        self
    }

    /// Shares this row's selection with every row given the same `id` (one per list), so the
    /// selection glides from row to row as the cursor moves instead of jumping. Directions
    /// that cut, and reduced motion, still land at once.
    pub fn glide(mut self, id: impl Into<String>) -> Self {
        self.glide = Some(id.into());
        self
    }

    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_press = Some(handler.into_tx_handler());
        self
    }

    pub fn on_double_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_double_press = Some(handler.into_tx_handler());
        self
    }

    /// Add this row to a persistent cursor track, sharing the row geometry
    /// even when a section heading or compact row interrupts the rhythm.
    pub fn append(self, mut track: ornament::SelectionTrack, p: Paint) -> ornament::SelectionTrack {
        if self.selected && !ornament::selection_is_solid(p) {
            track = track.selection(p, self.glide.as_deref().unwrap_or("cursor"), row_inset(p).0);
        }
        track.push(self.build_inner(p, true))
    }

    pub fn build(self, p: Paint) -> El {
        self.build_inner(p, false)
    }

    fn build_inner(self, p: Paint, tracked: bool) -> El {
        let accent = self.accent.unwrap_or(p.spec.accent);
        let row_h = if self.compact { row_height(p) - 6.0 } else { row_height(p) };
        let radius = p.m.radii.md;
        let (mx, px) = row_inset(p);

        // A solid selection knocks every ink on the row out of it.
        let knocked = self.selected && ornament::selection_is_solid(p);
        let (on_ink, on_muted) = ornament::selected_inks(p);
        // Every ink on a selected row is one the direction has checked against the selection's
        // own fill: a paperclip or a time in the page's faint grey is lost on navy or yellow.
        let ink = if self.selected { on_ink } else { p.text() };
        let muted = if self.selected { on_muted } else { p.muted() };
        let faint = if self.selected { on_muted } else { p.faint() };

        // Unread is the only mark a row carries. A read row keeps the slot and leaves it empty.
        let mark = if let Some(custom) = self.leading {
            custom
        } else if self.picked {
            row().key("marker").w(MARK_W).h(16.0).center().child(
                icon(&icons::CHECK, 12.0).color(if knocked { on_ink } else { accent }).a11y_hidden(),
            )
        } else if self.unread {
            let signal = if knocked {
                on_ink
            } else if p.spec.idiom.quiet_marks {
                p.spec.ink
            } else {
                accent
            };
            ornament::marker(p, signal, true).w(MARK_W)
        } else {
            row().key("marker").w(MARK_W).h(16.0).a11y_hidden()
        };

        // Weight carries unread on the sender; the subject is the darkest thing on a live row.
        let live = self.unread || self.selected || self.picked;
        let primary_font = if self.unread { p.strong() } else { p.row_title() };
        let primary_color = if live { ink } else { muted };
        let subject_color = if live { ink } else { crate::color::mix_srgb(p.text(), p.muted(), 0.45) };

        let has_snippet = self.snippet.as_deref().is_some_and(|s| !s.is_empty());
        let mut mid = row().key("mid").grow(1.0).shrink().min_w(0.0).gap(10.0).center_y();
        if let Some(sec) = self.secondary {
            let mut sec_el = text(sec).key("subject").font(p.row_title()).color(subject_color).truncate().min_w(0.0);
            // With a snippet beside it the subject keeps its own width and the snippet gives way.
            let leaders = p.spec.idiom.leaders && !has_snippet;
            sec_el = if has_snippet {
                sec_el.shrink_by(0.25)
            } else if leaders {
                sec_el.shrink()
            } else {
                sec_el.grow(1.0).shrink()
            };
            mid = mid.child(sec_el);
            if leaders {
                // Dotted leaders carry the eye from the item to its figure, as a receipt's do.
                mid = mid.child(ornament::leader(p, if knocked { on_muted } else { p.spec.border_strong }));
            }
        }
        if let Some(snip) = self.snippet.filter(|_| has_snippet) {
            mid = mid.child(text(snip).font(p.row_title()).color(faint).truncate().grow(1.0).shrink().min_w(0.0));
        }

        let lead_w = self.lead_width.unwrap_or(if self.compact { 108.0 } else { 136.0 });
        let mut r = row().key(self.key).role("option").a11y_selected(self.picked || self.selected).h(row_h).mx(mx).pl(px).pr(px).center_y();
        // Computah reverses the whole row, ink for paper, both on the one quick track.
        let reverses = p.theme == crate::DirectionTheme::Computah && !self.selected && !self.picked;
        r = if self.selected && tracked {
            r
        } else if reverses {
            let block = rune::el().key("hover-block").absolute(0.0, 0.0).w_full().h_full().inert().a11y_hidden();
            let (arrive, leave) = crate::interact::hover_curves(p);
            r.hover_group()
                .hover_motion(arrive, leave)
                .child(block.fill(p.text()).group_opacity(0.0, 1.0))
        } else if self.selected {
            ornament::selected_gliding(r, p, radius, self.glide.as_deref())
        } else if p.theme == crate::DirectionTheme::Dither && !self.picked {
            crate::button::curtain(r, p, crate::interact::curtain(p, p.spec.bg_panel), radius, None)
        } else if self.picked {
            crate::interact::hover_row(r.fill(surface::tint(p, 0.07, 0.045)), p, radius)
        } else {
            // An unselected row drops its selected inks in the same frame the mark leaves it.
            crate::interact::hover_row(r, p, radius)
        };
        if knocked && tracked {
            // Inverted ink must never wait for a travelling plate to catch it.
            let fill = p.spec.select_fill;
            r = p.corner(r, radius.min(p.spec.radii.sm)).fill(fill);
        }
        r = r
            .child(mark)
            .child(
                // How many messages a thread holds is said beside who it is with, where it cannot
                // be taken for a count of files.
                row()
                    .key("lead")
                    .w(lead_w)
                    .pr(12.0)
                    .gap(6.0)
                    .items_baseline()
                    .shrink()
                    .child(text(self.primary).key("sender").font(primary_font).color(primary_color).truncate().shrink().min_w(0.0))
                    .children(self.count.filter(|&n| n > 1).map(|n| text(n.to_string()).key("row-count").font(p.tabular(p.meta())).color(faint).nowrap())),
            )
            .child(mid);

        // What recedes to the trailing edge: a file, how many messages, then when.
        let mut meta = row().key("meta").gap(8.0).pl(10.0).center_y();
        if let Some(badge) = self.badge {
            meta = meta.child(badge);
        }
        if let Some((label, tone)) = self.tag {
            let tone_ink = if knocked { on_ink } else { p.tone(tone) };
            meta = meta.child(text(label).key("row-tag").font(p.meta()).color(tone_ink).nowrap());
        }
        if self.attachment {
            let clip = if self.selected { ink } else { faint };
            let file = icon(&icons::PAPERCLIP, 13.);
            meta = meta.child(file.key("row-file").color(clip).a11y_hidden());
        }
        r = r.child(meta);
        if let Some(trail) = self.trailing {
            r = r.child(
                row()
                    .key("trail")
                    .w(self.trailing_width.unwrap_or(52.0))
                    .justify_end()
                    .child(text(trail).key("time").font(p.tabular(p.meta())).color(if self.unread || knocked { muted } else { faint }).nowrap()),
            );
        }
        if reverses {
            r.children = std::mem::take(&mut r.children).into_iter().map(|part| crate::interact::reversed(part, p.spec.bg_panel)).collect();
        }
        if let Some(press) = self.on_press {
            r = crate::interact::focus_ring(r.focusable(true).cursor(rune::Cursor::Pointer), p, -2.0).on_press(press);
        }
        if let Some(dbl) = self.on_double_press {
            r = r.cursor(rune::Cursor::Pointer).on_double_press(dbl);
        }
        if tracked && !p.reduced_motion {
            r = r.motion(rune::Spring::NONE).frame_motion(crate::motion::FOLD);
        }
        r
    }
}

/// The slot a row's unread mark sits in.
const MARK_W: f32 = 18.0;

/// How tall a list row stands at this density: 34, 38 or 42 points.
pub fn row_height(p: Paint) -> f32 {
    if p.spec.tight {
        // A receipt's line: the type's own height and a little more.
        return match p.density {
            crate::theme::Density::Compact => 26.0,
            crate::theme::Density::Standard => 28.0,
            crate::theme::Density::Roomy => 32.0,
        };
    }
    match p.density {
        crate::theme::Density::Compact => 34.0,
        crate::theme::Density::Standard => 38.0,
        crate::theme::Density::Roomy => 42.0,
    }
}

/// Where a list row's copy starts from the pane's edge, for toolbars and headers that share
/// its rail.
pub fn text_rail(p: Paint) -> f32 {
    let (mx, px) = row_inset(p);
    mx + px + MARK_W
}

/// Bulk action bar shown in place of filter tabs while rows are multi-selected.
pub struct SelectionBar {
    key: String,
    count: usize,
    actions: Vec<El>,
    on_clear: Option<TxHandler>,
}

impl SelectionBar {
    pub fn new(key: impl Into<String>, count: usize) -> Self {
        Self { key: key.into(), count, actions: Vec::new(), on_clear: None }
    }

    pub fn action(mut self, el: El) -> Self {
        self.actions.push(el);
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    pub fn build(self, p: Paint) -> El {
        let mut bar = row()
            .key(self.key)
            .gap(8.0)
            .center_y()
            .child(
                text(format!("{} selected", self.count))
                    .font(p.tabular(p.strong()))
                    .color(p.accent())
                    .nowrap(),
            )
            .children(self.actions);
        if let Some(clear) = self.on_clear {
            let btn = p
                .corner(row().key("clear-selection").h(26.0).px(8.0).gap(6.0).center_y(), p.m.radii.sm)
                .hover_fill(p.k.c.hover)
                .on_press(clear)
                .child(text("Clear").font(p.description()).color(p.muted()))
                .child(surface::mini_caps(p, "esc-cap", &["Esc"], 16.0));
            bar = bar.child(btn);
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme, Paint};

    #[test]
    fn selected_file_marks_read_on_the_selection() {
        for theme in DirectionTheme::ALL {
            let p = Paint::themed(theme, false, Density::Standard, 1.25);
            let r = ListRow::new("thread", "Maya Okafor").attachment(true).selected(true).build_inner(p, true);
            let file = r.children.iter().flat_map(|c| &c.children).find(|c| c.key_ref() == Some("row-file")).unwrap();
            let ground = rune_kit::over(p.spec.select_fill, p.spec.bg_panel);
            assert!(crate::color::wcag(file.vis.icon.as_ref().unwrap().1, ground) >= 4.5, "{theme:?}");
        }
    }

    #[test]
    fn a_hovered_receipt_line_reverses_ground_and_copy_together() {
        let p = Paint::themed(DirectionTheme::Computah, false, Density::Standard, 1.25);
        let row = ListRow::new("thread", "Maya Okafor").secondary("Valve order").trailing("09:12").build(p);
        assert_eq!(row.children[0].key_ref(), Some("hover-block"));
        assert_eq!((row.children[0].vis.fill, row.children[0].vis.cold.group_opacity), (p.text(), Some([0.0, 1.0])));
        let copy: Vec<_> = row.children.iter().flat_map(|c| &c.children).filter(|c| c.text.is_some()).collect();
        assert!(copy.len() >= 3);
        assert!(copy.iter().all(|c| c.vis.cold.group_color == Some(p.spec.bg_panel)));
    }

    #[test]
    fn list_state_navigates_and_multi_selects() {
        let ids: Vec<String> = (0..5).map(|i| format!("id-{i}")).collect();
        let mut s = ListState::new();
        s.move_by(1, ids.len());
        assert_eq!(s.selected, 1);
        s.handle_click(1, &ids, false, true);
        assert_eq!(s.picked_count(), 1);
        s.handle_click(3, &ids, true, false);
        assert_eq!(s.picked_count(), 3);
        s.clear_picked();
        assert!(!s.has_picked());
    }

    #[test]
    fn list_row_builds_across_themes() {
        for theme in DirectionTheme::ALL {
            let p = Paint::themed(theme, true, Density::Standard, 2.0);
            let _ = ListRow::new("r1", "Ada Lovelace")
                .secondary("Analytical Engine notes")
                .snippet("Attached the Bernoulli table draft")
                .trailing("14:20")
                .unread(true)
                .selected(true)
                .build(p);
        }
    }
}
