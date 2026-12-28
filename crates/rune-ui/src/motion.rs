//! One motion grammar for every overlay and control: critically damped springs (no bounce,
//! nothing overshoots) that land in 110 to 160 ms, exits quicker than entrances, and surfaces
//! that grow out of whatever opened them.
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

use crate::DirectionTheme;
use crate::theme::Paint;

/// Dialogs and modals, switch thumbs, a picker's chevron: `0.16s` in, `0.11s` out.
pub const SWIFT: SpringPair = SpringPair::new(Spring::new(0.16, 0.0), Spring::new(0.11, 0.0));
/// Pointer-opened popovers, pickers and dropdowns: `0.14s` in, `0.11s` out.
pub const SNAP: SpringPair = SpringPair::new(Spring::new(0.14, 0.0), Spring::new(0.11, 0.0));
/// High-frequency context menus: open in the frame asked for, leave on a crisp `0.11s` fade.
pub const MENU: SpringPair = SpringPair::new(Spring::NONE, Spring::new(0.11, 0.0));
/// Larger travel (the sidebar's glide, toasts): `0.16s` in, `0.12s` out.
pub const SETTLE: SpringPair = SpringPair::new(Spring::new(0.16, 0.0), Spring::new(0.12, 0.0));
/// Feathered folds inside cards: `0.15s` open, `0.11s` shut.
pub const DISCLOSURE: SpringPair = SpringPair::new(Spring::new(0.15, 0.0), Spring::new(0.11, 0.0));
/// Reflow inside an overlay (a field's error folding open, the sheet around it growing): `0.16s`
/// both ways, one spring, so a change that reverses mid-fold keeps its velocity and never jolts.
pub const FOLD: Spring = Spring::new(0.16, 0.0);
/// Reduce Motion: an opacity-only `0.12s` fade both ways.
pub const REDUCED: SpringPair = SpringPair::new(Spring::new(0.12, 0.0), Spring::new(0.12, 0.0));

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
/// A pressed control goes down in `0.11s` and springs back over `0.16s`, both critically damped.
/// Unlike an overlay, the release is the slower half: the press answers the finger at once, and
/// the return is the part the eye follows.
pub const POP_PRESS: SpringPair = SpringPair::new(Spring::new(0.11, 0.0), Spring::new(0.16, 0.0));
/// A sliding selection's leading edge (the one facing where it travels): `0.11s`, so it snaps
/// ahead toward the pick.
pub const LEAD: Spring = Spring::new(0.11, 0.0);
/// A sliding selection's trailing edge: `0.16s`, half again the lead, so the shape stretches
/// toward its target and gathers in behind itself without a bounce at either end.
pub const TRAIL: Spring = Spring::new(0.16, 0.0);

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
/// Reduce Motion. A Computah control is a flat card: it moves [`hard_sink`] at once instead, a
/// change of state that holds under Reduce Motion too.
pub fn tactile_press(el: El, p: Paint) -> El {
    let sink = hard_sink(p);
    if sink > 0.0 {
        return el.press_offset(sink, sink).press_motion(rune::Anim::INSTANT, rune::Anim::INSTANT);
    }
    if p.reduced_motion {
        return el;
    }
    el.press_scale(PRESS_SCALE).press_motion(POP_PRESS.enter, POP_PRESS.exit)
}

/// How far a press carries the face of a hard-edged control, down and to the right.
pub fn hard_sink(p: Paint) -> f32 {
    if p.theme == DirectionTheme::Computah { 1.0 } else { 0.0 }
}

fn reduced() -> Transition {
    Transition::opacity().springs(REDUCED)
}

/// A modal's scrim: a fade on [`SWIFT`], in step with [`modal_panel`].
pub fn modal_scrim(p: Paint) -> Transition {
    if p.reduced_motion { reduced() } else { Transition::opacity().springs(SWIFT) }
}

/// How a surface comes to be on screen: it grows from `scale` while travelling `rise` times the
/// standard distance, so a popover's four points and a sheet's six scale together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrival {
    pub scale: f32,
    pub rise: f32,
}

/// For popovers, paper and light grow a little as they rise. Drawings, instruments and framed cards are ruled
/// to the pixel, so they only slide: scaling would smear their lines.
pub fn arrival(p: Paint) -> Arrival {
    match p.theme {
        DirectionTheme::Studio | DirectionTheme::Dither => Arrival { scale: ENTER_SCALE, rise: 1.0 },
        DirectionTheme::Editorial => Arrival { scale: 1.0, rise: 1.0 },
        DirectionTheme::Specimen | DirectionTheme::Drafting | DirectionTheme::Computah => Arrival { scale: 1.0, rise: 0.7 },
    }
}

/// Modal sheets always occlude the text beneath them. Ruled sheets grow half as far as Studio.
pub fn modal_panel(p: Paint) -> Transition {
    if p.reduced_motion {
        return reduced();
    }
    let Arrival { scale, rise } = arrival(p);
    let mut t = Transition::scale_anchor(scale.min(0.98), Vec2::new(0.5, 0.5))
        .combined(Transition::offset(0.0, MODAL_RISE * rise))
        .springs(SWIFT);
    t.insertion.opacity = 1.0;
    t.removal.opacity = 1.0;
    t
}

/// Whether the host can cull content hidden by a modal sheet during its arrival.
pub fn opaque_sheets(p: Paint) -> bool {
    !p.reduced_motion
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
    let Arrival { scale, rise } = arrival(p);
    Transition::scale_anchor(scale, anchor_for(side, align))
        .combined(Transition::offset(travel.x * rise, travel.y * rise))
        .springs(SNAP)
}

/// A context menu: whole in the frame it opens, then a crisp shrink-and-fade toward its
/// trigger on close ([`MENU`]).
pub fn menu(p: Paint, side: Side, align: Align) -> Transition {
    let removal = if p.reduced_motion {
        Effect::opacity(0.0)
    } else {
        Effect { scale: arrival(p).scale, anchor: anchor_for(side, align), ..Effect::opacity(0.0) }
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