//! Resizable horizontal split pane for master-detail, list-and-peek, and editor-and-preview layouts.

use std::rc::Rc;

use rune::{Cursor, Drag, El, Phase, Tx, col, el, row};

use crate::physics::{Detent, DragDeadband, DragOutcome, Hitstop, Input};
use crate::theme::{Paint, SurfaceStyle};

/// How wide the seam's hit area is. It lies over the seam and takes no room of its own.
pub const HIT_W: f32 = 24.0;

/// The least width the primary pane keeps while the detail pane still has room to give.
pub const PRIMARY_MIN: f32 = 320.0;
const GRIP_W: f32 = 3.0;
const GRIP_H: f32 = 40.0;

/// The one gutter of a window: between the window's edge and what floats in it, between a
/// sidebar and a tile, between two tiles.
pub const GUTTER: f32 = crate::theme::PANEL_INSET;

/// How the seam between the two panes is made in this direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seam {
    /// One rule this wide, in flow, that both panes' own rules meet squarely.
    Rule(f32),
    /// A gutter this wide between two tiles or two wells, and nothing drawn in it.
    Gutter(f32),
}

impl Seam {
    pub fn of(p: Paint) -> Self {
        if p.spec.tiled_panes || p.spec.detail_sheet {
            Self::Gutter(GUTTER)
        } else if p.spec.bg_well.is_some() {
            // Each well stands half a gutter in from its pane, so two meet a whole gutter apart.
            Self::Gutter(0.0)
        } else {
            Self::Rule(rule_weight(p))
        }
    }

    /// The room the seam takes between the panes.
    pub fn width(self) -> f32 {
        match self {
            Self::Rule(w) | Self::Gutter(w) => w,
        }
    }
}

/// The weight a direction rules a seam in: its own line where it draws in line, a hairline
/// everywhere else.
pub fn rule_weight(p: Paint) -> f32 {
    let line = matches!(
        p.spec.surface_style,
        SurfaceStyle::TechnicalHairline
            | SurfaceStyle::HardOffset
            | SurfaceStyle::PixelStep
            | SurfaceStyle::PrintOutline
    );
    if line {
        p.spec.border_width.max(1.0)
    } else {
        p.hair.max(0.5)
    }
}

/// Host-owned split pane state: secondary pane width, bounds, and visibility.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitState {
    pub width: f32,
    pub min: f32,
    pub max: f32,
    pub open: bool,
    drag_start: Option<DragDeadband>,
    reset_width: f32,
    stop: Hitstop,
}

impl SplitState {
    pub fn new(width: f32, min: f32, max: f32) -> Self {
        let lo = min.min(max).max(160.0);
        let hi = max.max(lo);
        let width = if width.is_finite() {
            width.clamp(lo, hi)
        } else {
            lo
        };
        Self {
            width,
            min: lo,
            max: hi,
            open: true,
            drag_start: None,
            reset_width: width,
            stop: Hitstop::default(),
        }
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
        self.drag_at(drag, drag.press_mods, drag.time, false);
    }
    fn drag_at(&mut self, drag: &Drag, mods: rune::Mods, now: f64, reduced: bool) {
        match drag.phase {
            Phase::Down => {
                self.stop = Hitstop::default();
                let input = Input::from_drag(drag);
                self.drag_start = Some(DragDeadband::start(self.width, input));
            }
            Phase::Move => {
                let home = Detent {
                    value: self.reset_width,
                    capture_pt: 6.0,
                    label: "Default",
                };
                if let Some(gesture) = &mut self.drag_start
                    && let Some(DragOutcome::Drag(_)) =
                        gesture.update(-drag.dx, mods.shift, &[], true)
                {
                    let width = gesture.handle_value();
                    let snap = self.stop.evaluate(width, &[home], mods.alt, now, reduced);
                    self.set_width(snap.value);
                }
            }
            Phase::Up => {
                let reset = (drag.clicks == 2).then_some(self.reset_width);
                if let Some(gesture) = self.drag_start.take()
                    && let DragOutcome::Rollback(width) | DragOutcome::Reset(width) =
                        gesture.finish(drag.cancelled(), reset)
                {
                    self.set_width(width);
                }
            }
        }
    }
}

impl crate::Tickable for SplitState {
    fn advance(&mut self, now: f64) -> bool {
        self.stop.advance(now)
    }
    fn deadline(&self) -> Option<f64> {
        self.stop.deadline()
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
            let seam = Seam::of(p);
            // The hit area lies over the seam, centred on it, and takes no room in the row: the
            // panes meet at the seam itself, so their rules join it squarely.
            let grip = el()
                .key("split-grip")
                .absolute((HIT_W - GRIP_W) / 2.0, 0.0)
                .w(GRIP_W)
                .h_full()
                .center()
                .a11y_hidden()
                .child(
                    p.corner(
                        el().w(GRIP_W).h(GRIP_H + 10. * state.stop.pulse),
                        GRIP_W / 2.0,
                    )
                    .fill(if dragging {
                        p.spec.accent
                    } else {
                        p.spec.border_strong
                    }),
                )
                .group_opacity(if dragging { 1.0 } else { 0.0 }, 1.0);
            let (enter, exit) = crate::interact::hover_curves(p);
            el().key("split-divider")
                // It hangs off the detail pane's leading edge, so it stays on the seam when a
                // narrow window squeezes the pane below the width it was dragged to.
                .pin(Some(-(seam.width() + HIT_W) / 2.0), Some(0.), None, Some(0.))
                .w(HIT_W)
                .cursor(Cursor::ResizeEw)
                .hover_group()
                .hover_motion(enter, exit)
                .on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                    tx.instant();
                    access(s).drag_at(d, tx.mods(), tx.clock(), p.reduced_motion);
                    if access(s).stop.pulse > 0. {
                        tx.drag_repeat_next_frame();
                    }
                })
                .child(grip)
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
        // A tiled direction stands each pane off the page as a tile of its own. The shell gives
        // the tiles their outer gutter; the split gives them the same gutter between.
        let tiled = p.spec.tiled_panes;
        let tile = |pane: El| {
            if tiled {
                let r = p.m.radii.xl;
                crate::surface::apply(pane, p, crate::surface::SurfaceLevel::Card, r)
                    .clip_rounded(p.round(r))
            } else {
                pane
            }
        };
        let seam = Seam::of(p);
        // In a narrow window the detail pane gives way first, down to its own minimum; only
        // then does the primary pane go below the width a list can be read at.
        let primary_min = if show_detail { PRIMARY_MIN } else { 0.0 };
        let primary = tile(
            col()
                .key("split-primary")
                .grow(1.0)
                .shrink()
                .min_w(primary_min)
                .h_full()
                .child(self.primary),
        );
        let mut root = row().key(self.key).w_full().h_full().min_w(0.0).min_h(0.0);
        // Wells stand half a gutter in from their pane; the split adds the other half outside,
        // so the outer margin and the gap between two wells are the same.
        if p.spec.bg_well.is_some() {
            root = root.px(crate::surface::WELL_INSET);
        }
        // One sheet on an open ground: it stands a gutter in from the window on its three
        // outer sides, and the list beside it keeps the same top and foot.
        if p.spec.detail_sheet && !tiled && show_detail {
            root = root.py(GUTTER).pr(GUTTER);
        }
        root = root.child(primary);
        if show_detail {
            root = root.child(match seam {
                Seam::Rule(w) if p.spec.sketch => el()
                    .key("split-rule")
                    .w(w)
                    .h_full()
                    .a11y_hidden()
                    .children(crate::sketch::upright(p, "stroke", p.spec.border_strong, w)),
                Seam::Rule(w) => el()
                    .key("split-rule")
                    .w(w)
                    .h_full()
                    .fill(if self.state.is_dragging() {
                        p.spec.accent
                    } else {
                        p.spec.border
                    })
                    .a11y_hidden(),
                Seam::Gutter(w) => el().key("split-gutter").w(w).h_full().a11y_hidden(),
            });
            let mut detail = col()
                .key("split-detail")
                .w(self.state.width)
                .shrink_by(1000.0)
                .min_w(self.state.min)
                .h_full()
                .min_h(0.0)
                .child(self.detail);
            if tiled || p.spec.detail_sheet {
                let r = p.m.radii.xl;
                // The tile clips its content, not itself: the divider hangs outside it.
                detail = crate::surface::apply(
                    col()
                        .key("split-detail")
                        .w(self.state.width)
                        .shrink_by(1000.0)
                        .min_w(self.state.min)
                        .h_full()
                        .min_h(0.0),
                    p,
                    crate::surface::SurfaceLevel::Card,
                    r,
                )
                .child(
                    col()
                        .key("split-detail-clip")
                        .w_full()
                        .h_full()
                        .min_h(0.0)
                        .clip_rounded(p.round(r))
                        .child(detail.key("split-detail-body").w_full()),
                );
            }
            if let Some(div) = self.divider.take() {
                detail = detail.child(div(p));
            }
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
    fn divider_spans_the_detail_without_consuming_layout_width() {
        use rune::{App, AppSpec, Cx, Env};
        let size = (960., 460.);
        let spec = AppSpec::new(
            "split",
            size,
            || SplitState::new(360., 200., 500.),
            |s: &SplitState, _: &mut Cx<SplitState>| {
                SplitPane::new("split", el(), el(), s, |s: &mut SplitState| s).build(Paint::new(
                    false,
                    Density::Standard,
                    1.,
                ))
            },
        );
        let mut rt = App::new(spec).headless_runtime(size, Env::new(false, 1.));
        rt.frame(0.);
        let [x, y, w, h] = rt.presented("split-divider").unwrap().0;
        let [left, top, _, height] = rt.presented("split-detail").unwrap().0;
        assert!(
            w >= 24. && h >= 400. && h == height && y == top,
            "{w} × {h}"
        );
        let seam = Seam::of(Paint::new(false, Density::Standard, 1.));
        assert!((x + w / 2. - left + seam.width() / 2.).abs() <= 1.);
        rt.pointer_down(x + 1., y + h - 5.);
        rt.pointer_move(x - 40., y + h - 5.);
        rt.frame(0.02);
        assert!(rt.state.width > 360.);
    }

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
        for theme in [
            DirectionTheme::BraunFunctionalism,
            DirectionTheme::Neobrutalism,
            DirectionTheme::RetroWin95,
        ] {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = SplitPane::new("sp", el(), el(), &s, |h: &mut Host| &mut h.split).build(p);
        }
    }
}
