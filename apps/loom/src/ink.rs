use super::*;
use color::{luminance, mix_srgb, srgb, wcag};
use rune::Color;

// Anchor each role to a different relative luminance, even when a theme
// deliberately uses a single ink for every semantic status.
fn level(c: Color, y: f32) -> Color {
    let src = luminance(c);
    let (base, t) = if y > src {
        (1., (y - src) / (1. - src))
    } else {
        (0., (src - y) / src.max(f32::EPSILON))
    };
    let adjust = |v: f32| v + (base - v) * t;
    Color {
        r: adjust(c.r),
        g: adjust(c.g),
        b: adjust(c.b),
        a: 1.,
    }
}
pub fn ramp(p: Paint) -> [Color; 4] {
    if p.theme == DirectionTheme::GameBoyDmg {
        return if p.dark() {
            [0x78c8a0, 0x112620, 0xb6f0d0, 0x3d8c68]
        } else {
            [0x306230, 0xc4cfa1, 0x0f380f, 0x8b956d]
        }
        .map(srgb);
    }
    let colors = if p.theme == DirectionTheme::Blueprint {
        [0x22baff, 0xffb53f, 0xffffff, 0x376ccd].map(srgb)
    } else {
        [
            p.accent(),
            p.spec.status.warning.signal,
            p.text(),
            if p.dark() && p.theme == DirectionTheme::HardwareSpecimen {
                srgb(0x32c7ff)
            } else {
                p.spec.status.success.signal
            },
        ]
    };
    let levels = if p.dark() {
        [0.40, 0.62, 0.87, 0.16]
    } else {
        [0.13, 0.47, 0.022, 0.275]
    };
    std::array::from_fn(|i| level(colors[i], levels[i]))
}
pub fn quiet(p: Paint, bg: Color) -> Color {
    [p.muted(), mix_srgb(bg, p.text(), 0.76), p.text()]
        .into_iter()
        .find(|&c| wcag(c, bg) >= 4.6)
        .unwrap_or(p.text())
}
pub fn marker(p: Paint, m: &Model, i: usize, z: f32) -> El {
    let n = m.nodes[i];
    let c = if m.severe(i) {
        p.danger()
    } else if n.hbm() {
        ramp(p)[0]
    } else {
        ramp(p)[2]
    };
    let dot = el().size(8. * z, 8. * z).radius(p.round(4. * z));
    if m.cfg.bypass[i] {
        dot.border(z, p.muted())
    } else if n.hbm() && !m.severe(i) {
        dot.border(2. * z, c)
    } else {
        dot.fill(c)
    }
}
#[test]
fn every_skin_separates_all_roles() {
    assert_eq!(DirectionTheme::VANGUARD.len() * 2, 48);
    for &theme in DirectionTheme::VANGUARD {
        for dark in [false, true] {
            let data = ramp(Paint::themed(theme, dark, Density::Standard, 2.));
            for (i, &a) in data.iter().enumerate() {
                for &b in &data[..i] {
                    assert!(
                        (luminance(a) - luminance(b)).abs() > 0.06 && color::delta_e(a, b) > 0.07,
                        "{theme:?} {dark}: {a:?} vs {b:?}"
                    );
                }
            }
        }
    }
}
