#![forbid(unsafe_code)]
use rune::{Env, Key, KeyEvent, Runtime};
use telemetry::{App, spec};

fn mount(name: &str) -> Runtime<App> {
    let spec = spec();
    let mut s = (spec.init)();
    let (_, scene) = spec
        .scenes
        .iter()
        .find(|(id, _)| *id == name)
        .unwrap_or_else(|| panic!("missing scene {name}"));
    scene(&mut s);
    let mut rt = Runtime::new(s, spec.view, spec.size, Env::new(true, 2.));
    rt.frame(0.);
    rt.settle_all();
    rt.frame(0.02);
    rt
}
fn tick(rt: &mut Runtime<App>, at: f64) {
    let poll = spec().poll.unwrap_or_else(|| panic!("missing poll hook"));
    rt.update(|s, tx| {
        poll(s, at, tx);
    });
    rt.frame(0.04);
}
#[test]
fn hold_requires_continuous_pressure_then_a_visible_lock() {
    for reduced in [false, true] {
        let mut rt = telemetry::app().headless_runtime((1280., 800.), Env::new(true, 1.25));
        spec()
            .scenes
            .iter()
            .find(|(id, _)| *id == "decision")
            .unwrap()
            .1(&mut rt.state);
        rt.set_system_reduced_motion(reduced);
        rt.frame(0.);
        rt.settle_all();
        rt.frame(0.02);
        let [x, y, w, h] = rt.presented("approve").unwrap().0;
        let (x, y) = (x + w / 2., y + h / 2.);
        rt.pointer_down(x, y);
        rt.frame(0.);
        rt.frame(0.549);
        rt.pointer_up(x, y);
        rt.frame(0.);
        rt.frame(0.2);
        assert!(rt.presented("approve").is_some());
        // Escape cancels both the fill and the 40 ms lock before confirmation.
        for held in [0.25, 0.56] {
            rt.pointer_down(x, y);
            rt.frame(0.);
            rt.frame(held);
            rt.key(KeyEvent {
                key: Key::Escape,
                mods: Default::default(),
            });
            rt.pointer_up(x, y);
            rt.frame(0.);
            rt.frame(0.8);
            rt.settle_all();
            rt.frame(0.);
            assert!(rt.presented("lag-action").is_some());
            if rt.presented("approve").is_none() {
                rt.click("lag-action");
                rt.frame(0.);
                rt.settle_all();
                rt.frame(0.);
            }
        }
        rt.pointer_down(x, y);
        rt.frame(0.);
        rt.frame(0.551);
        rt.frame(0.038);
        assert!(rt.presented("approve").is_some());
        rt.frame(0.003);
        rt.pointer_up(x, y);
        rt.frame(0.);
        rt.settle_all();
        rt.frame(0.);
        assert!(rt.presented("approve").is_none());
        assert!(rt.presented("lag-action").is_none());
    }
}
#[test]
fn replay_sleeps_on_pause() {
    for name in ["rest", "logs"] {
        let mut rt = telemetry::app().headless_runtime((1280., 800.), Env::new(true, 1.5));
        spec().scenes.iter().find(|(id, _)| *id == name).unwrap().1(&mut rt.state);
        rt.frame(0.);
        rt.settle_all();
        rt.frame(0.02);
        assert!(rt.next_wake().is_none());
        rt.click("play");
        rt.frame(0.1);
        assert!(rt.next_wake().is_some());
        rt.click("play");
        rt.frame(0.1);
        rt.settle_all();
        rt.frame(0.02);
        assert!(rt.next_wake().is_none());
    }
}
#[test]
fn pinned_tail_releases_and_rejoins() {
    let mut rt = mount("logs");
    rt.click("play");
    tick(&mut rt, 0.);
    assert_eq!(rt.scroll_at_bottom("tail-0"), Some(true));
    let n = rt
        .elements()
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("event-")))
        .count();
    assert!((10..100).contains(&n), "{n}");
    tick(&mut rt, 1.06);
    assert!(rt.presented("event-10029").is_some());
    rt.pointer_move(440., 410.);
    rt.wheel(440., 410., 260.);
    rt.frame(0.016);
    assert_eq!(rt.scroll_at_bottom("tail-0"), Some(false));
    let offset = rt.scroll_offset_f64("tail-0");
    tick(&mut rt, 2.);
    assert_eq!(offset, rt.scroll_offset_f64("tail-0"));
    assert!(rt.presented("jump").is_some());
    let [x, y, w, h] = rt.presented("jump").unwrap().0;
    rt.pointer_down(x + w / 2., y + h / 2.);
    rt.pointer_up(x + w / 2., y + h / 2.);
    rt.frame(0.05);
    assert_eq!(rt.scroll_at_bottom("tail-0"), Some(true));
    rt.click("tab-Error");
    rt.frame(0.05);
    assert!(rt.presented("tail-1").is_some());
}
#[test]
fn tracks_stay_aligned_through_collapse() {
    let mut rt = mount("waterfall");
    let ruler = rt.presented("ruler").unwrap().0;
    let path = rt.presented("critical-path").unwrap().0;
    assert!((path[0] - ruler[0]).abs() < 1. && (path[2] - ruler[2]).abs() < 1.);
    for i in 0..22 {
        let rect = rt.presented(&format!("track-{i}")).unwrap().0;
        assert!((rect[0] - ruler[0]).abs() < 1., "{rect:?} {ruler:?}");
    }
    let [x, y, w, _] = rt.presented("track-12").unwrap().0;
    rt.pointer_move(x + w / 2., y + 10.);
    rt.frame(0.02);
    assert!(
        rt.elements()
            .iter()
            .filter(|e| e.key.as_deref() == Some("crosshair"))
            .count()
            >= 22
    );
    rt.click("track-12");
    rt.frame(0.02);
    rt.key(KeyEvent {
        key: Key::Left,
        mods: Default::default(),
    });
    rt.frame(0.02);
    assert!(rt.presented("track-13").is_none());
    assert!(rt.presented("track-16").is_some());
}
#[test]
fn scenes_and_navigation() {
    let mut rt = mount("rest");
    assert!(rt.presented("lag-action").is_none());
    assert!(rt.presented("journal").is_some());
    rt.click("trace");
    rt.frame(0.02);
    assert!(rt.presented("ruler").is_some());
    assert!(mount("decision").presented("deny").is_some());
}

#[test]
fn resting_fleet_shows_the_entire_replicator_row() {
    for &theme in rune_ui::DirectionTheme::VANGUARD {
        for dark in [false, true] {
            let mut rt = telemetry::app().headless_runtime((1280., 800.), Env::new(dark, 2.));
            rt.state.appearance(theme, dark);
            rt.frame(0.);
            rt.settle_all();
            rt.frame(0.02);
            let row = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("replicator") && !e.exiting)
                .unwrap_or_else(|| panic!("{theme:?} dark={dark}: missing replicator"));
            assert!(
                row.rect[3] > 0. && row.visible[3] >= row.rect[3] - 0.5,
                "{theme:?} dark={dark}: {:?} vs {:?}",
                row.visible,
                row.rect
            );
        }
    }
}

#[test]
fn scene_matrix_has_live_content() {
    use rune_ui::DirectionTheme::*;
    let spec = spec();
    for theme in [
        EvangelionNerv,
        HardwareSpecimen,
        BraunFunctionalism,
        LiveDither,
        SwissTypographic,
        Lens,
        IlluminatedManuscript,
        Blueprint,
        RetroWin95,
    ] {
        for dark in [false, true] {
            for (id, scene) in spec.scenes {
                let mut s = (spec.init)();
                s.appearance(theme, dark);
                scene(&mut s);
                let mut rt = Runtime::new(s, spec.view, spec.size, Env::new(dark, 2.));
                rt.frame(0.);
                rt.frame(0.02);
                let key = match *id {
                    "rest" => "replicator",
                    "alarm" => "lag-action",
                    "decision" => "approve",
                    "waterfall" => "track-12",
                    "logs" => "event-9999",
                    _ => unreachable!(),
                };
                let [x, y, w, h] = rt.presented(key).unwrap().0;
                assert!(
                    x >= 0. && y >= 0. && w > 0. && h > 0. && x + w <= 1281. && y + h <= 801.,
                    "{theme:?} dark={dark} {id} {key} {x} {y} {w} {h}"
                );
            }
        }
    }
}
#[test]
fn slash_filters_live_and_historical_events() {
    let mut rt = mount("rest");
    rt.update(|s, tx| {
        assert!(spec().on_key.unwrap()(
            s,
            &KeyEvent {
                key: Key::Text("/".into()),
                mods: Default::default()
            },
            tx
        ));
    });
    rt.frame(0.02);
    rt.frame(0.02);
    rt.paste("FSYNC");
    rt.frame(0.02);
    rt.click("play");
    tick(&mut rt, 0.);
    tick(&mut rt, 1.06);
    let visible = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text)
        .filter(|t| t.contains(" · ") && t.contains("lsn="))
        .collect::<Vec<_>>();
    assert!(
        !visible.is_empty() && visible.iter().all(|v| v.contains("fsync")),
        "{visible:?}"
    );
}

#[test]
fn decision_contrast_across_vanguard() {
    let spec = spec();
    let scene = spec
        .scenes
        .iter()
        .find(|(id, _)| *id == "decision")
        .unwrap()
        .1;
    let mut failed = Vec::new();
    for &theme in rune_ui::DirectionTheme::VANGUARD {
        for dark in [true, false] {
            let mut s = (spec.init)();
            s.appearance(theme, dark);
            scene(&mut s);
            let mut rt = Runtime::new(s, spec.view, spec.size, Env::new(dark, 1.5));
            rt.frame(0.);
            rt.settle_all();
            rt.frame(0.02);
            for issue in rt.a11y_audit_with(&rune::A11yAuditOptions::all()) {
                if matches!(issue.rule, rune::A11yAuditRule::LowTextContrast) {
                    failed.push(format!("{theme:?} {dark} {issue:?}"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn trace_link_opens_the_sample_and_reports_the_actual_error() {
    let mut rt = mount("logs");
    rt.click("trace-9994");
    rt.frame(0.02);
    assert!(rt.presented("track-9994").is_some());
    let elements = rt.elements();
    for value in ["ERROR", "240 ms", "edge-gateway"] {
        assert!(
            elements.iter().any(|e| e.text.as_deref() == Some(value)),
            "{value}"
        );
    }
    rt.click("tab-overview");
    rt.frame(0.02);
    rt.click("trace");
    rt.frame(0.02);
    assert!(rt.presented("track-12").is_some());
}
