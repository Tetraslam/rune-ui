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
    let mut bar = row()
        .w_full()
        .h(56.)
        .center_y()
        .px(18.)
        .gap(6.)
        .fill(p.spec.bg_panel)
        .child(
            action("undo", "Undo")
                .disabled(!s.history.can_undo())
                .build(p),
        )
        .child(
            action("redo", "Redo")
                .disabled(!s.history.can_redo())
                .build(p),
        )
        .child(
            row()
                .h(34.)
                .px(12.)
                .center_y()
                .gap(12.)
                .grow(1.)
                .min_w(0.)
                .fill(p.spec.bg_card)
                .border(
                    if s.editing { 2. } else { p.hair },
                    if s.editing {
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
                .child(text("fx").font(p.serif_italic(17., 22.)).color(p.muted()))
                .child(field),
        );
    for (id, label, hint) in [
        ("currency", "$", "Currency"),
        ("percent", "%", "Percent"),
        ("integer", "0", "Integer"),
        ("decimal", ".0", "Decimal"),
    ] {
        bar = bar.child(action(id, label).label(hint).build(p))
    }
    bar.child(action("reset", "Reset…").build(p)).child(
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
fn cell(s: &Ledger, p: Paint, i: usize) -> El {
    let sheet = s.sheet();
    let v = &sheet.values[i];
    let r = i / COLS;
    let active = s.active == i;
    let selected = rect(s.anchor, s.active).any(|x| x == i);
    let computed = sheet.raw[i].starts_with('=');
    let numeric = !matches!(v, Value::Text(_));
    let bg = if matches!(r, 0 | 9 | 10) {
        p.spec.bg_panel
    } else {
        p.spec.bg_card
    };
    let bg = if selected {
        mix_srgb(bg, p.accent(), if active { 0.13 } else { 0.08 })
    } else {
        bg
    };
    let ink = if matches!(v, Value::Error(_)) {
        p.danger()
    } else if r == 11 && !numeric {
        p.muted()
    } else {
        p.text()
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
    if active {
        box_el = box_el.border(2., p.accent())
    }
    if active && s.editing && !s.in_bar {
        return box_el.child(editor(s, p));
    }
    if numeric {
        box_el = box_el.justify_end()
    }
    if computed {
        box_el = box_el.child(el().absolute(4., 4.).size(3., 3.).fill(p.accent()).inert())
    }
    box_el.child(text(val).font(p.tabular(font)).color(ink).truncate())
}
pub fn table(s: &Ledger, p: Paint) -> El {
    let mut headers = row()
        .w_full()
        .h(32.)
        .child(heading(p, String::new(), false).w(42.));
    for i in 0..COLS {
        headers = headers.child(
            heading(
                p,
                ((b'A' + i as u8) as char).to_string(),
                s.active % COLS == i,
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
            .min_h(24.)
            .grow(1.)
            .child(heading(p, (r + 1).to_string(), s.active / COLS == r).w(42.));
        for c in 0..COLS {
            line = line.child(cell(s, p, r * COLS + c))
        }
        table = table.child(line)
    }
    table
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
    let f = sheet.formats[s.active];
    if count > 0 {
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
    }
    bar.child(text("Count").font(p.meta()).color(p.muted()))
        .child(text(count.to_string()).font(p.strong()).color(p.text()))
}
