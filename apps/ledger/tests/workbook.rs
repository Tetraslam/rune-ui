#![forbid(unsafe_code)]
use ledger::{Ledger, app, formula::*, spec};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
type Desk = Runtime<Ledger>;
#[test]
fn dependencies() {
    let mut cells = vec![String::new(); SIZE];
    for (i, raw) in [
        "3",
        "=A1*2",
        "=SUM(A1:B1)",
        "=AVG(A1:B1)",
        "=MIN(A1:B1)",
        "=MAX(A1:B1)",
        "=COUNT(A1:F1)",
        "=(B1-1)/2+1",
        "=D2",
        "=C2",
        "=1/0",
        "=Z3",
    ]
    .iter()
    .enumerate()
    {
        cells[i] = raw.to_string();
    }
    let v = evaluate(&cells);
    assert_eq!(
        v[..12]
            .iter()
            .map(|x| x.display(Format::Decimal))
            .collect::<Vec<_>>(),
        [
            "3.0", "6.0", "9.0", "4.5", "3.0", "6.0", "6.0", "3.5", "#CYCLE!", "#CYCLE!",
            "#DIV/0!", "#REF!"
        ]
    );
}
fn settle(r: &mut Desk) {
    r.frame(0.);
    r.settle_all();
    r.frame(0.02);
}
fn mount(scene: &str) -> Desk {
    let mut r = app().headless_runtime((1280., 800.), Env::new(false, 2.));
    spec()
        .scenes
        .iter()
        .find(|(id, _)| *id == scene)
        .unwrap_or_else(|| panic!("missing {scene}"))
        .1(&mut r.state);
    settle(&mut r);
    r
}
fn click(r: &mut Desk, id: &str) {
    assert!(r.presented(id).is_some(), "{id}");
    r.click(id);
    settle(r);
}
fn key(r: &mut Desk, key: Key, shift: bool) {
    r.key(KeyEvent {
        key,
        mods: Mods {
            shift,
            ..Default::default()
        },
    });
    settle(r);
}
fn center(r: &Desk, id: &str) -> (f32, f32) {
    let [x, y, w, h] = r.presented(id).unwrap_or_else(|| panic!("missing {id}")).0;
    (x + w / 2., y + h / 2.)
}
fn has(r: &Desk, t: &str) -> bool {
    r.elements()
        .iter()
        .any(|e| !e.exiting && e.text.as_deref() == Some(t))
}
fn edit(r: &mut Desk, id: &str, t: &str) {
    click(r, id);
    key(r, Key::Function(2), false);
    assert_eq!(r.presented_focus_key(), Some("editor"));
    key(r, Key::Text(t.into()), false);
    key(r, Key::Enter, false)
}
#[test]
fn edit_recalc_undo_redo() {
    let mut r = mount("sheet");
    let old = r.state.sheet().clone();
    let segment = |r: &Desk| {
        r.presented("segment-0")
            .unwrap_or_else(|| panic!("missing category"))
            .0[2]
    };
    let initial = segment(&r);
    edit(&mut r, "B12", "40");
    assert_eq!(r.state.sheet().raw[67], "40");
    let new = r.state.sheet().clone();
    for i in [9, 10, 11, 57, 58, 59] {
        assert_ne!(old.values[i], new.values[i])
    }
    assert!(has(&r, &new.display(59)));
    assert_ne!(initial, segment(&r));
    assert!(has(&r, &format!("Aug   {}", new.display(53))));
    click(&mut r, "undo");
    assert!(r.state.sheet() == &old);
    assert_eq!(initial, segment(&r));
    click(&mut r, "redo");
    assert!(r.state.sheet() == &new);
}
#[test]
fn escape_draft() {
    let mut r = mount("sheet");
    key(&mut r, Key::Enter, false);
    key(&mut r, Key::Text("=F4".into()), false);
    key(&mut r, Key::Escape, false);
    assert_eq!(r.state.sheet().raw[23], "=SUM(D4:E4)");
    assert!(r.presented("editor").is_none());
    assert_eq!(r.presented_focus_key(), Some("F4"));
}
#[test]
fn selection() {
    let mut r = mount("sheet");
    click(&mut r, "B2");
    key(&mut r, Key::Down, true);
    assert!(has(&r, "B2:B3"));
    for t in ["40", "20", "2", "Sum", "Avg", "Count"] {
        assert!(has(&r, t), "{t}")
    }
    key(&mut r, Key::Tab, false);
    assert_eq!(r.state.active, 14);
    key(&mut r, Key::Tab, true);
    assert_eq!(r.state.active, 13);
    let (x, y) = center(&r, "D2");
    let (u, v) = center(&r, "F9");
    r.pointer_down(x, y);
    r.pointer_move(u, v);
    r.pointer_up(u, v);
    settle(&mut r);
    assert!(has(&r, "D2:F9"));
    assert!(has(&r, "24"));
}
#[test]
fn sheets() {
    let mut r = mount("sheet");
    click(&mut r, "tab-training");
    assert_eq!(r.state.tab, 1);
    edit(&mut r, "B12", "512");
    click(&mut r, "tab-econ");
    assert!(has(&r, "Monthly revenue"));
    click(&mut r, "tab-training");
    assert_eq!(r.state.sheet().raw[67], "512");
    click(&mut r, "tab-fleet");
    assert_eq!(r.state.sheet().raw[67], "24.50");
}
#[test]
fn preview() {
    let mut r = mount("sheet");
    click(&mut r, "D6");
    key(&mut r, Key::Text(" ".into()), false);
    assert!(r.presented("summary-panel").is_some());
    key(&mut r, Key::Escape, false);
    assert_eq!(r.presented_focus_key(), Some("D6"));
}
#[test]
fn guard() {
    let mut r = mount("sheet");
    edit(&mut r, "B12", "36");
    assert_eq!(r.state.sheet().raw[67], "36");
    click(&mut r, "reset");
    let (x, y) = center(&r, "confirm");
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.549);
    r.pointer_up(x, y);
    r.frame(0.);
    r.frame(0.2);
    assert_eq!(r.state.sheet().raw[67], "36");
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.551);
    r.frame(0.038);
    assert_eq!(r.state.sheet().raw[67], "36");
    r.frame(0.003);
    r.pointer_up(x, y);
    settle(&mut r);
    assert_eq!(r.state.sheet().raw[67], "24.50");
    click(&mut r, "undo");
    assert_eq!(r.state.sheet().raw[67], "36");
}
#[test]
fn scenes() {
    for (name, _) in spec().scenes {
        let r = mount(name);
        let issues = r.a11y_audit_with(&rune::A11yAuditOptions::all());
        assert!(issues.is_empty(), "{name}: {issues:?}");
        assert!(r.next_wake().is_none(), "{name}");
    }
}
#[test]
fn vanguard() {
    for (scene, _) in spec().scenes {
        let mut r = mount(scene);
        assert_eq!(rune_ui::DirectionTheme::VANGUARD.len(), 24);
        for &theme in rune_ui::DirectionTheme::VANGUARD {
            for dark in [false, true] {
                r.update(|s, _| {
                    s.ws.set_theme(theme);
                    s.ws.dark = Some(dark)
                });
                settle(&mut r);
                assert!(
                    has(&r, "738.7") && has(&r, "450.0"),
                    "incorrect end labels: {theme:?} {dark}"
                );
                let issues = r.a11y_audit_with(&rune::A11yAuditOptions::all());
                assert!(issues.is_empty(), "{scene} {theme:?} {dark}: {issues:?}");
                assert!(r.next_wake().is_none());
                let [_, y, _, h] = r
                    .presented("Variance")
                    .unwrap_or_else(|| panic!("missing variance"))
                    .0;
                assert!(y + h <= 756., "{theme:?} {scene} KPI bottom {}", y + h);
                for i in 0..SIZE {
                    let [x, y, w, h] = r
                        .presented(&address(i))
                        .unwrap_or_else(|| panic!("missing {i}"))
                        .0;
                    assert!(
                        x >= 0.
                            && y >= 0.
                            && x + w <= 1280.
                            && y + h <= 800.
                            && w >= 24.
                            && h >= 24.,
                        "{theme:?} {i} {x} {y} {w} {h}"
                    )
                }
            }
        }
    }
}
#[test]
fn text_reversed_ranges_and_bad_inputs() {
    let cells = [
        "heading",
        "3",
        "=a1",
        "=sum(C1:A1, MAX(4,2), -1)",
        "=count(C1:A1)",
        "=AVG(A1:A1)",
        "=B1 + 2 * 4 / (1 + 1)",
        "=A13",
        "=1+",
        "=B2",
        "=SUM(E2:F2)",
        "=E2",
    ]
    .map(String::from);
    let v = evaluate(&cells);
    assert_eq!(v[2], Value::Text("heading".into()));
    assert_eq!(v[3].number(), Some(6.));
    assert_eq!(v[4].number(), Some(1.));
    assert_eq!(v[5], Value::Error("#DIV/0!"));
    assert_eq!(v[6].number(), Some(7.));
    assert_eq!(v[7], Value::Error("#REF!"));
    assert_eq!(v[8], Value::Error("#VALUE!"));
    assert_eq!(v[11], Value::Error("#CYCLE!"));
    let mut chain = (1..SIZE)
        .map(|i| format!("={}", address(i)))
        .collect::<Vec<_>>();
    chain.push("1".into());
    assert_eq!(evaluate(&chain)[0], Value::Number(1.));
    chain[SIZE - 1] = "=A1".into();
    assert!(
        evaluate(&chain)
            .iter()
            .all(|v| v == &Value::Error("#CYCLE!"))
    );
}
#[test]
fn precision() {
    assert_eq!(Format::Decimal.show(0.1 + 0.2), "0.3");
    assert_eq!(Format::Percent.show(0.3625), "36.2%");
    assert_eq!(Format::Currency.show(-2543710.), "-$2,543,710");
    assert_eq!(Format::Currency.show(24.5), "$24.50");
    assert_eq!(Format::Integer.show(-0.01), "0");
}
#[test]
fn formula_bar_error_and_recovery() {
    let mut r = mount("sheet");
    click(&mut r, "formula");
    key(&mut r, Key::Text("=F4".into()), false);
    key(&mut r, Key::Enter, false);
    assert_eq!(r.state.sheet().values[23], Value::Error("#CYCLE!"));
    assert!(r.presented("plot-months").is_none());
    key(&mut r, Key::Command('z'), false);
    assert!(r.presented("plot-months").is_some());
    click(&mut r, "panel");
    assert!(r.presented("plot-months").is_none());
    click(&mut r, "panel");
    assert!(r.presented("plot-months").is_some());
}
#[test]
fn menu_format_and_clear() {
    let mut r = mount("sheet");
    let (x, y) = center(&r, "B2");
    r.secondary_down(x, y);
    r.secondary_up(x, y);
    settle(&mut r);
    assert!(r.presented("actions-menu").is_some());
    assert_eq!(r.state.active, 7);
    assert!(has(&r, "Reset Row"));
    key(&mut r, Key::Escape, false);
    click(&mut r, "currency");
    assert_eq!(r.state.sheet().display(7), "$18");
    key(&mut r, Key::Delete, false);
    assert_eq!(r.state.sheet().raw[7], "");
    click(&mut r, "undo");
    assert_eq!(r.state.sheet().display(7), "$18");
}
#[test]
fn reset_lock_escape() {
    let mut r = mount("sheet");
    edit(&mut r, "B12", "42");
    click(&mut r, "reset");
    let (x, y) = center(&r, "confirm");
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.551);
    key(&mut r, Key::Escape, false);
    r.pointer_up(x, y);
    r.frame(1.);
    settle(&mut r);
    assert_eq!(r.state.sheet().raw[67], "42");
    assert!(r.next_wake().is_none());
}
#[test]
fn minimum_size_and_command_navigation() {
    let mut r = app().headless_runtime((1160., 740.), Env::new(false, 1.25));
    settle(&mut r);
    for &theme in rune_ui::DirectionTheme::VANGUARD {
        r.update(|s, _| s.ws.set_theme(theme));
        settle(&mut r);
        for id in ["report", "Variance", "commands", "F12"] {
            let [x, y, w, h] = r.presented(id).unwrap_or_else(|| panic!("missing {id}")).0;
            assert!(
                x >= 0. && x + w <= 1160. && y + h <= 696.,
                "{theme:?} {id} {x} {y} {w} {h}"
            );
        }
    }
    key(&mut r, Key::Command('k'), false);
    assert!(r.state.ws.palette.is_open());
    key(&mut r, Key::Text("Training Run".into()), false);
    key(&mut r, Key::Enter, false);
    assert_eq!(r.state.tab, 1);
}

#[test]
fn scratch_rows_and_selection_summary() {
    let mut r = mount("sheet");
    assert!(has(&r, "Mar   $366,322"));
    assert!(!has(&r, "Avg") && !has(&r, "Count"));
    for row in 1..=ROWS {
        let h = r
            .presented(&format!("A{row}"))
            .unwrap_or_else(|| panic!("missing row {row}"))
            .0[3];
        assert!((34.0..=38.0).contains(&h), "row {row}: {h}");
    }
    edit(&mut r, "A13", "2");
    edit(&mut r, "F16", "=A13*3");
    assert_eq!(r.state.sheet().display(95), "6");
    click(&mut r, "F2");
    assert!(has(&r, &format!("Jan   {}", r.state.sheet().display(11))));
    key(&mut r, Key::Left, true);
    let (x, y) = center(&r, "fill-handle");
    let [left, top, width, height] = r.presented("F2").unwrap_or_else(|| panic!("missing F2")).0;
    assert!((left + width - x).abs() < 6. && (top + height - y).abs() < 6.);
}

#[test]
fn report_can_close_via_footer_or_space() {
    let mut r = mount("sheet");
    click(&mut r, "report");
    click(&mut r, "summary-close");
    assert_eq!(r.presented_focus_key(), Some("F4"));
    key(&mut r, Key::Text(" ".into()), false);
    key(&mut r, Key::Text(" ".into()), false);
    assert!(r.presented("summary-panel").is_none());
    assert_eq!(r.presented_focus_key(), Some("F4"));
}
