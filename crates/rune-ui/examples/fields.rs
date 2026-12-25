//! Headless material proof. Run with `--out target/fields --frames 4`.
#![forbid(unsafe_code)]
use rune::{App, AppSpec, Cx, El, ShaderStatus, Tx, col, el, row};
use rune_ui::{
    DirectionTheme, Paint,
    color::srgb,
    fonts,
    reactive_field::{self as field, DropMotion, ReactiveDropZone},
};
use std::cell::Cell;

struct State {
    motion: DropMotion,
    point: rune::Live<[f32; 2]>,
    staged: usize,
    status: Cell<[ShaderStatus; 3]>,
    views: Cell<usize>,
}
const SIZE: (f32, f32) = (800., 550.);
fn view(s: &State, cx: &mut Cx<State>) -> El {
    s.status.set(field::shaders().map(|spec| cx.shader_status(&spec)));
    s.views.set(s.views.get() + 1);
    let theme = DirectionTheme::WarmPaper;
    let p = Paint::from_cx_themed(cx, theme, Some(true), theme.recommended_density());
    let zone = ReactiveDropZone::new("intake", &s.motion, |s: &mut State| &mut s.motion)
        .extensions(&["PDF", "CSV", "XLSX"])
        .staged(s.staged)
        .build(p, cx.renderer_kind(), |s, _| s.staged += 1, |s, files, _| s.staged += files.len(), |s, _| s.staged = 0);
    let panel = || el().grow(1.).h_full().clip_rounded(16.);
    col().w_full().h_full().padding(24.).gap(20.).fill(srgb(0x07090d)).child(zone).child(
        row()
            .w_full()
            .h(208.)
            .gap(20.)
            .child(panel().child(field::ink(cx.renderer_kind(), if s.staged == 0 { 0.52 } else { 0.8 })))
            .child(field::optical_surface(panel().key("optics"), cx.renderer_kind(), &s.point, p.reduced_motion)),
    )
}
fn app() -> App<State> {
    App::new(AppSpec {
        poll: Some(|s: &mut State, now, tx: &mut Tx| s.motion.tick(now, tx)),
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        ..AppSpec::new(
            "Fields",
            SIZE,
            || State {
                point: rune::Live::new([0.42, 0.34]),
                motion: DropMotion::default(),
                staged: 0,
                views: Cell::default(),
                status: Cell::default(),
            },
            view,
        )
    })
    .prewarm_shaders(field::shaders())
}
fn main() {
    if std::env::args().any(|a| a == "--out") {
        app().run();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime, tooling::HeadlessStepperConfig};
    fn quiet(rt: &Runtime<State>) {
        assert!(!rt.animating());
        assert!(!rt.live_pending());
        assert_eq!(rt.next_wake(), None);
        assert_eq!(rt.wake_deadline(), None);
    }
    #[test]
    fn held_hover_sleeps() {
        let mut rt = app().headless_runtime(SIZE, Env::new(true, 1.));
        for point in [(0., 0.), (100., 100.), (4., 4.)] {
            rt.pointer_move(point.0, point.1);
            for _ in 0..160 {
                rt.frame(1. / 120.);
            }
            quiet(&rt);
            let views = rt.state.views.get();
            for _ in 0..120 {
                rt.frame(1. / 12.);
                quiet(&rt);
            }
            assert_eq!(rt.state.views.get(), views);
        }
    }
    #[test]
    fn reduced_hover_needs_no_clock() {
        let mut rt = app().headless_runtime(SIZE, Env::new(true, 1.));
        rt.set_system_reduced_motion(true);
        rt.frame(0.);
        rt.frame(1.);
        assert!(rt.reduced_motion());
        quiet(&rt);
        rt.pointer_move(100., 100.);
        rt.frame(1. / 120.);
        assert_eq!(rt.next_wake(), None);
        assert_eq!(rt.wake_deadline(), None);
        let geometry = |rt: &Runtime<State>| rt.elements().into_iter().map(|e| (e.rect, e.scale)).collect::<Vec<_>>();
        let first = geometry(&rt);
        for _ in 0..30 {
            rt.frame(1. / 120.);
            assert_eq!(first, geometry(&rt));
        }
        quiet(&rt);
    }
    #[test]
    fn drop_and_keyboard_stage_without_submitting() {
        use rune::{Key, KeyEvent, Mods};
        let mut rt = app().headless_runtime(SIZE, Env::new(true, 1.));
        rt.frame(0.);
        let at = Some((100., 100.));
        rt.drag_files(vec!["sample.csv".into()], at);
        for _ in 0..90 {
            rt.frame(1. / 60.);
        }
        assert!(rt.elements().iter().any(|e| e.label.as_deref() == Some("Release to add files")));
        quiet(&rt);
        rt.drop_files(vec!["sample.csv".into()], at);
        rt.frame(1. / 60.);
        assert_eq!(rt.state.staged, 1);
        rt.frame(1.);
        let press = |rt: &mut Runtime<State>, key| {
            let ev = KeyEvent { key, mods: Mods::default() };
            rt.key(ev.clone());
            rt.frame(1. / 60.);
            let _released = rt.key_up(ev);
            rt.frame(1. / 60.);
        };
        press(&mut rt, Key::Tab);
        assert!(rt.elements().iter().any(|e| e.focused && e.key.as_deref() == Some("intake")));
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.staged, 2);
        press(&mut rt, Key::Tab);
        press(&mut rt, Key::Text(" ".into()));
        assert_eq!(rt.state.staged, 0);
    }
    #[test]
    #[ignore = "requires a real GPU; run with cargo test --example fields -- --ignored"]
    fn pipelines() -> Result<(), String> {
        let mut gpu = app().headless_stepper(HeadlessStepperConfig::default().size(SIZE.0, SIZE.1).scale(1.).fps(60.).settle_passes(0))?;
        // Disable only the diagnostic view replay, not the actual latching path.
        gpu.runtime_mut().check_live_only(false);
        gpu.step_frames(8)?;
        let rest = gpu.read_rgba_buffer()?;
        gpu.runtime_mut().pointer_move(200., 125.);
        gpu.step_frames(43)?;
        let zoomed = gpu.read_rgba_buffer()?;
        gpu.step_frames(32)?;
        let hover = gpu.read_rgba_buffer()?;
        eprintln!("status {:?}", gpu.state().status.get());
        let diff = |a: &[u8], b: &[u8], x: usize, y: usize, w: usize, h: usize| {
            (y..y + h).flat_map(|j| (x..x + w).map(move |i| (j * 800 + i) * 4)).filter(|&i| a[i..i + 3] != b[i..i + 3]).count()
        };
        assert!(diff(&rest.bytes, &hover.bytes, 40, 42, 220, 210) > 1000);
        assert!(diff(&zoomed.bytes, &hover.bytes, 40, 42, 220, 210) > 30, "phase froze after zoom");
        quiet(gpu.runtime());
        gpu.runtime_mut().pointer_move(500., 410.);
        gpu.step_frames(75)?;
        let a = gpu.read_rgba_buffer()?;
        let views = gpu.state().views.get();
        gpu.runtime_mut().pointer_move(720., 461.);
        gpu.step_frames(2)?;
        let b = gpu.read_rgba_buffer()?;
        assert_eq!(views, gpu.state().views.get());
        assert!(diff(&a.bytes, &b.bytes, 430, 320, 300, 180) > 5000);
        gpu.runtime_mut().click("intake");
        gpu.step_frames(70)?;
        let c = gpu.read_rgba_buffer()?;
        assert!(diff(&b.bytes, &c.bytes, 60, 340, 300, 100) > 5000);
        assert_eq!(gpu.state().status.get(), [ShaderStatus::Ready; 3]);
        gpu.runtime_mut().set_renderer_kind(rune::RendererKind::Cpu);
        gpu.runtime_mut().invalidate();
        gpu.step_frames(40)?;
        let control = gpu.read_rgba_buffer()?;
        for (x, y, w, h) in [(40, 42, 220, 105), (45, 275, 310, 160), (430, 275, 300, 160)] {
            assert!(diff(&control.bytes, &c.bytes, x, y, w, h) > 1000, "unchanged shader at {x},{y}");
        }
        Ok(())
    }
}
