use crate::Appearance;
use rune::{Color, Env, Runtime};
use rune_ui::{
    Density, DirectionTheme, Paint, Selection, SpecimenPalette, TreeView,
    color::wcag,
    tree::{Node, TreeModel},
};

// tree::selection is crate-private. Sample its actual consumer instead of
// duplicating the theme-specific branches or testing raw select_fill tokens.
fn selected(p: Paint) -> Option<(Color, Color)> {
    let mut model = TreeModel::new();
    model.insert(None, "probe", Node::new("Selected row"));
    model.select("probe");
    let mut rt = Runtime::new(
        (model, p),
        |s, _| {
            let tree =
                TreeView::new(|m: &(TreeModel<Node>, Paint)| &m.0, |m| &mut m.0).build(s.1, s);
            rune::col().h(120.).fill(s.1.spec.bg_sidebar).child(tree)
        },
        (280., 120.),
        Env::new(p.dark(), 1. / p.hair),
    );
    rt.frame(0.);
    rt.settle_all();
    rt.frame(0.016);
    let nodes = rt.elements();
    let (i, label) = nodes
        .iter()
        .enumerate()
        .find(|(_, e)| e.text.as_deref() == Some("Selected row"))?;
    let row = crate::audit_layout::ancestors(&nodes, i)
        .map(|j| &nodes[j])
        .find(|e| e.role == "treeitem")?;
    Some((row.fill, label.text_color?))
}
fn ground(fill: Color, ink: Color, paper: Color, rules: bool) -> bool {
    wcag(ink, fill) >= 4.5 && (rules || wcag(fill, paper) >= 1.25)
}
fn polar(c: Color) -> (f32, f32) {
    let [_, a, b, _] = c.to_oklab();
    (a.hypot(b), b.atan2(a).to_degrees())
}
fn drift(fill: Color, ink: Color) -> Option<(f32, f32)> {
    let (c, h) = polar(fill);
    let (other, hue) = polar(ink);
    let dh = 180. - ((h - hue).abs() - 180.).abs();
    let dc = (c - other).abs();
    (c > 0.14 && (dc > 0.05 || dh > 12.)).then_some((dc, dh))
}
/// Specimen is one direction with many palettes; all of this appearance's must hold.
fn paints(theme: DirectionTheme, a: Appearance) -> Vec<(&'static str, Paint)> {
    if theme != DirectionTheme::Specimen {
        let p = Paint::themed(theme, a.dark, Density::Standard, a.scale);
        return vec![("palette", p)];
    }
    SpecimenPalette::ALL
        .iter()
        .filter(|palette| palette.dark() == a.dark)
        .map(|&palette| {
            let p = Paint::themed_with_palette(theme, a.dark, Density::Standard, a.scale, palette);
            (palette.id(), p)
        })
        .collect()
}
pub fn check(theme: DirectionTheme, a: Appearance, out: &mut Vec<String>) {
    for (id, p) in paints(theme, a) {
        let s = p.spec;
        if let Some((dc, dh)) = drift(p.accent_fill(), p.accent()) {
            out.push(format!("{id}: [PALETTE_COLLISION] accent fill/ink: chroma delta={dc:.4} (max 0.05), hue delta={dh:.2}° (max 12°)"));
        }
        let rules = s.idiom.selection == Selection::Rules;
        let Some((fill, ink)) = selected(p) else {
            out.push(format!(
                "{id}: [TREE_SELECTION_GROUND] missing selected probe row or ink"
            ));
            continue;
        };
        if !ground(fill, ink, s.bg_sidebar, rules) {
            out.push(format!(
                "{id}: [TREE_SELECTION_GROUND] treeitem: ink/fill={:.3} need 4.5, fill/sidebar={:.3} need {}",
                wcag(ink, fill),
                wcag(fill, s.bg_sidebar),
                if rules { "Rules exemption" } else { "1.25" }
            ));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accent_drift_and_ground() {
        let red = rune_ui::color::srgb(0xff3b30);
        assert!(drift(red, rune_ui::color::srgb(0xf07065)).is_some());
        assert!(drift(red, red).is_none());
        assert!(!ground(Color::BLACK, Color::WHITE, Color::BLACK, false));
        assert!(ground(Color::BLACK, Color::WHITE, Color::BLACK, true));
        assert!(!ground(Color::BLACK, Color::BLACK, Color::WHITE, false));
    }
    #[test]
    fn selection_probe_realizes_all_skins() {
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let a = Appearance {
                    dark,
                    ..Default::default()
                };
                let paints = paints(theme, a);
                assert!(!paints.is_empty(), "{theme:?} {dark}");
                for (id, p) in paints {
                    let (fill, ink) = selected(p).unwrap();
                    assert!(
                        fill.a > 0.99 && ink.a > 0.99,
                        "{theme:?} {id} {dark} {fill:?} {ink:?}"
                    );
                }
            }
        }
    }
}
