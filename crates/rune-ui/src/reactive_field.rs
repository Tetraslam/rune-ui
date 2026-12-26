//! Clockless materials. Put these inert layers *before* the content, never on its parent:
//! an element shader replaces all the pixels in its subtree. Pass [`shaders`] to
//! `App::prewarm_shaders`. Without isolation the same subtree is the CPU artwork.
use crate::{Density, DirectionTheme, Paint, color::mix_srgb};
use rune::{El, ElementShader, ImageFilter, Live, Pixels, RendererKind, ShaderSpec, el};
use std::sync::LazyLock;

mod drop_zone;
pub use drop_zone::{DropMotion, ReactiveDropZone};

// Keep the interactive family indices stable for field diagnostics.
macro_rules! family {
    ($name:ident, $($source:literal),+) => {
        static $name: LazyLock<ShaderSpec> = LazyLock::new(|| {
            ShaderSpec::new(concat!(include_str!("reactive_field/stock.wgsl"), $("\n", include_str!(concat!("reactive_field/", $source, ".wgsl")),)+))
        });
    };
}
family!(WARP, "warp", "grain_gradient", "cyanotype");
family!(INK, "ink", "watercolor_wash", "riso", "vellum_gold");
// The light entry point owns the interactive branch. Add the stock dispatch
// at assembly time so prewarming the field also compiles the cornice and LCD.
static LIGHT: LazyLock<ShaderSpec> = LazyLock::new(|| {
    let entry = include_str!("reactive_field/light.wgsl").replacen(
        '{',
        "{
    if (rune_param(0u) == 3.0) { return art_deco(input); }
    if (rune_param(0u) == 4.0) { return dmg_lcd(input); }",
        1,
    );
    ShaderSpec::new([
        include_str!("reactive_field/stock.wgsl"),
        include_str!("reactive_field/lens_atmosphere.wgsl"),
        include_str!("reactive_field/aero_aurora.wgsl"),
        include_str!("reactive_field/art_deco.wgsl"),
        include_str!("reactive_field/dmg_lcd.wgsl"),
        &entry,
    ].join("\n"))
});

pub fn shaders() -> [ShaderSpec; 3] {
    [WARP.clone(), INK.clone(), LIGHT.clone()]
}

#[derive(Clone, Copy)]
pub(crate) enum Stock { Grain, Blueprint, Wash, Riso, Gold, Lens, Aurora, Cornice, DmgLcd }

impl Stock {
    pub(crate) fn shader(self, dark: bool) -> ElementShader {
        let (family, mode) = match self {
            Self::Grain => (&WARP, 1.),
            Self::Blueprint => (&WARP, 2.),
            Self::Wash => (&INK, 1.),
            Self::Riso => (&INK, 2.),
            Self::Gold => (&INK, 3.),
            Self::Lens => (&LIGHT, 1.),
            Self::Aurora => (&LIGHT, 2.),
            Self::Cornice => (&LIGHT, 3.),
            Self::DmgLcd => (&LIGHT, 4.),
        };
        ElementShader::new(&**family).uniform_f32(mode).uniform_f32(f32::from(dark))
    }
}

/// The control supplies its own fill and drives opacity on focus or hover.
pub(crate) fn warp_print(print: crate::material::Print) -> ElementShader {
    ElementShader::new(&*WARP)
        .uniform_f32(3.)
        .uniform_f32(0.)
        .uniform_f32(print.strength)
        .uniform_color(print.ink)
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
            let coverage = if ink {
                0.58 + 0.18 * (u * 18. + v * 3.).sin() + 0.18 * (v * 15. - u * 3.).cos() + grain / 100.
            } else {
                let d = (u - 0.42) * 1.2 + v - 0.34 + (u - 0.5).powi(2);
                0.16 * (1. - v) + 0.8 * (-32. * d * d - (u - 0.42).powi(2) * 9.).exp()
            };
            rgba.extend([255, 255, 255, (coverage * 255.) as u8]);
        }
    }
    Pixels::from_rgba(320, 128, rgba)
}
fn layer() -> El {
    el().absolute(0., 0.).w_full().h_full().inert().a11y_hidden()
}

/// Subscribe to compilation changes in a view that presents field diagnostics.
pub fn status<S: 'static>(cx: &rune::Cx<S>) -> [rune::ShaderStatus; 3] {
    shaders().map(|spec| cx.shader_status(&spec))
}

// Compatibility for the standalone fields example. Apps should supply the actual paint.
fn default_paint() -> Paint {
    Paint::themed(DirectionTheme::LiveDither, true, Density::Standard, 1.)
}

/// The outer positional slot scopes the shader key even for siblings made in a loop.
fn slot(kind: &'static str, art: El) -> El {
    layer().child(art.key(kind))
}

pub fn warp(renderer: RendererKind, phase: &Live<f32>, lit: bool) -> El {
    warp_in(default_paint(), renderer, phase, &Live::new(f32::from(lit)))
}

/// Ordered warp. Phase is an integrated angle; edge follows the rim envelope.
pub fn warp_in(p: Paint, renderer: RendererKind, phase: &Live<f32>, edge: &Live<f32>) -> El {
    let back = p.spec.bg_card;
    let bold = p.theme == DirectionTheme::LiveDither;
    let dormant = mix_srgb(back, p.text(), if bold { 0.095 } else { 0.048 });
    let lit = mix_srgb(back, p.accent(), if bold { 0.29 } else { 0.12 });
    let mask = layer()
        .pixels_tile(&DOTS.with(Clone::clone), [1000., 260.])
        .image_filter(ImageFilter::Nearest)
        .pixels_tint(mix_srgb(dormant, lit, edge.get()));
    let base = layer().fill(back).child(mask);
    slot(
        "warp",
        if renderer.is_cpu() {
            base
        } else {
            base.shader(
                ElementShader::new(&*WARP).uniform_f32(0.)
                    .live_f32(phase)
                    .live_f32(edge)
                    .uniform_color(back)
                    .uniform_color(dormant)
                    .uniform_color(lit),
            )
        },
    )
}
pub fn ink(renderer: RendererKind, progress: f32) -> El {
    ink_in(default_paint(), renderer, progress)
}

/// Reveal pigment over the caller's ground, never over a synthetic opaque sheet.
pub fn ink_in(p: Paint, renderer: RendererKind, progress: f32) -> El {
    let t = progress.clamp(0., 1.);
    let base = layer().child(layer().pixels(&PAPER.with(Clone::clone)).pixels_tint(p.accent()).opacity(t));
    slot(
        "ink",
        if renderer.is_cpu() {
            base
        } else {
            base.shader(
                ElementShader::new(&*INK).uniform_f32(0.)
                    .uniform_f32(t)
                    .uniform_color(p.accent())
                    .uniform_color(p.spec.bg_panel),
            )
        },
    )
}
pub fn light(renderer: RendererKind, point: &Live<[f32; 2]>) -> El {
    light_in(default_paint(), renderer, point)
}

pub fn light_in(p: Paint, renderer: RendererKind, point: &Live<[f32; 2]>) -> El {
    let back = mix_srgb(p.spec.bg_panel, p.accent(), if p.dark() { 0.08 } else { 0.44 });
    let tint = mix_srgb(p.accent(), rune::Color::WHITE, 0.32);
    let base = layer().fill(back).child(layer().pixels(&SOFTBOX.with(Clone::clone)).pixels_tint(tint));
    slot(
        "light",
        if renderer.is_cpu() {
            base
        } else {
            base.shader(ElementShader::new(&*LIGHT).uniform_f32(0.).live_vec2(point).uniform_color(back).uniform_color(tint))
        },
    )
}

pub fn optical_surface(host: El, renderer: RendererKind, point: &Live<[f32; 2]>, reduced_motion: bool) -> El {
    optical_surface_in(default_paint().with_reduced_motion(reduced_motion), host, renderer, point)
}

/// Crossfade to a fixed softbox on exit. Path bindings chain with caller handlers
/// (including their transaction flags) rather than replacing them.
pub fn optical_surface_in(p: Paint, host: El, renderer: RendererKind, point: &Live<[f32; 2]>) -> El {
    let rest = light_in(p, renderer, &Live::new([0.42, 0.34]));
    let host = host.child(rest);
    if p.reduced_motion || renderer.is_cpu() {
        return host;
    }
    let point = point.clone();
    let (enter, leave) = crate::interact::hover_curves(p);
    host.hover_group_pointer()
        .hover_motion(enter, leave)
        .child(light_in(p, renderer, &point).group_opacity(0., 1.))
        .bind_path(move |_, patch| {
            let point = point.clone();
            patch.on_pointer_move_any(move |ev, tx| {
                point.set([(ev.x / ev.w.max(1.)).clamp(0., 1.), (ev.y / ev.h.max(1.)).clamp(0., 1.)]);
                tx.live_only();
            });
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime, render::cpu_boot};

    #[test]
    fn zero_ink_siblings_leave_every_pixel_untouched() {
        let mut rt = Runtime::new(
            (),
            |_, _| {
                el().size(120., 64.)
                    .fill(rune::Color::WHITE)
                    .children((0..2).map(|_| ink(RendererKind::Cpu, 0.)))
            },
            (120., 64.),
            Env::new(false, 1.),
        );
        rt.set_renderer_kind(RendererKind::Cpu);
        rt.frame(0.);
        let scene = cpu_boot::Scene::new(&rt.instances, &rt.text.atlas, &rt.images, (120, 64), [0.; 4]);
        let mut buf = vec![0; 120 * 64 * 4];
        cpu_boot::paint(&scene, &mut cpu_boot::Target::new(&mut buf, 120, 64), 1).unwrap();
        assert!(buf.iter().all(|&channel| channel == 255));
    }

    #[test]
    fn optics_chain_the_host_pointer_observer() {
        let mut rt = Runtime::new(
            (false, Live::new([0., 0.])),
            |state, _| {
                let host = el()
                    .key("host")
                    .size(120., 64.)
                    .on_pointer_move_local(|s: &mut (bool, Live<[f32; 2]>), _, _| s.0 = true);
                optical_surface(host, RendererKind::Gpu, &state.1, false)
            },
            (120., 64.),
            Env::new(false, 1.),
        );
        rt.frame(0.);
        rt.pointer_move(60., 32.);
        rt.frame(0.02);
        assert!(rt.state.0);
        assert_eq!(rt.state.1.get(), [0.5, 0.5]);
    }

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
