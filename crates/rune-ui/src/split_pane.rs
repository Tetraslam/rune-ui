//! Resizable horizontal split pane for master-detail, list-and-peek, and editor-and-preview layouts.

use std::rc::Rc;

use rune::{Cursor, Drag, El, Phase, Tx, col, el, row};

use crate::theme::{Paint, SurfaceStyle};

const HANDLE_W: f32 = 9.0;

fn handle_w(line: bool) -> f32 {
    if line { 8.0 } else { HANDLE_W }
}
const GRIP_W: f32 = 3.0;
const GRIP_H: f32 = 40.0;
/// The gutter round and between tiled panes.
const TILE_GUTTER: f32 = 10.0;

/// Host-owned split pane state: secondary pane width, bounds, and visibility.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitState {
    pub width: f32,
    pub min: f32,
    pub max: f32,
    pub open: bool,
    drag_start: Option<f32>,
}

impl SplitState {
    pub fn new(width: f32, min: f32, max: f32) -> Self {
        let lo = min.min(max).max(160.0);
        let hi = max.max(lo);
        Self { width: width.clamp(lo, hi), min: lo, max: hi, open: true, drag_start: None }
    }

    pub fn set_width(&mut self, width: f32) {
        if width.is_finite() {
            self.width = width.clamp(self.min, self.max);
        }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_start.is_some()
    }

    /// Updates width while dragging a divider on the leading edge of a right-hand detail pane
    /// (dragging left widens the detail pane, dragging right narrows it).
    pub fn drag_right_pane(&mut self, drag: &Drag) {
        match drag.phase {
            Phase::Down => self.drag_start = Some(self.width),
            Phase::Move => {
                if let Some(start) = self.drag_start {
                    self.set_width(start - drag.dx);
                }
            }
            Phase::Up => self.drag_start = None,
        }
    }
}

type Access<S> = Rc<dyn Fn(&mut S) -> &mut SplitState>;

/// A two-pane horizontal split: a flexible primary pane on the left, a draggable theme-styled
/// divider in the middle, and a fixed-width resizable detail pane on the right.
/// Automatically collapses to the primary pane when `state.open` is false or in compact windows.
pub struct SplitPane {
    key: String,
    primary: El,
    detail: El,
    state: SplitState,
    divider: Option<Box<dyn FnOnce(Paint) -> El>>,
    collapse_below_compact: bool,
}

impl SplitPane {
    pub fn new<S: 'static>(
        key: impl Into<String>,
        primary: El,
        detail: El,
        state: &SplitState,
        access: impl Fn(&mut S) -> &mut SplitState + 'static,
    ) -> Self {
        let state = *state;
        let access: Access<S> = Rc::new(access);
        let divider: Box<dyn FnOnce(Paint) -> El> = Box::new(move |p: Paint| {
            let dragging = state.is_dragging();
            let grip_color = if dragging {
                p.spec.accent
            } else {
                p.spec.border_strong
            };
            let line = matches!(
                p.spec.surface_style,
                SurfaceStyle::TechnicalHairline | SurfaceStyle::HardOffset | SurfaceStyle::PixelStep | SurfaceStyle::PrintOutline
            );
            let mut handle = row()
                .key("split-divider")
                .w(handle_w(line))
                .h_full()
                .center()
                .cursor(Cursor::ResizeEw)
                .on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                    tx.instant();
                    access(s).drag_right_pane(d);
                });
            // The seam is always ruled: a hairline (the direction's own weight where it draws in
            // line), with a grip that waits for the pointer. Between tiles the gutter is the seam.
            let grip = el()
                .key("split-grip")
                .absolute((handle_w(line) - GRIP_W) / 2.0, 0.0)
                .w(GRIP_W)
                .h_full()
                .center()
                .a11y_hidden()
                .child(p.corner(el().w(GRIP_W).h(GRIP_H), GRIP_W / 2.0).fill(grip_color))
                .group_opacity(if dragging { 1.0 } else { 0.0 }, 1.0);
            handle = handle.hover_group();
            if !p.spec.tiled_panes {
                let weight = if line { p.spec.border_width.max(1.0) } else { p.hair.max(0.5) };
                handle = handle.child(
                    el().key("split-rule")
                        .w(weight)
                        .h_full()
                        .fill(if dragging { p.spec.accent } else { p.spec.border })
                        .a11y_hidden(),
                );
            }
            if !line || p.spec.tiled_panes {
                handle = handle.child(grip);
            }
            handle
        });
        Self {
            key: key.into(),
            primary,
            detail,
            state,
            divider: Some(divider),
            collapse_below_compact: true,
        }
    }

    pub fn collapse_when_compact(mut self, collapse: bool) -> Self {
        self.collapse_below_compact = collapse;
        self
    }

    pub fn build(mut self, p: Paint) -> El {
        let show_detail = self.state.open && !(self.collapse_below_compact && p.layout.compact_nav);
        // A tiled direction stands each pane off the page as a tile of its own, with the
        // divider's hit area as the gutter between them.
        let tiled = p.spec.tiled_panes;
        let tile = |pane: El| {
            if tiled {
                let r = p.m.radii.xl;
                crate::surface::apply(pane, p, crate::surface::SurfaceLevel::Card, r).clip_rounded(p.round(r))
            } else {
                pane
            }
        };
        let primary = tile(col().key("split-primary").grow(1.0).shrink().min_w(0.0).h_full().child(self.primary));
        let mut root = row().key(self.key).w_full().h_full().min_w(0.0).min_h(0.0);
        if tiled {
            root = root.px(TILE_GUTTER).pb(TILE_GUTTER);
        }
        root = root.child(primary);
        if show_detail {
            if let Some(div) = self.divider.take() {
                root = root.child(div(p));
            }
            let detail = tile(
                col()
                    .key("split-detail")
                    .w(self.state.width)
                    .min_w(self.state.min)
                    .h_full()
                    .min_h(0.0)
                    .child(self.detail),
            );
            root = root.child(detail);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme, Paint};

    #[test]
    fn split_state_clamps_and_toggles() {
        let mut s = SplitState::new(420.0, 280.0, 640.0);
        assert_eq!(s.width, 420.0);
        s.set_width(520.0);
        assert_eq!(s.width, 520.0);
        s.set_width(1200.0);
        assert_eq!(s.width, 640.0);
        s.set_width(40.0);
        assert_eq!(s.width, 280.0);
        s.toggle();
        assert!(!s.open);
    }

    #[test]
    fn builds_open_and_closed_in_multiple_themes() {
        struct Host {
            split: SplitState,
        }
        let s = SplitState::new(380.0, 260.0, 540.0);
        for theme in [DirectionTheme::BraunFunctionalism, DirectionTheme::Neobrutalism, DirectionTheme::RetroWin95] {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = SplitPane::new("sp", el(), el(), &s, |h: &mut Host| &mut h.split).build(p);
        }
    }
}
