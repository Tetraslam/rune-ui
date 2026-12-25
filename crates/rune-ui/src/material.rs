//! Printed and physical materials: paper tooth, laid lines, an ordered-dither field, drafting
//! grids, LCD cells, pinstripes, halftone, brushed metal, pigment mottling.
//!
//! Each [`Texture`] is a coverage function evaluated analytically into device pixels (so it is
//! crisp at any display scale) and stored as a seamless alpha tile. A surface lays the tile over
//! its fill with [`overlay`], tinted in one ink at one strength, so the same tile serves every
//! direction and both appearances. Tiles are built once per `(texture, scale)` and cached.

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{Color, El, ImageFilter, Pixels, el};

/// A seamless surface texture, drawn as ink coverage over a fill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Texture {
    /// Nothing: the fill alone.
    #[default]
    None,
    /// Paper tooth: fine, even luminance grain.
    Grain,
    /// Cold-pressed cotton with a raking light across the hollows.
    Rag,
    /// Washi: grain with sparse long fibres.
    Fiber,
    /// Laid paper: close horizontal wires with a faint chain line.
    Laid,
    /// Book cloth: a plain weave.
    Linen,
    /// An 8×8 Bayer ordered dither of a slow noise field.
    Dither,
    /// A clockless 2.5-point ordered warp over a field’s existing fill.
    Warp,
    /// Drafting grid: fine lines every 8 points, a heavier one every fifth.
    Grid,
    /// A dot at every 12-point intersection.
    Dots,
    /// Horizontal raster lines, one in three.
    Scanline,
    /// A reflective LCD's cell gaps, three points apart.
    Lcd,
    /// One-pixel horizontal pinstripes, every other row.
    Pinstripe,
    /// A one-pixel 50% checkerboard: the System 7 desktop.
    Checker,
    /// A 45° halftone screen.
    Halftone,
    /// Registered spot inks on light or opaque black stock.
    Overprint { dark: bool },
    /// 45° hatching.
    Hatch,
    /// Brushed aluminium: long horizontal streaks.
    Brushed,
    /// Uneven riso coverage: clumped stipple.
    Stipple,
    /// Pigment pooling: soft low-frequency mottling.
    Blotch,
    /// Woodgrain: slow wavering rings along the plank.
    Woodgrain,
    /// Wide 45° warning bands.
    Hazard,
    /// Terrazzo chips.
    Terrazzo,
    /// A dotted rule: lay it on an element one or two points tall.
    DotRule,
    /// A dashed rule, likewise.
    DashRule,
    /// A pen line drawn twice by hand along the top of the tile: lay it on an element six
    /// points tall. The two passes wander apart and cross, as a marker's do.
    Scribble,
    /// [`Self::Scribble`] by another hand, so two parallel edges do not wobble in step.
    ScribbleAlt,
    /// [`Self::Scribble`] turned upright, down the tile's leading edge.
    ScribbleV,
    /// [`Self::ScribbleAlt`] turned upright.
    ScribbleVAlt,
}

impl Texture {
    /// The tile's edge in points. Every pattern repeats exactly at this period.
    const fn tile(self) -> f32 {
        match self {
            Self::None => 1.0,
            Self::Checker | Self::Pinstripe => 2.0,
            Self::Scanline | Self::Lcd => 3.0,
            Self::DotRule => 4.0,
            Self::Halftone | Self::Overprint { .. } | Self::Hatch | Self::DashRule => 6.0,
            Self::Dots => 12.0,
            Self::Hazard => 20.0,
            Self::Grid => 200.0,
            Self::Laid => 48.0,
            Self::Linen => 64.0,
            Self::Grain | Self::Stipple => 96.0,
            Self::Scribble | Self::ScribbleAlt | Self::ScribbleV | Self::ScribbleVAlt => 192.0,
            Self::Dither | Self::Warp | Self::Terrazzo => 128.0,
            Self::Rag | Self::Brushed => 160.0,
            Self::Fiber => 384.0,
            Self::Blotch | Self::Woodgrain => 256.0,
        }
    }

    /// Patterns made of whole device pixels, sampled without filtering.
    const fn pixel_exact(self) -> bool {
        matches!(self, Self::Checker | Self::Pinstripe | Self::Scanline | Self::Lcd | Self::Dither | Self::Warp)
    }
}

/// The band a scribbled line is drawn in, across its run.
pub const SCRIBBLE_BAND: f32 = 6.0;

/// Two passes of a pen along `along`, each wandering a point or so about the band's middle on
/// its own slow noise, pressed a little harder in places. `across` is the distance into the band.
fn scribble(along: f32, across: f32, tile: f32, seed: i32, aa: f32) -> f32 {
    if across > SCRIBBLE_BAND {
        return 0.0;
    }
    let mid = SCRIBBLE_BAND / 2.0;
    let pass = |seed: i32, reach: f32, weight: f32| {
        let wander = (fbm(along, 0.0, tile, 3, seed) - 0.5) * 2.0 * reach;
        let press = 0.75 + 0.5 * fbm(along + 40.0, 0.0, tile, 6, seed + 1);
        edge(weight * press * 0.5 - (across - mid - wander).abs(), aa)
    };
    pass(seed, 1.3, 1.25).max(0.8 * pass(seed + 7, 1.6, 0.9))
}

fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x85eb_ca6b) ^ (y as u32).wrapping_mul(0xc2b2_ae35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 16_777_216.0
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Value noise on a lattice `cell` points wide that wraps every `period` cells.
fn noise(x: f32, y: f32, cell: f32, period: i32, seed: i32) -> f32 {
    let (fx, fy) = (x / cell, y / cell);
    let (ix, iy) = (fx.floor(), fy.floor());
    let (tx, ty) = (smooth(fx - ix), smooth(fy - iy));
    let at = |dx: i32, dy: i32| {
        hash2((ix as i32 + dx).rem_euclid(period) + seed * 131, (iy as i32 + dy).rem_euclid(period) - seed * 71)
    };
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * tx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * tx;
    top + (bottom - top) * ty
}

/// Three octaves of [`noise`], normalised to `0..1`, wrapping every `tile` points.
pub(crate) fn fbm(x: f32, y: f32, tile: f32, base_cells: i32, seed: i32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut cells = base_cells;
    for octave in 0..3 {
        sum += amp * noise(x, y, tile / cells as f32, cells, seed + octave);
        amp *= 0.5;
        cells *= 2;
    }
    sum / 0.875
}

fn edge(d: f32, aa: f32) -> f32 {
    (d / aa + 0.5).clamp(0.0, 1.0)
}

/// Coverage of a line `w` wide repeating every `period`, at signed coordinate `d`.
fn stripe(d: f32, period: f32, w: f32, aa: f32) -> f32 {
    let m = (d.rem_euclid(period) - period * 0.5).abs();
    edge(w * 0.5 - m, aa)
}

const BAYER: [[u8; 8]; 8] = [
    [0, 32, 8, 40, 2, 34, 10, 42],
    [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38],
    [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41],
    [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37],
    [63, 31, 55, 23, 61, 29, 53, 21],
];

const R2: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Ink coverage (`0..=1`) of `texture` at `(x, y)` points. `(px, py)` is the device pixel and
/// `aa` one device pixel in points.
fn coverage(texture: Texture, x: f32, y: f32, px: i32, py: i32, aa: f32) -> f32 {
    let tile = texture.tile();
    match texture {
        Texture::None => 0.0,
        Texture::Rag => {
            let relief = |x, y| fbm(x, y, tile, 44, 31);
            let slope = relief(x - 0.6, y - 0.45) - relief(x + 0.6, y + 0.45);
            let fibres = fbm(x, y * 5., tile, 17, 8);
            (0.15 + slope * 1.25 + 0.23 * hash2(px, py) + (fibres - 0.58).max(0.)).clamp(0., 1.)
        }
        Texture::Grain => {
            let fine = hash2(px, py);
            let soft = fbm(x, y, tile, 24, 3);
            (0.55 * fine + 0.45 * soft).powf(1.6)
        }
        Texture::Fiber => {
            // Integer shears keep the strands continuous at both tile seams.
            let strand = |u, v, seed| {
                let ridge = noise(u, v, 6., 64, seed);
                let taper = noise(v, u, 12., 32, seed + 1);
                (1. - (ridge - 0.5).abs() * 18.).max(0.) * edge(taper - 0.53, 0.16)
            };
            let strands = strand(x + y, y, 11).max(strand(x, y - x, 17)).max(strand(y, x, 23));
            0.06 * hash2(px, py) + 0.24 * strands
        }
        Texture::Laid => {
            let wires = stripe(y, 1.5, 0.5, aa) * 0.55;
            let chain = stripe(x, 24.0, 0.75, aa) * 0.5;
            let tooth = 0.25 * hash2(px, py);
            (wires + chain + tooth).min(1.0)
        }
        Texture::Linen => {
            let warp = stripe(x, 2.0, 0.8, aa);
            let weft = stripe(y, 2.0, 0.8, aa);
            let slub = 0.5 + 0.5 * fbm(x, y * 6.0, tile, 8, 5);
            let over = ((x / 2.0).floor() as i32 + (y / 2.0).floor() as i32) & 1 == 0;
            (if over { warp } else { weft }) * slub
        }
        Texture::Dither | Texture::Warp => {
            let field = fbm(x, y, tile, 3, 7);
            let field = ((field - 0.2) / 0.6).clamp(0.0, 1.0);
            let threshold = (BAYER[py.rem_euclid(8) as usize][px.rem_euclid(8) as usize] as f32 + 0.5) / 64.0;
            if field > threshold { 1.0 } else { 0.0 }
        }
        Texture::Grid => {
            let (x, y) = ((x - 16.).rem_euclid(tile), (y - 16.).rem_euclid(tile));
            let grid = |step: f32| stripe(x + step * 0.5, step, aa, aa).max(stripe(y + step * 0.5, step, aa, aa));
            let (dx, dy) = (x.min(tile - x), y.min(tile - y));
            let datum = edge(0.8 - dx.min(dy), aa) * edge(5. - dx.max(dy), aa);
            (grid(8.) * 0.11).max(grid(40.) * 0.24).max(grid(200.) * 0.40).max(datum)
        }
        Texture::Dots => {
            let (dx, dy) = (x.rem_euclid(12.0) - 6.0, y.rem_euclid(12.0) - 6.0);
            edge(0.6 - (dx * dx + dy * dy).sqrt(), aa)
        }
        Texture::Scanline => {
            if py.rem_euclid((3.0 / aa).round().max(2.0) as i32) == 0 { 1.0 } else { 0.0 }
        }
        Texture::Lcd => {
            let n = (3.0 / aa).round().max(2.0) as i32;
            if px.rem_euclid(n) == 0 || py.rem_euclid(n) == 0 { 1.0 } else { 0.0 }
        }
        Texture::Pinstripe => {
            let n = (2.0 / aa).round().max(2.0) as i32;
            if py.rem_euclid(n) < n / 2 { 1.0 } else { 0.0 }
        }
        Texture::Checker => {
            let n = (1.0 / aa).round().max(1.0) as i32;
            if (px.div_euclid(n) + py.div_euclid(n)) & 1 == 0 { 1.0 } else { 0.0 }
        }
        Texture::Halftone | Texture::Overprint { .. } => {
            let (u, v) = ((x + y) * R2, (x - y) * R2);
            let cell = tile * R2 / 2.0;
            let (du, dv) = (u.rem_euclid(cell) - cell * 0.5, v.rem_euclid(cell) - cell * 0.5);
            edge(0.62 - (du * du + dv * dv).sqrt(), aa)
        }
        Texture::Hatch => stripe((x + y) * R2, tile * R2, 0.5, aa),
        Texture::Brushed => {
            let streak = fbm(x * 0.06, y * 3.0, tile, 40, 9);
            let fine = hash2(px.div_euclid(6), py);
            (0.6 * streak + 0.4 * fine).powf(1.4)
        }
        Texture::Stipple => {
            let clump = fbm(x, y, tile, 6, 13);
            let speck = hash2(px, py);
            if speck < 0.10 + 0.34 * clump { 1.0 } else { 0.0 }
        }
        Texture::Blotch => {
            let pool = fbm(x, y, tile, 2, 21);
            let bloom = fbm(x + 60.0, y + 20.0, tile, 5, 23);
            let tooth = hash2(px, py);
            (0.62 * pool + 0.28 * bloom + 0.10 * tooth).powf(1.8)
        }
        Texture::Woodgrain => {
            let wander = fbm(x * 0.25, y, tile, 4, 29) * 34.0;
            let rings = stripe(y + wander, 256.0 / 44.0, 0.9, aa * 1.5);
            let pores = 0.25 * hash2(px.div_euclid(5), py);
            (rings * 0.8 + pores).min(1.0)
        }
        Texture::Scribble => scribble(x, y, tile, 3, aa),
        Texture::ScribbleAlt => scribble(x, y, tile, 11, aa),
        Texture::ScribbleV => scribble(y, x, tile, 5, aa),
        Texture::ScribbleVAlt => scribble(y, x, tile, 17, aa),
        Texture::DotRule => edge(0.75 - (x.rem_euclid(4.0) - 1.0).abs(), aa),
        Texture::DashRule => edge(1.75 - (x.rem_euclid(6.0) - 2.0).abs(), aa),
        Texture::Hazard => edge(tile * R2 * 0.25 - (((x + y) * R2).rem_euclid(tile * R2) - tile * R2 * 0.5).abs(), aa),
        Texture::Terrazzo => {
            let cell = 16.0;
            let cells = (tile / cell) as i32;
            let (ci, cj) = ((x / cell).floor() as i32, (y / cell).floor() as i32);
            let mut out: f32 = 0.0;
            for dj in -1..=1 {
                for di in -1..=1 {
                    let (i, j) = ((ci + di).rem_euclid(cells), (cj + dj).rem_euclid(cells));
                    if hash2(i + 7, j - 3) < 0.45 {
                        continue;
                    }
                    let cx = ((ci + di) as f32 + 0.2 + 0.6 * hash2(i + 91, j - 17)) * cell;
                    let cy = ((cj + dj) as f32 + 0.2 + 0.6 * hash2(i - 53, j + 29)) * cell;
                    let ang = hash2(i, j) * std::f32::consts::PI;
                    let (s, c) = ang.sin_cos();
                    let (qx, qy) = (x - cx, y - cy);
                    // A lozenge chip: an ellipse with a random long axis.
                    let (u, v) = (qx * c + qy * s, -qx * s + qy * c);
                    let (ru, rv) = (2.2 + 2.6 * hash2(i + 3, j + 5), 1.1 + 1.2 * hash2(i - 9, j + 1));
                    let d = ((u / ru).powi(2) + (v / rv).powi(2)).sqrt();
                    out = out.max(edge((1.0 - d) * rv, aa));
                }
            }
            out
        }
    }
}

/// Renders `texture` as a white tile whose alpha is its coverage, at `scale` device pixels per
/// point. Returns `(width, height, straight-alpha RGBA)`.
pub fn render(texture: Texture, scale: f32) -> (u32, u32, Vec<u8>) {
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let n = (texture.tile() * scale).round().max(1.0) as u32;
    let aa = 1.0 / scale;
    let mut out = vec![255u8; (n * n * 4) as usize];
    for py in 0..n {
        let y = (py as f32 + 0.5) / scale;
        for px in 0..n {
            let x = (px as f32 + 0.5) / scale;
            let cov = coverage(texture, x, y, px as i32, py as i32, aa).clamp(0.0, 1.0);
            out[((py * n + px) * 4 + 3) as usize] = (cov * 255.0 + 0.5) as u8;
        }
    }
    (n, n, out)
}

thread_local! {
    static TILES: RefCell<HashMap<(Texture, u32), Pixels>> = RefCell::new(HashMap::new());
}

/// The cached alpha tile for `texture` at `scale`, built on first use.
pub fn tile(texture: Texture, scale: f32) -> Option<Pixels> {
    if texture == Texture::None {
        return None;
    }
    let scale = match texture {
        Texture::Blotch | Texture::Woodgrain | Texture::Rag | Texture::Fiber | Texture::Linen => scale.min(1.0),
        _ => scale,
    };
    let key = (texture, (scale * 4.0).round().max(1.0) as u32);
    Some(TILES.with(|tiles| {
        tiles
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let (w, h, rgba) = render(texture, key.1 as f32 / 4.0);
                Pixels::from_rgba(w, h, rgba)
            })
            .clone()
    }))
}

/// One texture printed in one ink at one strength.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Print {
    pub texture: Texture,
    pub ink: Color,
    /// How much of `ink` the texture's full coverage lays down, `0..=1`.
    pub strength: f32,
}

impl Print {
    pub const NONE: Self = Self { texture: Texture::None, ink: Color::TRANSPARENT, strength: 0.0 };

    pub const fn new(texture: Texture, ink: Color, strength: f32) -> Self {
        Self { texture, ink, strength }
    }

    pub fn is_none(self) -> bool {
        self.texture == Texture::None || self.strength <= 0.0
    }

    /// This print at `factor` of its strength (quieter behind text).
    pub fn scaled(self, factor: f32) -> Self {
        Self { strength: (self.strength * factor).clamp(0.0, 1.0), ..self }
    }
}

/// An inert, full-size layer printing `print` over its parent's fill, clipped to `radius`.
/// Put it first among the parent's children so content draws over it. `None` when there is
/// nothing to print.
pub fn overlay(print: Print, hair: f32, radius: f32) -> Option<El> {
    if print.is_none() {
        return None;
    }
    let scale = if hair > 0.0 { 1.0 / hair } else { 1.0 };
    let (pixels, edge) = if print.texture == Texture::Warp {
        (tile(Texture::Dither, 1.)?, Texture::Dither.tile() * 2.5)
    } else {
        (tile(print.texture, scale)?, print.texture.tile())
    };
    let mut layer = el()
        .key("material")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(radius)
        .pixels_tile(&pixels, [edge, edge])
        .pixels_tint(print.ink.alpha(print.strength))
        .inert()
        .a11y_hidden();
    if print.texture.pixel_exact() {
        layer = layer.image_filter(ImageFilter::Nearest);
    }
    if print.texture == Texture::Warp {
        layer = layer.shader(crate::reactive_field::warp_print(print));
    }
    if let Texture::Overprint { dark } = print.texture {
        layer = layer.shader(crate::reactive_field::Stock::Riso.shader(dark).uniform_f32(print.strength));
    }
    Some(layer)
}

/// Static until input. Interactive hosts supply their own event-driven phase.
pub fn living(print: Print, hair: f32, radius: f32, _reduced_motion: bool) -> Option<El> {
    overlay(print, hair, radius)
}

/// `el` with `print` laid under its children.
pub fn printed(el: El, print: Print, hair: f32, radius: f32) -> El {
    match overlay(print, hair, radius) {
        Some(layer) => el.child(layer),
        None => el,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Texture; 29] = [
        Texture::Scribble,
        Texture::ScribbleAlt,
        Texture::ScribbleV,
        Texture::ScribbleVAlt,
        Texture::DotRule,
        Texture::DashRule,
        Texture::Grain,
        Texture::Rag,
        Texture::Fiber,
        Texture::Laid,
        Texture::Linen,
        Texture::Dither,
        Texture::Warp,
        Texture::Grid,
        Texture::Dots,
        Texture::Scanline,
        Texture::Lcd,
        Texture::Pinstripe,
        Texture::Checker,
        Texture::Halftone,
        Texture::Overprint { dark: false },
        Texture::Overprint { dark: true },
        Texture::Hatch,
        Texture::Brushed,
        Texture::Stipple,
        Texture::Blotch,
        Texture::Woodgrain,
        Texture::Hazard,
        Texture::Terrazzo,
    ];

    #[test]
    fn every_texture_renders_a_full_tile_with_some_ink_and_some_paper() {
        for texture in ALL {
            for scale in [1.0, 2.0] {
                let (w, h, rgba) = render(texture, scale);
                assert_eq!(rgba.len(), (w * h * 4) as usize, "{texture:?}");
                let alphas: Vec<u8> = rgba.iter().skip(3).step_by(4).copied().collect();
                assert!(alphas.iter().any(|&a| a > 32), "{texture:?} prints nothing at {scale}x");
                assert!(alphas.iter().any(|&a| a < 224), "{texture:?} floods at {scale}x");
            }
        }
    }

    #[test]
    fn pixel_patterns_keep_their_period_in_whole_device_pixels() {
        for texture in [Texture::Checker, Texture::Pinstripe, Texture::Scanline, Texture::Lcd] {
            for scale in [1.0, 2.0, 3.0] {
                let (w, _, _) = render(texture, scale);
                assert_eq!(w as f32, texture.tile() * scale, "{texture:?}");
            }
        }
    }

    #[test]
    fn kozo_strands_are_fine_even_at_full_print_strength() {
        let (w, h, rgba) = render(Texture::Fiber, 1.);
        assert_eq!((w, h), (384, 384));
        let peak = rgba.as_chunks::<4>().0.iter().map(|px| px[3]).max().unwrap();
        assert!((56..=77).contains(&peak));
    }

    #[test]
    fn noise_wraps_at_the_tile_edge() {
        for texture in [Texture::Blotch, Texture::Dither, Texture::Woodgrain] {
            let tile = texture.tile();
            let a = fbm(0.25, 17.0, tile, 4, 3);
            let b = fbm(tile + 0.25, 17.0, tile, 4, 3);
            assert!((a - b).abs() < 1e-3, "{texture:?} seams: {a} vs {b}");
        }
    }

    #[test]
    fn nothing_prints_nothing() {
        assert!(overlay(Print::NONE, 0.5, 0.0).is_none());
        assert!(tile(Texture::None, 2.0).is_none());
        assert!(Print::new(Texture::Grain, Color::BLACK, 0.0).is_none());
    }
}
