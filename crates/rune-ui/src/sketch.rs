//! Lines drawn by hand: a frame, a rule and an underline whose two pen passes wander apart and
//! cross, overshooting their corners, for the one direction that draws its boxes instead of
//! ruling them. The wobble is in the geometry; the type stays set.
//!
//! Every stroke is a tiled, analytically drawn band ([`Texture::Scribble`]), so a frame fits a
//! box of any size without knowing it and costs four textured quads.

use rune::{Color, El, el};

use crate::material::{self, SCRIBBLE_BAND, Texture};
use crate::theme::Paint;

/// How far a stroke runs past the corner it meets.
const OVERSHOOT: f32 = 3.0;
/// How far inside the box's edge a stroke's centre line sits.
const INSET: f32 = 1.0;

fn stroke(p: Paint, key: &str, texture: Texture, color: Color) -> Option<El> {
    let scale = if p.hair > 0.0 { 1.0 / p.hair } else { 1.0 };
    let pixels = material::tile(texture, scale)?;
    Some(el().key(key.to_owned()).pixels_tile(&pixels, [192.0, 192.0]).pixels_tint(color).inert().a11y_hidden())
}

/// The four edges of a hand-drawn box in `color`, to add as the first children of the element
/// they frame. Opposite edges are drawn by different hands, so they never wobble in step.
pub fn frame(p: Paint, color: Color) -> Vec<El> {
    let half = SCRIBBLE_BAND / 2.0 - INSET;
    let edges = [
        ("sketch-top", Texture::Scribble, true, [Some(-OVERSHOOT), Some(-half), Some(-OVERSHOOT), None]),
        ("sketch-bottom", Texture::ScribbleAlt, true, [Some(-OVERSHOOT), None, Some(-OVERSHOOT), Some(-half)]),
        ("sketch-left", Texture::ScribbleV, false, [Some(-half), Some(-OVERSHOOT), None, Some(-OVERSHOOT)]),
        ("sketch-right", Texture::ScribbleVAlt, false, [None, Some(-OVERSHOOT), Some(-half), Some(-OVERSHOOT)]),
    ];
    edges
        .into_iter()
        .filter_map(|(key, texture, flat, [l, t, r, b])| {
            let line = stroke(p, key, texture, color)?.pin(l, t, r, b);
            Some(if flat { line.h(SCRIBBLE_BAND) } else { line.w(SCRIBBLE_BAND) })
        })
        .collect()
}

/// A hand-drawn rule across its parent, standing `height` points tall in the layout with the
/// stroke centred in it.
pub fn rule(p: Paint, key: &str, color: Color, height: f32) -> El {
    let line = stroke(p, "stroke", Texture::Scribble, color)
        .map(|s| s.pin(Some(0.0), Some((height - SCRIBBLE_BAND) / 2.0), Some(0.0), None).h(SCRIBBLE_BAND));
    el().key(key.to_owned()).w_full().h(height).a11y_hidden().children(line)
}

/// A hand-drawn underline pinned to the foot of its parent.
pub fn underline(p: Paint, key: &str, color: Color) -> Option<El> {
    Some(stroke(p, key, Texture::ScribbleAlt, color)?.pin(Some(-2.0), None, Some(-2.0), Some(-SCRIBBLE_BAND / 2.0)).h(SCRIBBLE_BAND))
}

/// A hand-drawn upright rule down the middle of an element `width` points wide.
pub fn upright(p: Paint, key: &str, color: Color, width: f32) -> Option<El> {
    Some(
        stroke(p, key, Texture::ScribbleV, color)?
            .pin(Some((width - SCRIBBLE_BAND) / 2.0), Some(0.0), None, Some(0.0))
            .w(SCRIBBLE_BAND),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn a_frame_has_four_edges_and_a_rule_keeps_its_height() {
        let p = Paint::themed(DirectionTheme::HandDrawnSketch, false, Density::Standard, 2.0);
        assert!(p.spec.sketch);
        assert_eq!(frame(p, p.spec.ink).len(), 4);
        let _ = rule(p, "rule", p.spec.ink, 6.0);
        assert!(underline(p, "u", p.spec.ink).is_some() && upright(p, "v", p.spec.ink, 6.0).is_some());
    }

    #[test]
    fn only_the_sketched_direction_draws_by_hand() {
        let drawn: Vec<_> = DirectionTheme::ALL
            .into_iter()
            .filter(|t| Paint::themed(*t, false, Density::Standard, 2.0).spec.sketch)
            .collect();
        assert_eq!(drawn, [DirectionTheme::HandDrawnSketch]);
    }
}
