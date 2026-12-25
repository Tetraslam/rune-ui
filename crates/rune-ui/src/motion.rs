//! One motion grammar for every overlay and control: critically damped springs (no bounce,
//! nothing overshoots), exits a fifth to a third quicker than entrances, and surfaces that
//! grow out of whatever opened them.
//!
//! - **Asymmetric springs.** An entrance has to be seen; an exit only has to get out of the
//!   way, so every [`SpringPair`] here leaves faster than it arrives.
//! - **Origin-aware.** A popover scales about the corner that faces its trigger
//!   ([`anchor_for`]) and glides a few points away from it ([`popover_offset`]), so it reads as
//!   coming out of the control and shrinks back into it. Springs retarget mid-flight, so a quick
//!   reopen reverses smoothly instead of restarting.
//! - **Frequency-aware.** A context menu opens in the frame it is asked for; a shortcut overlay
//!   (⌘K) has no motion at all.
//! - **Reduce Motion.** Every constructor drops scale and travel for a crisp opacity-only fade
//!   ([`REDUCED`]) when [`Paint::reduced_motion`] is set.
//! - **Tactile.** A pressed control sinks to [`PRESS_SCALE`] at once and springs back without
//!   overshoot ([`POP_PRESS`], [`tactile_press`]); a sliding selection's leading edge runs ahead
//!   of its trailing one ([`LEAD`], [`TRAIL`]), so it stretches as it travels and settles whole.

use rune::{Align, Effect, El, Side, Spring, SpringPair, Transition, Vec2};

use crate::theme::Paint;

/// Dialogs and modals, switch thumbs, a picker's chevron: `0.22s` in, `0.15s` out, so a sheet
/// leaves about a third quicker than it arrives.
pub const SWIFT: SpringPair = SpringPair::new(Spring::new(0.22, 0.0), Spring::new(0.15, 0.0));
/// Pointer-opened popovers, pickers and dropdowns: `0.22s` in, `0.16s` out.
pub const SNAP: SpringPair = SpringPair::new(Spring::new(0.22, 0.0), Spring::new(0.16, 0.0));
/// High-frequency context menus: open in the frame asked for, leave on a crisp `0.18s` fade.
pub const MENU: SpringPair = SpringPair::new(Spring::NONE, Spring::new(0.18, 0.0));
/// Larger travel (the sidebar's glide, toasts): `0.30s` in, `0.24s` out.
pub const SETTLE: SpringPair = SpringPair::new(Spring::new(0.30, 0.0), Spring::new(0.24, 0.0));
/// Feathered folds inside cards: `0.20s` open, `0.15s` shut.
pub const DISCLOSURE: SpringPair = SpringPair::new(Spring::new(0.20, 0.0), Spring::new(0.15, 0.0));
/// Reflow inside an overlay (a field's error folding open, the sheet around it growing): `0.24s`
/// both ways, one spring, so a change that reverses mid-fold keeps its velocity and never jolts.
pub const FOLD: Spring = Spring::new(0.24, 0.0);
/// Reduce Motion: an opacity-only `0.15s` fade both ways.
pub const REDUCED: SpringPair = SpringPair::new(Spring::new(0.15, 0.0), Spring::new(0.15, 0.0));

/// How much an entering surface is scaled down when it starts: just enough to read as growing.
pub const ENTER_SCALE: f32 = 0.96;
/// How far a modal rises as it arrives: it starts this many points low and settles into place.
pub const MODAL_RISE: f32 = 6.0;
/// How far a popover glides out of its trigger.
pub const POPOVER_TRAVEL: f32 = 4.0;
/// Where along a side a start- or end-aligned popover grows from: close to the corner, not on
/// it, so the scale reads as coming out of the trigger's body rather than its outer corner.
const CORNER: f32 = 0.12;

/// How far a pressed control sinks: enough to feel under the finger, never enough to read as a
/// resize.
pub const PRESS_SCALE: f32 = 0.97;
/// A pressed control goes down in `0.14s` and springs back over `0.22s`, both critically damped.
/// Unlike an overlay, the release is the slower half: the press answers the finger at once, and
/// the return is the part the eye follows.
pub const POP_PRESS: SpringPair = SpringPair::new(Spring::new(0.14, 0.0), Spring::new(0.22, 0.0));
/// A sliding selection's leading edge (the one facing where it travels): `0.11s`, so it snaps
/// ahead toward the pick.
pub const LEAD: Spring = Spring::new(0.11, 0.0);
/// A sliding selection's trailing edge: `0.28s`, two and a half times the lead, so the shape
/// visibly stretches toward its target and gathers in behind itself, like a drop of liquid
/// crossing a groove, without a bounce at either end.
pub const TRAIL: Spring = Spring::new(0.28, 0.0);

/// A persistent, inert layout sibling. Rune retains both edge velocities when
/// a new target arrives; the labels never join the moving subtree.
pub(crate) fn underlay(shape: El, p: Paint) -> El {
    let shape = shape.inert().a11y_hidden().paint_order(-1).transition(Transition::none());
    if crate::ornament::glides(p) {
        shape.animated_changes().motion(LEAD).lead(LEAD, TRAIL)
    } else if !p.reduced_motion {
        shape.animated_changes().motion(LEAD).lead(LEAD, LEAD)
    } else {
        shape.instant_changes().motion(Spring::NONE)
    }
}

/// One spring for the reader, slot and footer. Child content can change without
/// interpolating the text or resizing the caret.
pub fn fold(p: Paint) -> Spring {
    if p.reduced_motion { Spring::NONE } else if crate::ornament::glides(p) { FOLD } else { LEAD }
}

/// Gives a pressable `el` the tactile press: it sinks to [`PRESS_SCALE`] on [`POP_PRESS`] while
/// held. Paint-only (layout and hit testing keep the resting size), and left off entirely under
/// Reduce Motion.
pub fn tactile_press(el: El, p: Paint) -> El {
    use crate::theme::SurfaceStyle;
    // Hard-edged directions do not squeeze: the control sinks into its shadow or its bevel, at
    // once. That is a change of state, so it holds under reduced motion too.
    let sink = match p.spec.surface_style {
        SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => hard_sink(p),
        SurfaceStyle::BevelClassic => 1.0,
        _ => 0.0,
    };
    if sink > 0.0 {
        return el.press_offset(sink, sink).press_motion(rune::Anim::INSTANT, rune::Anim::INSTANT);
    }
    let scale = p.spec.motion.press_scale();
    if p.reduced_motion || (scale - 1.0).abs() < f32::EPSILON {
        return el;
    }
    el.press_scale(scale).press_motion(POP_PRESS.enter, POP_PRESS.exit)
}

/// How deep a hard-shadowed control's shadow is, which is how far a press carries its face.
pub fn hard_sink(p: Paint) -> f32 {
    use crate::theme::SurfaceStyle;
    (if p.spec.surface_style == SurfaceStyle::HardOffset { 2.5 } else { 2.0 }) * p.spec.lift.max(0.5)
}

fn reduced() -> Transition {
    Transition::opacity().springs(REDUCED)
}

/// A modal's scrim: a fade on [`SWIFT`], in step with [`modal_panel`].
pub fn modal_scrim(p: Paint) -> Transition {
    if p.reduced_motion {
        return reduced();
    }
    match arrival(p) {
        Arrival::Cut => Transition::none(),
        Arrival::Travel { springs, .. } => Transition::opacity().springs(springs),
    }
}

/// How a surface comes to be on screen in this direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrival {
    /// It is there in the next frame: a 1995 dialog, a terminal's redraw, a title card's cut.
    Cut,
    /// It grows from `scale` while travelling `rise` points (as a fraction of the studio
    /// distance, so a popover's four points and a sheet's six scale together).
    Travel { scale: f32, rise: f32, springs: SpringPair },
}

/// The direction's arrival. Studio surfaces grow a little and rise; paper is laid down
/// without growing; an instrument's panel slides a short way and stops; a hard-shadowed slab
/// is thrown up and overshoots; glass and paint take their time; the old machines cut.
pub fn arrival(p: Paint) -> Arrival {
    use crate::theme::{MotionProfile, SurfaceStyle};
    let springs = p.spec.motion.overlay_springs();
    match (p.spec.motion, p.spec.surface_style) {
        (MotionProfile::Instant, _) => Arrival::Cut,
        (MotionProfile::Lively, SurfaceStyle::HardOffset) => Arrival::Travel { scale: 1.0, rise: 2.4, springs },
        (MotionProfile::Lively, _) => Arrival::Travel { scale: 0.92, rise: 1.4, springs },
        (MotionProfile::Snappy, _) => Arrival::Travel { scale: 1.0, rise: 0.7, springs },
        (MotionProfile::Dreamy, _) => Arrival::Travel { scale: 0.985, rise: 2.0, springs },
        (MotionProfile::Studio, SurfaceStyle::PrintOutline) => Arrival::Travel { scale: 1.0, rise: 1.0, springs: SWIFT },
        (MotionProfile::Studio, _) => Arrival::Travel { scale: ENTER_SCALE, rise: 1.0, springs: SWIFT },
    }
}

/// A modal's sheet: it grows from `0.96` about its centre while rising [`MODAL_RISE`] points into
/// place, fading in on the same springs as [`modal_scrim`] so backdrop and sheet breathe as one
/// surface; it leaves the same way, quicker, sinking back as it goes.
pub fn modal_panel(p: Paint) -> Transition {
    if p.reduced_motion {
        return reduced();
    }
    match arrival(p) {
        Arrival::Cut => Transition::none(),
        Arrival::Travel { scale, rise, springs } => {
            let mut t = Transition::scale_anchor(scale, Vec2::new(0.5, 0.5)).combined(Transition::offset(0.0, MODAL_RISE * rise)).springs(springs);
            if opaque_sheets(p) {
                // Paper, a slab, an instrument's panel: it is all there from the first frame
                // and only moves. Nothing behind it is ever read through it.
                t.insertion.opacity = 1.0;
                t.removal.opacity = 1.0;
            }
            t
        }
    }
}

/// Whether this direction's sheets are solid things that move, not light that fades up. A
/// sheet that fades shows the page through its fields on the way, and is read as neither.
pub fn opaque_sheets(_p: Paint) -> bool {
    // Every direction, glass included: a sheet you write in is solid from its first frame. What
    // fades is the scrim behind it.
    true
}

/// The transform origin of a surface placed on `side` of its trigger and aligned `align` along
/// that side, in units of the surface's own size: the point that faces the trigger.
///
/// Below a trigger the surface grows down from its top edge (`y = 0`), above it up from its
/// bottom edge (`y = 1`); beside it, out from the edge nearest the trigger. Along the side, a
/// start-aligned surface grows from near its start corner, a centred one from its middle.
pub fn anchor_for(side: Side, align: Align) -> Vec2 {
    let along = match align {
        Align::Start => CORNER,
        Align::Center => 0.5,
        Align::End => 1.0 - CORNER,
    };
    match side {
        Side::Bottom => Vec2::new(along, 0.0),
        Side::Top => Vec2::new(along, 1.0),
        Side::Right => Vec2::new(0.0, along),
        Side::Left => Vec2::new(1.0, along),
    }
}

/// Where a popover on `side` of its trigger starts: [`POPOVER_TRAVEL`] points back toward the
/// trigger, so it emerges away from it.
pub fn popover_offset(side: Side) -> Vec2 {
    match side {
        Side::Bottom => Vec2::new(0.0, -POPOVER_TRAVEL),
        Side::Top => Vec2::new(0.0, POPOVER_TRAVEL),
        Side::Left => Vec2::new(POPOVER_TRAVEL, 0.0),
        Side::Right => Vec2::new(-POPOVER_TRAVEL, 0.0),
    }
}

/// A pointer-opened popover, picker or dropdown: grows from `0.96` about the corner facing its
/// trigger, glides out [`POPOVER_TRAVEL`] points and fades in on [`SNAP`]; leaves the same way,
/// quicker, back into the trigger.
pub fn popover(p: Paint, side: Side, align: Align) -> Transition {
    if p.reduced_motion {
        return reduced();
    }
    let travel = popover_offset(side);
    match arrival(p) {
        Arrival::Cut => Transition::none(),
        // The studio popover keeps its own spring, a touch slower out than a sheet's.
        Arrival::Travel { scale, rise, springs } => Transition::scale_anchor(scale, anchor_for(side, align))
            .combined(Transition::offset(travel.x * rise, travel.y * rise))
            .springs(if springs == SWIFT { SNAP } else { springs }),
    }
}

/// A context menu: whole in the frame it opens, then a crisp shrink-and-fade toward its
/// trigger on close ([`MENU`]).
pub fn menu(p: Paint, side: Side, align: Align) -> Transition {
    let (scale, cut) = match arrival(p) {
        Arrival::Cut => (1.0, true),
        Arrival::Travel { scale, .. } => (scale, false),
    };
    if cut && !p.reduced_motion {
        return Transition::none();
    }
    let removal = if p.reduced_motion {
        Effect::opacity(0.0)
    } else {
        Effect { scale, anchor: anchor_for(side, align), ..Effect::opacity(0.0) }
    };
    let exit = if p.reduced_motion { REDUCED.exit } else { MENU.exit };
    Transition {
        insertion: Effect::IDENTITY,
        removal,
        springs: SpringPair::new(Spring::NONE, exit),
        ..Transition::identity()
    }
}

/// A keyboard-summoned overlay (⌘K): no motion either way, so typing never waits on a fade.
pub fn shortcut_overlay() -> Transition {
    Transition::none()
}

#[cfg(test)]
#[path = "motion_tests.rs"]
mod tests;