use crate::Result;
use rune::{
    App, AppSpec, Color, Cx, El, ElementShader, Live, ShaderStatus, el,
    tooling::headless::HeadlessStepperConfig,
};
use rune_ui::reactive_field as field;
// reactive_field packs stock.wgsl and the following draw-wide branches
// into three pipelines. Ready proves compilation; draw each branch too.
const STOCKS: [(&str, usize, f32); 9] = [
    ("grain_gradient", 0, 1.),
    ("cyanotype", 0, 2.),
    ("watercolor_wash", 1, 1.),
    ("riso", 1, 2.),
    ("vellum_gold", 1, 3.),
    ("lens_atmosphere", 2, 1.),
    ("aero_aurora", 2, 2.),
    ("art_deco", 2, 3.),
    ("dmg_lcd", 2, 4.),
];
fn stock_origin(i: usize) -> (f32, f32) {
    // Reserve the fourth-row center slot for the scalar ink reference.
    let slot = if i >= 7 { i + 1 } else { i };
    (
        16. + (slot % 3) as f32 * 160.,
        144. + (slot / 3) as f32 * 128.,
    )
}
struct Fields {
    phase: Live<f32>,
    point: Live<[f32; 2]>,
    ink: Live<f32>,
}
fn view(s: &Fields, cx: &mut Cx<Fields>) -> El {
    let renderer = cx.renderer_kind();
    let host = |i: f32| {
        el().absolute(16. + 160. * i, 16.)
            .size(128., 96.)
            .radius(24.)
            .clip_rounded(24.)
    };
    let specs = field::shaders();
    // The Folio control below uses scalar progress. Exercise the same pipeline
    // with a live uniform here so all three animation paths must bypass layout.
    let p = rune_ui::Paint::themed(
        rune_ui::DirectionTheme::LiveDither,
        true,
        rune_ui::Density::Standard,
        1.,
    );
    let ink = ElementShader::new(&specs[1])
        .uniform_f32(0.)
        .live_f32(&s.ink)
        .uniform_color(p.accent())
        .uniform_color(p.spec.bg_panel);
    let mut root = el()
        .size(480., 640.)
        .fill(Color::BLACK)
        .child(host(0.).child(field::warp(renderer, &s.phase, true)))
        .child(host(1.).child(el().size(128., 96.).fill(Color::WHITE).shader(ink)))
        .child(
            host(1.)
                .absolute(176., 400.)
                .child(field::ink_in(p, renderer, 0.6)),
        )
        .child(field::optical_surface(host(2.), renderer, &s.point, false));
    for (i, (_, family, mode)) in STOCKS.into_iter().enumerate() {
        let (x, y) = stock_origin(i);
        root = root.child(
            el().absolute(x, y)
                .size(128., 96.)
                .fill(Color::BLACK)
                .shader(
                    ElementShader::new(&specs[family])
                        .uniform_f32(mode)
                        .uniform_f32(0.),
                ),
        );
    }
    root
}
pub fn proof(scale: f32) -> Result {
    let app = App::new(AppSpec::new(
        "fields",
        (480., 640.),
        || Fields {
            phase: Live::new(0.),
            point: Live::new([0.2, 0.2]),
            ink: Live::new(0.),
        },
        view,
    ))
    .prewarm_shaders(field::shaders());
    let mut s = app.headless_stepper(
        HeadlessStepperConfig::default()
            .size(480., 640.)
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
    let mut before = s.read_rgba_buffer()?;
    println!("stock Ready (shared WGSL)");
    let mut errors = vec![];
    for (i, (name, _, _)) in STOCKS.into_iter().enumerate() {
        let (x, y) = stock_origin(i);
        let [l, t, r, b] = super::pixels::crop([x + 4., y + 4., 120., 88.], &before, 0., scale)?;
        let first = before.pixel(l as u32, t as u32);
        let varied = (t..b).any(|y| (l..r).any(|x| before.pixel(x as u32, y as u32) != first));
        if !varied {
            errors.push(format!("{name} flat stock output"));
        }
        if name == "dmg_lcd" {
            // The bottom-right corner lies outside the glass highlight. Every pitch
            // must contain one gap row and one gap column, even at fractional DPI.
            let pitch = if scale >= 1.25 { 4 } else { 3 };
            let edge = pitch * 3;
            if r - l < edge || b - t < edge {
                return Err("LCD probe too small".into());
            }
            let sample = |x: usize, y: usize| before.pixel((r - edge + x) as u32, (b - edge + y) as u32);
            let mut gaps = 0;
            for y in 0..2 * pitch {
                for x in 0..2 * pitch {
                    let pixel = sample(x, y);
                    if pixel != sample(x + pitch, y) || pixel != sample(x, y + pitch) {
                        return Err("LCD grid pitch drift".into());
                    }
                    gaps += usize::from(pixel.is_some_and(|rgba| rgba[0] < 192));
                }
            }
            if gaps != 4 * (2 * pitch - 1) {
                errors.push(format!("LCD grid has {gaps} gap pixels in four cells"));
            }
        }
        // Sample the black gutter around each stock, including the last row.
        let [left, top, right, bottom] =
            super::pixels::crop([x - 4., y - 4., 136., 104.], &before, 0., scale)?;
        let mut bleed = 0;
        for row in top..bottom {
            for col in left..right {
                let dx = (col as f32 + 0.5) / scale - x;
                let dy = (row as f32 + 0.5) / scale - y;
                if (!(-1.0..=129.0).contains(&dx) || !(-1.0..=97.0).contains(&dy))
                    && before.pixel(col as u32, row as u32) != Some([0, 0, 0, 255])
                {
                    bleed += 1;
                }
            }
        }
        if bleed > 0 {
            errors.push(format!("{name} bleed={bleed}"));
        }
        println!("{name} Ready varied={varied} bleed={bleed}");
    }
    for (i, name) in ["warp", "ink", "light"].into_iter().enumerate() {
        let rt = s.runtime_mut();
        let stats = (rt.stats.rebuilds, rt.stats.relayouts);
        match i {
            0 => rt.update(|state, tx| {
                state.phase.set(0.1875);
                tx.live_only()
            }),
            1 => rt.update(|state, tx| {
                state.ink.set(0.6);
                tx.live_only()
            }),
            _ => rt.pointer_move(336. + 0.8 * 128., 16. + 0.8 * 96.),
        }
        s.step_frame()?;
        let after = s.read_rgba_buffer()?;
        if i == 1 {
            // The live probe must reproduce the production scalar field.
            let [l, t, r, b] = super::pixels::crop([200., 40., 80., 48.], &after, 0., scale)?;
            let offset = (384. * scale).round() as usize;
            if (t..b).any(|y| {
                (l..r).any(|x| {
                    after.pixel(x as u32, y as u32) != after.pixel(x as u32, (y + offset) as u32)
                })
            }) {
                errors.push("live ink differs from scalar field".to_string());
            }
        }
        let rt = s.runtime();
        let delta = (rt.stats.rebuilds - stats.0, rt.stats.relayouts - stats.1);
        let (mut changed, mut bleed) = (0, 0);
        // Interactive uniforms must never invalidate any stock below the probes.
        let stocks = (128. * scale).round() as usize * after.width as usize * 4;
        if before.bytes[stocks..] != after.bytes[stocks..] {
            errors.push(format!("{name} changed static stocks"));
        }
        for y in 0..(128. * scale) as u32 {
            for x in 0..after.width {
                let px = (x as f32 + 0.5) / scale;
                let py = (y as f32 + 0.5) / scale;
                let panel = (px / 160.).floor();
                let dx = ((px - panel * 160. - 80.).abs() - 40.).max(0.);
                let dy = ((py - 64.).abs() - 24.).max(0.);
                let dist = dx.hypot(dy) - 24.;
                let a = after.pixel(x, y);
                let b = before.pixel(x, y);
                if dist * scale > 1. && (a != Some([0, 0, 0, 255]) || b != Some([0, 0, 0, 255])) {
                    bleed += 1
                }
                if dist < 0. && panel as usize == i && a != b {
                    changed += 1
                }
            }
        }
        let report = format!(
            "{name} Ready changed={changed} bleed={bleed} rebuilds={} relayouts={}",
            delta.0, delta.1
        );
        println!("{report}");
        if changed == 0 || bleed > 0 || delta != (0, 0) {
            errors.push(report)
        }
        before = after;
    }
    let gpu = s.gpu().clone();
    s.finish()?;
    // The isolated fixtures above establish clip geometry and phase. Also
    // verify each dedicated Folio shader studio scene and live optical pointer response.
    let specs = field::shaders();
    let ws = rune_ui::WorkspaceState::from_env(rune_ui::DirectionTheme::TufteDataInk, false);
    let style = ws.theme.spec(ws.dark.unwrap_or(false)).surface_style;
    for (scene, key, spec) in [
        ("intake", "warp", &specs[0]),
        ("ink", "ink", &specs[1]),
        ("optical", "light", &specs[2]),
    ] {
        let mut folio = rune_ui_folio::app().headless_stepper_with_gpu(
            gpu.clone(),
            HeadlessStepperConfig::default()
                .scene(scene)
                .size(1280., 800.)
                .scale(scale)
                .settle_passes(0),
        )?;
        folio.runtime_mut().check_live_only(false);
        folio.step_frames(4)?;
        let key = specimen_key(key, style);
        if folio.runtime().presented(key).is_none()
            || !matches!(
                folio
                    .inner
                    .renderer
                    .shader_status(&folio.gpu().device, spec),
                ShaderStatus::Ready
            )
        {
            errors.push(format!(
                "[SHADER_NOT_READY] folio {scene}/{key} missing or not ready"
            ));
            folio.finish()?;
            continue;
        }
        if key == "light" {
            let rect = folio
                .runtime()
                .presented("light")
                .ok_or("missing optical surface")?
                .0;
            let [x, y, w, h] = rect;
            folio.runtime_mut().pointer_move(x + 0.2 * w, y + 0.2 * h);
            folio.step_frames(4)?;
            let before = folio.read_rgba_buffer()?;
            let rt = folio.runtime_mut();
            let stats = (rt.stats.rebuilds, rt.stats.relayouts);
            rt.pointer_move(x + 0.8 * w, y + 0.8 * h);
            folio.step_frame()?;
            let after = folio.read_rgba_buffer()?;
            let rt = folio.runtime();
            let delta = (rt.stats.rebuilds - stats.0, rt.stats.relayouts - stats.1);
            let [l, t, r, b] = super::pixels::crop(rect, &after, 0., scale)?;
            let mut changed = 0;
            for y in t..b {
                for x in l..r {
                    if before.pixel(x as u32, y as u32) != after.pixel(x as u32, y as u32) {
                        changed += 1
                    }
                }
            }
            let report = format!(
                "folio light changed={changed} rebuilds={} relayouts={}",
                delta.0, delta.1
            );
            println!("{report}");
            if changed == 0 || delta != (0, 0) {
                errors.push(report)
            }
        }
        folio.finish()?;
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

fn specimen_key(key: &str, style: rune_ui::SurfaceStyle) -> &str {
    // The classic drop zone deliberately mounts a bevel instead of warp.
    // Still require renderer readiness and the isolated warp draw above.
    if key == "warp" && style == rune_ui::SurfaceStyle::BevelClassic {
        "zone"
    } else {
        key
    }
}

#[test]
fn only_classic_intake_has_a_static_face() {
    use rune_ui::SurfaceStyle::*;
    assert_eq!(specimen_key("warp", BevelClassic), "zone");
    assert_eq!(specimen_key("ink", BevelClassic), "ink");
    assert_eq!(specimen_key("warp", StudioLit), "warp");
}
