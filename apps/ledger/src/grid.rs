use super::*;
use rune::{Phase, text_input};
use rune_ui::{
    behaviors::{GridFocus2D, Nav},
    color::mix_srgb,
};
fn tab(s: &mut Ledger, back: bool, tx: &mut Tx) {
    let i = (s.active + if back { SIZE - 1 } else { 1 }) % SIZE;
    s.choose(i, false);
    tx.focus(address(i), false)
}
pub fn editor_key(s: &mut Ledger, e: &KeyEvent, tx: &mut Tx) -> bool {
    match e.key {
        Key::Enter => s.run("save", tx),
        Key::Escape => {
            s.editing = false;
            tx.focus(address(s.active), false)
        }
        Key::Tab => {
            s.run("save", tx);
            tab(s, e.mods.shift, tx)
        }
        _ => return false,
    }
    true
}
pub fn navigate(s: &mut Ledger, e: &KeyEvent, tx: &mut Tx) -> bool {
    let nav = match &e.key {
        Key::Left => Nav::Left,
        Key::Right => Nav::Right,
        Key::Up => Nav::Up,
        Key::Down => Nav::Down,
        Key::Home => Nav::Home,
        Key::End => Nav::End,
        Key::Tab => {
            tab(s, e.mods.shift, tx);
            return true;
        }
        Key::Enter | Key::Function(2) => {
            s.begin(tx);
            return true;
        }
        Key::Delete | Key::Backspace => {
            s.run("clear", tx);
            return true;
        }
        Key::Text(t) if t == " " => {
            s.run("report", tx);
            return true;
        }
        _ => return false,
    };
    let mut grid = GridFocus2D::default();
    grid.0.current = Some(s.active);
    if let Some(i) = grid.navigate(nav, SIZE, COLS, |_| true) {
        s.choose(i, e.mods.shift);
        tx.focus(address(i), false)
    }
    true
}
fn editor(s: &Ledger, p: Paint) -> El {
    text_input(&s.draft, p.mono())
        .key("editor")
        .label("Cell formula")
        .single_line()
        .caret(p.accent(), p.accent().alpha(0.22))
        .caret_blink(false)
        .on_mount(|_: &mut Ledger, tx| tx.focus("editor", true))
        .h(26.)
        .grow(1.)
        .min_w(0.)
        .color(p.text())
        .on_edit(|s: &mut Ledger| &mut s.draft)
        .on_input_key(editor_key)
}
pub fn bar(s: &Ledger, p: Paint) -> El {
    let raw = if s.editing {
        &s.draft.text
    } else {
        &s.sheet().raw[s.active]
    };
    let field = if s.editing && s.in_bar {
        editor(s, p)
    } else {
        row()
            .key("formula")
            .label(format!("Edit formula {raw} F2"))
            .h(32.)
            .grow(1.)
            .min_w(0.)
            .center_y()
            .on_press(|s: &mut Ledger, tx: &mut Tx| {
                if !s.editing {
                    s.start()
                }
                s.in_bar = true;
                tx.focus("editor", true)
            })
            .child(text(raw).font(p.mono()).color(p.text()).truncate())
            .child(space())
            .child(text("F2").font(p.meta()).color(p.muted()))
    };
    let focused = s.editing && s.in_bar;
    let divider = || el().w(p.hair).h(18.).fill(p.spec.border_strong);
    let fx = match p.theme {
        DirectionTheme::TufteDataInk | DirectionTheme::WarmPaper => p.serif_italic(17., 22.),
        _ => p.mono(),
    };
    let mut bar = row()
        .w_full()
        .h(56.)
        .center_y()
        .px(18.)
        .gap(6.)
        .fill(p.spec.bg_panel)
        .child(
            action("undo", "Undo")
                .build(p)
                .disabled(!s.history.can_undo())
                .layer_opacity(if s.history.can_undo() { 1. } else { 0.58 }),
        )
        .child(
            action("redo", "Redo")
                .build(p)
                .disabled(!s.history.can_redo())
                .layer_opacity(if s.history.can_redo() { 1. } else { 0.58 }),
        )
        .child(divider())
        .child({
            let well = row()
                .h(34.)
                .px(12.)
                .center_y()
                .gap(12.)
                .grow(1.)
                .min_w(0.)
                .fill(p.spec.bg_well.unwrap_or(p.spec.bg_card))
                .border(
                    if focused { 2. } else { p.hair },
                    if focused {
                        p.accent()
                    } else {
                        p.spec.border_strong
                    },
                )
                .child(
                    text(address(s.active))
                        .font(p.strong())
                        .color(p.text())
                        .w(32.),
                )
                .child(el().w(p.hair).h(18.).fill(p.spec.border_strong))
                .child(text("fx").font(fx).color(p.muted()))
                .child(field);
            if p.spec.bg_well.is_some() && !focused {
                surface::bevel(well, p, false)
            } else {
                well
            }
        })
        .child(divider());
    for (id, label, hint, format) in [
        ("currency", "$", "Currency", Format::Currency),
        ("percent", "%", "Percent", Format::Percent),
        ("integer", "0", "Integer", Format::Integer),
        ("decimal", ".0", "Decimal", Format::Decimal),
    ] {
        bar = bar.child(
            action(id, label)
                .label(hint)
                .help(hint)
                .active(s.sheet().formats[s.active] == format)
                .build(p),
        )
    }
    bar.child(divider())
        .child(
            action("reset", "Reset…")
                .build(p)
                .hover_fill(p.danger().alpha(0.12)),
        )
        .child(divider())
        .child(
            action(
                "panel",
                if s.pane.open {
                    "Hide model"
                } else {
                    "Show model"
                },
            )
            .build(p),
        )
}
fn heading(p: Paint, name: String, on: bool) -> El {
    row()
        .h_full()
        .center()
        .fill(if on {
            mix_srgb(p.spec.bg_panel, p.accent(), 0.17)
        } else {
            p.spec.bg_panel
        })
        .border_sides([0., p.hair, p.hair, 0.], p.spec.border)
        .child(
            text(name)
                .font(p.tabular(p.meta()))
                .color(if on { p.text() } else { p.muted() }),
        )
}
fn spans(a: usize, b: usize, i: usize) -> bool {
    (a.min(b)..=a.max(b)).contains(&i)
}
fn cell(s: &Ledger, p: Paint, i: usize, refs: &[bool; SIZE]) -> El {
    let sheet = s.sheet();
    let v = &sheet.values[i];
    let r = i / COLS;
    let active = s.active == i;
    let c = i % COLS;
    let selected =
        spans(s.anchor % COLS, s.active % COLS, c) && spans(s.anchor / COLS, s.active / COLS, r);
    let reference = p.warning();
    let computed = sheet.raw[i].starts_with('=');
    let numeric = !matches!(v, Value::Text(_));
    let bg = if matches!(r, 0 | 9 | 10) {
        p.spec.bg_panel
    } else {
        p.spec.bg_well.unwrap_or(p.spec.bg_card)
    };
    let bg = if selected {
        mix_srgb(bg, p.accent(), if active { 0.16 } else { 0.10 })
    } else if refs[i] {
        mix_srgb(bg, reference, 0.12)
    } else {
        bg
    };
    let ink = if matches!(v, Value::Error(_)) {
        p.danger()
    } else if r == 11 {
        if numeric { p.accent() } else { p.muted() }
    } else {
        p.text()
    };
    let ink = if color::wcag(ink, bg) < 5. {
        mix_srgb(ink, p.text(), 0.45)
    } else {
        ink
    };
    let font = if matches!(r, 0 | 9 | 10) || i % COLS == 5 || r == 11 && numeric {
        p.strong()
    } else {
        p.row_title()
    };
    let val = if active && s.editing {
        s.draft.text.clone()
    } else {
        sheet.display(i)
    };
    let mut box_el = row()
        .key(address(i))
        .role("gridcell")
        .label(format!("{} {val}", address(i)))
        .focusable(active)
        .w(0.)
        .grow(1.)
        .min_w(0.)
        .h_full()
        .center_y()
        .px(11.)
        .fill(bg)
        .border_sides([0., p.hair, p.hair, 0.], p.spec.border)
        .on_drag(move |s: &mut Ledger, d, tx| {
            if d.phase == Phase::Down {
                if s.editing && i == s.active && !s.in_bar {
                    return;
                }
                s.choose(i, d.press_mods.shift);
                tx.focus(address(i), false);
                if d.clicks == 2 {
                    s.begin(tx)
                }
                return;
            }
            if s.editing || d.cancelled {
                return;
            }
            let axis = |at: usize, x: f32, w: f32, n: usize| {
                (at as isize + (x / w.max(1.)).floor() as isize).clamp(0, n as isize - 1) as usize
            };
            let next = axis(i / COLS, d.y, d.h, ROWS) * COLS + axis(i % COLS, d.x, d.w, COLS);
            if next != s.active {
                s.choose(next, true);
                tx.focus(address(next), false)
            }
        })
        .on_secondary_press(move |s: &mut Ledger, point, _| {
            s.choose(i, false);
            s.menu.open(point)
        })
        .on_key_preview(|s: &mut Ledger, e, tx| {
            !s.editing
                && s.overlay == Overlay::None
                && !s.menu.is_open()
                && !s.ws.palette.is_open()
                && navigate(s, e, tx)
        });
    if r == 9 {
        box_el = box_el
            .child(
                el().pin(Some(0.), Some(0.), Some(0.), Some(0.))
                    .border_sides([1., 0., 1., 0.], p.spec.border_strong)
                    .inert(),
            )
            .child(
                el().pin(Some(0.), None, Some(0.), Some(3.))
                    .h(p.hair)
                    .fill(p.spec.border_strong)
                    .inert(),
            );
    }
    // Draw on top of the grid, keeping cell geometry invariant as the selection moves.
    if selected || refs[i] {
        let edges = if s.editing && active {
            [!s.in_bar; 4]
        } else if selected {
            [
                r == s.anchor.min(s.active) / COLS,
                c == (s.anchor % COLS).max(s.active % COLS),
                r == s.anchor.max(s.active) / COLS,
                c == (s.anchor % COLS).min(s.active % COLS),
            ]
        } else {
            [
                r == 0 || !refs[i - COLS],
                c + 1 == COLS || !refs[i + 1],
                r + 1 == ROWS || !refs[i + COLS],
                c == 0 || !refs[i - 1],
            ]
        };
        let (stroke, width) = if selected {
            (p.accent(), 2.)
        } else {
            (reference, 1.5)
        };
        box_el = box_el.child(
            el().pin(Some(0.), Some(0.), Some(0.), Some(0.))
                .border_sides(edges.map(|edge| if edge { width } else { 0. }), stroke)
                .inert(),
        );
        if selected && !s.editing && edges[1] && edges[2] {
            box_el = box_el.child(
                el().key("fill-handle")
                    .pin(None, None, Some(0.), Some(0.))
                    .size(7., 7.)
                    .border(1., p.spec.bg_card)
                    .fill(stroke)
                    .inert(),
            );
        }
    }
    if active && s.editing && !s.in_bar {
        return box_el.child(editor(s, p));
    }
    if numeric {
        box_el = box_el.justify_end()
    }
    if computed {
        box_el = box_el.child(
            el().pin(Some(5.), Some(10.), None, Some(10.))
                .w(2.)
                .fill(p.accent().alpha(0.65))
                .inert(),
        )
    }
    box_el.child(text(val).font(p.tabular(font)).color(ink).truncate())
}
pub fn table(s: &Ledger, p: Paint) -> El {
    let refs = if s.editing {
        precedents(&s.draft.text)
    } else {
        [false; SIZE]
    };
    let mut headers = row()
        .w_full()
        .h(32.)
        .child(heading(p, String::new(), false).w(42.));
    for i in 0..COLS {
        headers = headers.child(
            heading(
                p,
                ((b'A' + i as u8) as char).to_string(),
                spans(s.anchor % COLS, s.active % COLS, i),
            )
            .w(0.)
            .grow(1.),
        )
    }
    let mut table = col()
        .w_full()
        .h_full()
        .role("grid")
        .label(TABS[s.tab].1)
        .child(headers);
    for r in 0..ROWS {
        let mut line = row()
            .role("row")
            .w_full()
            .h(0.)
            .min_h(34.)
            .max_h(38.)
            .grow(1.)
            .child(
                heading(
                    p,
                    (r + 1).to_string(),
                    spans(s.anchor / COLS, s.active / COLS, r),
                )
                .w(42.),
            );
        for c in 0..COLS {
            line = line.child(cell(s, p, r * COLS + c, &refs))
        }
        table = table.child(line)
    }
    surface::well(table, p)
}
pub fn status(s: &Ledger, p: Paint) -> El {
    let sheet = s.sheet();
    let name = if s.active == s.anchor {
        address(s.active)
    } else {
        format!("{}:{}", address(s.anchor), address(s.active))
    };
    let state = if s.editing {
        "Editing   ·   Enter to save   /   Esc to cancel"
    } else if let Value::Error(e) = sheet.values[s.active] {
        e
    } else if sheet.raw[s.active].starts_with('=') {
        "Formula"
    } else {
        "Input"
    };
    let mut bar = row()
        .w_full()
        .h(44.)
        .px(20.)
        .gap(10.)
        .center_y()
        .child(text(name).font(p.strong()).color(p.text()))
        .child(text(state).font(p.meta()).color(p.muted()))
        .child(space());
    let ns = rect(s.anchor, s.active)
        .filter_map(|i| sheet.values[i].number())
        .collect::<Vec<_>>();
    let sum = ns.iter().sum::<f64>();
    let count = ns.len();
    let mut formats = rect(s.anchor, s.active)
        .filter(|&i| sheet.values[i].number().is_some())
        .map(|i| sheet.formats[i]);
    let first = formats.next().unwrap_or(sheet.formats[s.active]);
    let f = if formats.all(|f| f == first) {
        first
    } else {
        Format::Decimal
    };
    if count <= 1 {
        let n = precedents(if s.editing {
            &s.draft.text
        } else {
            &sheet.raw[s.active]
        })
        .into_iter()
        .filter(|x| *x)
        .count();
        let mut summary = if count == 1 {
            format!("{f:?}   ·   {}", f.show(sum))
        } else if sheet.raw[s.active].is_empty() {
            "Empty cell".into()
        } else {
            sheet.display(s.active)
        };
        if n > 0 {
            summary.push_str(&format!(
                "   ·   {n} precedent{}",
                if n == 1 { "" } else { "s" }
            ));
        }
        return bar.child(
            text(summary)
                .font(p.tabular(p.meta()))
                .color(p.muted())
                .truncate(),
        );
    }
    for (label, v) in [
        ("Sum", sum),
        ("Avg", sum / count as f64),
        ("Min", ns.iter().copied().fold(f64::INFINITY, f64::min)),
        ("Max", ns.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
    ] {
        bar = bar
            .child(text(label).font(p.meta()).color(p.muted()))
            .child(
                text(f.show(v))
                    .font(p.tabular(p.row_title()))
                    .color(p.text()),
            )
            .child(el().w(6.))
    }
    bar.child(text("Count").font(p.meta()).color(p.muted()))
        .child(text(count.to_string()).font(p.strong()).color(p.text()))
}
