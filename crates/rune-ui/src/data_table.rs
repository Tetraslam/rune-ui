//! A fixed header over Rune's virtual body. Row identity belongs to the app, never to the
//! display index. Sorting reorders the app projection; selection and widths stay in TableState.
use crate::{Density, Paint, Tone};
use rune::{Align, El, Tx};
pub use rune_kit::{Cell, SortDir, TableColumn, TableState};
use rune_kit::{Table, TableStyle};
use std::borrow::Cow;

use std::rc::Rc;
type RowSelected<S> = Rc<dyn Fn(&S, usize) -> bool>;
type HeaderKey = (crate::DirectionTheme, Density, bool, String);
thread_local! {
    static WIDTHS: std::cell::RefCell<std::collections::HashMap<HeaderKey, f32>> = std::cell::RefCell::default();
}
fn header_width(p: Paint, label: &str) -> f32 {
    WIDTHS.with_borrow_mut(|cache| {
        let key = (p.theme, p.density, p.dark(), label.to_owned());
        if let Some(w) = cache.get(&key) {
            return *w;
        }
        let w = rune::text::measure(label, &[], p.label(), None).0.ceil();
        if cache.len() >= 512 {
            cache.clear();
        }
        cache.insert(key, w);
        w
    })
}
#[derive(Clone, Copy)]
pub struct ColumnOptions {
    pub sortable: bool,
    pub resizable: bool,
    pub numeric: bool,
}
pub struct DataTable<S> {
    table: Table<S>,
    selected: RowSelected<S>,
    cursor: RowSelected<S>,
    cursor_fill: Rc<std::cell::Cell<Option<rune::Color>>>,
    len: Rc<dyn Fn(&S) -> usize>,
    empty: Option<El>,
    loading: Option<El>,
}
impl<S: 'static> DataTable<S> {
    pub fn state(key: impl Into<String>) -> TableState {
        TableState::new().key(key).multi_select(true)
    }
    pub fn from_lens(
        lens: crate::Lens<S, TableState>,
        len: impl Fn(&S) -> usize + 'static,
        id: impl for<'a> Fn(&'a S, usize) -> Cow<'a, str> + 'static,
    ) -> Self {
        Self::new(lens.get, lens.get_mut, len, id)
    }
    pub fn new(
        get: impl Fn(&S) -> &TableState + 'static,
        edit: impl Fn(&mut S) -> &mut TableState + 'static,
        len: impl Fn(&S) -> usize + 'static,
        id: impl for<'a> Fn(&'a S, usize) -> Cow<'a, str> + 'static,
    ) -> Self {
        let len = Rc::new(len);
        let count = len.clone();
        let get = Rc::new(get);
        let state = get.clone();
        let id = Rc::new(id);
        let row = id.clone();
        let cursor: RowSelected<S> = {
            let get = get.clone();
            let id = id.clone();
            Rc::new(move |s, i| get(s).cursor() == Some(id(s, i).as_ref()))
        };
        let cursor_fill = Rc::new(std::cell::Cell::new(None));
        let fill = cursor_fill.clone();
        let active = cursor.clone();
        Self {
            table: Table::new(
                move |s| state(s),
                edit,
                move |s| count(s),
                move |s, i| row(s, i),
            )
            .row(move |s, i, row| match fill.get() {
                Some(color) if active(s, i) => row.fill(color),
                _ => row,
            })
            .scroll_wide(true)
            .keyboard_resize(true)
            .cursor_outline(true),
            cursor,
            cursor_fill,
            selected: Rc::new(move |s, i| get(s).is_selected(&id(s, i))),
            len,
            empty: None,
            loading: None,
        }
    }
    /// Include the sort arrow and divider hit area even after a manual resize. Overfull
    /// layouts scroll horizontally instead of borrowing space from the next header.
    pub fn column(self, p: Paint, id: &str, title: &str, width: f32, numeric: bool) -> Self {
        self.column_with(
            p,
            id,
            title,
            width,
            ColumnOptions {
                sortable: true,
                resizable: true,
                numeric,
            },
        )
    }
    pub fn empty(mut self, slot: El) -> Self {
        self.empty = Some(slot);
        self
    }
    pub fn loading(mut self, slot: El) -> Self {
        self.loading = Some(slot);
        self
    }
    pub fn column_with(
        mut self,
        p: Paint,
        id: &str,
        title: &str,
        width: f32,
        options: ColumnOptions,
    ) -> Self {
        let label = p.format_label(title);
        let min = if label.is_empty() {
            1.
        } else {
            header_width(p, &label) + if options.sortable { 52. } else { 32. }
        };
        let mut col = TableColumn::new(id, label)
            .min(min)
            .width(width.max(min))
            .resizable(options.resizable)
            .align(if options.numeric {
                Align::End
            } else {
                Align::Start
            });
        if options.sortable {
            col = col.sortable();
        }
        if !options.resizable {
            col = col.max(width.max(min));
        }
        self.table = self.table.column(col);
        self
    }
    /// Extend with the native row, cell, open, sort and reorder handlers before building.
    pub fn configure(mut self, f: impl FnOnce(Table<S>) -> Table<S>) -> Self {
        self.table = f(self.table);
        self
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
        if let Some(slot) = self
            .loading
            .or_else(|| if (self.len)(s) == 0 { self.empty } else { None })
        {
            return crate::surface::well(slot, p);
        }
        let (row_height, header_height, cell_pad) = match p.density {
            Density::Compact => (26., 30., 10.),
            Density::Standard => (34., 36., 13.),
            Density::Roomy => (42., 44., 16.),
        };
        let raw = p.theme == crate::DirectionTheme::RawText;
        let (selected, ink) = if raw {
            (p.text(), p.spec.bg_panel)
        } else {
            crate::tree::selection(p)
        };
        self.cursor_fill.set(raw.then_some(selected));
        let font = if raw {
            p.tabular(p.row_title())
        } else {
            p.row_title()
        };
        let style = TableStyle {
            row_height,
            header_height,
            cell_pad,
            font,
            mono: p.tabular(p.row_title()),
            header_font: p.label(),
            text: p.text(),
            muted: p.muted(),
            header_text: p.label_ink(),
            rule: p.spec.border,
            selected,
            ..TableStyle::from_kit(p.k)
        };
        let mut table = self
            .table
            .cell(move |s, i, key| {
                let c = cell(s, i, key);
                if (self.selected)(s, i) || (raw && (self.cursor)(s, i)) {
                    c.color(ink)
                } else {
                    c
                }
            })
            .on_sort(sort)
            .style(style)
            .scroll_fade(crate::surface::edge_fade(p))
            .build(s, p.k);
        style_header(&mut table, p);
        crate::surface::well(table, p)
    }
}

// Rune Kit shares one rule ink across both axes and pins the native
// resize grabber to 9pt. Keep its handlers and horizontal rule intact.
fn style_header(node: &mut El, p: Paint) {
    if node.key_ref() != Some("header") {
        for child in &mut node.children {
            style_header(child, p);
        }
        return;
    }
    use crate::DirectionTheme::*;
    let horizontal_only = p.theme == TufteDataInk;
    if !p.dark() && matches!(p.theme, LiveDither | Lens | Painterly | FrutigerAero) {
        // A sticky header must occlude the rows scrolling underneath it.
        let stock = crate::color::mix_srgb(p.spec.bg_panel, p.spec.bg_sidebar, 0.5);
        *node = std::mem::replace(node, rune::el()).fill(stock);
    }
    for cell in &mut node.children {
        if horizontal_only {
            cell.children.retain(|el| el.key_ref() != Some("rule"));
        }
        for handle in &mut cell.children {
            if handle.key_ref() == Some("resize") {
                if horizontal_only {
                    handle.children.retain(|el| el.key_ref() != Some("line"));
                }
                *handle = std::mem::replace(handle, rune::el()).w(24.).pin(
                    None,
                    Some(2.),
                    Some(-12.),
                    Some(2.),
                );
            }
        }
    }
}

pub fn number(value: impl ToString) -> Cell {
    Cell::text(value.to_string()).mono()
}
pub fn status(p: Paint, label: &str, tone: Tone) -> Cell {
    Cell::el(crate::Badge::new(label).tone(tone).build(p)).label(label)
}
pub fn trend(p: Paint, label: &str, values: &[f32], range: (f32, f32), width: f32) -> Cell {
    trend_tone(p, label, values, range, width, Tone::Accent)
}
pub fn trend_tone(
    p: Paint,
    label: &str,
    values: &[f32],
    range: (f32, f32),
    width: f32,
    tone: Tone,
) -> Cell {
    Cell::el(crate::sparkline(
        p,
        values,
        values.len(),
        range,
        (width.max(12.), 16.),
        p.tone(tone),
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
    fn editorial_rules_and_terminal_cursor() {
        for theme in [
            crate::DirectionTheme::RawText,
            crate::DirectionTheme::TufteDataInk,
        ] {
            let p = Paint::themed(theme, false, Density::Compact, 1.25);
            let mut state = DataTable::<TableState>::state("grid");
            state.select("current");
            state.clear_selection();
            let mut rt = Runtime::new(
                (state, p),
                |s, _| {
                    let p = s.1;
                    DataTable::new(
                        |s: &(TableState, Paint)| &s.0,
                        |s| &mut s.0,
                        |_| 1,
                        |_, _| "current".into(),
                    )
                    .column(p, "a", "A", 140., false)
                    .column(p, "b", "B", 140., true)
                    .build(p, s, |_, _, _| number(7), |_, _, _, _| {})
                    .h(180.)
                },
                (360., 180.),
                Env::new(false, 1.25),
            );
            rt.frame(0.);
            rt.frame(0.1);
            let els = rt.elements();
            if theme == crate::DirectionTheme::RawText {
                assert!(
                    els.iter()
                        .any(|e| e.key.as_deref() == Some("current") && e.fill == p.text())
                );
                assert!(els.iter().any(
                    |e| e.text.as_deref() == Some("7") && e.text_color == Some(p.spec.bg_panel)
                ));
            } else {
                assert!(els.iter().any(|e| e.key.as_deref() == Some("rule")));
                assert!(!els.iter().any(|e| e.key.as_deref() == Some("line")));
            }
        }
    }
    #[test]
    fn light_atmospheric_headers_use_opaque_stock() {
        use crate::DirectionTheme::*;
        for theme in [LiveDither, Lens, Painterly, FrutigerAero] {
            let p = Paint::themed(theme, false, Density::Standard, 1.);
            let mut header = rune::row().key("header").fill(rune::Color::WHITE);
            style_header(&mut header, p);
            assert_ne!(header.vis.fill, rune::Color::WHITE);
            assert_eq!(header.vis.fill.a, 1.);
            assert!(crate::color::wcag(p.label_ink(), header.vis.fill) >= 4.5);
        }
    }
    #[test]
    fn cached_headers_and_empty_slots() {
        WIDTHS.with_borrow_mut(|c| c.clear());
        let p = Paint::new(false, Density::Roomy, 1.);
        for _ in 0..100 {
            assert!(header_width(p, "Latency") > 0.);
        }
        assert_eq!(WIDTHS.with_borrow(|c| c.len()), 1);
        let state = Host {
            table: DataTable::<Host>::state("grid"),
            ids: vec![],
            painted: Default::default(),
        };
        let build = || {
            DataTable::from_lens(
                crate::lens!(Host=>table),
                |s| s.ids.len(),
                |s, i| s.ids[i].as_str().into(),
            )
            .column_with(
                p,
                "action",
                "",
                28.,
                ColumnOptions {
                    sortable: false,
                    resizable: false,
                    numeric: false,
                },
            )
            .empty(col().key("empty"))
        };
        let render = |table: DataTable<Host>| {
            table.build(p, &state, |_, _, _| panic!("empty"), |_, _, _, _| {})
        };
        assert_eq!(render(build()).key_ref(), Some("empty"));
        assert_eq!(
            render(build().loading(col().key("loading"))).key_ref(),
            Some("loading")
        );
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
        let elements = rt.elements();
        let handles: Vec<_> = elements
            .iter()
            .filter(|e| e.key.as_deref() == Some("resize"))
            .collect();
        assert!(!handles.is_empty());
        assert!(handles.iter().all(|e| e.rect[2] >= 24. && e.rect[3] >= 24.));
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
