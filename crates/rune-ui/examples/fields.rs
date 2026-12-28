//! Headless material proof. Run with `--out target/fields --frames 4`.
#![forbid(unsafe_code)]
use rune::{App, AppSpec, Cx, El, ShaderStatus, Tx, col, el};
use rune_ui::{
    DirectionTheme, Paint,
    color::srgb,
    fonts,
    reactive_field::{self as field, DropMotion, ReactiveDropZone},
};
use std::cell::Cell;

struct State {
    motion: DropMotion,
    staged: usize,
    status: Cell<[ShaderStatus; 2]>,
    views: Cell<usize>,
}
const SIZE: (f32, f32) = (800., 550.);
fn view(s: &State, cx: &mut Cx<State>) -> El {
    s.status.set(field::shaders().map(|spec| cx.shader_status(&spec)));
    s.views.set(s.views.get() + 1);
    let theme = DirectionTheme::Dither;
    let p = Paint::from_cx_themed(cx, theme, Some(true), theme.recommended_density());
    let zone = ReactiveDropZone::new("intake", &s.motion, |s: &mut State| &mut s.motion)
        .extensions(&["PDF", "CSV", "XLSX"])
        .staged(s.staged)
        .build(p, cx, |s, _| s.staged += 1, |s, files, _| s.staged += files.len(), |s, _| s.staged = 0);
    let drafting = Paint::from_cx_themed(cx, DirectionTheme::Drafting, Some(true), p.density);
    col().w_full().h_full().padding(24.).gap(20.).fill(srgb(0x07090d)).child(zone)
        .child(el().w_full().h(208.).fill(drafting.spec.bg_panel).child(field::grid_in(drafting, cx.renderer_kind())))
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
    fn held_hover_only_changes_live_uniforms() {
        let mut rt = app().headless_runtime(SIZE, Env::new(true, 1.));
        rt.window_focus(true);
        for point in [(0., 0.), (100., 100.), (4., 4.)] {
            rt.pointer_move(point.0, point.1);
            for _ in 0..160 {
                rt.frame(1. / 120.);
            }
            let phase = rt.state.motion.phase().get();
            let views = rt.state.views.get();
            assert!(rt.state.motion.next_wake().is_some());
            for _ in 0..120 {
                rt.frame(1. / 60.);
            }
            assert_ne!(phase, rt.state.motion.phase().get());
            assert_eq!(rt.state.views.get(), views);
        }
        rt.window_focus(false);
        for _ in 0..120 {
            rt.frame(1. / 60.);
        }
        quiet(&rt);
    }
    #[test]
    fn reduced_hover_needs_no_clock() {
        let mut rt = app().headless_runtime(SIZE, Env::new(true, 1.));
        rt.window_focus(true);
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
        rt.window_focus(true);
        rt.frame(0.);
        let at = Some((100., 100.));
        rt.drag_files(vec!["sample.csv".into()], at);
        for _ in 0..90 {
            rt.frame(1. / 60.);
        }
        assert!(rt.elements().iter().any(|e| e.label.as_deref() == Some("Release to add files")));
        assert!(rt.state.motion.next_wake().is_some());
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
        gpu.runtime_mut().window_focus(true);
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
        assert_eq!(diff(&rest.bytes, &hover.bytes, 50, 330, 700, 160), 0, "hover escaped clip");
        assert_eq!(gpu.state().status.get(), [ShaderStatus::Ready; 2]);
        gpu.runtime_mut().set_renderer_kind(rune::RendererKind::Cpu);
        gpu.runtime_mut().invalidate();
        gpu.step_frames(40)?;
        let control = gpu.read_rgba_buffer()?;
        assert!(diff(&control.bytes, &hover.bytes, 40, 42, 220, 105) > 1000);
        Ok(())
    }
}
