//! Clockless materials. Put these inert layers *before* the content, never on its parent:
//! an element shader replaces all the pixels in its subtree. Pass [`shaders`] to
//! `App::prewarm_shaders`. Without isolation the same subtree is the CPU artwork.
use crate::color::srgb;
use rune::{El, ElementShader, ImageFilter, Live, Pixels, RendererKind, ShaderSpec, el};
use std::sync::LazyLock;

mod drop_zone;
pub use drop_zone::{DropMotion, ReactiveDropZone};

static WARP: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(include_str!("reactive_field/warp.wgsl")));
static INK: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(include_str!("reactive_field/ink.wgsl")));
static LIGHT: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(include_str!("reactive_field/light.wgsl")));

pub fn shaders() -> [ShaderSpec; 3] {
    [WARP.clone(), INK.clone(), LIGHT.clone()]
}

fn mark(cx: i32, cy: i32, t: f32) -> bool {
    let mut rank = 0;
    for j in 0..3 {
        let (x, y) = ((cx >> j) & 1, (cy >> j) & 1);
        rank = rank * 4 + 2 * (x ^ y) + y;
    }
    let start = |c: i32| 0.003 * ((c as f32 + 0.5) * 2.5 + 0.5);
    let (mut x, mut y) = (start(cx), start(cy));
    for i in 1..=5 {
        let i = i as f32;
        x += (0.6 / i) * (2.5 * i * y + t).cos();
        y += (0.6 / i) * (1.5 * i * x + t).cos();
    }
    let a = 0.15 / (t - y - x).sin().abs().max(0.001);
    let q = ((a - 0.02) / 0.98).clamp(0., 1.);
    q * q * (3. - 2. * q) + rank as f32 / 64. >= 1.
}

// A bounded whole-field mask, one texel per signed cell. Freeze phase on CPU;
// tint and optical zoom still respond without uploading another texture.
thread_local! {
    static DOTS: Pixels = {
        let mut rgba=Vec::with_capacity(400*104*4);
        for y in (-52..52).rev() {
            for x in -200..200 {
                rgba.extend([255,255,255,if mark(x,y,0.) {255} else {0}]);
            }
        }
        Pixels::from_rgba(400,104,rgba)
    };
    static SOFTBOX: Pixels = wash(false);
    static PAPER: Pixels = wash(true);
}

fn wash(ink: bool) -> Pixels {
    let mut rgba = Vec::with_capacity(320 * 128 * 4);
    for y in 0..128 {
        for x in 0..320 {
            let (u, v) = (x as f32 / 320., y as f32 / 128.);
            let grain = ((x * 73 + y * 41 + x * y * 7) % 17) as f32 - 8.;
            let color = if ink {
                let pool = 0.5 + 0.22 * (u * 18. + v * 3.).sin() + 0.21 * (v * 15. - u * 3.).cos();
                [18. + 54. * pool + grain, 52. + 95. * pool + grain, 82. + 75. * pool + grain]
            } else {
                let d = (u - 0.42) * 1.2 + v - 0.34 + (u - 0.5).powi(2);
                let shine = (-32. * d * d).exp() * (-(u - 0.42).powi(2) * 9.).exp();
                [26. + 90. * shine, 60. - 28. * v + 123. * shine, 91. - 48. * v + 133. * shine]
            };
            rgba.extend(color.map(|c| c as u8));
            rgba.push(255);
        }
    }
    Pixels::from_rgba(320, 128, rgba)
}
fn layer() -> El {
    el().absolute(0., 0.).w_full().h_full().inert().a11y_hidden()
}

/// Ordered warp. `phase` is an integrated angle in radians, never wall time.
pub fn warp(renderer: RendererKind, phase: &Live<f32>, lit: bool) -> El {
    let mask = layer().pixels(&DOTS.with(Clone::clone)).image_filter(ImageFilter::Nearest).pixels_tint(srgb(if lit {
        0x1a4a3a
    } else {
        0x0f1a24
    }));
    let base = layer().key("warp").fill(srgb(0x07090d)).child(mask);
    if renderer.is_cpu() {
        return base;
    }
    base.shader(ElementShader::new(&*WARP).live_f32(phase).uniform_f32(f32::from(lit)))
}

/// Reveal against normalized progress (scroll, hover or a finite timeline).
pub fn ink(renderer: RendererKind, progress: f32) -> El {
    let t = progress.clamp(0., 1.);
    let base = layer().key("ink").fill(srgb(0xf6edd6)).child(layer().pixels(&PAPER.with(Clone::clone)).opacity(t));
    if renderer.is_cpu() {
        return base;
    }
    base.shader(ElementShader::new(&*INK).uniform_f32(t))
}

/// Softbox on a curved face. Normalized pointer coordinates, local to the host.
pub fn light(renderer: RendererKind, point: &Live<[f32; 2]>) -> El {
    let base = layer().key("light").pixels(&SOFTBOX.with(Clone::clone));
    if renderer.is_cpu() {
        return base;
    }
    base.shader(ElementShader::new(&*LIGHT).live_vec2(point))
}

/// Apply to the hit owner before adding labels. The shader is its first child.
pub fn optical_surface(host: El, renderer: RendererKind, point: &Live<[f32; 2]>, reduced_motion: bool) -> El {
    let point = point.clone();
    let host = host.child(light(renderer, &point));
    if reduced_motion || renderer.is_cpu() {
        return host;
    }
    host.on_pointer_move_any(move |ev, tx| {
        point.set([(ev.x / ev.w.max(1.)).clamp(0., 1.), (ev.y / ev.h.max(1.)).clamp(0., 1.)]);
        tx.live_only();
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime, render::cpu_boot};

    #[test]
    fn signed_lattice_matches_reference() {
        for (t, expected) in [(0., 6177), (0.15, 7721), (0.3, 11442)] {
            let count: i32 = (-52..52).flat_map(|y| (-200..200).map(move |x| i32::from(mark(x, y, t)))).sum();
            assert!((count - expected).abs() <= 2, "{count} vs {expected}");
        }
    }
    #[test]
    fn cpu_painter_gets_three_nonuniform_fields() {
        let mut rt = Runtime::new(
            (),
            |_, cx| {
                let renderer = cx.renderer_kind();
                rune::col()
                    .size(400., 312.)
                    .child(el().size(400., 104.).child(warp(renderer, &Live::new(0.), true)))
                    .child(el().size(400., 104.).child(ink(renderer, 0.6)))
                    .child(el().size(400., 104.).child(light(renderer, &Live::new([0.4, 0.3]))))
            },
            (400., 312.),
            Env::new(true, 1.),
        );
        rt.set_renderer_kind(RendererKind::Cpu);
        rt.frame(0.);
        let scene = cpu_boot::Scene::new(&rt.instances, &rt.text.atlas, &rt.images, (400, 312), [0.; 4]);
        let mut buf = vec![0; 400 * 312 * 4];
        cpu_boot::paint(&scene, &mut cpu_boot::Target::new(&mut buf, 400, 312), 1).unwrap();
        for band in buf.as_chunks::<{ 400 * 104 * 4 }>().0 {
            let green = band.as_chunks::<4>().0.iter().map(|p| p[1]);
            assert!(green.clone().max().unwrap() - green.min().unwrap() > 25);
        }
    }
}
