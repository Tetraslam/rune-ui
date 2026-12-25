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
    let rt = mount("intake");
    assert!(bounds(&rt, "zone-submit").is_none());
    assert!(bounds(&rt, "examples").is_none());
    let mut rt = mount("intake-staged");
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
fn each_bench_exposes_only_its_own_parameters() {
    for (scene, expected) in [
        ("intake", vec![0, 1]),
        ("ink", vec![2]),
        ("optical", vec![3]),
    ] {
        let rt = mount(scene);
        for i in 0..4 {
            for prefix in ["scrub", "slider"] {
                assert_eq!(
                    bounds(&rt, &format!("{prefix}-{i}")).is_some(),
                    expected.contains(&i),
                    "{scene} {prefix}-{i}"
                );
            }
        }
    }
}

#[test]
fn staged_submit_arrow_stays_put_under_reduced_motion() {
    for scale in [1.25, 1.5] {
        let mut rt = app().headless_runtime((1280., 800.), Env::new(false, scale));
        rt.set_system_reduced_motion(true);
        let (_, set) = spec()
            .scenes
            .iter()
            .find(|(k, _)| *k == "intake-staged")
            .unwrap_or_else(|| panic!("missing staged scene"));
        set(&mut rt.state);
        rt.frame(0.);
        let arrow = |rt: &Runtime<Folio>| {
            rt.elements()
                .into_iter()
                .find(|e| e.text.as_deref() == Some("→"))
                .unwrap_or_else(|| panic!("missing submit arrow"))
                .rect
        };
        let before = arrow(&rt);
        for tick in 1..=90 {
            if tick == 58 {
                over(&mut rt, "zone-submit");
            }
            rt.frame(1. / 120.);
            assert_eq!(arrow(&rt), before, "{scale}x tick {tick}");
        }
    }
}

#[test]
fn scenes_pass_accessibility_audit() {
    for (scene, _) in spec().scenes {
        let rt = mount(scene);
        let issues = rt.a11y_audit_with(&rune::A11yAuditOptions::all());
        assert!(issues.is_empty(), "{scene}: {issues:?}");
    }
}
#[test]
fn scenes_have_a_nonempty_tree_and_workspace() {
    for (scene, _) in spec().scenes {
        let rt = mount(scene);
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.label.as_deref() == Some("Reading journal") && e.visible[3] > 0.),
            "{scene}: empty vault"
        );
        assert!(bounds(&rt, "viewport").is_some_and(|r| r[3] > 300.));
        assert!(
            bounds(
                &rt,
                match *scene {
                    "ink" => "ink",
                    "optical" => "light",
                    s if s.starts_with("intake") => "zone",
                    _ => "context-loss",
                }
            )
            .is_some()
        );
    }
}

#[test]
fn one_long_drag_is_one_history_step() {
    let mut rt = mount("ink");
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
    rt.click("intake");
    rt.frame(0.02);
    assert!(bounds(&rt, "scrub-0").is_some());
    assert!(bounds(&rt, "scrub-3").is_none());
}

#[test]
fn cancel_numeric_edit_restores_the_scrub_target() {
    let mut rt = mount("ink");
    rt.update(|_, tx| tx.focus("scrub-2", true));
    rt.frame(0.02);
    key(&mut rt, Key::Enter);
    key(&mut rt, Key::Text("10".into()));
    key(&mut rt, Key::Escape);
    rt.frame(0.02);
    assert_eq!(rt.presented_focus_key(), Some("scrub-2"));
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.label.as_deref() == Some("Ink progress: 62%"))
    );
}

#[test]
fn lightbox_keeps_the_bench_and_returns_focus() {
    let mut rt = mount("ink");
    rt.click("expand");
    rt.frame(0.02);
    rt.frame(0.02);
    for (arrow, shader) in [
        (Key::Left, "warp"),
        (Key::Right, "ink"),
        (Key::Right, "light"),
    ] {
        key(&mut rt, arrow);
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some(shader)
                    && e.visible[2] > 1000.
                    && e.visible[3] > 600.),
            "{shader}"
        );
    }
    key(&mut rt, Key::Escape);
    rt.frame(0.02);
    assert_eq!(rt.presented_focus_key(), Some("expand"));
    assert!(bounds(&rt, "scrub-2").is_some());
}
#[test]
fn tag_typing_survives_navigation_without_opening_theme_shortcuts() {
    let mut rt = app().headless_runtime((620., 540.), Env::new(false, 1.25));
    rt.frame(0.);
    rt.click("notes");
    rt.frame(0.02);
    rt.click("tags");
    for k in [Key::Text("t".into()), Key::Text("heory".into()), Key::Enter] {
        key(&mut rt, k);
    }
    rt.click("essay");
    rt.frame(0.02);
    assert!(bounds(&rt, "read-essay").is_some());
    assert!(bounds(&rt, "tags-theory").is_some());
}
