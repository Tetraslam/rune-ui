//! What lies behind everything, across the whole window, in a direction whose ground is not a
//! flat colour: pigment laid on wet paper, or daylight falling through a window. It is drawn
//! once, as vector shapes, under the panes; copy never sits in it unprotected, because the
//! surfaces that hold long reading are opaque sheets laid over it.

use rune::{El, Shape, canvas};

use crate::color::srgb;
use crate::theme::{Atmosphere, Paint};

const W: f32 = 1000.0;
const H: f32 = 640.0;

/// The direction's atmosphere as a full-window layer, or `None` where the ground is plain.
pub fn layer(p: Paint) -> Option<El> {
    let shape = match p.spec.atmosphere {
        Atmosphere::None => return None,
        Atmosphere::Wash => wash(p),
        Atmosphere::WindowLight => window_light(p),
    };
    Some(canvas(shape.view_box(W, H)).key("atmosphere").absolute(0.0, 0.0).w_full().h_full().inert().a11y_hidden())
}

/// A repeatable number in `0..1` from two integers.
fn noise(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b).rotate_left(13);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65_535.0
}

/// The outline of a wash: a circle pulled about by five harmonics, so no two are alike and
/// none is a regular blob.
fn outline(cx: f32, cy: f32, rx: f32, ry: f32, seed: u32, scale: f32) -> Vec<[f32; 2]> {
    let phase = |k: u32| noise(seed, k) * std::f32::consts::TAU;
    (0..72)
        .map(|i| {
            let t = i as f32 / 72.0 * std::f32::consts::TAU;
            let wobble = 1.0
                + 0.17 * (2.0 * t + phase(1)).sin()
                + 0.11 * (3.0 * t + phase(2)).sin()
                + 0.07 * (5.0 * t + phase(3)).sin()
                + 0.04 * (8.0 * t + phase(4)).sin()
                + 0.025 * (13.0 * t + phase(5)).sin();
            [cx + rx * scale * wobble * t.cos(), cy + ry * scale * wobble * t.sin()]
        })
        .collect()
}

/// Watercolour laid wet on wet. Each wash is a flat body of thin pigment, darker where it
/// dried last (its rim, twice: the hard tide line and a softer one inside it), with a bloom
/// where water ran back into it and a scatter of granulation where pigment settled in the
/// paper's tooth. Washes overlap, and where they do the glazes add up.
fn wash(p: Paint) -> Shape {
    let dark = p.dark();
    let paper = p.spec.bg_window;
    let inks: [u32; 4] = if dark { [0x4f86c6, 0x8a68c2, 0xe0a84a, 0x35a39b] } else { [0xd5682a, 0x4f7f9f, 0xdfa53c, 0xb9504a] };
    // (cx, cy, rx, ry, which ink): composed off-centre, heaviest at the left and the foot,
    // thinning toward the upper right where the reading sheet lies.
    let washes: [(f32, f32, f32, f32, usize); 8] = [
        (90.0, 150.0, 210.0, 170.0, 0),
        (210.0, 470.0, 260.0, 190.0, 1),
        (30.0, 600.0, 190.0, 130.0, 2),
        (430.0, 610.0, 280.0, 110.0, 0),
        (360.0, 60.0, 230.0, 100.0, 2),
        (700.0, 590.0, 240.0, 90.0, 3),
        (930.0, 80.0, 180.0, 140.0, 1),
        (560.0, 320.0, 170.0, 130.0, 3),
    ];
    let (body, rim) = if dark { (0.17, 0.26) } else { (0.11, 0.19) };
    let mut shape = Shape::new();
    for (n, &(cx, cy, rx, ry, ink)) in washes.iter().enumerate() {
        let seed = 17 + n as u32 * 31;
        let color = srgb(inks[ink]);
        let edge = outline(cx, cy, rx, ry, seed, 1.0);
        shape = shape.fill(edge.clone(), color.alpha(body));
        // Pigment carried to the edge as the wash dried.
        let mut tide = edge;
        tide.push(tide[0]);
        shape = shape.stroke(tide, 1.6, color.alpha(rim));
        // The body thins toward the middle, where the water stood deepest and left least.
        shape = shape.fill(outline(cx, cy, rx, ry, seed, 0.6), paper.alpha(if dark { 0.06 } else { 0.16 }));
        // A bloom: water dropped back in pushes the pigment out of a paler, cauliflower-edged patch.
        let (bx, by) = (cx + (noise(seed, 9) - 0.5) * rx * 0.7, cy + (noise(seed, 10) - 0.5) * ry * 0.7);
        let bloom = outline(bx, by, rx * 0.30, ry * 0.30, seed + 5, 1.0);
        shape = shape.fill(bloom.clone(), paper.alpha(if dark { 0.22 } else { 0.42 }));
        // Granulation: specks of pigment caught in the tooth, thickest toward the rim.
        for k in 0..46 {
            let a = noise(seed + 100, k) * std::f32::consts::TAU;
            let r = 0.35 + 0.6 * noise(seed + 200, k).sqrt();
            let (x, y) = (cx + rx * r * a.cos(), cy + ry * r * a.sin());
            let size = 0.9 + 1.6 * noise(seed + 300, k);
            shape = shape.rounded_rect([x, y, size, size], size / 2.0, color.alpha(0.20 + 0.18 * noise(seed + 400, k)));
        }
    }
    // Two strokes of a loaded flat brush in the margin, dragged left to right and running dry: each is a
    // band of parallel hairs that thin and break as the brush empties.
    for (n, &(x0, y0, len, ink)) in [(8.0, 330.0, 150.0, 1usize), (20.0, 520.0, 130.0, 0)].iter().enumerate() {
        let color = srgb(inks[ink]);
        for hair in 0..14 {
            let seed = 900 + n as u32 * 40 + hair;
            let y = y0 + hair as f32 * 2.3 + (noise(seed, 1) - 0.5) * 1.2;
            let reach = len * (0.55 + 0.45 * noise(seed, 2));
            let mut x = x0 + noise(seed, 3) * 14.0;
            let mut step = 0;
            while x < x0 + reach {
                // Long unbroken at first, then shorter and further apart.
                let dry = (x - x0) / len;
                let run = (60.0 * (1.0 - dry) + 6.0) * (0.5 + noise(seed, 10 + step));
                let lift = y + 5.0 * ((x - x0) / len * 2.4).sin();
                shape = shape.rounded_rect([x, lift, run.min(x0 + reach - x), 1.3], 0.65, color.alpha(0.17 * (1.0 - 0.6 * dry)));
                x += run + 2.0 + 26.0 * dry * noise(seed, 40 + step);
                step += 1;
            }
        }
    }
    shape
}

/// Daylight through a window out of frame at the upper left: its four panes fall across the
/// ground as slanted patches of warm light, brightest where they land and fading down their
/// length, and the far corner keeps the room's cool shade. By night it is a lamp's light.
fn window_light(p: Paint) -> Shape {
    let dark = p.dark();
    let warm = srgb(if dark { 0xffc890 } else { 0xfff3d6 });
    let cool = srgb(if dark { 0x070a1c } else { 0x7f93c4 });
    let near = if dark { 0.14 } else { 0.66 };
    let mut shape = Shape::new();
    // The shade of the room, deepening toward the corner furthest from the window.
    shape = shape.triangles(
        vec![[W, H], [W * 0.25, H], [W, H * 0.1]],
        vec![cool.alpha(if dark { 0.5 } else { 0.20 }), cool.alpha(0.0), cool.alpha(0.0)],
    );
    // Four panes in two rows, parted by the shadow of the glazing bars. Each is a
    // parallelogram running down and to the right.
    let slant = 0.62;
    for (row, col) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let x0 = -40.0 + col as f32 * 172.0 + row as f32 * 118.0;
        let y0 = -30.0 + row as f32 * 190.0;
        let (w, h) = (150.0, 172.0);
        let (a, b) = ([x0, y0], [x0 + w, y0]);
        let (c, d) = ([x0 + w + h * slant, y0 + h], [x0 + h * slant, y0 + h]);
        // Light through glass has no hard edge by the time it lands: the patch is laid as
        // eight skins, each a little larger and fainter than the last, so it feathers out.
        const SKINS: usize = 8;
        for skin in 0..SKINS {
            let grow = skin as f32 * 5.0;
            let share = 1.0 / SKINS as f32;
            let (top, foot) = (
                warm.alpha(near * share * (1.0 - 0.28 * row as f32)),
                warm.alpha(near * 0.4 * share * (1.0 - 0.3 * row as f32)),
            );
            let (a, b) = ([a[0] - grow, a[1] - grow], [b[0] + grow, b[1] - grow]);
            let (c, d) = ([c[0] + grow, c[1] + grow], [d[0] - grow, d[1] + grow]);
            shape = shape.triangles(vec![a, b, c, a, c, d], vec![top, top, foot, top, foot, foot]);
        }
    }
    // The light that spills past the patches: a broad soft fall from the same corner.
    shape.triangles(
        vec![[0.0, 0.0], [W * 0.9, 0.0], [0.0, H * 1.1]],
        vec![warm.alpha(near * 0.55), warm.alpha(0.0), warm.alpha(0.0)],
    )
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
                assert_eq!(layer(p).is_some(), p.spec.atmosphere != Atmosphere::None, "{}", theme.id());
                drawn += usize::from(layer(p).is_some());
            }
        }
        assert_eq!(drawn, 4, "painterly and lens, by day and by night");
    }

    #[test]
    fn noise_is_repeatable_and_spread() {
        assert_eq!(noise(3, 7).to_bits(), noise(3, 7).to_bits());
        let mean = (0..400).map(|i| noise(5, i)).sum::<f32>() / 400.0;
        assert!((0.4..0.6).contains(&mean), "{mean}");
    }
}
