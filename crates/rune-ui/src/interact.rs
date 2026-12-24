//! How a direction answers the hand: what a hover looks like, how a press travels, where the
//! keyboard's ring sits. One uniform grey overlay would make every direction the same machine;
//! here each state is drawn in the direction's own material.
//!
//! - **Hover echoes the selection.** A row under the pointer shows a quieter form of what it
//!   would look like selected: a dashed key line where selection is an outline, a faint bar
//!   where it is a bar, hairlines where it is rules, a hollow pointer where it is a cursor.
//!   The two operating systems from before hover existed (Windows 95, System 7) show none.
//! - **Press is the material giving.** Studio controls squeeze, hard-offset ones sink into
//!   their shadow, bevels invert, gels darken ([`crate::motion::tactile_press`]).
//! - **Focus is the direction's own line.** A two-point accent halo in studio directions, a
//!   heavy black frame in brutalist ones, a one-point inner rectangle in 1995.
//! - **Reduce Motion** lands every state at once; nothing here depends on travel to be read.

use rune::{Anim, Color, Curve, Easing, El, el};

use crate::ornament;
use crate::theme::{MotionProfile, Paint, Selection, SurfaceStyle};

/// The keyboard ring a direction draws: `(width, offset from the edge, colour)`.
pub fn ring(p: Paint) -> (f32, f32, Color) {
    let s = p.spec;
    match s.surface_style {
        SurfaceStyle::StudioLit | SurfaceStyle::SoftBloom => (2.0, 1.0, s.focus),
        // A soft halo the width of the gel's own glow.
        SurfaceStyle::AquaGloss => (3.0, 0.0, s.focus.alpha(0.78)),
        // A second black frame, standing clear of the first.
        // (On a dark ground the black frame cannot be seen, so the second one is the ink's.)
        SurfaceStyle::HardOffset => {
            let seen = crate::color::wcag(s.border_strong, s.bg_panel) >= 2.4;
            (2.0, 2.0, if seen { s.border_strong } else { s.ink })
        }
        // The inner focus rectangle of a 1995 push button.
        SurfaceStyle::BevelClassic => (1.0, -4.0, s.ink),
        SurfaceStyle::PixelStep => (2.0, 2.0, s.ink),
        SurfaceStyle::TechnicalHairline => (1.0, 2.0, s.focus),
        SurfaceStyle::PrintOutline => (1.5, 1.5, s.focus),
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

/// The curves a hover arrives and leaves on: at once in, a short decay out, and no decay at
/// all in directions that cut or under Reduce Motion.
pub fn hover_curves(p: Paint) -> (Anim, Anim) {
    let out = p.spec.motion.hover_out();
    if p.reduced_motion || out <= 0.0 {
        return (Anim::INSTANT, Anim::INSTANT);
    }
    let arrive = match p.spec.motion {
        // Light takes a moment to pool.
        MotionProfile::Dreamy => Curve::tween(0.09, Easing::EASE_OUT).into(),
        _ => Anim::INSTANT,
    };
    (arrive, Curve::tween(out, Easing::EASE_OUT).into())
}

/// Whether rows answer the pointer at all. Windows 95 and System 7 lists do not: the pointer
/// is the feedback, and a list that lights under it reads as a later decade.
pub fn rows_hover(p: Paint) -> bool {
    !(matches!(p.spec.surface_style, SurfaceStyle::BevelClassic | SurfaceStyle::PixelStep)
        && p.spec.idiom.selection == Selection::Invert
        && p.spec.bg_well.is_some())
        && !is_system7(p)
}

fn is_system7(p: Paint) -> bool {
    p.spec.idiom.header == crate::theme::HeaderStyle::Striped
}

/// Dresses an unselected `row` (not yet given its content) to answer the pointer in the
/// direction's own idiom. Call it where [`ornament::selected`] would be called for the
/// selected row: the shapes it adds lie under the row's children.
pub fn hover_row(row: El, p: Paint, radius: f32) -> El {
    hover_echo(row.hover_group(), p, radius)
}

/// [`hover_row`] for a row inside a hover group of its own making (a navigation item whose hit
/// area is larger than what it paints): the same shapes, lit by the nearest group.
pub fn hover_echo(row: El, p: Paint, radius: f32) -> El {
    if !rows_hover(p) {
        return p.corner(row, radius);
    }
    let s = p.spec;
    let (arrive, leave) = hover_curves(p);
    let under = |key: &str| el().key(key.to_owned()).absolute(0.0, 0.0).w_full().h_full().a11y_hidden();
    let lit = |shape: El, strength: f32| shape.group_opacity(0.0, strength).group_motion(arrive, leave);
    let hair = p.hair.max(0.5);
    // The group's own track carries the curve; the shapes follow it.
    let row = p.corner(row, radius).hover_motion(arrive, leave);
    match s.idiom.selection {
        // A wash arrives as a lighter wash.
        Selection::Wash => row.child(lit(p.corner(under("hover-wash"), radius).fill(p.k.c.hover), 1.0)),
        // A solid block is announced by its own outline: the copy keeps its ink until you choose.
        Selection::Invert => {
            row.child(lit(under("hover-frame").border(s.border_width.max(1.0), s.select_fill), 1.0))
        }
        Selection::Bar => row
            .child(lit(under("hover-wash").fill(s.select_fill), 0.6))
            .child(lit(el().key("hover-bar").absolute(0.0, 0.0).w(3.0).h_full().fill(s.accent).a11y_hidden(), 0.35)),
        // The key line, not yet inked in: dashed.
        Selection::Outline => {
            let bw = s.border_width.max(1.0);
            row.child(lit(p.corner(under("hover-outline"), radius).border(bw, s.border_strong).border_dash(4.0 * bw, 3.0 * bw), 1.0))
        }
        Selection::Slab => row.child(lit(under("hover-slab").fill(s.shadow_color).slant(ornament::LEAN), 0.16)),
        Selection::Rules => row.child(lit(under("hover-rules").border_sides([hair, 0.0, hair, 0.0], s.border), 1.0)),
        // The cursor, hollow: where it would land.
        Selection::Cursor => row.child(lit(
            el().key("hover-cursor").absolute(2.0, 0.0).h_full().center().a11y_hidden().child(ornament::pointer(s.ink)),
            0.4,
        )),
        Selection::Marker => row.child(lit(
            el().key("hover-stroke")
                .absolute(2.0, 0.0)
                .w_full()
                .h_full()
                .py(4.0)
                .pr(4.0)
                .a11y_hidden()
                .child(el().w_full().h_full().radius(3.0).fill(s.select_fill).rotate(ornament::TILT)),
            0.4,
        )),
        // The reticle closing in: the two leading corners only.
        Selection::Brackets => {
            let w = s.border_width.max(1.0);
            row.child(lit(el().key("hover-tl").pin(Some(0.0), Some(0.0), None, None).size(7.0, 7.0).border_sides([w, 0.0, 0.0, w], s.border_strong).a11y_hidden(), 1.0))
                .child(lit(el().key("hover-bl").pin(Some(0.0), None, None, Some(0.0)).size(7.0, 7.0).border_sides([0.0, 0.0, w, w], s.border_strong).a11y_hidden(), 1.0))
        }
        Selection::Gloss => row.child(lit(
            p.corner(under("hover-gel"), radius)
                .fill(s.select_fill)
                .gradient(crate::color::mix_srgb(s.select_fill, Color::WHITE, 0.5), s.select_fill),
            0.16,
        )),
    }
}

/// Gives a pressable control `el` the direction's hover and press over its own fill: an ink
/// overlay in studio directions, a change of line in drawn ones, a change of light in glossy
/// ones, and nothing but the press in the two old operating systems.
pub fn control(el: El, p: Paint, hover: Color, pressed: Color) -> El {
    let s = p.spec;
    let (arrive, leave) = hover_curves(p);
    let el = match s.surface_style {
        // 1995: a button does not know the pointer is there until it is pressed.
        SurfaceStyle::BevelClassic => return el,
        SurfaceStyle::PixelStep => el.hover(hover).press(pressed),
        SurfaceStyle::AquaGloss | SurfaceStyle::SoftBloom => el.hover_brightness(1.06).press_brightness(0.93),
        SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline => el.hover(hover).hover_border(s.ink).press(pressed),
        SurfaceStyle::HardOffset => el.hover(hover).press(pressed),
        SurfaceStyle::StudioLit => el.hover(hover).press(pressed),
    };
    el.hover_motion(arrive, leave)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn every_direction_has_a_ring_that_can_be_seen() {
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.0);
                let (width, _, color) = ring(p);
                assert!(width >= 1.0, "{}", theme.id());
                let seen = rune_kit::over(color, p.spec.bg_panel);
                let contrast = crate::color::wcag(seen, p.spec.bg_panel);
                assert!(contrast >= 2.4, "{} dark={dark}: ring contrast {contrast:.2}", theme.id());
            }
        }
    }

    #[test]
    fn a_ring_asked_inside_stays_inside() {
        for theme in DirectionTheme::ALL {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = focus_ring(rune::row().key("r"), p, -2.0);
            assert!(ring_offset(p, -2.0) <= -2.0);
            assert!(ring_offset(p, 0.0) >= ring(p).1);
        }
    }

    #[test]
    fn hover_decays_only_where_the_direction_moves() {
        let cut = Paint::themed(DirectionTheme::RawText, false, Density::Standard, 2.0);
        assert_eq!(hover_curves(cut), (Anim::INSTANT, Anim::INSTANT));
        let studio = Paint::themed(DirectionTheme::BraunFunctionalism, false, Density::Standard, 2.0);
        assert_ne!(hover_curves(studio).1, Anim::INSTANT);
        assert_eq!(hover_curves(studio.with_reduced_motion(true)), (Anim::INSTANT, Anim::INSTANT));
        assert!(!rows_hover(Paint::themed(DirectionTheme::RetroWin95, false, Density::Standard, 2.0)));
        assert!(!rows_hover(Paint::themed(DirectionTheme::RetroClassicMac, false, Density::Standard, 2.0)));
        assert!(rows_hover(cut));
    }

    #[test]
    fn every_idiom_dresses_a_hovered_row() {
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.0);
                let _ = hover_row(rune::row().key("row"), p, p.m.radii.md);
                let _ = control(rune::row().key("button"), p, p.k.c.hover, p.k.c.pressed);
            }
        }
    }
}
