//! A direction's picture: the one drawn composition that a pictorial tradition is not itself
//! without. A woodblock print has a mountain and a band of mist; a Constructivist poster has
//! its wedge; a travel poster has its terrace. They are drawn here as flat vector shapes in
//! the direction's own inks, for the place in a window that would otherwise be empty.
//!
//! A direction that is not pictorial has no scene, and nothing is drawn.

use rune::{Color, El, Shape, canvas};

use crate::color::{mix_srgb, srgb};
use crate::theme::{Paint, Scene};

/// The scene's drawing space. Every composition is laid out in these units and scaled to fit.
const W: f32 = 200.0;
const H: f32 = 132.0;

/// The direction's scene `width` points wide, or `None` where the direction has none.
pub fn vignette(p: Paint, width: f32) -> Option<El> {
    let shape = match p.spec.idiom.scene {
        Scene::None => return None,
        Scene::Terrace => terrace(p),
        Scene::Woodblock => woodblock(p),
        Scene::Canopy => canopy(p),
        Scene::Water => water(p),
        Scene::Colonnade => colonnade(p),
        Scene::Sunburst => sunburst(p),
        Scene::Terrazzo => terrazzo(p),
        Scene::Wedge => wedge(p),
        Scene::Planes => planes(p),
        Scene::Wash => wash(p),
        Scene::Overprint => overprint(p),
    };
    let height = (width * H / W).round();
    let picture = canvas(shape.view_box(W, H)).key("scene-drawing").size(width, height);
    // A picture with a horizon is a view through something: a print's key line, a pane of
    // glass, a poster's trimmed edge. One made of free shapes lies on the page as it is.
    let frame = rune::el().key("scene").size(width, height).a11y_hidden();
    Some(match p.spec.idiom.scene {
        Scene::Woodblock => frame.clip_rounded(0.0).child(picture).child(
            rune::el().key("key-line").absolute(0.0, 0.0).w_full().h_full().border(1.5, p.spec.border_strong),
        ),
        Scene::Water => frame.clip_rounded(12.0).child(picture).child(
            rune::el().key("glass").absolute(0.0, 0.0).w_full().h_full().radius(12.0).border(1.0, Color::WHITE.alpha(if p.dark() { 0.18 } else { 0.7 })),
        ),
        Scene::Terrace | Scene::Canopy => frame.clip_rounded(p.round(8.0)).child(picture),
        _ => frame.child(picture),
    })
}

fn disc(shape: Shape, cx: f32, cy: f32, r: f32, color: Color) -> Shape {
    ellipse(shape, cx, cy, r, r, 0.0, color)
}

fn ellipse(shape: Shape, cx: f32, cy: f32, rx: f32, ry: f32, turn: f32, color: Color) -> Shape {
    let (sin, cos) = turn.sin_cos();
    let points: Vec<[f32; 2]> = (0..40)
        .map(|i| {
            let a = i as f32 / 40.0 * std::f32::consts::TAU;
            let (x, y) = (rx * a.cos(), ry * a.sin());
            [cx + x * cos - y * sin, cy + x * sin + y * cos]
        })
        .collect();
    shape.fill(points, color)
}

/// Ground below a rolling line: `crest(x)` gives the line's height at `x`.
fn land(shape: Shape, crest: impl Fn(f32) -> f32, color: Color) -> Shape {
    let mut points: Vec<[f32; 2]> = (0..=50).map(|i| W * i as f32 / 50.0).map(|x| [x, crest(x)]).collect();
    points.push([W, H]);
    points.push([0.0, H]);
    shape.fill(points, color)
}

/// A vertical blend from `top` to `bottom` across `[y0, y1]`, the full width.
fn graded(shape: Shape, y0: f32, y1: f32, top: Color, bottom: Color) -> Shape {
    shape.triangles(
        vec![[0.0, y0], [W, y0], [W, y1], [0.0, y0], [W, y1], [0.0, y1]],
        vec![top, top, bottom, top, bottom, bottom],
    )
}

/// A travel poster's terrace: a low sun (or a moon), two ranges of hills, cypresses on the
/// near one, and by night one lit window.
fn terrace(p: Paint) -> Shape {
    let s = p.spec;
    let dark = p.dark();
    let sky = s.bg_sidebar;
    let far = mix_srgb(sky, s.accent, if dark { 0.30 } else { 0.34 });
    let near = mix_srgb(sky, s.ink, if dark { 0.55 } else { 0.62 });
    let light = if dark { srgb(0xf2e6c4) } else { mix_srgb(s.accent, srgb(0xffd9a0), 0.72) };
    let mut shape = disc(Shape::new(), 142.0, if dark { 34.0 } else { 58.0 }, if dark { 11.0 } else { 20.0 }, light);
    if dark {
        // A crescent: the same disc of sky, set a little aside.
        shape = disc(shape, 147.0, 31.0, 10.0, sky);
    }
    shape = land(shape, |x| 82.0 - 16.0 * ((x - 20.0) / 62.0).sin() - 5.0 * (x / 23.0).cos(), far);
    shape = land(shape, |x| 104.0 + 9.0 * ((x + 30.0) / 48.0).sin(), near);
    for (x, tall) in [(34.0, 30.0), (44.0, 22.0), (158.0, 26.0)] {
        let foot = 104.0 + 9.0 * ((x + 30.0_f32) / 48.0).sin() + 2.0;
        shape = ellipse(shape, x, foot - tall / 2.0, 3.6, tall / 2.0, 0.0, near);
    }
    // The house on the terrace, and its window.
    shape = shape.rect([92.0, 92.0, 22.0, 14.0], mix_srgb(near, sky, 0.18)).fill(vec![[89.0, 92.0], [103.0, 84.0], [117.0, 92.0]], near);
    shape.rect([100.0, 96.0, 5.0, 6.0], if dark { srgb(0xffc56e) } else { mix_srgb(sky, light, 0.6) })
}

/// A woodblock landscape: bokashi sky graded down from Prussian blue, a mountain with its
/// snow, bands of mist cut straight across it, and the publisher's seal.
fn woodblock(p: Paint) -> Shape {
    let s = p.spec;
    let dark = p.dark();
    let paper = s.bg_sidebar;
    let blue = if dark { srgb(0x0e2a4d) } else { srgb(0x24507f) };
    let mist = if dark { mix_srgb(paper, srgb(0x9fb4c8), 0.5) } else { mix_srgb(paper, Color::WHITE, 0.55) };
    let peak = if dark { srgb(0x2c5a8a) } else { srgb(0x3d6890) };
    let mut shape = graded(Shape::new(), 0.0, 46.0, blue, paper);
    // The mountain: steep, off-centre, its shoulders unequal.
    shape = shape.fill(vec![[18.0, 112.0], [96.0, 30.0], [106.0, 30.0], [190.0, 112.0]], peak);
    // Snow in three tongues.
    shape = shape.fill(
        vec![[96.0, 30.0], [106.0, 30.0], [120.0, 44.0], [112.0, 41.0], [108.0, 50.0], [101.0, 42.0], [95.0, 52.0], [91.0, 42.0], [84.0, 44.0]],
        if dark { srgb(0xcfd8e2) } else { Color::WHITE },
    );
    // Mist: flat bands with rounded ends, as a block cuts them.
    for (x, y, w) in [(0.0, 74.0, 96.0), (70.0, 86.0, 130.0), (-10.0, 98.0, 120.0)] {
        shape = shape.rounded_rect([x, y, w, 7.0], 3.5, mist);
    }
    shape = land(shape, |x| 112.0 + 4.0 * (x / 30.0).sin(), mix_srgb(paper, s.ink, if dark { 0.35 } else { 0.78 }));
    // The seal.
    shape.rect([170.0, 10.0, 12.0, 18.0], srgb(if dark { 0xd4543a } else { 0xc23b22 })).rect([173.0, 13.0, 6.0, 5.0], paper).rect([173.0, 20.0, 6.0, 5.0], paper)
}

/// Solarpunk: a sun with its rays as a Nouveau fan, a glasshouse on a green hill, and leaves
/// coming up in the foreground.
fn canopy(p: Paint) -> Shape {
    let s = p.spec;
    let dark = p.dark();
    let ground = s.bg_sidebar;
    let sun = if dark { srgb(0xe9c46a) } else { srgb(0xf2b632) };
    let leaf = mix_srgb(s.accent, ground, if dark { 0.20 } else { 0.10 });
    let deep = mix_srgb(s.accent, s.ink, 0.45);
    let mut shape = Shape::new();
    for i in 0..9 {
        let a = std::f32::consts::PI * (1.0 + (i as f32 + 0.5) / 9.0);
        let (c, d) = (a.cos(), a.sin());
        shape = shape.stroke(vec![[100.0 + 30.0 * c, 86.0 + 30.0 * d], [100.0 + 64.0 * c, 86.0 + 64.0 * d]], 2.2, sun.alpha(0.55));
    }
    shape = disc(shape, 100.0, 86.0, 24.0, sun);
    shape = land(shape, |x| 92.0 - 10.0 * ((x - 100.0) / 70.0).cos(), leaf);
    // The glasshouse: an arch of panes.
    let glass = mix_srgb(ground, Color::WHITE, if dark { 0.25 } else { 0.7 });
    shape = ellipse(shape, 100.0, 84.0, 17.0, 15.0, 0.0, glass).rect([83.0, 84.0, 34.0, 4.0], glass);
    for x in [91.5, 100.0, 108.5] {
        shape = shape.stroke(vec![[x, 70.0], [x, 88.0]], 1.0, deep.alpha(0.6));
    }
    shape = land(shape, |x| 112.0 + 5.0 * (x / 26.0).sin(), deep);
    // Leaves, each an ellipse leaning out from its stem.
    for (x, y, turn) in [(24.0, 104.0, -0.9), (36.0, 100.0, -0.3), (48.0, 106.0, 0.5), (160.0, 102.0, 0.4), (172.0, 106.0, -0.6)] {
        shape = ellipse(shape, x, y, 4.2, 11.0, turn, leaf);
    }
    shape
}

/// Aero: sky over water, a horizon glow, and bubbles with their highlights.
fn water(p: Paint) -> Shape {
    let _ = p.spec;
    let dark = p.dark();
    let sea = if dark { srgb(0x0b3a66) } else { srgb(0x3aa0e0) };
    let deep = if dark { srgb(0x06223d) } else { srgb(0x1b6fb8) };
    let glow = if dark { srgb(0x6fd3ff) } else { Color::WHITE };
    let high = if dark { srgb(0x0a2c4f) } else { srgb(0x8fd0f5) };
    let mut shape = graded(Shape::new(), 0.0, 74.0, high, mix_srgb(high, glow, 0.7));
    shape = graded(shape, 74.0, H, sea, deep);
    // Light lying on the water in broken bars.
    for (x, y, w) in [(70.0, 80.0, 60.0), (84.0, 87.0, 36.0), (60.0, 95.0, 84.0), (92.0, 104.0, 22.0)] {
        shape = shape.rounded_rect([x, y, w, 2.0], 1.0, glow.alpha(0.5));
    }
    for (x, y, r) in [(42.0, 48.0, 15.0), (150.0, 36.0, 10.0), (168.0, 64.0, 6.0), (70.0, 28.0, 5.0)] {
        shape = disc(shape, x, y, r, glow.alpha(if dark { 0.16 } else { 0.42 }));
        shape = disc(shape, x, y, r - 1.2, sea.alpha(0.14));
        shape = ellipse(shape, x - r * 0.35, y - r * 0.4, r * 0.32, r * 0.2, -0.6, glow.alpha(0.85));
    }
    shape
}

/// Greco-futurism: a colonnade on its stylobate under an open sky, entablature and all.
fn colonnade(p: Paint) -> Shape {
    let s = p.spec;
    let dark = p.dark();
    let sky = s.bg_sidebar;
    let stone = if dark { mix_srgb(sky, srgb(0xdfe6f0), 0.62) } else { mix_srgb(s.bg_panel, Color::WHITE, 0.5) };
    let shade = mix_srgb(stone, s.ink, if dark { 0.45 } else { 0.22 });
    let mut shape = disc(Shape::new(), 150.0, 40.0, 13.0, mix_srgb(sky, Color::WHITE, if dark { 0.5 } else { 0.8 }));
    // Entablature, then the columns under it, each with its shaded side and its capital.
    shape = shape.rect([22.0, 44.0, 156.0, 6.0], stone).rect([26.0, 50.0, 148.0, 3.0], shade);
    for i in 0..6 {
        let x = 32.0 + 26.0 * i as f32;
        shape = shape.rect([x - 2.0, 53.0, 14.0, 3.0], stone).rect([x, 56.0, 10.0, 46.0], stone).rect([x + 7.0, 56.0, 3.0, 46.0], shade).rect([x - 2.0, 102.0, 14.0, 3.0], stone);
    }
    // The stylobate's three steps.
    shape.rect([18.0, 105.0, 164.0, 4.0], stone).rect([12.0, 109.0, 176.0, 4.0], shade).rect([6.0, 113.0, 188.0, 5.0], stone)
}

/// Deco: a sunburst behind stepped setbacks, bronze on the ground.
fn sunburst(p: Paint) -> Shape {
    let s = p.spec;
    let ground = s.bg_sidebar;
    let bronze = mix_srgb(s.accent, ground, 0.12);
    let pale = mix_srgb(ground, s.accent, 0.28);
    let mut shape = Shape::new();
    let (cx, cy) = (100.0, 118.0);
    for i in 0..13 {
        let a0 = std::f32::consts::PI * (1.0 + i as f32 / 13.0);
        let a1 = std::f32::consts::PI * (1.0 + (i as f32 + 0.5) / 13.0);
        shape = shape.fill(vec![[cx, cy], [cx + 120.0 * a0.cos(), cy + 120.0 * a0.sin()], [cx + 120.0 * a1.cos(), cy + 120.0 * a1.sin()]], pale);
    }
    // The tower: three setbacks and a spire, each a step narrower.
    for (w, top) in [(64.0, 92.0), (44.0, 70.0), (26.0, 50.0), (8.0, 28.0)] {
        shape = shape.rect([cx - w / 2.0, top, w, cy - top], bronze);
    }
    for x in [-9.0, -3.0, 3.0, 9.0] {
        shape = shape.rect([cx + x - 0.75, 54.0, 1.5, 60.0], ground.alpha(0.55));
    }
    shape.rect([0.0, cy, W, 2.0], bronze).rect([0.0, cy + 5.0, W, 1.0], bronze)
}

/// Memphis: a few large pieces of laminate at odds with each other, and a squiggle.
fn terrazzo(p: Paint) -> Shape {
    let dark = p.dark();
    let s = p.spec;
    let (pink, teal, yellow) = (srgb(0xff6fa8), srgb(0x18b7a6), srgb(0xffd23f));
    let ink = if dark { srgb(0xf5f1e6) } else { s.ink };
    let mut shape = disc(Shape::new(), 58.0, 62.0, 34.0, yellow);
    shape = shape.fill(vec![[96.0, 112.0], [150.0, 20.0], [190.0, 112.0]], teal);
    shape = shape.rect([20.0, 84.0, 84.0, 22.0], pink);
    // The laminate's own pattern: short bars scattered across the pink.
    for (i, x) in [28.0, 42.0, 55.0, 70.0, 84.0].into_iter().enumerate() {
        let y = if i % 2 == 0 { 89.0 } else { 97.0 };
        shape = shape.rect([x, y, 7.0, 2.5], ink);
    }
    // A squiggle: one stroke through five turns.
    let squiggle: Vec<[f32; 2]> = (0..=60).map(|i| i as f32 / 60.0).map(|t| [108.0 + 74.0 * t, 30.0 + 9.0 * (t * 5.0 * std::f32::consts::PI).sin()]).collect();
    shape.stroke(squiggle, 3.5, ink)
}

/// Constructivism: the red wedge driven into the white disc, a black bar, and the paper.
fn wedge(p: Paint) -> Shape {
    let s = p.spec;
    let dark = p.dark();
    let red = srgb(0xd52b1e);
    let paper = if dark { srgb(0xece6d6) } else { Color::WHITE };
    let black = if dark { srgb(0x000000) } else { s.ink };
    let mut shape = Shape::new().fill(vec![[110.0, 0.0], [W, 0.0], [W, H], [60.0, H]], black);
    shape = disc(shape, 136.0, 70.0, 40.0, paper);
    shape = shape.fill(vec![[8.0, 16.0], [150.0, 70.0], [20.0, 104.0]], red);
    // Two bars on the wedge's own diagonal.
    shape = shape.fill(vec![[18.0, 112.0], [92.0, 92.0], [94.0, 99.0], [20.0, 119.0]], if dark { paper } else { black });
    shape.fill(vec![[150.0, 14.0], [190.0, 4.0], [191.0, 8.0], [151.0, 18.0]], red)
}

/// Bauhaus: the three forms in the three colours, and the lines that order them.
fn planes(p: Paint) -> Shape {
    let s = p.spec;
    let dark = p.dark();
    let (red, yellow, blue) = (srgb(0xd4332b), srgb(0xf2c230), srgb(0x1f4fa3));
    let ink = if dark { srgb(0xf2efe6) } else { s.ink };
    // Each form keeps its colour unless the ground already is that colour; then it is set in
    // paper, so all three are always there to be read.
    let paper = srgb(0xf4efe2);
    let clear = |c: Color| if crate::color::wcag(c, s.bg_sidebar) < 1.35 { paper } else { c };
    let mut shape = Shape::new().rect([24.0, 30.0, 62.0, 62.0], clear(red));
    shape = disc(shape, 118.0, 62.0, 36.0, clear(blue).alpha(0.94));
    shape = shape.fill(vec![[120.0, 108.0], [156.0, 44.0], [192.0, 108.0]], clear(yellow));
    shape = shape.rect([10.0, 108.0, 180.0, 3.0], ink).rect([24.0, 16.0, 3.0, 92.0], ink);
    shape.rect([34.0, 116.0, 60.0, 1.5], ink)
}

/// Painterly: washes laid over each other while wet, each with the darker edge pigment
/// leaves where it dries, and a few strokes of a loaded brush.
fn wash(p: Paint) -> Shape {
    let _ = p.spec;
    let dark = p.dark();
    let a = if dark { srgb(0x3f6fa8) } else { srgb(0xe58a4e) };
    let b = if dark { srgb(0x8a5fb0) } else { srgb(0x4f86a8) };
    let c = if dark { srgb(0xd9a441) } else { srgb(0xc9573a) };
    let blot = |shape: Shape, cx: f32, cy: f32, r: f32, seed: f32, color: Color| {
        let ring = |scale: f32| -> Vec<[f32; 2]> {
            (0..48)
                .map(|i| {
                    let t = i as f32 / 48.0 * std::f32::consts::TAU;
                    let wobble = 1.0 + 0.16 * (3.0 * t + seed).sin() + 0.09 * (7.0 * t + 2.0 * seed).sin() + 0.05 * (13.0 * t + seed).cos();
                    [cx + r * scale * wobble * t.cos() * 1.25, cy + r * scale * wobble * t.sin()]
                })
                .collect()
        };
        // The edge, where pigment gathers; then the body of the wash inside it.
        let mut edge = ring(1.0);
        edge.push(edge[0]);
        // Pigment pools toward the rim: four passes, each a little smaller and paler, and the
        // faintest line where the wash stopped.
        shape
            .fill(ring(1.0), color.alpha(0.20))
            .fill(ring(0.93), color.alpha(0.10))
            .fill(ring(0.80), color.alpha(0.10))
            .fill(ring(0.55), color.alpha(0.08))
            .stroke(edge, 0.5, color.alpha(0.28))
    };
    let mut shape = blot(Shape::new(), 66.0, 58.0, 44.0, 0.4, a);
    shape = blot(shape, 132.0, 70.0, 40.0, 2.1, b);
    shape = blot(shape, 98.0, 92.0, 26.0, 4.0, c);
    // A spatter thrown off the brush.
    for (x, y, r) in [(170.0, 26.0, 2.2), (178.0, 34.0, 1.2), (164.0, 18.0, 1.0), (30.0, 104.0, 1.6), (22.0, 96.0, 0.9)] {
        shape = disc(shape, x, y, r, c.alpha(0.5));
    }
    shape
}

/// Risograph: two plates, each a flat shape in one ink, printed a little out of register so
/// the overlap makes the third colour.
fn overprint(p: Paint) -> Shape {
    let s = p.spec;
    let dark = p.dark();
    let pink = srgb(0xff5c8a);
    let blue = if dark { srgb(0x4f7dff) } else { srgb(0x1f3fb3) };
    // Inks are translucent: where the plates cross, both show.
    let mut shape = disc(Shape::new(), 78.0, 60.0, 42.0, pink.alpha(0.82));
    shape = shape.fill(vec![[84.0, 112.0], [132.0, 22.0], [184.0, 112.0]], blue.alpha(0.78));
    // The pink plate again, two points off: the misregistration.
    let mut ring: Vec<[f32; 2]> = (0..=48).map(|i| i as f32 / 48.0 * std::f32::consts::TAU).map(|t| [81.0 + 42.0 * t.cos(), 62.5 + 42.0 * t.sin()]).collect();
    ring.push(ring[0]);
    shape = shape.stroke(ring, 1.0, blue.alpha(0.7));
    // Halftone: a field of dots thinning out to the corner.
    for row in 0..6 {
        for col in 0..9 {
            let r = 2.2 - 0.22 * (row + col) as f32;
            if r > 0.3 {
                shape = disc(shape, 16.0 + 7.0 * col as f32, 100.0 + 5.5 * row as f32, r, blue.alpha(0.8));
            }
        }
    }
    // Registration mark.
    let ink = s.ink;
    let mut mark: Vec<[f32; 2]> = (0..=24).map(|i| i as f32 / 24.0 * std::f32::consts::TAU).map(|t| [182.0 + 5.0 * t.cos(), 16.0 + 5.0 * t.sin()]).collect();
    mark.push(mark[0]);
    shape.stroke(mark, 0.8, ink).stroke(vec![[174.0, 16.0], [190.0, 16.0]], 0.8, ink).stroke(vec![[182.0, 8.0], [182.0, 24.0]], 0.8, ink)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn pictorial_directions_have_a_scene_in_both_appearances_and_the_rest_have_none() {
        let mut drawn = 0;
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.0);
                let scene = vignette(p, 180.0);
                assert_eq!(scene.is_some(), p.spec.idiom.scene != Scene::None, "{}", theme.id());
                drawn += usize::from(scene.is_some());
            }
        }
        assert!(drawn >= 20, "only {drawn} scenes drawn");
    }
}
