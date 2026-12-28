//! The two GPU materials: Dither's ordered warp and Drafting's ruled grid. Neither reads a clock.
//! [`DropMotion`] integrates the warp's phase and asks the host for wakes, so a window with no
//! mounted field, without focus, or under Reduce Motion schedules nothing.
//!
//! Put a layer *before* the content, never on its parent: an element shader replaces all the
//! pixels in its subtree. Pass [`shaders`] to `App::prewarm_shaders`.
use crate::{Density, DirectionTheme, Paint, color::srgb};
use rune::{Color, El, ElementShader, ImageFilter, Live, Pixels, RendererKind, ShaderSpec, el};
use std::sync::LazyLock;

mod drop_zone;
pub use drop_zone::{DropMotion, ReactiveDropZone};

static WARP: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(include_str!("reactive_field/warp.wgsl")));
static GRID: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(include_str!("reactive_field/grid.wgsl")));

/// `[warp, grid]`.
pub fn shaders() -> [ShaderSpec; 2] {
    [WARP.clone(), GRID.clone()]
}

/// Subscribe to compilation changes in a view that presents field diagnostics.
pub fn status<S: 'static>(cx: &rune::Cx<S>) -> [rune::ShaderStatus; 2] {
    shaders().map(|spec| cx.shader_status(&spec))
}

/// The field's inks: its ground, the dots at rest, the dots lit, and the ignited rim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldInks {
    pub back: Color,
    pub dormant: Color,
    pub lit: Color,
    pub rim: Color,
}

impl FieldInks {
    pub fn of(dark: bool) -> Self {
        let [back, dormant, lit, rim] = if dark {
            [0x07090d, 0x0f1a24, 0x1a4a3a, 0xa3d9a5]
        } else {
            [0xf2f4f3, 0xdce4e0, 0x94c7b1, 0x13795b]
        }
        .map(srgb);
        Self { back, dormant, lit, rim }
    }
}

/// The control supplies its own fill and drives opacity on focus or hover.
pub(crate) fn warp_print(print: crate::material::Print) -> ElementShader {
    ElementShader::new(&*WARP)
        .uniform_f32(1.)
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

// One texel per cell, with the phase frozen. Tint and zoom still respond.
thread_local! {
    static DOTS: Pixels = {
        let mut rgba = Vec::with_capacity(400 * 104 * 4);
        for y in (-52..52).rev() {
            for x in -200..200 {
                rgba.extend([255, 255, 255, if mark(x, y, 0.) { 255 } else { 0 }]);
            }
        }
        Pixels::from_rgba(400, 104, rgba)
    };
}

fn layer() -> El {
    el().absolute(0., 0.).w_full().h_full().inert().a11y_hidden()
}

/// The warp's dots alone, still, in one ink. Small controls and the CPU renderer use this:
/// a list of rows must not each isolate a shader layer.
pub(crate) fn dots(ink: Color) -> El {
    layer().pixels_tile(&DOTS.with(Clone::clone), [1000., 260.]).image_filter(ImageFilter::Nearest).pixels_tint(ink)
}

/// The outer positional slot scopes the shader key even for siblings made in a loop.
fn slot(kind: &'static str, art: El) -> El {
    layer().child(art.key(kind))
}

/// [`warp_in`] in Dither Dark, for hosts without a [`Paint`].
pub fn warp(renderer: RendererKind, phase: &Live<f32>, lit: bool) -> El {
    let p = Paint::themed(DirectionTheme::Dither, true, Density::Standard, 1.);
    warp_in(p, renderer, phase, &Live::new(f32::from(lit)))
}

/// The ordered warp behind an instruction: its dots recede where the copy sits. `phase` is an
/// integrated angle, `edge` runs from the dormant ink (0) to the lit one (1).
pub fn warp_in(p: Paint, renderer: RendererKind, phase: &Live<f32>, edge: &Live<f32>) -> El {
    field(p, renderer, phase, edge, true)
}

/// The same warp at full strength everywhere, for a ground with nothing written on it.
pub fn warp_ground(p: Paint, renderer: RendererKind, phase: &Live<f32>) -> El {
    field(p, renderer, phase, &Live::new(0.), false)
}

pub(crate) fn field(p: Paint, renderer: RendererKind, phase: &Live<f32>, edge: &Live<f32>, reserve: bool) -> El {
    let inks = FieldInks::of(p.dark());
    // The field can burn brighter than a curtain directly beneath small text.
    let lit = if p.dark() { srgb(0x1e5c47) } else { inks.lit };
    let crest = if p.dark() { srgb(0x132634) } else { srgb(0xd2dcd7) };
    let art = if renderer.is_cpu() {
        layer().fill(inks.back).child(dots(crate::color::mix_srgb(crest, lit, edge.get())))
    } else {
        layer().fill(inks.back).shader(
            ElementShader::new(&*WARP)
                .uniform_f32(0.)
                .live_f32(phase)
                .live_f32(edge)
                .uniform_color(inks.back)
                .uniform_color(inks.dormant)
                .uniform_color(lit)
                .uniform_f32(f32::from(reserve))
                .uniform_color(crest),
        )
    };
    slot("warp", art)
}

/// Points between Drafting's rules.
pub const GRID_PITCH: f32 = 24.;
/// How much of the ink a rule lays down.
pub const GRID_INK: f32 = 0.055;

/// Drafting's ruled ground: one device pixel per rule on either renderer.
pub fn grid_in(p: Paint, renderer: RendererKind) -> El {
    let ink = p.text().alpha(GRID_INK);
    let art = if renderer.is_cpu() {
        ruled(p.hair, ink)
    } else {
        // Use an opaque source so the renderer cannot cull a low-alpha layer.
        layer().fill(p.spec.bg_window).shader(ElementShader::new(&*GRID).uniform_f32(GRID_PITCH).uniform_color(ink))
    };
    slot("grid", art)
}

fn ruled(hair: f32, ink: Color) -> El {
    thread_local! {
        static TILE: std::cell::RefCell<Option<(u32, Pixels)>> = const { std::cell::RefCell::new(None) };
    }
    let hair = if hair > 0. { hair } else { 1. };
    let pitch = (GRID_PITCH / hair).round().max(2.) as u32;
    let tile = TILE.with(|slot| match &mut *slot.borrow_mut() {
        Some((cached, tile)) if *cached == pitch => tile.clone(),
        empty => {
            let rgba = (0..pitch * pitch)
                .flat_map(|i| [255, 255, 255, if i < pitch || i % pitch == 0 { 255 } else { 0 }])
                .collect();
            let tile = Pixels::from_rgba(pitch, pitch, rgba);
            *empty = Some((pitch, tile.clone()));
            tile
        }
    });
    layer().pixels_tile(&tile, [pitch as f32 * hair; 2]).image_filter(ImageFilter::Nearest).pixels_tint(ink)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime, render::cpu_boot};

    fn paint_cpu(size: (u32, u32), view: impl Fn(RendererKind) -> El + 'static) -> Vec<u8> {
        let logical = (size.0 as f32, size.1 as f32);
        let mut rt = Runtime::new(view, |view, cx| view(cx.renderer_kind()), logical, Env::new(true, 1.));
        rt.set_renderer_kind(RendererKind::Cpu);
        rt.frame(0.);
        assert!(rt.next_wake().is_none(), "a still material asks for no frame");
        let scene = cpu_boot::Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, [0.; 4]);
        let mut buf = vec![0; (size.0 * size.1 * 4) as usize];
        cpu_boot::paint(&scene, &mut cpu_boot::Target::new(&mut buf, size.0, size.1), 1).unwrap();
        buf
    }

    #[test]
    fn signed_lattice_matches_reference() {
        for (t, expected) in [(0., 6177), (0.15, 7721), (0.3, 11442)] {
            let count: i32 = (-52..52).flat_map(|y| (-200..200).map(move |x| i32::from(mark(x, y, t)))).sum();
            assert!((count - expected).abs() <= 2, "{count} vs {expected}");
        }
    }

    #[test]
    fn the_cpu_warp_lights_up() {
        let spread = |lit| {
            let buf = paint_cpu((400, 104), move |r| el().size(400., 104.).child(warp(r, &Live::new(0.), lit)));
            let green = buf.as_chunks::<4>().0.iter().map(|px| px[1]);
            green.clone().max().unwrap() - green.min().unwrap()
        };
        let (rest, lit) = (spread(false), spread(true));
        assert!(rest > 10 && lit > rest * 2, "{rest} then {lit}");
    }

    #[test]
    fn grid_rules_are_one_pixel_on_an_even_pitch() {
        let buf = paint_cpu((96, 96), |r| {
            let p = Paint::themed(DirectionTheme::Drafting, false, Density::Standard, 1.);
            el().size(96., 96.).fill(Color::WHITE).child(grid_in(p, r))
        });
        let ruled: Vec<usize> = (0..96).filter(|x| buf[(12 * 96 + x) * 4] < 255).collect();
        assert_eq!(ruled, [0, 24, 48, 72]);
    }
}
