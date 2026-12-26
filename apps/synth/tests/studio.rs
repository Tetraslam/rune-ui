#![forbid(unsafe_code)]
use rune::{Env, Key, KeyEvent, Mods, PhysicalInput, Runtime};
use synth::{Synth, app, spec};
type Desk = Runtime<Synth>;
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
#[test]
fn all_scenes_at_rest() {
    for (name, _) in spec().scenes {
        let r = mount(name);
        let issues = r.a11y_audit_with(&rune::A11yAuditOptions::all());
        assert!(issues.is_empty(), "{name}: {issues:?}");
        assert!(r.next_wake().is_none(), "{name}");
    }
}
#[test]
fn vanguard() {
    let mut r = mount("studio");
    for &theme in rune_ui::DirectionTheme::VANGUARD {
        for dark in [false, true] {
            r.update(|s, _| {
                s.ws.set_theme(theme);
                s.ws.dark = Some(dark);
            });
            settle(&mut r);
            let issues = r.a11y_audit_with(&rune::A11yAuditOptions::all());
            assert!(issues.is_empty(), "{theme:?} {dark} {issues:?}");
            for id in ["M-0", "S-3", "seq-63", "commands", "keys", "wave-3", "pan"] {
                let [x, y, w, h] = r.presented(id).unwrap_or_else(|| panic!("missing {id}")).0;
                assert!(
                    x >= 0. && y >= 0. && x + w <= 1280. && y + h <= 800. && w >= 24. && h >= 24.,
                    "{theme:?} {id} {x} {y} {w} {h}"
                );
            }
        }
    }
}
#[test]
fn shift_preview_escape_and_commit() {
    let mut r = mount("studio");
    let (x, y) = center(&r, "drive");
    r.pointer_down(x, y);
    r.pointer_move(x, y - 19.);
    r.frame(0.01);
    assert_eq!(r.state.knobs[2].value(), 34.);
    r.physical_input(PhysicalInput::Modifiers(Mods {
        shift: true,
        ..Default::default()
    }));
    r.pointer_move(x, y - 35.);
    r.frame(0.01);
    assert_eq!(r.state.knobs[2].value(), 35.);
    key(&mut r, Key::Escape, false);
    r.pointer_up(x, y - 35.);
    r.physical_input(PhysicalInput::Modifiers(Mods::default()));
    settle(&mut r);
    assert_eq!(r.state.knobs[2].value(), 24.);
    let (x, y) = center(&r, "cutoff");
    r.pointer_down(x, y);
    r.pointer_move(x, y - 30.);
    r.pointer_move(x, y - 60.);
    r.pointer_up(x, y - 60.);
    settle(&mut r);
    let v = r.state.knobs[0].value();
    assert!(v > 5000.);
    click(&mut r, "undo");
    assert_eq!(r.state.knobs[0].value(), 1800.);
    click(&mut r, "redo");
    assert_eq!(r.state.knobs[0].value(), v);
}
#[test]
fn detent() {
    let mut r = mount("studio");
    for (i, id) in [(3, "env"), (4, "pan")] {
        r.update(|s, _| s.knobs[i].set(-50.));
        settle(&mut r);
        let (x, y) = center(&r, id);
        r.pointer_down(x, y);
        r.pointer_move(x, y - 42.);
        r.frame(0.01);
        r.pointer_up(x, y - 42.);
        settle(&mut r);
        assert_eq!(r.state.knobs[i].value(), 0.);
        key(&mut r, Key::Command('z'), false);
        assert_eq!(r.state.knobs[i].value(), -50.);
    }
}
#[test]
fn pads() {
    let mut r = mount("studio");
    click(&mut r, "seq-1");
    assert_eq!(r.state.grid().velocity(0, 1), Some(1));
    key(&mut r, Key::Text(" ".into()), true);
    assert_eq!(r.state.grid().velocity(0, 1), Some(2));
    let (x, y) = center(&r, "seq-5");
    let (z, _) = center(&r, "seq-7");
    r.pointer_down(x, y);
    r.pointer_move(z, y);
    r.pointer_up(z, y);
    settle(&mut r);
    for i in 5..8 {
        assert_eq!(r.state.grid().velocity(0, i), Some(1));
    }
    click(&mut r, "pattern-1");
    assert_eq!(r.state.bank, 1);
    assert_eq!(r.state.grid().velocity(0, 1), Some(0));
    click(&mut r, "pattern-0");
    assert_eq!(r.state.grid().velocity(0, 1), Some(2));
}
#[test]
fn patch_focus() {
    let mut r = mount("studio");
    key(&mut r, Key::Text("p".into()), false);
    assert!(r.presented("routing-panel").is_some());
    key(&mut r, Key::Escape, false);
    assert_eq!(r.presented_focus_key(), Some("patch"));
}
#[test]
fn hold_to_clear() {
    let mut r = mount("studio");
    click(&mut r, "clear");
    let (x, y) = center(&r, "confirm");
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.549);
    r.pointer_up(x, y);
    r.frame(0.);
    r.frame(0.2);
    assert_eq!(r.state.grid().velocity(0, 0), Some(2));
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.551);
    r.frame(0.038);
    assert!(r.presented("confirm").is_some());
    r.frame(0.003);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(r.presented("confirm").is_none());
    for i in 0..64 {
        assert_eq!(r.state.grid().velocity(i / 16, i % 16), Some(0));
    }
    click(&mut r, "undo");
    assert_eq!(r.state.grid().velocity(0, 0), Some(2));
}
#[test]
fn clock() {
    let mut r = mount("studio");
    key(&mut r, Key::Text(" ".into()), false);
    assert_eq!(r.state.grid().playhead, Some(0));
    r.frame(0.13);
    assert_eq!(r.state.grid().playhead, Some(1));
    click(&mut r, "play");
    assert_eq!(r.state.grid().playhead, None);
    assert!(r.next_wake().is_none());
}
#[test]
fn cancel_during_hitstop_preserves_the_bank() {
    let mut r = mount("panic-guard");
    let (x, y) = center(&r, "confirm");
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.551);
    key(&mut r, Key::Escape, false);
    r.pointer_up(x, y);
    r.frame(1.);
    settle(&mut r);
    // Escape first cancels pointer capture. The guard remains available to retry.
    assert!(r.presented("confirm").is_some());
    assert_eq!(r.state.grid().velocity(0, 0), Some(2));
    assert!(r.next_wake().is_none());
}
#[test]
fn sound_controls_follow_routing() {
    let mut r = mount("studio");
    let has = |r: &Desk, t: &str| {
        r.elements()
            .iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some(t))
    };
    assert!(has(&r, "10 / 32"));
    click(&mut r, "M-3");
    assert!(has(&r, "4 / 32"));
    click(&mut r, "S-1");
    assert!(has(&r, "2 / 32"));
    click(&mut r, "wave-3");
    click(&mut r, "patch");
    assert!(r.presented("routing-panel").is_some());
    assert_eq!(r.state.wave, 3);
    assert!(has(&r, "SINE"));
}
#[test]
fn focused_space_edits_without_starting_the_clock() {
    let mut r = mount("studio");
    click(&mut r, "seq-1");
    key(&mut r, Key::Text(" ".into()), false);
    assert_eq!(r.state.grid().velocity(0, 1), Some(0));
    assert_eq!(r.state.grid().playhead, None);
}

#[test]
fn stereo_bus_and_step_banks_align() {
    let r = mount("studio");
    let bounds = |id: &str| r.presented(id).unwrap_or_else(|| panic!("missing {id}")).0;
    let [x, _, w, h] = bounds("out");
    let [wx, _, ww, _] = bounds("wave");
    assert_eq!((w, h), (23., 168.));
    assert!((x + w - wx - ww).abs() <= 0.5);
    for step in 1..16 {
        let pitch = bounds(&format!("seq-{step}"))[0] - bounds(&format!("seq-{}", step - 1))[0];
        assert_eq!(pitch, if step % 4 == 0 { 42. } else { 32. });
    }
}
