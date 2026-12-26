//! Clockless window stocks. The source art doubles as the CPU fallback.
use crate::{
    color::srgb,
    material::{self, Print, Texture},
    reactive_field::Stock,
    theme::{Atmosphere, Paint},
};
use rune::{El, Live, Pixels, RendererKind, el};

fn plane() -> El {
    el().absolute(0., 0.).w_full().h_full().inert().a11y_hidden()
}

/// Renderer-agnostic callers keep the complete unshaded source.
pub fn layer(p: Paint) -> Option<El> {
    layer_for(p, RendererKind::Cpu)
}

/// Use `cx.renderer_kind()` when known. The stock shaders generate their own
/// pixels; only software rendering needs a bitmap in the source subtree.
pub fn layer_for(p: Paint, renderer: RendererKind) -> Option<El> {
    let print = |texture, strength| {
        if renderer.is_cpu() {
            material::overlay(Print::new(texture, p.spec.accent, strength), p.hair, 0.)
        } else {
            None
        }
    };
    let art = match p.spec.atmosphere {
        Atmosphere::None => return None,
        Atmosphere::DmgLcd => {
            let (reflection, strength) = if p.dark() { (p.spec.ink, 0.04) } else { (srgb(0xffffd8), 0.13) };
            plane()
                .fill(p.spec.bg_window)
                .children(renderer.is_cpu().then(|| {
                    plane().radial_gradient([0., 0.], 0.85, [(0., reflection.alpha(strength)), (1., reflection.alpha(0.))])
                        .children(lcd_cells(p))
                }))
                .shader(Stock::DmgLcd.shader(p.dark()))
        }
        Atmosphere::Cornice => plane()
            .fill(p.spec.bg_window)
            .children(renderer.is_cpu().then(|| cornice(p)))
            .shader(Stock::Cornice.shader(p.dark())),
        Atmosphere::Wash => wash(p).shader(Stock::Wash.shader(p.dark())),
        Atmosphere::GrainField => plane()
            .gradient(p.spec.accent.alpha(0.13), p.spec.bg_window.alpha(0.))
            .children(print(Texture::Dither, 0.055))
            .shader(Stock::Grain.shader(p.dark())),
        Atmosphere::Aurora => plane()
            .gradient(p.spec.bg_window, p.spec.bg_sidebar)
            .shader(Stock::Aurora.shader(p.dark())),
        Atmosphere::Risograph => print(Texture::Halftone, 0.08)
            .map_or_else(|| plane().fill(p.spec.accent.alpha(0.01)), |dots| plane().child(dots))
            .shader(Stock::Riso.shader(p.dark()).uniform_f32(0.)),
        Atmosphere::Cyanotype => plane()
            .fill(p.spec.bg_window)
            .children(print(Texture::Grid, 0.85))
            .shader(Stock::Blueprint.shader(p.dark())),
        Atmosphere::VellumGold => gold(p, false, &Live::new([0.34, 0.22])),
        Atmosphere::Bokashi => {
            let sky = srgb(if p.dark() { 0x060a12 } else { 0x123f68 });
            let horizon = srgb(if p.dark() { 0x4379a6 } else { 0xd39946 });
            plane().child(el().w_full().h(216.).linear_gradient(
                std::f32::consts::PI,
                [
                    (0., sky.alpha(if p.dark() { 0.52 } else { 0.24 })),
                    (0.46, sky.alpha(0.04)),
                    (0.66, horizon.alpha(0.23)),
                    (1., horizon.alpha(0.)),
                ],
            ))
        }
        Atmosphere::WindowLight => {
            let sun = srgb(if p.dark() { 0x8acaff } else { 0xffefbc });
            plane()
                .radial_gradient(
                    [0.12, 0.04],
                    0.85,
                    [
                        (0., sun.alpha(if p.dark() { 0.42 } else { 0.95 })),
                        (0.42, sun.alpha(if p.dark() { 0.10 } else { 0.52 })),
                        (1., sun.alpha(0.)),
                    ],
                )
                .children(renderer.is_cpu().then(|| window_light(p)))
                .shader(Stock::Lens.shader(p.dark()))
        }
    };
    Some(art.key("atmosphere").inert().a11y_hidden())
}

// Match the shader's integer pitch instead of stretching a three-point tile at high DPI.
fn lcd_cells(p: Paint) -> Option<El> {
    let (pitch, scale) = if p.hair <= 0.8 { (4., 1.25) } else { (3., 1.) };
    let tile = material::tile(Texture::Lcd, scale)?;
    Some(plane()
        .pixels_tile(&tile, [pitch * p.hair; 2])
        .image_filter(rune::ImageFilter::Nearest)
        .pixels_tint(p.spec.accent.alpha(if p.dark() { 0.035 } else { 0.065 })))
}

// Cache just the corner masks at 2x. A stretched window bitmap would turn
// the fans into ellipses and soften the double rules on long windows.
fn cornice(p: Paint) -> El {
    thread_local! {
        static FANS: [Pixels; 4] = std::array::from_fn(|corner| {
            let mut rgba = vec![255; 320 * 320 * 4];
            let smooth = |v: f32| {
                let t = v.clamp(0., 1.);
                t * t * (3. - 2. * t)
            };
            for y in 0..320 {
                for x in 0..320 {
                    let u = (x as f32 + 0.5) / 2.;
                    let v = (y as f32 + 0.5) / 2.;
                    let r = u.hypot(v);
                    let edge = u.min(v);
                    let step = edge.max((u.max(v) - 12.).min(edge + 6.));
                    let d = (step - 9.).abs().min((step - 12.).abs());
                    let glint = smooth((0.85 - d) / 0.7) * (0.24 + 0.14 * (0.08 * r).cos());
                    let fan = 0.5 + 0.5 * (32. * v.atan2(u)).cos();
                    let rays = smooth((r - 12.) / 16.) * (0.035 * fan + 0.065 * fan.powi(12));
                    let col = if corner & 1 == 0 { x } else { 319 - x };
                    let row = if corner & 2 == 0 { y } else { 319 - y };
                    rgba[(row * 320 + col) * 4 + 3] = (255. * smooth((160. - r) / 136.) * (rays + glint)) as u8;
                }
            }
            Pixels::from_rgba(320, 320, rgba)
        });
    }
    plane().children((0..4).map(|i| {
        let (l, t) = (i & 1 == 0, i & 2 == 0);
        el().pin(l.then_some(0.), t.then_some(0.), (!l).then_some(0.), (!t).then_some(0.))
            .size(160., 160.)
            .pixels_fit(&FANS.with(|fans| fans[i].clone()), rune::SurfaceFit::Fill)
            .pixels_tint(p.spec.border_strong)
    }))
}

pub(crate) fn gold(p: Paint, initial: bool, point: &Live<[f32; 2]>) -> El {
    plane().fill(p.spec.bg_panel).border(1.5, p.spec.border_strong).shader(
        Stock::Gold
            .shader(p.dark())
            .uniform_f32(f32::from(initial))
            .live_vec2(point),
    )
}

// The source subtree is built even with GPU isolation. Keep fallback washes
// analytical rather than rasterizing four noise textures on first paint.
fn wash(p: Paint) -> El {
    let inks = if p.dark() {
        [0x2d6658, 0xc99442, 0xa84232]
    } else {
        [0x24507e, 0xc48029, 0xb33e23]
    };
    let pool = |center, ink| {
        let color = srgb(ink);
        plane().radial_gradient(
            center,
            0.32,
            [
                (0., color.alpha(0.28)),
                (0.68, color.alpha(0.04)),
                (1., color.alpha(0.)),
            ],
        )
    };
    plane()
        .gradient(srgb(inks[0]).alpha(0.09), srgb(inks[2]).alpha(0.05))
        .child(pool([0., 0.], inks[0]))
        .child(pool([0.84, 0.], inks[1]))
        .child(pool([0.17, 1.], inks[2]))
        .child(pool([1., 0.89], inks[0]))
}

// Project the window into a sheared coordinate frame. The penumbra widens
// away from the sill, so the mullion shadows lose definition down the page.
fn window_light(p: Paint) -> El {
    thread_local! {
        static PANE: Pixels = {
            // Skip fully transparent scanlines below the sill.
            let mut rgba = vec![255; 256 * 160 * 4];
            for y in 0..160 {
                let v = y as f32 / 160.;
                let spread = 0.023 + 0.065 * v;
                let pane = |d: f32, width: f32| {
                    let t = ((width + spread - d.abs()) / (2. * spread)).clamp(0.,1.);
                    t*t*(3.-2.*t)
                };
                let row = pane(v - 0.065, 0.14) + pane(v - 0.39, 0.135);
                if row == 0. && v > 0.21 + 0.041 + spread {
                    for pixel in rgba[y * 1024..(y + 1) * 1024].as_chunks_mut::<4>().0 {
                        pixel[3] = 0;
                    }
                    continue;
                }
                for x in 0..256 {
                    let u = x as f32 / 256. - 0.44 * v;
                    let col = pane(u - 0.075, 0.097) + pane(u - 0.31, 0.105);
                    let orb = |x: f32, y: f32, r: f32| {
                        let dx = (u + 0.44 * v - x) * 1.6_f32;
                        let dy = v - y;
                        if dx.abs().max(dy.abs()) >= r + spread { 0. } else { pane(dx.hypot(dy), r) }
                    };
                    let bloom = 0.18 * orb(0.49, 0.14, 0.041) + 0.12 * orb(0.56, 0.21, 0.024);
                    let transmission = (row*col*(1.-v).powi(2) + bloom).clamp(0.,1.);
                    rgba[(y * 256 + x) * 4 + 3] = (255.*transmission) as u8;
                }
            }
            Pixels::from_rgba(256,160,rgba)
        };
    }
    let beam = if p.dark() {
        srgb(0x8acaff).alpha(0.15)
    } else {
        srgb(0xfff2cc).alpha(0.68)
    };
    plane()
        .pixels_fit(&PANE.with(Clone::clone), rune::SurfaceFit::Fill)
        .surface_anchor(rune::Align::Start, rune::Align::Start)
        .pixels_tint(beam)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn an_atmosphere_is_drawn_exactly_where_the_direction_has_one() {
        let mut drawn = 0;
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.0);
                assert_eq!(
                    layer(p).is_some(),
                    p.spec.atmosphere != Atmosphere::None,
                    "{}",
                    theme.id()
                );
                drawn += usize::from(layer(p).is_some());
            }
        }
        assert_eq!(drawn, 20);
    }

    #[test]
    fn every_stock_has_visible_cpu_art() {
        use rune::{Env, RendererKind, Runtime, render::cpu_boot};
        for theme in DirectionTheme::VANGUARD.iter().copied() {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 1.);
                if p.spec.atmosphere == Atmosphere::None {
                    continue;
                }
                let mut rt = Runtime::new(
                    p,
                    |&p, cx| {
                        el().size(320., 200.)
                            .fill(p.spec.bg_window)
                            .children(layer_for(p, cx.renderer_kind()))
                    },
                    (320., 200.),
                    Env::new(dark, 1.),
                );
                rt.set_renderer_kind(RendererKind::Cpu);
                rt.frame(0.);
                assert!(rt.next_wake().is_none(), "{theme:?} {dark}");
                let scene = cpu_boot::Scene::new(&rt.instances, &rt.text.atlas, &rt.images, (320, 200), [0.; 4]);
                let mut buf = vec![0; 320 * 200 * 4];
                // Match the host’s CPU fallback: render isolated sources unshaded.
                cpu_boot::paint(&scene.degraded(true), &mut cpu_boot::Target::new(&mut buf, 320, 200), 1).unwrap();
                assert!(
                    buf.as_chunks::<4>().0.iter().any(|px| px != &buf[..4]),
                    "{theme:?} {dark}"
                );
            }
        }
    }

    #[test]
    #[ignore = "requires hardware Vulkan"]
    fn stocks_are_ready_and_idle() -> Result<(), String> {
        use crate::reactive_field::shaders;
        use DirectionTheme::*;
        use rune::{App, AppSpec, ShaderStatus, tooling::HeadlessStepperConfig};
        let spec = AppSpec::new(
            "Window stocks",
            (640., 400.),
            || (LiveDither, false),
            |&(theme, dark), cx| {
                let p = Paint::themed(theme, dark, Density::Standard, 1.25);
                el().size(640., 400.)
                    .fill(p.spec.bg_window)
                    .children(layer_for(p, cx.renderer_kind()))
            },
        );
        let mut gpu = App::new(spec).prewarm_shaders(shaders()).headless_stepper(
            HeadlessStepperConfig::default()
                .size(640., 400.)
                .scale(1.25)
                .settle_passes(0),
        )?;
        let info = gpu.gpu().adapter.get_info();
        assert_eq!(format!("{:?}", info.backend), "Vulkan");
        assert_ne!(format!("{:?}", info.device_type), "Cpu");
        eprintln!("{}", info.name);
        for (theme, family) in [
            (LiveDither, 0),
            (Blueprint, 0),
            (Painterly, 1),
            (RisographZine, 1),
            (IlluminatedManuscript, 1),
            (Lens, 2),
            (FrutigerAero, 2),
            (ArtDeco, 2),
            (GameBoyDmg, 2),
        ] {
            for dark in [false, true] {
                gpu.runtime_mut().update(move |state, _| *state = (theme, dark));
                gpu.step_frames(4)?;
                let status = gpu.inner.renderer.shader_status(&gpu.gpu().device, &shaders()[family]);
                assert_eq!(status, ShaderStatus::Ready, "{theme:?}");
                let frame = gpu.read_rgba_buffer()?;
                assert!(frame.bytes.as_chunks::<4>().0.iter().any(|px| px != &frame.bytes[..4]));
                let rt = gpu.runtime();
                assert!(
                    !rt.animating() && !rt.live_pending() && rt.next_wake().is_none() && rt.wake_deadline().is_none()
                );
                eprintln!("{theme:?} dark={dark} {status:?} idle");
            }
        }
        gpu.finish()
    }
}
