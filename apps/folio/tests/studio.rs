#![forbid(unsafe_code)]
use rune::{Env, Key, KeyEvent, Runtime};
use rune_ui_folio::{Folio, app, spec};

fn mount(scene: &str) -> Runtime<Folio> {
    let mut rt = app().headless_runtime((1280., 800.), Env::new(false, 2.));
    let (_, set) = spec()
        .scenes
        .iter()
        .find(|(k, _)| *k == scene)
        .unwrap_or_else(|| panic!("missing scene or target"));
    set(&mut rt.state);
    rt.frame(0.);
    rt.settle_all();
    rt.frame(0.02);
    rt
}
fn bounds(rt: &Runtime<Folio>, key: &str) -> Option<[f32; 4]> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .map(|e| e.rect)
}
fn over(rt: &mut Runtime<Folio>, key: &str) {
    let [x, y, w, h] = bounds(rt, key).unwrap_or_else(|| panic!("missing {key}"));
    rt.pointer_move(x + w / 4., y + h / 2.);
    rt.frame(0.02);
}
fn key(rt: &mut Runtime<Folio>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Default::default(),
    });
    rt.frame(0.02);
}
#[test]
fn citations_open_on_pointer_and_peel_in_order() {
    let mut rt = mount("essay");
    over(&mut rt, "shannon-trigger");
    rt.settle_all();
    rt.frame(0.02);
    over(&mut rt, "entropy-trigger");
    assert!(bounds(&rt, "entropy-card").is_some());
    key(&mut rt, Key::Escape);
    assert!(bounds(&rt, "entropy-card").is_none());
    assert!(bounds(&rt, "shannon-card").is_some());
    key(&mut rt, Key::Escape);
    assert!(bounds(&rt, "shannon-card").is_none());
}
#[test]
fn held_hover_goes_idle_without_changing_the_target() {
    let mut rt = mount("intake");
    let before = bounds(&rt, "zone").unwrap_or_else(|| panic!("missing scene or target"));
    over(&mut rt, "zone");
    for _ in 0..120 {
        rt.frame(1. / 60.);
    }
    assert_eq!(bounds(&rt, "zone"), Some(before));
    assert!(!rt.animating());
    assert_eq!(rt.next_wake(), None);
}
#[test]
fn review_before_submit() {
    let mut rt = mount("intake");
    assert!(bounds(&rt, "zone-submit").is_none());
    rt.click("examples");
    rt.frame(0.02);
    assert!(bounds(&rt, "remove-2").is_some());
    rt.click("remove-1");
    rt.frame(0.02);
    assert!(bounds(&rt, "remove-2").is_none());
    rt.click("zone-submit");
    rt.frame(0.02);
    assert!(bounds(&rt, "zone-submit").is_none());
    assert!(bounds(&rt, "examples").is_none());
}
#[test]
fn scenes_have_a_nonempty_tree_and_workspace() {
    for (scene, _) in spec().scenes {
        let rt = mount(scene);
        assert!(bounds(&rt, "viewport").is_some_and(|r| r[3] > 300.));
        assert!(
            bounds(
                &rt,
                if scene.starts_with("intake") {
                    "zone"
                } else {
                    "context-loss"
                }
            )
            .is_some()
        );
    }
}

#[test]
fn one_long_drag_is_one_history_step() {
    let mut rt = mount("intake");
    let value = |rt: &Runtime<Folio>| {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("scrub-2"))
            .and_then(|e| e.label)
    };
    let start = value(&rt);
    let [x, y, _, _] = bounds(&rt, "scrub-2").unwrap_or_else(|| panic!("missing ink control"));
    rt.pointer_down(x + 10., y + 10.);
    for i in 1..=60 {
        rt.pointer_move(x + 10. + i as f32, y + 10.);
        rt.frame(1. / 60.);
    }
    rt.pointer_up(x + 70., y + 10.);
    rt.frame(0.02);
    let end = value(&rt);
    assert_ne!(start, end);
    rt.click("undo");
    rt.frame(0.02);
    assert_eq!(value(&rt), start);
    rt.click("redo");
    rt.frame(0.02);
    assert_eq!(value(&rt), end);
}

#[test]
fn vault_arrows_reach_the_journal() {
    let mut rt = mount("essay");
    rt.update(|_, tx| tx.focus("vault", true));
    rt.frame(0.02);
    for k in [
        Key::Left,
        Key::Left,
        Key::Right,
        Key::Right,
        Key::Down,
        Key::Down,
    ] {
        key(&mut rt, k);
    }
    assert!(bounds(&rt, "read-notes").is_some());
}

#[test]
fn diagonal_transit_gets_grace_then_expires() {
    let mut rt = mount("essay");
    let [x, y, w, h] = bounds(&rt, "shannon-trigger").unwrap_or_else(|| panic!("missing trigger"));
    for t in [0.3, 0.55, 0.94] {
        rt.pointer_move(x + w * 0.4 + t * 4., y + h * t);
        rt.frame(0.016);
    }
    rt.pointer_move(x + w * 0.4 + 5., y + h + 2.);
    for _ in 0..18 {
        rt.frame(1. / 60.);
    }
    assert!(bounds(&rt, "shannon-card").is_some());
    for _ in 0..30 {
        rt.frame(1. / 60.);
    }
    assert!(bounds(&rt, "shannon-card").is_none());
}

#[test]
fn compact_navigation_swaps_tree_for_file_tabs() {
    let mut rt = app().headless_runtime((620., 540.), Env::new(false, 1.));
    rt.frame(0.);
    assert!(bounds(&rt, "vault").is_none());
    rt.click("notes");
    rt.frame(0.02);
    assert!(bounds(&rt, "read-notes").is_some());
    rt.click("switch");
    rt.frame(0.02);
    assert!(bounds(&rt, "scrub-3").is_some());
}
