#![forbid(unsafe_code)]
use kaleidoscope::{Library, spec};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
type Cinema = Runtime<Library>;
fn scene(name: &str) -> Cinema {
    let config = spec();
    let mut state = (config.init)();
    config
        .scenes
        .iter()
        .find(|(k, _)| *k == name)
        .unwrap_or_else(|| panic!("Unknown scene {name}"))
        .1(&mut state);
    let mut rt = Runtime::new(state, config.view, config.size, Env::new(true, 2.));
    rt.on_key = config.on_key;
    rt.poll = config.poll;
    settle(&mut rt, 0.);
    rt
}
fn settle(rt: &mut Cinema, at: f64) {
    for i in 0..36 {
        rt.frame(at + i as f64 / 60.);
    }
}
fn rect(rt: &Cinema, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("Missing {key}"))
        .rect
}
fn press(rt: &mut Cinema, key: &str) {
    let [x, y, w, h] = rect(rt, key);
    rt.pointer_down(x + w / 2., y + h / 2.);
    rt.pointer_up(x + w / 2., y + h / 2.)
}
fn key(rt: &mut Cinema, k: Key) {
    rt.key(KeyEvent {
        key: k,
        mods: Mods::NONE,
    })
}
#[test]
fn dock_remains_live() {
    for name in ["inspector", "palette", "edit", "queue", "context-menu"] {
        let mut rt = scene(name);
        press(&mut rt, "play-pause");
        settle(&mut rt, 1.);
        assert!(rt.state.playing(), "{name}");
        assert!(rt.state.position() > 2576.4, "{name}");
    }
}
#[test]
fn projection_and_reflow() {
    let mut rt = scene("library");
    assert_eq!(rt.state.visible().len(), 36);
    assert_eq!(rt.state.columns(), 6);
    key(&mut rt, Key::Down);
    rt.frame(0.7);
    assert_eq!(rt.state.selected(), Some(6));
    rt.set_viewport((938., 710.), 2.);
    settle(&mut rt, 1.);
    assert_eq!(rt.state.selected(), Some(6));
    let cols = rt.state.columns();
    assert!(cols < 6);
    key(&mut rt, Key::Down);
    rt.frame(1.7);
    assert_eq!(rt.state.selected(), Some(6 + cols));
    key(&mut rt, Key::End);
    settle(&mut rt, 2.);
    let [_, y, _, h] = rect(&rt, "film-35");
    assert!(y + h <= rect(&rt, "transport")[1] + 1.);
    press(&mut rt, "tab-Favorites");
    settle(&mut rt, 3.);
    assert!(
        rt.state
            .visible()
            .iter()
            .all(|id| [0, 3, 7].contains(&(id % 10)))
    );
}
#[test]
fn detents_and_seek() {
    let mut rt = scene("library");
    let [x, y, w, h] = rect(&rt, "timeline");
    let dx = x + w * 0.48 + 3.;
    rt.pointer_down(dx, y + h / 2.);
    rt.pointer_up(dx, y + h / 2.);
    settle(&mut rt, 1.);
    let marker = 117. * 60. * 0.48;
    assert!((rt.state.position() - marker).abs() < 0.01);
    key(&mut rt, Key::Right);
    rt.frame(2.);
    assert!((rt.state.position() - marker - 10.).abs() < 0.01);
    key(&mut rt, Key::Text(" ".into()));
    rt.frame(3.);
    assert!(rt.state.playing())
}
#[test]
fn queue_anchor_and_context_target() {
    let mut rt = scene("queue");
    assert!(rect(&rt, "next-3")[2] > 100.);
    key(&mut rt, Key::Escape);
    settle(&mut rt, 1.);
    let [x, y, w, h] = rect(&rt, "film-2");
    rt.secondary_down(x + w / 2., y + h / 2.);
    rt.secondary_up(x + w / 2., y + h / 2.);
    settle(&mut rt, 2.);
    assert_eq!(rt.state.selected(), Some(2));
    assert!(rect(&rt, "actions-menu")[2] > 50.)
}
#[test]
fn search_does_not_leak_shortcuts() {
    let mut rt = scene("library");
    key(&mut rt, Key::Text("/".into()));
    settle(&mut rt, 1.);
    for ch in "tide".chars() {
        key(&mut rt, Key::Text(ch.to_string()));
    }
    settle(&mut rt, 2.);
    assert_eq!(rt.state.visible(), &[1, 7]);
    key(&mut rt, Key::Escape);
    settle(&mut rt, 3.);
    assert_eq!(rt.state.visible().len(), 36)
}
#[test]
fn hover_and_multi_select() {
    let mut rt = scene("library");
    let [x, y, _, _] = rect(&rt, "film-2");
    rt.pointer_move(x + 50., y + 40.);
    settle(&mut rt, 1.);
    settle(&mut rt, 2.);
    assert!(rect(&rt, "preview-body")[2] > 150.);
    rt.pointer_move(1., 1.);
    settle(&mut rt, 3.);
    rt.key(KeyEvent {
        key: Key::Right,
        mods: Mods {
            shift: true,
            ..Mods::NONE
        },
    });
    rt.frame(4.);
    assert_eq!(rt.state.picked(), 2);
    key(&mut rt, Key::Text("q".into()));
    settle(&mut rt, 5.);
    press(&mut rt, "up-next-trigger");
    settle(&mut rt, 6.);
    assert!(rect(&rt, "next-0")[2] > 100.);
}
#[test]
fn queue_drag_and_cancel() {
    let mut rt = scene("queue");
    let [x, y, w, h] = rect(&rt, "reorder-3");
    let (x, y) = (x + w / 2., y + h / 2.);
    rt.pointer_down(x, y);
    rt.pointer_move(x, y + 60.);
    rt.frame(1.);
    rt.pointer_up(x, y + 60.);
    settle(&mut rt, 1.1);
    assert!(rect(&rt, "next-1")[1] < rect(&rt, "next-3")[1]);
    let [a, b, _, _] = rect(&rt, "reorder-1");
    rt.pointer_down(a + 5., b + 10.);
    rt.pointer_move(a + 5., b + 80.);
    rt.frame(2.);
    rt.cancel_pointer();
    settle(&mut rt, 2.1);
    assert!(rect(&rt, "next-1")[1] < rect(&rt, "next-3")[1]);
}
#[test]
fn picker_inside_inspector_keeps_transport() {
    let mut rt = scene("inspector");
    press(&mut rt, "facet-3-trigger");
    settle(&mut rt, 1.);
    assert!(rect(&rt, "facet-3-listbox")[2] > 90.);
    press(&mut rt, "play-pause");
    settle(&mut rt, 2.);
    assert!(rt.state.playing());
    key(&mut rt, Key::Escape);
    settle(&mut rt, 3.);
    assert!(rect(&rt, "split-detail")[2] > 260.)
}

#[test]
fn inspector_clears_dock_and_transport_thumbs_match() {
    let rt = scene("inspector");
    let [_, y, _, h] = rect(&rt, "Credits");
    assert!(y + h <= rect(&rt, "split-detail")[1] + rect(&rt, "split-detail")[3]);
    let thumbs: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref() == Some("thumb"))
        .map(|e| e.rect)
        .collect();
    assert_eq!(thumbs.len(), 2);
    assert_eq!(thumbs[0][1..], thumbs[1][1..]);
    for key in ["timeline", "volume", "find-input"] {
        assert!(rect(&rt, key)[3] >= 24., "{key}");
    }
    for key in ["Favorite", "enqueue"] {
        assert_eq!(rect(&rt, key)[3], rect(&rt, "resume")[3]);
    }
}
#[test]
fn search_clear_restores_library() {
    let mut rt = scene("empty-search");
    let [_, _, w, h] = rect(&rt, "search-clear");
    assert!(w >= 24. && h >= 24.);
    press(&mut rt, "search-clear");
    settle(&mut rt, 1.);
    assert_eq!(rt.state.visible().len(), 36);
}
#[test]
fn clear_queue_updates_projection() {
    let mut rt = scene("queue");
    press(&mut rt, "clear-queue");
    settle(&mut rt, 1.);
    assert!(rt.find("next-3").is_none());
    key(&mut rt, Key::Escape);
    settle(&mut rt, 2.);
    press(&mut rt, "Queue");
    settle(&mut rt, 3.);
    assert!(rt.state.visible().is_empty());
}
#[test]
fn scrub_cancel_restores_playhead() {
    let mut rt = scene("library");
    let before = rt.state.position();
    let [x, y, w, h] = rect(&rt, "timeline");
    rt.pointer_down(x + w * 0.6, y + h / 2.);
    rt.pointer_move(x + w * 0.8, y + h / 2.);
    rt.frame(1.);
    assert_ne!(rt.state.position(), before);
    rt.cancel_pointer();
    settle(&mut rt, 1.1);
    assert_eq!(rt.state.position(), before);
}

#[test]
fn chapter_marker_tracks_seek_and_filter_hit_boxes_stay_separate() {
    let mut rt = scene("inspector");
    for name in ["The crossing", "Interlude"] {
        let [_, y, _, h] = rect(&rt, name);
        let [_, top, _, height] = rect(&rt, "current-chapter");
        assert!((top + height / 2. - y - h / 2.).abs() < 1.);
        if name == "The crossing" {
            press(&mut rt, "Interlude");
            settle(&mut rt, 1.);
        }
    }
    let [x, _, w, _] = rect(&rt, "tab-Unwatched");
    assert!(w > 80. && x + w <= rect(&rt, "tab-4K HDR")[0]);
}

#[test]
fn inspect_still_and_return_to_artwork() {
    let mut rt = scene("inspector");
    key(&mut rt, Key::Text(" ".into()));
    settle(&mut rt, 1.);
    assert!(!rt.state.playing());
    assert!(rect(&rt, "still-panel")[2] > 600.);
    key(&mut rt, Key::Right);
    settle(&mut rt, 2.);
    assert_eq!(rt.state.selected(), Some(1));
    key(&mut rt, Key::Escape);
    settle(&mut rt, 3.);
    assert!(rt.find("still-panel").is_none());
    assert_eq!(rt.presented_focus_key(), Some("artwork"));
    press(&mut rt, "artwork");
    settle(&mut rt, 4.);
    assert!(rect(&rt, "still-panel")[2] > 600.);
    key(&mut rt, Key::Text(" ".into()));
    settle(&mut rt, 5.);
    assert!(rt.find("still-panel").is_none());
    assert_eq!(rt.presented_focus_key(), Some("artwork"));
    assert!(!rt.state.playing());
}

#[test]
fn rename_commits_without_leaking_shortcuts_and_escape_reverts() {
    let mut rt = scene("library");
    key(&mut rt, Key::Text("e".into()));
    settle(&mut rt, 1.);
    assert!(rect(&rt, "rename-input")[2] > 90.);
    assert_eq!(rt.presented_focus_key(), Some("rename-input"));
    for ch in "tide sequence".chars() {
        key(&mut rt, Key::Text(ch.to_string()));
    }
    key(&mut rt, Key::Enter);
    settle(&mut rt, 2.);
    assert!(!rt.state.playing());
    press(&mut rt, "Edit metadata");
    settle(&mut rt, 3.);
    assert!(rect(&rt, "rename-input")[2] > 90.);
    assert_eq!(rt.presented_focus_key(), Some("rename-input"));
    key(&mut rt, Key::Text("x".into()));
    key(&mut rt, Key::Escape);
    settle(&mut rt, 4.);
    key(&mut rt, Key::Text("/".into()));
    settle(&mut rt, 5.);
    for ch in "tide sequence".chars() {
        key(&mut rt, Key::Text(ch.to_string()));
    }
    settle(&mut rt, 6.);
    assert_eq!(rt.state.visible(), &[0]);
}

#[test]
fn reorder_by_keyboard_keeps_focus_on_the_same_film() {
    let mut rt = scene("queue");
    press(&mut rt, "reorder-3");
    settle(&mut rt, 1.);
    let grip = rt.presented_focus_key().map(str::to_owned);
    assert!(grip.is_some());
    rt.key(KeyEvent {
        key: Key::Down,
        mods: Mods {
            alt: true,
            ..Mods::NONE
        },
    });
    settle(&mut rt, 2.);
    assert!(rect(&rt, "next-1")[1] < rect(&rt, "next-3")[1]);
    assert_eq!(rt.presented_focus_key(), grip.as_deref());
}

#[test]
fn toggling_inspector_preserves_shelf_and_visible_selection() {
    let mut rt = scene("library");
    let initial = rt.state.columns();
    let shelf_path = |rt: &Cinema| {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("shelf"))
            .map(|e| e.path)
    };
    let path = shelf_path(&rt);
    assert!(path.is_some());
    key(&mut rt, Key::End);
    settle(&mut rt, 1.);
    for open in [true, false] {
        key(&mut rt, Key::Text("i".into()));
        settle(&mut rt, if open { 2. } else { 3. });
        assert_eq!(shelf_path(&rt), path);
        assert_eq!(rt.state.columns() < initial, open);
        assert_eq!(rt.state.selected(), Some(35));
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("film-35")
                    && !e.exiting
                    && e.visible[3] >= e.rect[3] - 1.)
        );
    }
}
