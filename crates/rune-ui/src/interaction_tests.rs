//! Exercise dispatch, not just the element builders. No platform window required.
use crate::{
    AttachmentChip, Composer, ComposerState, Density, DirectionTheme, ModalPanel, ModalSheet, ModalWidth, Paint,
    TabBar, TabItem, TextField,
};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};

fn paint() -> Paint {
    Paint::themed(DirectionTheme::RawText, false, Density::Standard, 1.)
}
fn mount<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El) -> Runtime<S> {
    let mut rt = Runtime::new(state, view, (800., 600.), Env::new(false, 1.));
    rt.frame(0.);
    rt.settle_all();
    rt.frame(0.02);
    rt
}
fn key(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        mods: Mods::default(),
    }
}
#[test]
fn alert_backdrop_and_escape() {
    struct State {
        alert: bool,
        closed: usize,
    }
    for alert in [true, false] {
        let mut rt = mount(State { alert, closed: 0 }, |s, _| {
            let panel = if s.alert {
                ModalPanel::alert("panel", "Discard?", ModalWidth::Narrow)
            } else {
                ModalPanel::new("panel", "Info", ModalWidth::Narrow)
            };
            let mut layer = vec![];
            ModalSheet::new("sheet", panel.build(paint()))
                .click_outside(true)
                .on_close(|s: &mut State| s.closed += 1)
                .mount(paint(), &mut layer);
            col().w_full().h_full().children(layer)
        });
        rt.pointer_down(780., 580.);
        rt.pointer_up(780., 580.);
        rt.frame(0.02);
        assert_eq!(rt.state.closed, usize::from(!alert));
        if alert {
            rt.key(key(Key::Escape));
            rt.frame(0.02);
            assert_eq!(rt.state.closed, 1)
        }
    }
}
#[test]
fn written_file_keeps_distinct_targets() {
    let mut rt = mount((0, 0), |_, _| {
        col().child(
            AttachmentChip::new("file", "report.pdf")
                .on_press(|s: &mut (i32, i32)| s.0 += 1)
                .on_remove(|s: &mut (i32, i32)| s.1 += 1)
                .build(paint()),
        )
    });
    rt.click("file");
    rt.frame(0.02);
    assert_eq!(rt.state, (1, 0));
    rt.click("remove");
    rt.frame(0.02);
    assert_eq!(rt.state, (1, 1));
}
#[test]
fn tabs_follow_horizontal_keys() {
    let mut rt = mount(String::from("a"), |s, _| {
        TabBar::new("tabs", ["a", "b", "c"].map(|id| TabItem::new(id, id)).into(), s)
            .on_pick(|s: &mut String, id| *s = id.into())
            .build(paint())
    });
    rt.update(|_, tx| tx.focus("tab-a", true));
    rt.frame(0.02);
    for (k, want) in [(Key::Right, "b"), (Key::End, "c"), (Key::Home, "a"), (Key::Left, "c")] {
        rt.key(key(k));
        rt.frame(0.02);
        assert_eq!(rt.state, want)
    }
}
#[test]
fn compose_shortcut_and_error_slot() {
    struct State {
        body: ComposerState,
        name: rune::TextEdit,
        sends: usize,
    }
    let mut rt = mount(
        State {
            body: ComposerState::new("hello"),
            name: rune::TextEdit::new(""),
            sends: 0,
        },
        |s, _| {
            col()
                .w_full()
                .child(
                    TextField::new("name", &s.name, |s: &mut State| &mut s.name)
                        .label("Name")
                        .build(paint()),
                )
                .child(
                    Composer::new("reply", &s.body, |s: &mut State| &mut s.body)
                        .on_submit(|s, _| s.sends += 1)
                        .build(paint()),
                )
        },
    );
    assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("name-err")));
    rt.click("toggle-format");
    rt.frame(0.02);
    rt.settle_all();
    rt.frame(0.02);
    rt.click("reply-body-format-B");
    rt.frame(0.02);
    assert!(rt.state.body.body.focused);
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods {
            ctrl: true,
            ..Default::default()
        },
    });
    rt.frame(0.02);
    assert_eq!(rt.state.sends, 1);
}

#[test]
fn cancelled_resize_restores_displayed_width() {
    use crate::{SplitPane, SplitState};
    let mut rt = mount(SplitState::new(300., 200., 450.), |s, _| {
        SplitPane::new("split", col(), col(), s, |s: &mut SplitState| s)
            .collapse_when_compact(false)
            .build(paint())
    });
    let ([x, y, w, h], _) = rt.presented("split-divider").unwrap();
    rt.pointer_down(x + w / 2., y + h / 2.);
    rt.pointer_move(x + w / 2. - 40., y + h / 2.);
    rt.frame(0.02);
    assert_eq!(rt.state.width, 340.);
    rt.cancel_pointer();
    rt.frame(0.02);
    assert_eq!(rt.state.width, 300.);
    assert!(!rt.state.is_dragging());
}

#[test]
fn search_field_releases_focus_without_reflow() {
    use crate::{SearchBar, SearchBarState};
    let mut rt = mount(SearchBarState::default(), |s, _| {
        col()
            .child(
                SearchBar::new("find", s, |s: &mut SearchBarState| s)
                    .syntax_hint("from: author")
                    .build(paint()),
            )
            .child(rune::el().key("other").size(50., 50.).focusable(true))
    });
    let before = rt.presented("find").unwrap().0;
    rt.click("find");
    rt.frame(0.02);
    rt.frame(0.02);
    assert!(rt.state.open);
    assert_eq!(rt.presented("find").unwrap().0, before);
    rt.update(|_, tx| tx.focus("other", true));
    rt.frame(0.02);
    rt.frame(0.02);
    assert!(!rt.state.open);
}
