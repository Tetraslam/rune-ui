//! What lies behind a whole window: Dither's ordered field and Drafting's grid. The other
//! directions keep a plain ground.
use crate::{
    DirectionTheme,
    reactive_field::{grid_in, warp_ground},
    theme::Paint,
};
use rune::{El, Live, RendererKind};

use std::sync::{Arc, Weak, atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed}};

pub(crate) const DITHER_WAKE: rune::WakeKey = rune::WakeKey::new(0x646974686572);

// Paint is Copy and shared by both AppShell and custom viewports. Pass a non-owning
// token through it. Only the workspace and mounted fields own a clock; paints from
// another window or a previous lifetime can never pick up the current window's phase.
thread_local! {
    static CLOCKS: std::cell::RefCell<Vec<Weak<FieldClock>>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub struct FieldClock {
    id: u64,
    phase: Live<f32>,
    pub(crate) edge: Live<f32>,
    mounts: AtomicUsize,
}

impl FieldClock {
    pub(crate) fn new(phase: Live<f32>) -> Arc<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Arc::new(Self { id: NEXT.fetch_add(1, Relaxed), phase, edge: Live::new(0.), mounts: AtomicUsize::new(0) })
    }

    pub(crate) fn bind(self: &Arc<Self>) -> u64 {
        CLOCKS.with_borrow_mut(|clocks| {
            clocks.retain(|c| c.strong_count() > 0);
            let weak = Arc::downgrade(self);
            if !clocks.iter().any(|c| c.ptr_eq(&weak)) { clocks.push(weak); }
        });
        self.id
    }

    pub(crate) fn mounted(&self) -> bool { self.mounts.load(Relaxed) > 0 }

    fn layer(self: Arc<Self>, p: Paint) -> El {
        let enter = self.clone();
        let clock = rune::el().key("dither-clock").absolute(0., 0.).inert().a11y_hidden()
            .on_mount_any(move |tx| {
                enter.mounts.fetch_add(1, Relaxed);
                tx.wake_at_key(DITHER_WAKE, tx.clock() + 1. / 120.);
                tx.live_only();
            })
            .on_unmount_any({
                let exit = self.clone();
                move |tx| {
                    if exit.mounts.fetch_sub(1, Relaxed) == 1 {
                        tx.cancel_wake(DITHER_WAKE);
                        exit.edge.set(0.);
                    }
                    tx.live_only();
                }
            });
        crate::reactive_field::field(p, p.renderer, &self.phase, &self.edge, false).key("atmosphere").child(clock)
    }
}

/// Workspace paints know their renderer. Standalone paints default to CPU art.
pub fn layer(p: Paint) -> Option<El> {
    layer_for(p, if p.field_clock.is_some() { p.renderer } else { RendererKind::Cpu })
}

/// A focused workspace supplies its own clock. Standalone callers may use [`layer_live`].
pub fn layer_for(p: Paint, renderer: RendererKind) -> Option<El> {
    if p.theme == DirectionTheme::Dither && !renderer.is_cpu()
        && let Some((id, active)) = p.field_clock
        && let Some(clock) = CLOCKS.with_borrow(|clocks| clocks.iter().filter_map(Weak::upgrade).find(|c| c.id == id))
    {
        if active && !p.reduced_motion { return Some(clock.layer(p)); }
        return layer_live(p, renderer, &clock.phase);
    }
    layer_live(p, renderer, &Live::new(0.))
}

/// [`layer_for`] with a phase the host moves, such as [`crate::DropMotion::phase`].
pub fn layer_live(p: Paint, renderer: RendererKind, phase: &Live<f32>) -> Option<El> {
    let art = match p.theme {
        DirectionTheme::Dither => warp_ground(p, renderer, phase),
        DirectionTheme::Drafting => grid_in(p, renderer),
        _ => return None,
    };
    Some(art.key("atmosphere"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Density;

    #[test]
    fn only_dither_and_drafting_have_a_ground() {
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.);
                let drawn = matches!(theme, DirectionTheme::Dither | DirectionTheme::Drafting);
                assert_eq!(layer(p).is_some(), drawn, "{}", theme.id());
                assert_eq!(layer_for(p, RendererKind::Gpu).is_some(), drawn, "{}", theme.id());
            }
        }
    }
}
