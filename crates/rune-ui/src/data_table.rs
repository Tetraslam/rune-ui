//! A fixed header over Rune's virtual body. Row identity belongs to the app, never to the
//! display index. Sorting reorders the app projection; selection and widths stay in TableState.
use crate::{Density, Paint, Tone};
use rune::{Align, El, Tx};
pub use rune_kit::{Cell, SortDir, TableColumn, TableState};
use rune_kit::{Table, TableStyle};
use std::borrow::Cow;

pub struct DataTable<S>(Table<S>);
impl<S: 'static> DataTable<S> {
    pub fn state(key: impl Into<String>) -> TableState {
        TableState::new().key(key).multi_select(true)
    }
    pub fn new(
        get: fn(&S) -> &TableState,
        edit: fn(&mut S) -> &mut TableState,
        len: impl Fn(&S) -> usize + 'static,
        id: impl for<'a> Fn(&'a S, usize) -> Cow<'a, str> + 'static,
    ) -> Self {
        Self(
            Table::new(get, edit, len, id)
                .scroll_wide(true)
                .keyboard_resize(true)
                .cursor_outline(true),
        )
    }
    /// Include the sort arrow and divider hit area even after a manual resize. Overfull
    /// layouts scroll horizontally instead of borrowing space from the next header.
    pub fn column(mut self, p: Paint, id: &str, title: &str, width: f32, numeric: bool) -> Self {
        let label = p.format_label(title);
        let min = rune::text::measure(&label, &[], p.label(), None).0.ceil() + 48.;
        let col = TableColumn::new(id, label)
            .min(min)
            .width(width.max(min))
            .sortable()
            .resizable(true)
            .align(if numeric { Align::End } else { Align::Start });
        self.0 = self.0.column(col);
        self
    }
    /// Extend with the native row, cell, open, sort and reorder handlers before building.
    pub fn configure(self, f: impl FnOnce(Table<S>) -> Table<S>) -> Self {
        Self(f(self.0))
    }
    /// Bound the virtual viewport: use `.h(height)` or, in a bounded column,
    /// `.grow(1.).min_h(0.)`. Virtual rows don't contribute an intrinsic height.
    pub fn build(
        self,
        p: Paint,
        s: &S,
        cell: impl Fn(&S, usize, &str) -> Cell + 'static,
        sort: impl Fn(&mut S, &str, SortDir, &mut Tx) + 'static,
    ) -> El {
        let compact = p.density == Density::Compact;
        let style = TableStyle {
            row_height: if compact { 26. } else { 34. },
            header_height: if compact { 30. } else { 36. },
            cell_pad: if compact { 7. } else { 10. },
            font: p.row_title(),
            mono: p.tabular(p.row_title()),
            header_font: p.label(),
            text: p.text(),
            muted: p.muted(),
            header_text: p.label_ink(),
            rule: p.spec.border,
            selected: p.spec.accent.alpha(if p.dark() { 0.17 } else { 0.09 }),
            ..TableStyle::from_kit(p.k)
        };
        self.0
            .cell(cell)
            .on_sort(sort)
            .style(style)
            .scroll_fade(crate::surface::edge_fade(p))
            .build(s, p.k)
    }
}

pub fn number(value: impl ToString) -> Cell {
    Cell::text(value.to_string()).mono()
}
pub fn status(p: Paint, label: &str, tone: Tone) -> Cell {
    Cell::el(crate::Badge::new(label).tone(tone).build(p)).label(label)
}
pub fn trend(p: Paint, label: &str, values: &[f32], range: (f32, f32), width: f32) -> Cell {
    Cell::el(crate::sparkline(
        p,
        values,
        values.len(),
        range,
        (width.max(12.), 16.),
        p.accent(),
    ))
    .label(label)
}
#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime, col};
    struct Host {
        table: TableState,
        ids: Vec<String>,
        painted: std::cell::Cell<usize>,
    }
    fn view(s: &Host, _: &mut Cx<Host>) -> El {
        let p = Paint::new(true, Density::Compact, 2.);
        col().size(560., 240.).child(
            DataTable::new(
                |s: &Host| &s.table,
                |s| &mut s.table,
                |s| s.ids.len(),
                |s, i| s.ids[i].as_str().into(),
            )
            .column(p, "name", "Experiment", 160., false)
            .column(p, "number", "Validation loss", 1., true)
            .build(
                p,
                s,
                |s, i, col| {
                    s.painted.set(s.painted.get() + 1);
                    if col == "name" {
                        Cell::text(&s.ids[i])
                    } else {
                        number(i)
                    }
                },
                |s, _, _, _| s.ids.reverse(),
            )
            .h(240.),
        )
    }
    #[test]
    fn wide_header_virtual_body_and_stable_selection() {
        let host = Host {
            table: DataTable::<Host>::state("grid"),
            ids: (0..100_000).map(|i| format!("id{i}")).collect(),
            painted: std::cell::Cell::new(0),
        };
        let mut rt = Runtime::new(host, view, (560., 240.), Env::new(true, 2.));
        rt.frame(0.);
        rt.frame(0.1);
        let headers = rt
            .elements()
            .into_iter()
            .filter(|e| e.role == "columnheader")
            .map(|e| e.rect)
            .collect::<Vec<_>>();
        assert_eq!(headers.len(), 2);
        assert!(headers[0][0] + headers[0][2] <= headers[1][0] + 0.5);
        assert!(headers[1][2] > 100.);
        assert!((1..500).contains(&rt.state.painted.get()));
        rt.click("id0");
        rt.frame(0.2);
        rt.key(KeyEvent {
            key: Key::Down,
            mods: Mods {
                shift: true,
                ..Mods::default()
            },
        });
        rt.frame(0.3);
        assert_eq!(rt.state.table.selected_len(), 2);
        rt.click("name");
        rt.frame(0.4);
        assert_eq!(rt.state.ids[0], "id99999");
        assert!(rt.state.table.is_selected("id0"));
    }
}
