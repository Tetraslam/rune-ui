use crate::Result;
use rune::{
    App, AppSpec, Color, Cx, El, Live, RendererKind, ShaderStatus, el,
    tooling::headless::{HeadlessStepperConfig, RgbaFrame},
};
use rune_ui::{Density, DirectionTheme, Paint, atmosphere, reactive_field as field};

// Three rounded 128x96 hosts on black, 32pt apart: the Dither warp, then the
// Drafting grid in each appearance. Black gutters expose any escaped pixel.
const PANELS: [&str; 3] = ["warp", "grid light", "grid dark"];
struct Fields {
    phase: Live<f32>,
    edge: Live<f32>,
}
/// The grid is transparent, so it needs the direction's own window behind it.
fn grid_ground(host: El, renderer: RendererKind, dark: bool) -> El {
    let p = Paint::themed(DirectionTheme::Drafting, dark, Density::Standard, 1.);
    host.fill(p.spec.bg_window)
        .children(atmosphere::layer_for(p, renderer))
}
fn view(s: &Fields, cx: &mut Cx<Fields>) -> El {
    let renderer = cx.renderer_kind();
    let host = |i: f32| {
        el().absolute(16. + 160. * i, 16.)
            .size(128., 96.)
            .radius(24.)
            .clip_rounded(24.)
    };
    let p = Paint::themed(DirectionTheme::Dither, true, Density::Standard, 1.);
    el().size(480., 128.)
        .fill(Color::BLACK)
        .child(host(0.).child(field::warp_in(p, renderer, &s.phase, &s.edge)))
        .child(grid_ground(host(1.).key("light"), renderer, false))
        .child(grid_ground(host(2.).key("dark"), renderer, true))
}
/// Signed distance in points from a panel's rounded edge, and which panel.
fn panel(x: u32, y: u32, scale: f32) -> (usize, f32) {
    let (px, py) = ((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
    let i = (px / 160.).floor();
    let dx = ((px - i * 160. - 80.).abs() - 40.).max(0.);
    let dy = ((py - 64.).abs() - 24.).max(0.);
    (i as usize, dx.hypot(dy) - 24.)
}
/// One device pixel per rule, `GRID_PITCH` snapped to the device, from the host's corner.
fn ruled(frame: &RgbaFrame, i: usize, scale: f32) -> Result {
    let pitch = (field::GRID_PITCH * scale).round() as u32;
    let left = ((16. + 160. * i as f32) * scale).round() as u32;
    let top = (16. * scale).round() as u32;
    let (w, h) = ((128. * scale) as u32, (96. * scale) as u32);
    // Probe between rules in the third cell, clear of the rounded corners.
    let clear = 2 * pitch + pitch / 2;
    let paper = frame.pixel(left + clear, top + clear);
    let across = (1..w - 1).map(|x| (x, frame.pixel(left + x, top + clear)));
    let down = (1..h - 1).map(|y| (y, frame.pixel(left + clear, top + y)));
    for (axis, at, pixel) in across
        .map(|(x, p)| ("x", x, p))
        .chain(down.map(|(y, p)| ("y", y, p)))
    {
        if (pixel != paper) != at.is_multiple_of(pitch) {
            return Err(format!(
                "{} rule at {axis}={at}px, expected 1px every {pitch}px",
                PANELS[i]
            ));
        }
    }
    Ok(())
}
pub fn proof(scale: f32) -> Result {
    let app = App::new(AppSpec::new(
        "fields",
        (480., 128.),
        || Fields {
            phase: Live::new(0.),
            edge: Live::new(0.),
        },
        view,
    ))
    .prewarm_shaders(field::shaders());
    let mut s = app.headless_stepper(
        HeadlessStepperConfig::default()
            .size(480., 128.)
            .scale(scale)
            .settle_passes(0),
    )?;
    let info = s.gpu().adapter.get_info();
    println!("adapter={info:?}");
    if format!("{:?}", info.backend) != "Vulkan" || format!("{:?}", info.device_type) == "Cpu" {
        return Err("hardware Vulkan required".into());
    }
    s.runtime_mut().check_live_only(false);
    s.step_frames(4)?;
    for (family, shader) in field::shaders().into_iter().enumerate() {
        // The pinned stepper compiles synchronously but does not flush status
        // to Runtime like a window host. Query the compiling renderer directly.
        let status = s.inner.renderer.shader_status(&s.gpu().device, &shader);
        if !matches!(status, ShaderStatus::Ready) {
            return Err(format!("[SHADER_NOT_READY] family={family} {status:?}"));
        }
    }
    // A static grid has no live uniform to invalidate its unshaded startup frame.
    s.runtime_mut().invalidate();
    s.step_frame()?;
    let mut errors = vec![];
    let mut before = s.read_rgba_buffer()?;
    let mut first = [None; 3];
    let mut varied = [false; 3];
    let mut bleed = 0;
    for y in 0..before.height {
        for x in 0..before.width {
            let (i, distance) = panel(x, y, scale);
            let pixel = before.pixel(x, y);
            if distance * scale > 1. {
                bleed += usize::from(pixel != Some([0, 0, 0, 255]));
            } else if distance < -4. && i < PANELS.len() {
                varied[i] |= *first[i].get_or_insert(pixel) != pixel;
            }
        }
    }
    println!("rest Ready varied={varied:?} bleed={bleed}");
    if bleed > 0 {
        errors.push(format!("rest bleed={bleed}"));
    }
    for (name, varied) in PANELS.into_iter().zip(varied) {
        if !varied {
            errors.push(format!("{name} drew a flat field"));
        }
    }
    for i in [1, 2] {
        if let Err(e) = ruled(&before, i, scale) {
            errors.push(e);
        }
    }
    // Phase and rim are live uniforms: each must repaint the warp without a
    // rebuild or relayout, and never touch the static grids beside it.
    for name in ["warp phase", "warp edge"] {
        let rt = s.runtime_mut();
        let stats = (rt.stats.rebuilds, rt.stats.relayouts);
        rt.update(|state, tx| {
            if name == "warp phase" {
                state.phase.set(0.1875);
            } else {
                state.edge.set(1.);
            }
            tx.live_only()
        });
        s.step_frame()?;
        let after = s.read_rgba_buffer()?;
        let rt = s.runtime();
        let delta = (rt.stats.rebuilds - stats.0, rt.stats.relayouts - stats.1);
        let (mut changed, mut escaped) = (0, 0);
        for y in 0..after.height {
            for x in 0..after.width {
                if after.pixel(x, y) != before.pixel(x, y) {
                    let (i, distance) = panel(x, y, scale);
                    if i == 0 && distance * scale <= 1. {
                        changed += 1;
                    } else {
                        escaped += 1;
                    }
                }
            }
        }
        let report = format!(
            "{name} changed={changed} escaped={escaped} rebuilds={} relayouts={}",
            delta.0, delta.1
        );
        println!("{report}");
        if changed == 0 || escaped > 0 || delta != (0, 0) {
            errors.push(report);
        }
        before = after;
    }
    s.finish()?;
    if errors.is_empty() {
        workspace_drift(scale)
    } else {
        Err(errors.join("; "))
    }
}

/// Exercise the real shell and poll path, not just the isolated shader uniforms.
fn workspace_drift(scale: f32) -> Result {
    let mut s = rune_ui_showcase::app().headless_stepper(
        HeadlessStepperConfig::default().size(1120., 700.).scale(scale).settle_passes(0),
    )?;
    s.runtime_mut().check_live_only(false);
    s.runtime_mut().update(|app, tx| {
        app.set_theme(DirectionTheme::Dither);
        app.dark = Some(true);
        tx.instant();
    });
    s.runtime_mut().window_focus(true);
    s.step_frames(60)?;
    let [x, y, w, h] = s.runtime().presented("compose").ok_or("missing compose button")?.0;
    for (name, point, speed) in [
        ("drift", (780., 100.), 0.2),
        ("lit", (x + w / 2., y + h / 2.), 0.6),
    ] {
        s.runtime_mut().pointer_move(point.0, point.1);
        s.step_frames(60)?;
        let before = s.read_rgba_buffer()?;
        let stats = (s.runtime().stats.rebuilds, s.runtime().stats.relayouts);
        let phase = s.state().dither_phase.get();
        s.step_frames(15)?;
        let after = s.read_rgba_buffer()?;
        let rt = s.runtime();
        let delta = (rt.stats.rebuilds - stats.0, rt.stats.relayouts - stats.1);
        // Empty sidebar below navigation, clear of controls and their transitions.
        let mut changed = 0;
        for y in (380. * scale) as u32..(540. * scale) as u32 {
            for x in 0..(200. * scale) as u32 {
                changed += usize::from(before.pixel(x, y) != after.pixel(x, y));
            }
        }
        let rate = s.state().dither_rate;
        let report = format!("workspace {name} rate={rate:.3} changed={changed} rebuilds={} relayouts={}", delta.0, delta.1);
        println!("{report}");
        if (rate - speed).abs() > 0.02 || s.state().dither_phase.get() == phase || changed < 10 || delta != (0, 0) {
            return Err(report);
        }
    }
    s.runtime_mut().window_focus(false);
    s.step_frames(30)?;
    let phase = s.state().dither_phase.get();
    s.step_frames(10)?;
    if s.state().dither_phase.get() != phase || s.runtime().next_wake().is_some() {
        return Err("workspace clock did not park on blur".into());
    }
    s.finish()
}
#[test]
fn panels_are_separated_by_gutters() {
    for scale in [1., 1.25, 1.5, 2.] {
        let at = |x: f32, y: f32| panel((x * scale) as u32, (y * scale) as u32, scale);
        for i in 0..3 {
            let (hit, inside) = at(80. + 160. * i as f32, 64.);
            assert!(hit == i && inside < -4.);
        }
        assert!(at(159., 64.).1 > 1. && at(17., 17.).1 > 1.);
    }
}
