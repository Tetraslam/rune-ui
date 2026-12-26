#![forbid(unsafe_code)]
use meridian::{Meridian, app, spec};
use rune::{Env, Key, KeyEvent, Runtime};
type Desk = Runtime<Meridian>;
fn settle(r: &mut Desk) {
    r.frame(0.);
    r.settle_all();
    r.frame(0.02);
}
fn mount(scene: &str) -> Desk {
    let mut r = app().headless_runtime((1280., 800.), Env::new(true, 2.));
    spec()
        .scenes
        .iter()
        .find(|(id, _)| *id == scene)
        .unwrap_or_else(|| panic!("missing {scene}"))
        .1(&mut r.state);
    settle(&mut r);
    r
}
fn key(r: &mut Desk, k: Key) {
    r.key(KeyEvent {
        key: k,
        mods: Default::default(),
    });
    settle(r);
}
fn type_in(r: &mut Desk, t: &str) {
    key(r, Key::Text(t.to_owned()));
}
fn has(r: &Desk, t: &str) -> bool {
    r.elements()
        .iter()
        .any(|e| !e.exiting && e.text.as_deref() == Some(t))
}
fn click(r: &mut Desk, id: &str) {
    assert!(r.presented(id).is_some(), "missing {id}");
    r.click(id);
    settle(r);
}
#[test]
fn files_and_diff_modes() {
    let mut r = mount("unified");
    for name in [
        "watercolor_wash.wgsl",
        "surface.rs",
        "tree.rs",
        "chart.rs",
        "theme_tests.rs",
        "gpu/shader.rs",
        "Cargo.toml",
        "atmosphere.rs",
    ] {
        type_in(&mut r, "j");
        assert!(r.presented(&format!("path-{name}")).is_some(), "{name}");
    }
    type_in(&mut r, "k");
    assert!(r.presented("path-Cargo.toml").is_some());
    type_in(&mut r, "j");
    let copies = |r: &Desk| {
        r.elements()
            .iter()
            .filter(|e| !e.exiting && e.text.as_deref() == Some("    let ink = p.spec.accent;"))
            .count()
    };
    assert_eq!(copies(&r), 1);
    type_in(&mut r, "s");
    assert_eq!(copies(&r), 2);
    type_in(&mut r, "u");
    assert_eq!(copies(&r), 1);
    click(&mut r, "tab-checks");
    assert!(has(&r, "Snapshots / Metal"));
    click(&mut r, "tab-split");
    assert_eq!(copies(&r), 2);
}
#[test]
fn context_and_navigation() {
    let mut r = mount("unified");
    assert!(!has(&r, "impl WashParams {"));
    click(&mut r, "fold-0");
    assert!(has(&r, "impl WashParams {"));
    type_in(&mut r, "n");
    assert!(has(&r, "Hunk 2 / 2"));
    type_in(&mut r, "p");
    assert!(has(&r, "Hunk 1 / 2"));
    click(&mut r, "fold-0");
    assert!(!has(&r, "impl WashParams {"));
}
#[test]
fn review_is_anchored() {
    let mut r = mount("split");
    type_in(&mut r, "c");
    assert_eq!(r.presented_focus_key(), Some("reply-0"));
    let reply = "Pinned to the tile origin.";
    type_in(&mut r, reply);
    click(&mut r, "post-0");
    assert!(has(&r, reply));
    click(&mut r, "resolve-0");
    assert!(!has(&r, reply));
    type_in(&mut r, "j");
    assert!(r.presented("thread-0").is_none());
    type_in(&mut r, "k");
    click(&mut r, "resolve-0");
    assert!(has(&r, reply));
}
#[test]
fn title_commit_and_revert() {
    let mut r = mount("unified");
    for (value, k) in [("World-space wash", Key::Enter), ("discard", Key::Escape)] {
        click(&mut r, "title");
        type_in(&mut r, value);
        key(&mut r, k);
        assert!(has(&r, "World-space wash"));
        assert!(r.presented("title-input").is_none());
    }
}
#[test]
fn label_tokens() {
    let mut r = mount("unified");
    click(&mut r, "labels");
    type_in(&mut r, "wgsl");
    key(&mut r, Key::Enter);
    assert!(r.presented("labels-wgsl").is_some());
    click(&mut r, "remove-wgsl");
    assert!(r.presented("labels-wgsl").is_none());
    assert!(r.presented("labels-vulkan").is_some());
}
#[test]
fn merge_requires_pressure_and_hitstop() {
    let mut r = mount("merge-guard");
    let [x, y, w, h] = r
        .presented("confirm")
        .unwrap_or_else(|| panic!("missing confirm"))
        .0;
    let (x, y) = (x + w / 2., y + h / 2.);
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.549);
    r.pointer_up(x, y);
    r.frame(0.);
    r.frame(0.2);
    assert!(r.presented("confirm").is_some());
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.551);
    r.frame(0.038);
    assert!(r.presented("confirm").is_some());
    r.frame(0.003);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(r.presented("confirm").is_none());
    assert!(r.presented("merged").is_some());
}
#[test]
fn accessible_at_rest() {
    for (name, _) in spec().scenes {
        let r = mount(name);
        let issues = r.a11y_audit_with(&rune::A11yAuditOptions::all());
        assert!(issues.is_empty(), "{name}: {issues:?}");
    }
}
#[test]
fn no_idle_wakes() {
    for (name, _) in spec().scenes {
        let r = mount(name);
        assert!(r.next_wake().is_none(), "{name}");
    }
}
#[test]
fn search_limits_navigation() {
    let mut r = mount("unified");
    type_in(&mut r, "/");
    assert_eq!(r.presented_focus_key(), Some("filter-input"));
    type_in(&mut r, "shader");
    assert!(has(&r, "Changed files"));
    assert!(
        r.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("file-count") && e.text.as_deref() == Some("1"))
    );
    click(&mut r, "tab-unified");
    type_in(&mut r, "j");
    assert!(r.presented("path-gpu/shader.rs").is_some());
}
#[test]
fn overlay_focus_and_keyboard_routing() {
    let mut r = mount("unified");
    click(&mut r, "plate");
    assert!(r.presented("preview-panel").is_some());
    type_in(&mut r, "j");
    key(&mut r, Key::Escape);
    assert!(r.presented("preview-panel").is_none());
    assert!(r.presented("path-atmosphere.rs").is_some());
    type_in(&mut r, "?");
    assert!(has(&r, "Next / previous hunk"));
    key(&mut r, Key::Escape);
    assert!(!has(&r, "Next / previous hunk"));
    r.key(KeyEvent {
        key: Key::Text("k".into()),
        mods: rune::Mods {
            ctrl: true,
            ..Default::default()
        },
    });
    settle(&mut r);
    assert!(r.presented("palette-search").is_some());
    type_in(&mut r, "theme_tests.rs");
    key(&mut r, Key::Enter);
    assert!(r.presented("path-theme_tests.rs").is_some());
}
#[test]
fn pane_geometry_across_directions() {
    use rune_ui::DirectionTheme::*;
    for (theme, dark) in [
        (RawText, true),
        (RawText, false),
        (HardwareSpecimen, true),
        (BraunFunctionalism, true),
        (BraunFunctionalism, false),
        (SwissTypographic, false),
        (WarmPaper, false),
        (RetroWin95, false),
    ] {
        let mut r = mount("split");
        r.update(|s, _| s.appearance(theme, dark));
        settle(&mut r);
        for id in [
            "title",
            "filter-input",
            "watercolor_wash.wgsl",
            "Cargo.toml",
            "merge",
            "labels",
            "resolve-0",
            "fold-0",
        ] {
            let e = r
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(id) && !e.exiting)
                .unwrap_or_else(|| panic!("{theme:?}: missing {id}"));
            assert!(
                e.visible[3] >= e.rect[3] - 1. && e.visible[2] >= e.rect[2] - 1.,
                "{theme:?}: {id} {:?} vs {:?}",
                e.visible,
                e.rect
            );
        }
        let issues = r.a11y_audit();
        assert!(issues.is_empty(), "{theme:?} {issues:?}");
    }
}

#[test]
fn split_preserves_old_coordinates_after_an_unpaired_insertion() {
    let r = mount("split");
    let elements = r.elements();
    let gutter = |line: &str| {
        elements
            .iter()
            .filter(|e| e.text.as_deref() == Some(line))
            .map(|e| e.rect)
            .collect::<Vec<_>>()
    };
    let old = gutter("106");
    let new = gutter("107");
    assert_eq!((old.len(), new.len()), (2, 2));
    assert!(
        old.iter()
            .any(|a| new.iter().any(|b| a[0] < b[0] && a[1] == b[1]))
    );
    assert!(has(&r, "@@ -82,7 +82,7 @@"));
    assert!(has(&r, "@@ -103,13 +103,13 @@"));
}
#[test]
fn drafts_stay_on_their_hunk_and_do_not_capture_global_shortcuts() {
    let mut r = mount("unified");
    type_in(&mut r, "n");
    type_in(&mut r, "c");
    assert_eq!(r.presented_focus_key(), Some("reply-1"));
    type_in(&mut r, "j");
    type_in(&mut r, "s");
    key(&mut r, Key::Enter);
    assert!(has(&r, "js"));
    assert!(r.presented("message-1-0").is_some());
    type_in(&mut r, "p");
    type_in(&mut r, "c");
    type_in(&mut r, "drop this");
    key(&mut r, Key::Escape);
    assert!(r.presented("reply-0").is_none());
    assert!(!has(&r, "drop this"));
    assert!(has(&r, "js"));
}
#[test]
fn escape_during_merge_lock_cancels_even_after_the_deadline() {
    let mut r = mount("unified");
    click(&mut r, "merge");
    let [x, y, w, h] = r
        .presented("confirm")
        .unwrap_or_else(|| panic!("missing confirm"))
        .0;
    let (x, y) = (x + w / 2., y + h / 2.);
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.551);
    key(&mut r, Key::Escape);
    r.pointer_up(x, y);
    r.frame(1.);
    settle(&mut r);
    assert!(r.presented("merged").is_none());
    assert!(r.presented("merge").is_some());
}

#[test]
fn selected_file_stats_are_legible_across_vanguard() {
    let mut r = mount("unified");
    for &theme in rune_ui::DirectionTheme::VANGUARD {
        for dark in [false, true] {
            r.update(|s, _| s.appearance(theme, dark));
            settle(&mut r);
            let elements = r.elements();
            let row = elements
                .iter()
                .find(|e| e.role == "treeitem" && e.item_selected)
                .unwrap_or_else(|| panic!("missing selected file"));
            let prefix = format!("{}/", row.path);
            let p = rune_ui::Paint::themed(theme, dark, theme.recommended_density(), 2.);
            let mut filename = None;
            for token in ["atmosphere.rs", "+12", "−12", "M"] {
                let ink = elements
                    .iter()
                    .find(|e| e.path.starts_with(&prefix) && e.text.as_deref() == Some(token))
                    .and_then(|e| e.text_color)
                    .unwrap_or_else(|| panic!("missing {token} in {prefix}"));
                if rune_ui::ornament::selection_is_solid(p)
                    || theme == rune_ui::DirectionTheme::EvangelionNerv
                {
                    assert_eq!(
                        ink,
                        *filename.get_or_insert(ink),
                        "{theme:?} dark={dark} {token}"
                    );
                }
                let ratio = rune_ui::color::wcag(ink, row.fill);
                assert!(ratio >= 4.5, "{theme:?} dark={dark} {token}: {ratio}");
            }
        }
    }
}

#[test]
fn dmg_distinguishes_additions_from_deletions() {
    let mut r = mount("unified");
    for dark in [false, true] {
        r.update(|s, _| s.appearance(rune_ui::DirectionTheme::GameBoyDmg, dark));
        settle(&mut r);
        let elements = r.elements();
        let segment = |key| {
            elements
                .iter()
                .find(|e| e.path.contains("/changes/") && e.key.as_deref() == Some(key))
                .unwrap()
                .fill
        };
        assert_ne!(segment("segment-0"), segment("segment-1"));
        let wash = |mark| {
            let marker = elements
                .iter()
                .find(|e| e.path.contains("/patch/") && e.text.as_deref() == Some(mark))
                .unwrap();
            let bg = elements
                .iter()
                .filter(|e| marker.path.starts_with(&e.path) && e.fill.a == 1.)
                .max_by_key(|e| e.path.len())
                .unwrap()
                .fill;
            assert!(rune_ui::color::wcag(marker.text_color.unwrap(), bg) >= 4.5);
            bg
        };
        assert_ne!(wash("+"), wash("−"));
    }
}

#[test]
fn review_ink_and_selected_file_stats_across_vanguard() {
    let mut r = mount("comment-thread");
    for &theme in rune_ui::DirectionTheme::VANGUARD {
        for dark in [false, true] {
            r.update(|s, _| s.appearance(theme, dark));
            settle(&mut r);
            let issues = r.a11y_audit_with(&rune::A11yAuditOptions::all());
            assert!(issues.is_empty(), "{theme:?} dark={dark}: {issues:?}");
        }
    }
}

#[test]
fn reduced_motion_never_interpolates_gutters_between_modes() {
    let mut r = mount("unified");
    r.set_system_reduced_motion(true);
    settle(&mut r);
    for key in ["tab-split", "tab-unified"] {
        r.click(key);
        for _ in 0..8 {
            r.frame(1. / 120.);
            for e in r
                .elements()
                .into_iter()
                .filter(|e| e.path.contains("/patch/") && e.visible[3] > 0. && e.text.is_some())
            {
                assert!(!e.flying && e.scale == 1., "{}", e.path);
                assert!(
                    (e.rect[0] + e.scrolled[0] - e.target[0]).abs() < 0.25,
                    "{}",
                    e.path
                );
            }
        }
    }
}
