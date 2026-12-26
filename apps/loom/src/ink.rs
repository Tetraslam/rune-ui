use super::*;
use color::{mix_srgb, wcag};
use rune::Color;

pub fn ramp(p: Paint) -> [Color; 4] {
    p.data_ramp()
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
                        (color::luminance(a) - color::luminance(b)).abs() > 0.06
                            && color::delta_e(a, b) > 0.07,
                        "{theme:?} {dark}: {a:?} vs {b:?}"
                    );
                }
            }
        }
    }
}
