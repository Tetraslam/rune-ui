//! Printed grounds and rules: an ordered-dither field, a drafting grid, a cell grid, the finest
//! checker screen, and the dotted rule.
//!
//! Each [`Texture`] is a coverage function evaluated analytically into device pixels (so it is
//! crisp at any display scale) and stored as a seamless alpha tile. A surface lays the tile over
//! its fill with [`overlay`], tinted in one ink at one strength, so the same tile serves every
//! direction and both appearances. Tiles are built once per `(texture, scale)` and cached.
//!
//! Technical patterns ([`Texture::Grid`], [`Texture::DotRule`]) are drawn in whole
//! device pixels and sampled without filtering: a hairline is one pixel at 1.25x, 1.5x and 2x,
//! never a grey pair.

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{Color, El, ImageFilter, Pixels, el};

/// A seamless surface texture, drawn as ink coverage over a fill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Texture {
    /// Nothing: the fill alone.
    #[default]
    None,
    /// An 8×8 Bayer ordered dither of a slow noise field.
    Dither,
    /// A clockless 2.5-point ordered warp over a field’s existing fill.
    Warp,
    /// Drafting grid: one-pixel lines every 8 points, a stronger one every fifth.
    Grid,
    /// A dot at every 12-point intersection.
    Dots,
    /// One-pixel horizontal pinstripes, every other row.
    Pinstripe,
    /// A one-pixel 50% checkerboard: the finest neutral screen.
    Checker,
    /// A dotted rule, square dots every 4 points: lay it on an element one dot tall.
    DotRule,
}

impl Texture {
    /// The tile's edge in points. Every pattern repeats exactly at this period.
    const fn tile(self) -> f32 {
        match self {
            Self::None => 1.0,
            Self::Checker | Self::Pinstripe => 2.0,
            Self::DotRule => 4.0,
            Self::Dots => 12.0,
            Self::Grid => 200.0,
            Self::Dither | Self::Warp => 128.0,
        }
    }

    /// Patterns made of whole device pixels, sampled without filtering.
    const fn pixel_exact(self) -> bool {
        !matches!(self, Self::None | Self::Dots)
    }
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

// Sample each octave at the pixel centres once per axis. The lattice has
// a duplicate closing row and column, so interpolation never needs a modulo.
#[derive(Clone, Copy)]
struct Sample(usize, f32);

struct Lattice {
    side: usize,
    knots: Vec<f32>,
}

impl Lattice {
    fn new(period: i32, seed: i32) -> Self {
        let side = period as usize + 1;
        let mut knots = Vec::with_capacity(side * side);
        for y in 0..=period {
            for x in 0..=period {
                knots.push(hash2(x % period + seed * 131, y % period - seed * 71));
            }
        }
        Self { side, knots }
    }

    fn axis(&self, x: f32, cell: f32) -> Sample {
        let f = x / cell;
        let i = f.floor();
        Sample((i as i32).rem_euclid(self.side as i32 - 1) as usize, smooth(f - i))
    }

    fn at(&self, Sample(x, tx): Sample, Sample(y, ty): Sample) -> f32 {
        let row = |i| self.knots[i] + (self.knots[i + 1] - self.knots[i]) * tx;
        let top = row(y * self.side + x);
        top + (row((y + 1) * self.side + x) - top) * ty
    }
}

/// Three octaves of value noise, normalised to `0..1`, wrapping every `tile` points.
fn field(n: usize, scale: f32, tile: f32, cells: i32, seed: i32) -> impl Fn(usize, usize) -> f32 {
    let octaves = [0, 1, 2].map(|octave| {
        let period = cells << octave;
        let grid = Lattice::new(period, seed + octave);
        let cell = tile / period as f32;
        let axis: Vec<_> = (0..n).map(|p| grid.axis((p as f32 + 0.5) / scale, cell)).collect();
        (grid, axis)
    });
    move |x, y| {
        let value = |i: usize| {
            let (grid, axis) = &octaves[i];
            grid.at(axis[x], axis[y])
        };
        (0.5 * value(0) + 0.25 * value(1) + 0.125 * value(2)) / 0.875
    }
}

fn edge(d: f32, aa: f32) -> f32 {
    (d / aa + 0.5).clamp(0.0, 1.0)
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

/// Ink coverage (`0..=1`) of `texture` at `(x, y)` points. `(px, py)` is the device pixel and
/// `aa` one device pixel in points.
fn coverage(texture: Texture, x: f32, y: f32, px: i32, py: i32, aa: f32) -> f32 {
    // A length in whole device pixels, never less than one.
    let device = |points: f32| (points / aa).round().max(1.0) as i32;
    match texture {
        // Noise fields are prepared a row at a time in `render`.
        Texture::None | Texture::Dither | Texture::Warp => 0.0,
        Texture::Grid => {
            // Every ruling falls on a device pixel at quarter-step scales, and is one pixel wide.
            let tile = device(texture.tile());
            let origin = device(16.0);
            let (gx, gy) = ((px - origin).rem_euclid(tile), (py - origin).rem_euclid(tile));
            let grid = |step: f32| f32::from(gx % device(step) == 0 || gy % device(step) == 0);
            let (dx, dy) = (gx.min(tile - gx), gy.min(tile - gy));
            let datum = if dx.min(dy) == 0 && dx.max(dy) <= device(5.0) { 1.0 } else { 0.0 };
            (grid(8.0) * 0.11).max(grid(40.0) * 0.24).max(grid(200.0) * 0.40).max(datum)
        }
        Texture::Dots => {
            let (dx, dy) = (x.rem_euclid(12.0) - 6.0, y.rem_euclid(12.0) - 6.0);
            edge(0.6 - (dx * dx + dy * dy).sqrt(), aa)
        }
        Texture::Pinstripe => {
            let n = (2.0 / aa).round().max(2.0) as i32;
            if py.rem_euclid(n) < n / 2 { 1.0 } else { 0.0 }
        }
        Texture::Checker => {
            let n = (1.0 / aa).round().max(1.0) as i32;
            if (px.div_euclid(n) + py.div_euclid(n)) & 1 == 0 {
                1.0
            } else {
                0.0
            }
        }
        Texture::DotRule => f32::from(px.rem_euclid(device(4.0)) < device(1.0)),
    }
}

fn raster(n: usize, sample: impl Fn(usize, usize) -> f32) -> Vec<u8> {
    let mut out = vec![255; n * n * 4];
    for (y, row) in out.chunks_exact_mut(n * 4).enumerate() {
        for (x, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            pixel[3] = (sample(x, y) * 255. + 0.5) as u8;
        }
    }
    out
}

/// Renders `texture` as a white tile whose alpha is its coverage, at `scale` device pixels per
/// point. Returns `(width, height, straight-alpha RGBA)`.
pub fn render(texture: Texture, scale: f32) -> (u32, u32, Vec<u8>) {
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let n = (texture.tile() * scale).round().max(1.0) as u32;
    let aa = 1.0 / scale;
    let size = n as usize;
    let point = |i: usize| (i as f32 + 0.5) / scale;
    let out = match texture {
        Texture::Dither | Texture::Warp => {
            let field = field(size, scale, texture.tile(), 3, 7);
            raster(size, |x, y| {
                let threshold = (BAYER[y % 8][x % 8] as f32 + 0.5) / 64.;
                f32::from((field(x, y) - 0.2) / 0.6 > threshold)
            })
        }
        _ => raster(size, |x, y| {
            coverage(texture, point(x), point(y), x as i32, y as i32, aa)
        }),
    };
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
    pub const NONE: Self = Self {
        texture: Texture::None,
        ink: Color::TRANSPARENT,
        strength: 0.0,
    };

    pub const fn new(texture: Texture, ink: Color, strength: f32) -> Self {
        Self { texture, ink, strength }
    }

    pub fn is_none(self) -> bool {
        self.texture == Texture::None || self.strength <= 0.0
    }

    /// This print at `factor` of its strength (quieter behind text).
    pub fn scaled(self, factor: f32) -> Self {
        Self {
            strength: (self.strength * factor).clamp(0.0, 1.0),
            ..self
        }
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
    Some(layer)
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

    const ALL: [Texture; 7] = [
        Texture::Dither,
        Texture::Warp,
        Texture::Grid,
        Texture::Dots,
        Texture::Pinstripe,
        Texture::Checker,
        Texture::DotRule,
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
        for texture in [Texture::Checker, Texture::Pinstripe] {
            for scale in [1.0, 2.0, 3.0] {
                let (w, _, _) = render(texture, scale);
                assert_eq!(w as f32, texture.tile() * scale, "{texture:?}");
            }
        }
    }

    #[test]
    fn technical_rules_are_whole_pixels_at_fractional_scales() {
        for (scale, period, dot) in [(1.0, 4, 1), (1.25, 5, 1), (1.5, 6, 2), (2.0, 8, 2)] {
            let (w, _, rgba) = render(Texture::DotRule, scale);
            assert_eq!(w, period);
            let row: Vec<u8> = rgba.iter().skip(3).step_by(4).take(w as usize).copied().collect();
            assert!(row.iter().all(|&a| a == 0 || a == 255), "{scale}: {row:?}");
            assert_eq!(row.iter().filter(|&&a| a == 255).count(), dot);
        }
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let (w, h, rgba) = render(Texture::Grid, scale);
            // Between the horizontal rulings only the upright ones print, each one pixel wide.
            let clear = (0..h as usize)
                .map(|y| (0..w as usize).map(|x| rgba[(y * w as usize + x) * 4 + 3] > 0).collect::<Vec<_>>())
                .min_by_key(|row| row.iter().filter(|&&on| on).count())
                .unwrap();
            assert_eq!(clear.iter().filter(|&&on| on).count(), 25, "{scale}");
            assert!(!clear.windows(2).any(|pair| pair[0] && pair[1]), "a ruling is two pixels at {scale}");
        }
    }

    #[test]
    fn nothing_prints_nothing() {
        assert!(overlay(Print::NONE, 0.5, 0.0).is_none());
        assert!(tile(Texture::None, 2.0).is_none());
        assert!(Print::new(Texture::Dots, Color::BLACK, 0.0).is_none());
    }
}
