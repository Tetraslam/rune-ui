//! How a direction answers the hand: what a hover looks like, how a press travels, where the
//! keyboard's ring sits.
//!
//! - **Dither** sweeps its lit ink in from the leading edge with the field's dots
//!   behind it, ignites the rim and lights the glyph. Copy stays on a flat, checked colour.
//! - **Computah** reverses, ink for paper, in the frame the pointer arrives.
//! - **Drafting** rules the row off with one device pixel.
//! - **Studio, Editorial and Specimen** wash toward the ink.
//! - **Reduce Motion** lands every state at once; nothing here depends on travel to be read.

use rune::{Anim, AnimExt, Color, Curve, Easing, El, Shadow, el};

use crate::DirectionTheme::{self, Computah, Dither, Drafting};
use crate::color::mix_srgb;
use crate::reactive_field::{FieldInks, dots};
use crate::theme::Paint;

/// The keyboard ring a direction draws: `(width, offset from the edge, colour)`.
pub fn ring(p: Paint) -> (f32, f32, Color) {
    let s = p.spec;
    match p.theme {
        DirectionTheme::Studio | DirectionTheme::Editorial => (2.0, 2.0, s.focus),
        DirectionTheme::Specimen | Drafting => (1.0, 3.0, s.focus),
        Computah => (2.0, 2.0, s.ink),
        Dither => (1.5, 2.0, FieldInks::of(p.dark()).rim),
    }
}

/// Where the ring sits for a control that asked for it `nudge` points out: the direction's own
/// offset further out, or, for a ring asked inside (a full-width row, a clipped cell), at least
/// that far inside whatever the direction prefers.
pub fn ring_offset(p: Paint, nudge: f32) -> f32 {
    let (_, offset, _) = ring(p);
    if nudge < 0.0 { nudge + offset.min(0.0) } else { offset + nudge }
}

/// Gives `el` the direction's keyboard ring, `nudge` points further out than the direction
/// puts it (negative for a ring that must sit inside).
pub fn focus_ring(el: El, p: Paint, nudge: f32) -> El {
    let (width, _, color) = ring(p);
    el.focus_ring(width, ring_offset(p, nudge), color)
}

/// The curves a hover arrives and leaves on: a quick rise and a short decay, or neither under
/// Reduce Motion. A ground that reverses under its copy never uses them; it cuts.
pub fn hover_curves(p: Paint) -> (Anim, Anim) {
    let out = p.spec.motion.hover_out();
    if p.reduced_motion || out <= 0.0 {
        return (Anim::INSTANT, Anim::INSTANT);
    }
    let ease = |secs| Curve::tween(secs, Easing::EASE_OUT).into();
    // The curtain is the one hover with distance to cover.
    if p.theme == Dither { (ease(0.18), ease(0.14)) } else { (ease(0.055), ease(out)) }
}

/// The colour a Dither curtain lays over `ground`. Dark takes the field's lit ink whole; Light
/// takes a wash of the rim, so copy keeps its own ink while the edge passes under it.
pub(crate) fn curtain(p: Paint, ground: Color) -> Color {
    let inks = FieldInks::of(p.dark());
    if p.dark() { inks.lit } else { mix_srgb(ground, inks.rim, 0.16) }
}

/// Steps the curtain crosses its host in.
const FOLDS: u8 = 8;

/// A layer that sweeps `fill` in from the leading edge while the nearest hover group is lit,
/// clipped to `radius`. Put it before the host's content. `fill` must be opaque: each fold lies
/// over the ones before it, so no seam can show between them.
///
/// The folds never move or scale. They light in turn, so Reduce Motion lands on the same tree.
/// Neither this layer nor its parents may be `inert`: Rune holds an inert member's own
/// `group_motion` at rest.
pub(crate) fn sweep(p: Paint, fill: Color, radius: f32) -> El {
    let (arrive, leave) = hover_curves(p);
    let grain = FieldInks::of(p.dark()).rim.alpha(if p.dark() { 0.10 } else { 0.12 });
    let fold = |i: u8| {
        let arrive = if p.reduced_motion {
            arrive
        } else {
            Curve::tween(0.07, Easing::EASE_OUT).delay(0.014 * f32::from(i))
        };
        el().key(format!("fold-{i}"))
            .absolute(0.0, 0.0)
            .w_frac(f32::from(i + 1) / f32::from(FOLDS))
            .h_full()
            .fill(fill)
            .group_opacity(0.0, 1.0)
            .group_motion(arrive, leave)
    };
    let host = el().key("curtain").absolute(0.0, 0.0).w_full().h_full().a11y_hidden();
    p.corner(host, radius)
        .clip_rounded(p.round(radius))
        .group_opacity(0.0, 1.0)
        .children((0..FOLDS).map(fold))
        .child(dots(grain).key("curtain-grain"))
}

/// Dither's ignited rim and its soft halo, lit by the nearest hover group. Unclipped.
pub(crate) fn halo(p: Paint, radius: f32) -> El {
    let rim = FieldInks::of(p.dark()).rim;
    let face = el().key("halo").absolute(0.0, 0.0).w_full().h_full().inert().a11y_hidden();
    p.corner(face, radius)
        .border(p.hair.max(1.0), rim.alpha(if p.dark() { 0.40 } else { 0.55 }))
        .box_shadow(Shadow { blur: 30.0, spread: -8.0, color: rim.alpha(0.20), ..Shadow::default() })
        .group_opacity(0.0, 1.0)
}

/// A glyph that takes the rim's light while its hover group is lit. For a neutral ground only.
pub(crate) fn glint(glyph: El, p: Paint) -> El {
    if p.theme == Dither { glyph.group_color(FieldInks::of(p.dark()).rim) } else { glyph }
}

/// Sets every piece of copy and every glyph under `el` to `ink` while its hover group is lit,
/// for a host whose ground reverses. Anything on an opaque chip of its own keeps its ink.
pub(crate) fn reversed(mut el: El, ink: Color) -> El {
    if el.vis.fill.a > 0.5 {
        return el;
    }
    el.children = std::mem::take(&mut el.children).into_iter().map(|child| reversed(child, ink)).collect();
    if el.text.is_some() || el.vis.icon.is_some() { el.group_color(ink) } else { el }
}

/// Dresses an unselected `row` (not yet given its content) to answer the pointer. Call it where
/// [`crate::ornament::selected`] would be called for the selected row: the shapes it adds lie
/// under the row's children.
pub fn hover_row(row: El, p: Paint, radius: f32) -> El {
    hover_echo(row.hover_group(), p, radius)
}

/// [`hover_row`] for a row inside a hover group of its own making (a navigation item whose hit
/// area is larger than what it paints): the same shapes, lit by the nearest group.
pub fn hover_echo(row: El, p: Paint, radius: f32) -> El {
    let (arrive, leave) = hover_curves(p);
    // The group's own track carries the curve; the shapes follow it. They stand a point clear
    // of their neighbours, so a hovered row never joins a selected one.
    let row = p.corner(row, radius).hover_motion(arrive, leave);
    let under = el().key("hover-wash").pin(Some(0.0), Some(1.0), Some(0.0), Some(1.0)).a11y_hidden();
    let tint = p.text().alpha(if p.dark() { 0.07 } else { 0.045 });
    match p.theme {
        Dither => row.child(under.child(sweep(p, curtain(p, p.spec.bg_panel), radius))),
        Drafting => row.child(
            under.fill(tint).border_sides([p.hair, 0.0, p.hair, 0.0], p.text().alpha(0.28)).group_opacity(0.0, 1.0),
        ),
        // The caller's copy cannot be reversed from here, so the ground stays paper.
        Computah => row.child(under.fill(p.text().alpha(0.10)).group_opacity(0.0, 1.0)),
        _ => row.child(p.corner(under, radius).fill(tint).group_opacity(0.0, 1.0)),
    }
}

/// Gives a pressable control `el` the direction's hover and press over its own fill, whatever
/// its content: only a press may reverse the ink, because only a press reaches copy inside.
pub fn control(el: El, p: Paint, hover: Color, pressed: Color) -> El {
    let s = p.spec;
    let (arrive, leave) = hover_curves(p);
    match p.theme {
        Computah => el
            .hover(s.ink.alpha(0.10))
            .press(s.ink)
            .press_color(s.bg_panel)
            .press_border(s.ink)
            .press_motion(Anim::INSTANT, Anim::INSTANT),
        Drafting => el.hover(hover).hover_border(s.ink).press(pressed),
        _ => el.hover(hover).press(pressed),
    }
    .hover_motion(arrive, leave)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Density;

    fn paints() -> impl Iterator<Item = Paint> {
        DirectionTheme::ALL
            .into_iter()
            .flat_map(|theme| [false, true].map(|dark| Paint::themed(theme, dark, Density::Standard, 2.0)))
    }

    #[test]
    fn every_direction_has_a_ring_that_can_be_seen() {
        for p in paints() {
            let (width, _, color) = ring(p);
            assert!(width >= 1.0);
            let contrast = crate::color::wcag(rune_kit::over(color, p.spec.bg_panel), p.spec.bg_panel);
            assert!(contrast >= 2.4, "{} dark={}: ring contrast {contrast:.2}", p.theme.id(), p.dark());
        }
    }

    #[test]
    fn a_ring_asked_inside_stays_inside() {
        for p in paints() {
            assert!(ring_offset(p, -2.0) <= -2.0);
            assert!(ring_offset(p, 0.0) >= ring(p).1);
        }
    }

    #[test]
    fn hover_lands_at_once_only_under_reduced_motion() {
        for p in paints() {
            assert_eq!(hover_curves(p.with_reduced_motion(true)), (Anim::INSTANT, Anim::INSTANT));
            assert_ne!(hover_curves(p).1, Anim::INSTANT);
        }
    }

    #[test]
    fn copy_reads_on_the_curtain_from_edge_to_edge() {
        for dark in [false, true] {
            let p = Paint::themed(Dither, dark, Density::Standard, 2.0);
            for ground in [p.spec.bg_panel, p.spec.bg_control, p.spec.bg_card] {
                let contrast = crate::color::wcag(p.text(), curtain(p, ground));
                assert!(contrast >= 7.0, "dark={dark}: {contrast:.2}");
            }
        }
    }

    #[test]
    fn every_fold_lights_under_the_pointer_and_leaves_with_it() {
        for reduced in [false, true] {
            let p = Paint::themed(Dither, true, Density::Standard, 2.0).with_reduced_motion(reduced);
            let view = |p: &Paint, _: &mut rune::Cx<Paint>| {
                rune::col().size(200.0, 80.0).child(hover_row(rune::row().key("row").h(28.0), *p, 6.0))
            };
            let mut rt = rune::Runtime::new(p, view, (200.0, 80.0), rune::Env::new(true, 2.0));
            let mut folds = |x: f32, y: f32| -> Vec<f32> {
                rt.pointer_move(x, y);
                (0..60).for_each(|_| _ = rt.frame(1.0 / 60.0));
                let lit = |e: &rune::ElementInfo| e.key.as_deref().is_some_and(|k| k.starts_with("fold-"));
                rt.elements().iter().filter(|e| lit(e)).map(|e| e.opacity).collect()
            };
            assert_eq!(folds(100.0, 70.0), [0.0; FOLDS as usize]);
            assert_eq!(folds(100.0, 14.0), [1.0; FOLDS as usize], "reduced={reduced}");
            assert_eq!(folds(100.0, 70.0), [0.0; FOLDS as usize]);
        }
    }

    #[test]
    fn a_reversed_row_leaves_opaque_chips_alone() {
        let chip = rune::row().fill(Color::WHITE).child(rune::text("3"));
        let row = reversed(rune::row().child(rune::text("Ada")).child(chip), Color::BLACK);
        assert_eq!(row.children[0].vis.cold.group_color, Some(Color::BLACK));
        assert_eq!(row.children[1].children[0].vis.cold.group_color, None);
    }

    #[test]
    fn every_direction_dresses_rows_and_controls() {
        for p in paints() {
            for p in [p, p.with_reduced_motion(true)] {
                let _ = hover_row(rune::row().key("row"), p, p.m.radii.md);
                let _ = control(rune::row().key("button"), p, p.k.c.hover, p.k.c.pressed);
            }
        }
    }
}
