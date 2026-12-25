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
fn guarded_halt_and_escape() {
    let mut rt = mount("alarm");
    rt.click("lag-action");
    rt.frame(0.02);
    assert!(rt.presented("approve").is_some());
    rt.click("approve");
    rt.frame(0.02);
    assert!(rt.presented("approve").is_some());
    tick(&mut rt, 1.);
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Default::default(),
    });
    rt.frame(0.02);
    rt.settle_all();
    rt.frame(0.02);
    assert!(rt.presented("approve").is_none());
    rt.click("lag-action");
    rt.frame(0.02);
    rt.click("approve");
    rt.frame(0.02);
    assert!(rt.presented("approve").is_some());
    tick(&mut rt, 5.);
    rt.click("approve");
    rt.frame(0.02);
    rt.settle_all();
    rt.frame(0.02);
    assert!(rt.presented("lag-action").is_none());
}
#[test]
fn pinned_tail_releases_and_rejoins() {
    let mut rt = mount("logs");
    tick(&mut rt, 0.);
    assert_eq!(rt.scroll_at_bottom("tail-0"), Some(true));
    let n = rt
        .elements()
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("event-")))
        .count();
    assert!((10..100).contains(&n), "{n}");
    tick(&mut rt, 1.);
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
fn scene_matrix_has_live_content() {
    use rune_ui::DirectionTheme::*;
    let spec = spec();
    for theme in [
        EvangelionNerv,
        HardwareSpecimen,
        BraunFunctionalism,
        LiveDither,
        SwissTypographic,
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
                    "rest" => "journal",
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
    tick(&mut rt, 0.);
    tick(&mut rt, 1.);
    let visible = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text)
        .filter(|t| t.contains("shard="))
        .collect::<Vec<_>>();
    assert!(
        !visible.is_empty() && visible.iter().all(|v| v.contains("fsync")),
        "{visible:?}"
    );
}
