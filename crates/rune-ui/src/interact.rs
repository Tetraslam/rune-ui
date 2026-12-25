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
        SurfaceStyle::StudioLit | SurfaceStyle::SoftBloom => (2.0, 2.0, s.focus),
        // A soft halo the width of the gel's own glow.
        SurfaceStyle::AquaGloss => (3.0, 0.0, s.focus.alpha(0.78)),
        // A second black frame, standing clear of the first.
        // (On a dark ground the black frame cannot be seen, so the second one is the ink's.)
        SurfaceStyle::HardOffset => {
            let seen = crate::color::wcag(s.border_strong, s.bg_panel) >= 2.4;
            (2.0, 3.0, if seen { s.border_strong } else { s.ink })
        }
        // The inner focus rectangle of a 1995 push button.
        SurfaceStyle::BevelClassic => (1.0, -4.0, s.ink),
        SurfaceStyle::PixelStep => (2.0, 3.0, s.ink),
        SurfaceStyle::TechnicalHairline => (1.0, 3.0, s.focus),
        SurfaceStyle::PrintOutline => (1.5, 2.5, s.focus),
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
    let offset = ring_offset(p, nudge);
    if p.theme == crate::DirectionTheme::RetroWin95 && let Some(key) = el.key_ref() {
        // The tile is exactly two device pixels wide, including on fractional displays.
        let width = p.hair;
        thread_local! {
            static DOTS: rune::Pixels = rune::Pixels::from_rgba(2, 2, vec![
                255,255,255,255, 0,0,0,0, 0,0,0,0, 255,255,255,255,
            ]);
        }
        let inset = Some((-offset).max(2.));
        let pixel = DOTS.with(Clone::clone);
        let edge = |name, l, t, r, b| rune::el().key(name).pin(l, t, r, b)
            .pixels_tile(&pixel, [2. * width; 2]).pixels_tint(color).image_filter(rune::ImageFilter::Nearest);
        let reveal = if p.reduced_motion { Anim::INSTANT } else { Curve::tween(0.055, Easing::EASE_OUT).into() };
        let dots = rune::el().key("focus-dots").pin(inset, inset, inset, inset)
            .group_focus_within(key.to_owned()).group_opacity(0., 1.).group_motion(reveal, reveal)
            .a11y_hidden()
            .child(edge("t", Some(0.), Some(0.), Some(0.), None).h(width))
            .child(edge("b", Some(0.), None, Some(0.), Some(0.)).h(width))
            .child(edge("l", Some(0.), Some(0.), None, Some(0.)).w(width))
            .child(edge("r", None, Some(0.), Some(0.), Some(0.)).w(width));
        return el.no_focus_ring().child(dots);
    }
    el.focus_ring(width, offset, color)
}

/// The curves a hover arrives and leaves on: a quick rise, a short decay out, and no decay at
/// all in directions that cut or under Reduce Motion.
pub fn hover_curves(p: Paint) -> (Anim, Anim) {
    let out = p.spec.motion.hover_out();
    if p.reduced_motion || out <= 0.0 {
        return (Anim::INSTANT, Anim::INSTANT);
    }
    let arrive = match p.spec.motion {
        // Light takes a moment to pool.
        MotionProfile::Dreamy => Curve::tween(0.09, Easing::EASE_OUT).into(),
        _ => Curve::tween(0.055, Easing::EASE_OUT).into(),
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
    let (arrive, leave) = if !p.reduced_motion && p.spec.motion == MotionProfile::Instant {
        let quick = Curve::tween(0.05, Easing::EASE_OUT).into();
        (quick, quick)
    } else { hover_curves(p) };
    // Hover is never the selection again at half strength: it is a mark of its own, and it
    // stands a point clear of its neighbours so a hovered row never joins a selected one.
    let under = |key: &str| el().key(key.to_owned()).pin(Some(0.0), Some(CLEAR), Some(0.0), Some(CLEAR)).a11y_hidden();
    let lit = |shape: El, strength: f32| shape.group_opacity(0.0, strength).group_motion(arrive, leave);
    let tint = s.ink.alpha(if p.dark() { 0.07 } else { 0.045 });
    // A locator in the margin: a short upright stroke at the row's leading edge.
    let tick = |color: Color, w: f32| el().key("hover-tick").pin(Some(0.0), Some(6.0), None, Some(6.0)).w(w).fill(color).a11y_hidden();
    // The group's own track carries the curve; the shapes follow it.
    let row = p.corner(row, radius).hover_motion(arrive, leave);
    match s.idiom.selection {
        // Selection is a wash of the accent; hover is the paper going a shade toward the ink.
        Selection::Wash => row.child(lit(p.corner(under("hover-wash"), radius).fill(tint), 1.0)),
        // Selection reverses the row; hover only points at it from the margin.
        // (With the faintest tint behind it, so the row is found on pale grounds too.)
        Selection::Invert => row
            .child(lit(p.corner(under("hover-tint"), radius.min(s.radii.sm)).fill(s.ink.alpha(if p.dark() { 0.09 } else { 0.06 })), 1.0))
            .child(lit(tick(s.ink, s.border_width.max(2.0)), 1.0)),
        // Selection owns the bar; hover is the neutral tint alone.
        Selection::Bar => row.child(lit(under("hover-wash").fill(tint), 1.0)),
        // Selection is the key line; hover is a flat tint inside where the line would be.
        Selection::Outline => {
            let inset = s.border_width.max(1.0) + 1.0;
            row.child(lit(p.corner(el().key("hover-tint").pin(Some(inset), Some(inset), Some(inset), Some(inset)).a11y_hidden(), (radius - inset).max(0.0)).fill(s.accent.alpha(0.10)), 1.0))
        }
        // The slab's own backing, come forward on its lean before the slab does.
        // (As an outline, so it shows on the red rail and the white page alike and never covers copy.)
        Selection::Slab => row.child(lit(under("hover-slab").border(2.0, s.ink).slant(ornament::LEAN), 0.9)),
        // Selection is ruled off; hover is the paper shifting between where the rules would be.
        Selection::Rules => row.child(lit(under("hover-shift").fill(tint), 1.0)),
        // The cursor, hollow: where it would land.
        Selection::Cursor => row.child(lit(
            el().key("hover-cursor").absolute(2.0, 0.0).h_full().center().a11y_hidden().child(ornament::pointer_hollow(s.ink)),
            1.0,
        )),
        // Selection is a stroke of the marker across the row; hover is a tick of it.
        Selection::Marker => row.child(lit(
            // A dab of the marker in the margin, where a hand would tick the line.
            el().key("hover-dab").pin(Some(3.0), Some(7.0), None, Some(7.0)).w(4.0).radius(2.0).fill(s.accent).rotate(ornament::TILT * 4.0).a11y_hidden(),
            0.8,
        )),
        // The reticle closing in: the two leading corners only, inside the row.
        Selection::Brackets => {
            let w = s.border_width.max(1.0);
            row.child(lit(el().key("hover-tl").pin(Some(3.0), Some(3.0), None, None).size(6.0, 6.0).border_sides([w, 0.0, 0.0, w], s.ink).a11y_hidden(), 0.7))
                .child(lit(el().key("hover-bl").pin(Some(3.0), None, None, Some(3.0)).size(6.0, 6.0).border_sides([0.0, 0.0, w, w], s.ink).a11y_hidden(), 0.7))
        }
        // Selection is a lit gel; hover is a catchlight along the top edge of clear glass.
        Selection::Gloss => row
            .child(lit(p.corner(under("hover-glass"), radius).fill(Color::WHITE.alpha(if p.dark() { 0.05 } else { 0.30 })), 1.0))
            .child(lit(
                el().key("hover-glint").pin(Some(radius.max(4.0)), Some(CLEAR), Some(radius.max(4.0)), None).h(1.0).fill(Color::WHITE.alpha(if p.dark() { 0.35 } else { 0.9 })).a11y_hidden(),
                1.0,
            )),
    }
}

/// How far a hover mark stands clear of the row above and below.
const CLEAR: f32 = 1.0;

/// Gives a pressable control `el` the direction's hover and press over its own fill: an ink
/// overlay in studio directions, a change of line in drawn ones, a change of light in glossy
/// ones, and nothing but the press in the two old operating systems.
pub fn control(el: El, p: Paint, hover: Color, pressed: Color) -> El {
    let s = p.spec;
    let (arrive, leave) = hover_curves(p);
    let el = match s.surface_style {
        // 1995: a button does not know the pointer is there until it is pressed.
        SurfaceStyle::BevelClassic => return el,
        SurfaceStyle::PixelStep => return invert(el.hover(hover), p),
        SurfaceStyle::AquaGloss | SurfaceStyle::SoftBloom => el.hover_brightness(1.06).press_brightness(0.93),
        // Print and instruments have two states of ink: held, the control reverses.
        SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline => {
            return invert(el.hover(hover).hover_border(s.ink).hover_motion(arrive, leave), p);
        }
        SurfaceStyle::HardOffset => el.hover(hover).press(pressed),
        // A studio surface in a direction that cuts (a receipt, a title card) is still print.
        SurfaceStyle::StudioLit if s.motion == MotionProfile::Instant => return invert(el.hover(hover), p),
        SurfaceStyle::StudioLit => el.hover(hover).press(pressed),
    };
    el.hover_motion(arrive, leave)
}

/// A held control reverses, ink for paper, in the frame it is pressed.
fn invert(el: El, p: Paint) -> El {
    let s = p.spec;
    // (An opaque overlay over the fill: a replacement fill does not show through a hover overlay.)
    el.press(s.ink).press_color(s.bg_panel).press_border(s.ink).press_motion(Anim::INSTANT, Anim::INSTANT)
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
