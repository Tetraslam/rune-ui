#![forbid(unsafe_code)]
use atelier::{Atelier, Tool, app, spec};
use rune::{A11yAuditOptions, Env, Key, KeyEvent, Runtime};
use rune_ui::DirectionTheme;
type Desk = Runtime<Atelier>;
fn settle(r: &mut Desk) {
    r.frame(0.02);
    r.settle_all();
    r.frame(0.02);
}
fn mount(theme: DirectionTheme, dark: bool, scene: &str) -> Desk {
    let mut r = app().headless_runtime((1280., 800.), Env::new(dark, 2.));
    r.state.ws.set_theme(theme);
    r.state.ws.dark = Some(dark);
    r.state.ws.specimen_palette = r.state.ws.specimen_palette.for_dark(dark);
    spec()
        .scenes
        .iter()
        .find(|(id, _)| *id == scene)
        .unwrap_or_else(|| panic!("missing {scene}"))
        .1(&mut r.state);
    settle(&mut r);
    r
}
fn studio() -> Desk {
    mount(DirectionTheme::Studio, true, "viewport")
}
fn rect(r: &Desk, key: &str) -> [f32; 4] {
    r.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}
fn key(r: &mut Desk, key: Key) {
    r.key(KeyEvent {
        key,
        mods: Default::default(),
    });
    settle(r);
}
fn tap(r: &mut Desk, id: &str) {
    rect(r, id);
    r.click(id);
    settle(r);
}
fn drag(r: &mut Desk, id: &str, dx: f32, dy: f32, abort: bool) {
    let [x, y, w, h] = rect(r, id);
    let (x, y) = (x + w / 2., y + h / 2.);
    r.pointer_down(x, y);
    for i in 1..=4 {
        r.pointer_move(x + dx * i as f32 / 4., y + dy * i as f32 / 4.);
        r.frame(0.01);
    }
    if abort {
        key(r, Key::Escape)
    }
    r.pointer_up(x + dx, y + dy);
    settle(r);
}
#[test]
fn hover() {
    let mut r = studio();
    r.pointer_move(510., 340.);
    settle(&mut r);
    let before = (r.stats.rebuilds, r.stats.relayouts);
    r.pointer_move(610., 355.);
    r.frame(0.02);
    assert_eq!(r.state.cursor_screen.get(), [374., 355.]);
    assert_ne!(r.state.cursor_world.get(), [0.; 2]);
    assert_eq!(before, (r.stats.rebuilds, r.stats.relayouts));
}
#[test]
fn snap_undo() {
    let mut r = studio();
    drag(&mut r, "gizmo-fillet", 20., 0., false);
    assert_eq!(r.state.params().fillet, 6.);
    assert_eq!(r.state.history.len(), 1);
    tap(&mut r, "undo");
    assert_eq!(r.state.params().fillet, 4.5);
    tap(&mut r, "redo");
    assert_eq!(r.state.params().fillet, 6.);
}
#[test]
fn cancel() {
    let mut r = studio();
    drag(&mut r, "gizmo-fillet", 20., 0., true);
    assert_eq!(r.state.params().fillet, 4.5);
    assert!(r.state.history.is_empty());
    assert_eq!(r.state.selected().next(), Some("base-flange"));
}
#[test]
fn free() {
    let mut r = studio();
    r.physical_input(rune::PhysicalInput::Modifiers(rune::Mods {
        alt: true,
        ..Default::default()
    }));
    r.frame(0.01);
    assert!(r.held_mods().alt);
    drag(&mut r, "gizmo-fillet", 20., 0., false);
    assert!(
        (r.state.params().fillet - 5.86).abs() < 0.001,
        "{}",
        r.state.params().fillet
    );
}
#[test]
fn command() {
    let mut r = studio();
    key(&mut r, Key::Text("f".into()));
    assert_eq!(r.state.tool, Tool::Fillet);
    drag(&mut r, "cmd-radius-value", 24., 0., false);
    let value = r.state.params().fillet;
    assert_ne!(value, 4.5);
    tap(&mut r, "undo");
    assert_eq!(r.state.params().fillet, 4.5);
    tap(&mut r, "redo");
    assert_eq!(r.state.params().fillet, value);
    key(&mut r, Key::Escape);
    assert_eq!(r.state.params().fillet, 4.5);
    assert!(r.presented("command-card").is_none());
    key(&mut r, Key::Escape);
    assert!(r.presented("selection-bar").is_none());
}
#[test]
fn gallery() {
    let mut r = studio();
    key(&mut r, Key::Text(" ".into()));
    for (k, i) in [(Key::Right, 1), (Key::Right, 2), (Key::Left, 1)] {
        key(&mut r, k);
        assert_eq!(r.state.blueprint_sheet, i);
        rect(&r, &format!("blueprint-sheet-{i}"));
    }
    key(&mut r, Key::Escape);
    assert_eq!(r.presented_focus_key(), Some("open-blueprint"));
}
#[test]
fn outliner() {
    let mut r = studio();
    tap(&mut r, "vis-boss-collar");
    assert!(!r.state.visible("boss-collar"));
    assert_eq!(r.state.selected().next(), Some("base-flange"));
    tap(&mut r, "lock-base-flange");
    assert!(r.state.locked("base-flange"));
    assert!(r.presented("gizmo-fillet").is_none());
    let [_, y, _, h] = rect(&r, "vis-boss-collar");
    r.secondary_down(100., y + h / 2.);
    r.secondary_up(100., y + h / 2.);
    settle(&mut r);
    assert!(r.state.menu.is_open());
    assert_eq!(r.state.selected().next(), Some("boss-collar"));
    key(&mut r, Key::Escape);
    assert!(!r.state.menu.is_open());
}
#[test]
fn palette() {
    let mut r = mount(DirectionTheme::Studio, true, "palette");
    key(&mut r, Key::Enter);
    assert_eq!(r.state.tool, Tool::Fillet);
    rect(&r, "command-card");
}
#[test]
fn matrix() {
    for &t in &DirectionTheme::ALL {
        for dark in [false, true] {
            for &(scene, _) in spec().scenes {
                let r = mount(t, dark, scene);
                if scene == "viewport" {
                    let [_, top, _, height] = rect(&r, "outliner-slot");
                    let [_, y, _, h] = rect(&r, "vis-polar-array");
                    assert!(y + h <= top + height, "{t:?}: clipped modifier");
                    let p = rune_ui::Paint::themed(t, dark, r.state.ws.density, 2.);
                    let mut checked = 0;
                    for e in r.elements().into_iter().filter(|e| {
                        e.key.as_deref() == Some("label")
                            && (e.path.contains("/projection/") || e.path.contains("/feature-dag/"))
                    }) {
                        checked += 1;
                        let width = rune_ui::fonts::measure_cached(
                            if e.path.contains("/projection/") {
                                p.row_title()
                            } else {
                                p.strong()
                            },
                            e.text.as_deref().unwrap(),
                        );
                        assert!(
                            width <= e.rect[2] + 1.,
                            "{t:?}: {} needs {width}, got {}",
                            e.path,
                            e.rect[2]
                        );
                    }
                    assert_eq!(checked, 8, "{t:?}");
                }
                let audit = r.a11y_audit_with(&A11yAuditOptions::all());
                assert!(audit.is_empty(), "{t:?} {dark} {scene}: {audit:?}");
                assert!(
                    !r.animating()
                        && !r.live_pending()
                        && r.next_wake().is_none()
                        && r.wake_deadline().is_none(),
                    "{t:?} {dark} {scene} anim={} wake={:?}",
                    r.animating(),
                    r.next_wake()
                );
                for id in [
                    "viewport-canvas",
                    "outliner",
                    "vis-base-flange",
                    "tool-fillet",
                    "param-fillet",
                    "dof",
                ] {
                    let [_, _, w, h] = rect(&r, id);
                    assert!(w > 0. && h > 0., "{id}");
                }
            }
        }
    }
}
#[test]
fn marquee_and_blank_click() {
    let mut r = studio();
    tap(&mut r, "lock-boss-collar");
    r.pointer_down(360., 120.);
    r.pointer_move(361., 121.);
    r.frame(0.01);
    assert!(r.presented("marquee").is_none());
    r.pointer_move(910., 590.);
    r.frame(0.01);
    rect(&r, "marquee");
    r.pointer_up(910., 590.);
    settle(&mut r);
    assert_eq!(
        r.state.selected().collect::<Vec<_>>(),
        ["base-flange", "clevis-rib"]
    );
    r.pointer_down(360., 120.);
    r.pointer_up(360., 120.);
    settle(&mut r);
    assert!(r.presented("selection-bar").is_none());
}
#[test]
fn apply_groups_edits_and_preserves_inspector_changes() {
    let mut r = studio();
    tap(&mut r, "tool-fillet");
    tap(&mut r, "fillet-continuity-1");
    assert!(r.state.params().g2);
    drag(&mut r, "gizmo-fillet", 20., 0., false);
    drag(&mut r, "param-extrude-value", 24., 0., false);
    let h = r.state.params().extrude;
    assert_ne!(h, 22.);
    tap(&mut r, "apply");
    assert_eq!(r.state.params().fillet, 6.);
    assert_eq!(r.state.history.len(), 2);
    tap(&mut r, "undo");
    assert_eq!(r.state.params().fillet, 4.5);
    assert!(!r.state.params().g2);
    assert_eq!(r.state.params().extrude, h);
    tap(&mut r, "undo");
    assert_eq!(r.state.params().extrude, 22.);
}
#[test]
fn fine_and_extrude() {
    let mut r = studio();
    r.physical_input(rune::PhysicalInput::Modifiers(rune::Mods {
        shift: true,
        ..Default::default()
    }));
    r.frame(0.01);
    drag(&mut r, "gizmo-fillet", 20., 0., false);
    assert!((r.state.params().fillet - 4.636).abs() < 0.001);
    r.physical_input(rune::PhysicalInput::Modifiers(Default::default()));
    r.frame(0.01);
    drag(&mut r, "gizmo-extrude", 0., -28., false);
    assert!((r.state.params().extrude - 27.).abs() < 0.001);
}
#[test]
fn pan_zoom_and_reset() {
    let mut r = studio();
    r.pointer_move(511., 248.);
    settle(&mut r);
    let before = r.state.cursor_world.get();
    r.wheel_event(rune::WheelEvent::new(0., 120.).at(511., 248.).notch(true));
    settle(&mut r);
    assert!(r.state.camera.zoom > 4.2, "{}", r.state.camera.zoom);
    for (i, v) in before.iter().enumerate() {
        assert!((r.state.cursor_world.get()[i] - v).abs() < 0.001)
    }
    let pan = r.state.camera.pan;
    r.physical_input(rune::PhysicalInput::Modifiers(rune::Mods {
        alt: true,
        ..Default::default()
    }));
    r.frame(0.01);
    r.pointer_down(511., 248.);
    r.pointer_move(535., 280.);
    r.pointer_up(535., 280.);
    settle(&mut r);
    assert_eq!(r.state.camera.pan, [pan[0] + 24., pan[1] + 32.]);
    key(&mut r, Key::Text("0".into()));
    assert_eq!(r.state.camera.pan, [0.; 2]);
    assert_eq!(r.state.camera.zoom, 4.2);
}
#[test]
fn live_sheet() {
    let mut r = studio();
    drag(&mut r, "gizmo-fillet", 20., 0., false);
    tap(&mut r, "open-blueprint");
    assert!(
        r.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("FILLET: R6.0"))
    );
    key(&mut r, Key::Right);
    key(&mut r, Key::Right);
    assert!(
        r.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("CHORD PITCH: 35.0 mm"))
    );
}
#[test]
fn snap_expires() {
    let mut r = studio();
    let [x, y, _, _] = rect(&r, "gizmo-fillet");
    r.pointer_down(x + 12., y + 12.);
    r.pointer_move(x + 32., y + 12.);
    r.frame(0.01);
    assert!(r.state.hitstop.pulse > 0.);
    r.pointer_up(x + 32., y + 12.);
    for _ in 0..12 {
        r.frame(0.01);
    }
    settle(&mut r);
    assert_eq!(r.state.hitstop.pulse, 0.);
    assert_eq!(r.next_wake(), None);
    assert_eq!(r.wake_deadline(), None);
}
#[test]
fn dag_bypass_and_undo() {
    let mut r = studio();
    tap(&mut r, "dag-fillet");
    assert_eq!(r.state.selected().next(), Some("fillet"));
    r.physical_input(rune::PhysicalInput::Modifiers(rune::Mods {
        shift: true,
        ..Default::default()
    }));
    r.frame(0.01);
    let [x, y, w, h] = rect(&r, "dag-polar-array");
    r.pointer_down(x + w / 2., y + h / 2.);
    r.pointer_up(x + w / 2., y + h / 2.);
    settle(&mut r);
    assert!(!r.state.visible("polar-array"));
    assert_eq!(r.state.selected().next(), Some("fillet"));
    tap(&mut r, "undo");
    assert!(r.state.visible("polar-array"));
}
#[test]
fn scene_menu() {
    let mut r = mount(DirectionTheme::Studio, true, "outliner-context");
    assert!(r.state.menu.is_open());
    tap(&mut r, "vis-base-flange");
    // Native menus consume the first outside press.
    assert!(!r.state.menu.is_open());
    assert!(r.state.visible("base-flange"));
    tap(&mut r, "vis-base-flange");
    assert!(!r.state.visible("base-flange"));
    tap(&mut r, "lock-boss-collar");
    assert!(r.state.locked("boss-collar"));
}
#[test]
fn undo_before_apply_discards_redo_branch() {
    let mut r = studio();
    tap(&mut r, "tool-fillet");
    drag(&mut r, "gizmo-fillet", 20., 0., false);
    tap(&mut r, "undo");
    tap(&mut r, "apply");
    assert!(r.state.history.is_empty());
    assert_eq!(r.state.params().fillet, 4.5);
}
