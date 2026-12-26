#![forbid(unsafe_code)]
use deck::{Deck, app, spec};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_ui::DirectionTheme;
type Desk = Runtime<Deck>;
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
        .find(|(k, _)| *k == scene)
        .unwrap_or_else(|| panic!("{scene}"))
        .1(&mut r.state);
    settle(&mut r);
    r
}
fn key(r: &mut Desk, key: Key, shift: bool) {
    r.key(KeyEvent {
        key,
        mods: Mods {
            shift,
            ..Default::default()
        },
    });
    settle(r)
}
fn click(r: &mut Desk, k: &str) {
    assert!(r.presented(k).is_some(), "{k}");
    r.click(k);
    settle(r)
}
fn center(r: &Desk, k: &str) -> (f32, f32) {
    let [x, y, w, h] = r.presented(k).unwrap_or_else(|| panic!("{k}")).0;
    (x + w / 2., y + h / 2.)
}
#[test]
fn skins() {
    for &(scene, _) in spec().scenes {
        let mut r = mount(scene);
        assert_eq!(DirectionTheme::VANGUARD.len(), 24);
        for &theme in DirectionTheme::VANGUARD {
            for dark in [false, true] {
                r.update(|s, _| {
                    s.ws.set_theme(theme);
                    s.ws.dark = Some(dark)
                });
                settle(&mut r);
                if scene == "cycle-sheet" {
                    let total_x = center(&r, "Total-4").0;
                    for owner in deck::model::OWNERS {
                        let x = center(&r, &format!("{owner}-4")).0;
                        assert!((x - total_x).abs() < 1., "{theme:?} {owner} total drift");
                    }
                }
                for e in r.elements() {
                    for t in e.text.iter().chain(e.label.iter()) {
                        for digits in t.split('.').skip(1) {
                            assert!(
                                digits.bytes().take_while(u8::is_ascii_digit).count() <= 2,
                                "{theme:?} {scene} {t}"
                            );
                        }
                    }
                }
                let [_, y, _, h] = r.presented("burn").unwrap().0;
                assert!(y + h <= 752., "{theme:?} {scene} bottom {}", y + h);
                let issues = r.a11y_audit_with(&rune::A11yAuditOptions::all());
                assert!(issues.is_empty(), "{scene} {theme:?} {dark} {issues:?}");
                assert!(r.next_wake().is_none(), "{scene} {theme:?}");
            }
        }
    }
}
#[test]
#[ignore = "requires a headless GPU"]
fn proofs() -> Result<(), String> {
    use DirectionTheme::*;
    use rune::{FramePixels, tooling::headless::HeadlessStepperConfig};
    let path = std::env::var("DECK_PROOF_DIR").unwrap_or_else(|_| "/tmp/opencode/w20b-deck".into());
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    for (theme, dark, name) in [
        (BraunFunctionalism, false, "braun-functionalism-light"),
        (HardwareSpecimen, true, "hardware-specimen-dark"),
        (MuseumArchive, false, "museum-archive-light"),
        (EvangelionNerv, true, "evangelion-nerv-dark"),
        (TransitSignage, false, "transit-signage-light"),
        (HardwareSpecimen, true, "cycle-sheet"),
        (BraunFunctionalism, false, "archive-guard"),
        (RetroClassicMac, false, "retro-classic-mac-light"),
    ] {
        let mut s = app().headless_stepper(
            HeadlessStepperConfig::default()
                .scene(if spec().scenes.iter().any(|(id, _)| *id == name) {
                    name
                } else {
                    "board"
                })
                .size(1280., 800.)
                .scale(2.)
                .dark(dark)
                .fps(120.),
        )?;
        s.runtime_mut().update(|s, _| {
            s.ws.set_theme(theme);
            s.ws.dark = Some(dark)
        });
        s.step_frames(5)?;
        let f = s.read_rgba_buffer()?;
        if name == "archive-guard" {
            let [x, y, w, h] = s
                .runtime_mut()
                .presented("confirm")
                .ok_or("missing guard")?
                .0;
            let luma = |x: usize, y: usize| {
                let i = (y * 2560 + x) * 4;
                let rgb = (u32::from(f.bytes[i]) << 16)
                    | (u32::from(f.bytes[i + 1]) << 8)
                    | u32::from(f.bytes[i + 2]);
                rune_ui::color::luminance(rune_ui::color::srgb(rgb))
            };
            let mid = (2. * y + h) as usize;
            let bg = luma((2. * x + 18.) as usize, mid);
            let mut ink = bg;
            for y in mid - 12..mid + 12 {
                for x in (2. * x + 40.) as usize..(2. * (x + w) - 40.) as usize {
                    ink = ink.min(luma(x, y))
                }
            }
            let contrast = (bg + 0.05) / (ink + 0.05);
            assert!(contrast >= 5., "Guard contrast: {contrast}");
        }
        s.finish()?;
        assert_eq!((f.width, f.height), (2560, 1600));
        let png = FramePixels {
            width: f.width,
            height: f.height,
            scale: 2.,
            rgba: f.bytes.into(),
        }
        .to_png()
        .ok_or("png")?;
        std::fs::write(format!("{path}/{name}.png"), png).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn hit(r: &mut Desk, k: &str) {
    key(r, Key::Text(k.into()), false)
}
#[test]
fn move_and_cancel() {
    let mut r = mount("board");
    let start = r.state.issues().to_vec();
    key(&mut r, Key::Right, true);
    assert_eq!(r.state.selected().unwrap().lane, 2);
    key(&mut r, Key::Command('z'), false);
    assert_eq!(r.state.issues(), start);
    for cancel in [true, false] {
        let (x, y) = center(&r, "RUN-418");
        let (a, b) = center(&r, "RUN-422");
        r.pointer_down(x, y);
        r.frame(0.);
        r.pointer_move(a, b);
        settle(&mut r);
        assert_eq!(r.state.target(), Some(3));
        if cancel {
            key(&mut r, Key::Escape, false)
        }
        r.pointer_up(a, b);
        settle(&mut r);
        assert_eq!(r.state.selected().unwrap().lane, if cancel { 1 } else { 3 });
    }
    key(&mut r, Key::Command('z'), false);
    assert_eq!(r.state.issues(), start);
    key(&mut r, Key::Command('z'), true);
    assert_eq!(r.state.selected().unwrap().lane, 3);
}
#[test]
fn search_and_triage() {
    let mut r = mount("board");
    hit(&mut r, "/");
    assert_eq!(r.presented_focus_key(), Some("search-input"));
    hit(&mut r, "run-414");
    assert_eq!(r.state.visible().count(), 1);
    assert_eq!(r.state.selected().unwrap().id, 414);
    key(&mut r, Key::Escape, false);
    click(&mut r, "triage-1");
    assert_eq!(r.state.visible().count(), 2);
    click(&mut r, "tag-perf");
    assert_eq!(r.state.visible().count(), 1);
    click(&mut r, "clear");
    click(&mut r, "triage-2");
    assert!(r.state.visible().all(|i| i.priority == 1));
    click(&mut r, "triage-3");
    assert_eq!(r.state.visible().count(), 11);
}
#[test]
fn edits() {
    let mut r = mount("board");
    click(&mut r, "title");
    hit(&mut r, "Pace FIFO");
    key(&mut r, Key::Enter, false);
    assert_eq!(r.state.selected().unwrap().title, "Pace FIFO");
    click(&mut r, "labels");
    hit(&mut r, "sync");
    key(&mut r, Key::Enter, false);
    assert_eq!(r.state.selected().unwrap().labels.last().unwrap(), "sync");
    click(&mut r, "remove-sync");
    assert_eq!(r.state.selected().unwrap().labels.len(), 2);
    click(&mut r, "priority-2");
    assert_eq!(r.state.selected().unwrap().priority, 2);
    click(&mut r, "status-3");
    assert_eq!(r.state.selected().unwrap().lane, 3);
}
#[test]
fn create_and_reorder() {
    let mut r = mount("board");
    hit(&mut r, "l");
    assert_eq!(r.state.selected().unwrap().id, 414);
    key(&mut r, Key::Text("j".into()), true);
    assert_eq!(r.state.visible().find(|i| i.lane == 2).unwrap().id, 417);
    hit(&mut r, "c");
    assert_eq!(r.presented_focus_key(), Some("draft"));
    hit(&mut r, "Retire staging ring");
    key(&mut r, Key::Enter, false);
    let issue = r.state.selected().unwrap();
    assert_eq!(issue.title, "Retire staging ring");
    assert_eq!(issue.lane, 2);
    assert_eq!(issue.id, 428);
    key(&mut r, Key::Command('z'), false);
    assert_eq!(r.state.issues().len(), 15);
}
#[test]
fn menu_and_focus() {
    let mut r = mount("board");
    let (x, y) = center(&r, "RUN-412");
    r.secondary_down(x, y);
    r.secondary_up(x, y);
    settle(&mut r);
    assert_eq!(r.state.selected().unwrap().id, 412);
    assert!(r.presented("actions-menu").is_some());
    key(&mut r, Key::Down, false);
    key(&mut r, Key::Enter, false);
    assert_eq!(r.state.selected().unwrap().lane, 1);
    for k in [Key::Text(" ".into()), Key::Escape, Key::Enter] {
        hit(&mut r, " ");
        assert!(r.presented("cycle-panel").is_some());
        if k == Key::Enter {
            click(&mut r, "cycle-close")
        } else {
            key(&mut r, k, false)
        }
        assert_eq!(r.presented_focus_key(), Some("RUN-412"));
    }
}
#[test]
fn archive() {
    let mut r = mount("board");
    for cancel in [true, false] {
        click(&mut r, "archive");
        let (x, y) = center(&r, "confirm");
        r.pointer_down(x, y);
        r.frame(0.);
        r.frame(0.551);
        assert_eq!(r.state.issues().len(), 15);
        if cancel {
            key(&mut r, Key::Escape, false)
        }
        r.frame(0.05);
        r.pointer_up(x, y);
        settle(&mut r);
        assert_eq!(r.state.issues().len(), if cancel { 15 } else { 11 });
        if cancel && r.presented("confirm").is_some() {
            key(&mut r, Key::Escape, false)
        }
        assert!(r.presented("confirm").is_none());
    }
    key(&mut r, Key::Command('z'), false);
    assert_eq!(r.state.issues().len(), 15);
}
#[test]
fn points_scrub_commits_once() {
    let mut r = mount("board");
    let (x, y) = center(&r, "points");
    r.pointer_down(x, y);
    for dx in [4., 8., 12., 16.] {
        r.pointer_move(x - dx, y);
        r.frame(0.01);
    }
    r.pointer_up(x - 16., y);
    settle(&mut r);
    let n = r.state.selected().unwrap().points;
    assert!([1, 2, 3, 5].contains(&n), "{n}");
    key(&mut r, Key::Command('z'), false);
    assert_eq!(r.state.selected().unwrap().points, 8);
}
#[test]
fn collapsed_drop_outside_and_filtered_create() {
    let mut r = mount("triage-filter");
    click(&mut r, "inspector");
    assert!(r.presented("inspector-panel").is_none());
    let (x, y) = center(&r, "RUN-418");
    r.pointer_down(x, y);
    r.pointer_move(x, 20.);
    r.pointer_up(x, 20.);
    settle(&mut r);
    assert_eq!(r.state.selected().unwrap().lane, 1);
    hit(&mut r, "h");
    assert!(r.state.selected().is_none());
    hit(&mut r, "c");
    hit(&mut r, "Model cache eviction");
    key(&mut r, Key::Enter, false);
    assert_eq!(r.state.selected().unwrap().lane, 0);
    assert_eq!(r.state.visible().count(), 16);
    assert_eq!(r.presented_focus_key(), Some("RUN-428"));
    hit(&mut r, "]");
    assert_eq!(r.state.selected().unwrap().lane, 1);
    hit(&mut r, "[");
    assert_eq!(r.state.selected().unwrap().lane, 0);
}
#[test]
fn blur_saves_to_the_original_card() {
    let mut r = mount("board");
    click(&mut r, "title");
    hit(&mut r, "Pace queue");
    let (x, y) = center(&r, "RUN-419");
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert_eq!(r.state.selected().unwrap().id, 419);
    assert_eq!(
        r.state.issues().iter().find(|i| i.id == 418).unwrap().title,
        "Pace queue"
    );
    assert_eq!(r.state.selected().unwrap().title, "Batch clip masks");
}
#[test]
fn reduced_motion_reflows_without_travel() {
    let mut r = mount("board");
    r.set_system_reduced_motion(true);
    settle(&mut r);
    for id in ["triage-1", "clear", "inspector", "inspector"] {
        r.click(id);
        for _ in 0..8 {
            r.frame(1. / 120.);
            for e in r
                .elements()
                .into_iter()
                .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("RUN-")))
            {
                assert!(!e.flying && e.scale == 1., "{}", e.path);
                assert!(
                    (e.rect[0] + e.scrolled[0] - e.target[0]).abs() < 0.25,
                    "{}",
                    e.path
                );
            }
        }
        settle(&mut r)
    }
}
