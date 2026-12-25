//! Window-scale atmospheres. Only the unprinted margins receive pigment.
use crate::{
    color::srgb,
    material::fbm,
    theme::{Atmosphere, Paint},
};
use rune::{El, Pixels, col, el, row};

fn plane() -> El {
    el().absolute(0., 0.).w_full().h_full().inert().a11y_hidden()
}

pub fn layer(p: Paint) -> Option<El> {
    let art = match p.spec.atmosphere {
        Atmosphere::None => return None,
        Atmosphere::Wash => wash(p),
        Atmosphere::Bokashi => {
            let sky = srgb(if p.dark() { 0x080f24 } else { 0x123f68 });
            let horizon = srgb(if p.dark() { 0x52658a } else { 0xd39946 });
            plane().child(el().w_full().h(216.).linear_gradient(std::f32::consts::PI, [
                (0., sky.alpha(0.52)), (0.46, sky.alpha(0.04)),
                (0.66, horizon.alpha(0.23)), (1., horizon.alpha(0.)),
            ]))
        }
        Atmosphere::WindowLight => {
            let sun = srgb(if p.dark() { 0xff9863 } else { 0xffefbc });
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
                .child(window_light(p))
        }
    };
    Some(art.key("atmosphere").inert().a11y_hidden())
}

// A margin is a periodic strip measured in points. Only the *length* repeats;
// a wide window exposes more of the same sheet instead of stretching the tooth.
const LENGTH: usize = 512;
const DEPTH: usize = 72;
fn margin(side: usize, dark: bool) -> Pixels {
    let vertical = side < 2;
    let (w, h) = if vertical { (DEPTH, LENGTH) } else { (LENGTH, DEPTH) };
    let mut rgba = Vec::with_capacity(w * h * 4);
    let seed = 13 + side as i32 * 19;
    let palette = if dark {
        [[83., 151., 201.], [218., 167., 99.], [203., 98., 79.]]
    } else {
        [[36., 80., 126.], [196., 128., 41.], [179., 62., 35.]]
    };
    for y in 0..h {
        for x in 0..w {
            let (u, v) = if vertical { (y, x) } else { (x, y) };
            let v = if side % 2 == 1 { DEPTH - 1 - v } else { v } as f32;
            let u = u as f32;
            let field = |cells, offset| fbm(u, v, LENGTH as f32, cells, seed + offset);
            let pool = field(8, 0);
            let tooth = field(186, 4);
            let reach = 29. + 90. * pool + 26. * (field(34, 9) - 0.5) + 9. * (tooth - 0.5);
            let depth = (1. - 2. * v / reach).clamp(0., 1.);
            let dilution = depth * depth * (3. - 2. * depth);
            let alpha = dilution * (0.055 + 0.26 * pool) * (0.55 + 0.9 * tooth);
            let tint = (field(4, 13) * 2.6 - 0.65).clamp(0., 1.);
            for (a, b) in palette[0].into_iter().zip(palette[1 + side % 2]) {
                rgba.push((a + (b - a) * tint) as u8);
            }
            rgba.push((255. * alpha) as u8);
        }
    }
    Pixels::from_rgba(w as u32, h as u32, rgba)
}
thread_local! {
    static DAY: [Pixels;4] = std::array::from_fn(|i|margin(i,false));
    static NIGHT: [Pixels;4] = std::array::from_fn(|i|margin(i,true));
}
fn wash(p: Paint) -> El {
    let strips = if p.dark() { &NIGHT } else { &DAY };
    let (w, h) = (2. * DEPTH as f32, 2. * LENGTH as f32);
    let side = |i: usize| {
        strips.with(|tiles| {
            if i < 2 {
                el().w(w).h_full().pixels_tile(&tiles[i], [w, h])
            } else {
                el().h(w).w_full().pixels_tile(&tiles[i], [h, w])
            }
        })
    };
    plane()
        .child(
            row()
                .absolute(0., 0.)
                .w_full()
                .h_full()
                .child(side(0))
                .child(el().grow(1.))
                .child(side(1)),
        )
        .child(
            col()
                .absolute(0., 0.)
                .w_full()
                .h_full()
                .child(side(2))
                .child(el().grow(1.))
                .child(side(3)),
        )
}

// Project the window into a sheared coordinate frame. The penumbra widens
// away from the sill, so the mullion shadows lose definition down the page.
fn window_light(p: Paint) -> El {
    thread_local! {
        static PANE: Pixels = {
            let mut rgba = Vec::with_capacity(256 * 160 * 4);
            for y in 0..160 {
                let v = y as f32 / 160.;
                let spread = 0.023 + 0.065 * v;
                let pane = |d: f32, width: f32| {
                    let t = ((width + spread - d.abs()) / (2. * spread)).clamp(0.,1.);
                    t*t*(3.-2.*t)
                };
                let row = pane(v - 0.065, 0.14) + pane(v - 0.39, 0.135);
                for x in 0..256 {
                    let u = x as f32 / 256. - 0.44 * v;
                    let col = pane(u - 0.075, 0.097) + pane(u - 0.31, 0.105);
                    let orb = |x: f32, y: f32, r: f32| pane(((u + 0.44*v - x)*1.6_f32).hypot(v-y), r);
                    let bloom = 0.18 * orb(0.49, 0.14, 0.041) + 0.12 * orb(0.56, 0.21, 0.024);
                    let transmission = (row*col*(1.-v).powi(2) + bloom).clamp(0.,1.);
                    rgba.extend([255,255,255,(255.*transmission) as u8]);
                }
            }
            Pixels::from_rgba(256,160,rgba)
        };
    }
    let beam = if p.dark() {
        srgb(0xffb186).alpha(0.15)
    } else {
        srgb(0xfff2cc).alpha(0.68)
    };
    plane().pixels_fit(&PANE.with(Clone::clone), rune::SurfaceFit::Fill).surface_anchor(rune::Align::Start, rune::Align::Start).pixels_tint(beam)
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
        assert_eq!(drawn, 6);
    }
}
