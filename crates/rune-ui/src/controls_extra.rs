//! Direct manipulation controls and a row-virtualized media browser.
pub use crate::Segmented as SegmentedToggle;
use crate::behaviors::{GridFocus2D, Nav, PointerGate, RovingFocus};
use crate::physics::{DragDeadband, DragOutcome, Input};
pub use crate::slider::Slider;
use crate::{Paint, surface};
use rune::{
    Cursor, Drag, El, Key, Phase, ScrollSpec, TextEdit, Tx, col, el, row, text, text_input,
};
use std::rc::Rc;

/// One step per four logical points. Modifier changes during capture don't change the
/// interpretation of distance already travelled. Cancellation restores the exact start.
pub struct ScrubNumber {
    value: f64,
    reset: f64,
    min: f64,
    max: f64,
    step: f64,
    edit: TextEdit,
    editing: bool,
    start: Option<f64>,
    moved: bool,
    gesture: DragDeadband,
    unit: String,
    key: String,
    decimals: usize,
    pending: Option<f64>,
}
impl ScrubNumber {
    pub fn new(value: f64, min: f64, max: f64, step: f64) -> Option<Self> {
        if ![value, min, max, step].into_iter().all(f64::is_finite) || min > max || step <= 0. {
            return None;
        }
        let value = value.clamp(min, max);
        Some(Self {
            value,
            reset: value,
            min,
            max,
            step,
            edit: TextEdit::new(""),
            editing: false,
            start: None,
            moved: false,
            gesture: DragDeadband::start(0., Input::Mouse),
            unit: String::new(),
            key: String::new(),
            decimals: (0..=12)
                .find(|&i| {
                    let n = step * 10f64.powi(i);
                    (n.round() - n).abs() < 1e-9
                })
                .unwrap_or(12) as usize
                + 1,
            pending: None,
        })
    }
    /// Group captured changes as one edit, including a possible cancellation.
    pub fn is_busy(&self) -> bool {
        self.start.is_some() || self.editing
    }
    pub fn value(&self) -> f64 {
        self.value
    }
    pub fn set(&mut self, value: f64) {
        if value.is_finite() {
            self.value = value.clamp(self.min, self.max);
        }
    }
    pub fn default_value(mut self, v: f64) -> Self {
        if v.is_finite() {
            self.reset = v.clamp(self.min, self.max);
        }
        self
    }
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }
    pub fn decimals(mut self, n: usize) -> Self {
        self.decimals = n.min(15);
        self
    }
    fn number(&self) -> String {
        let mut s = format!("{:.*}", self.decimals, self.value);
        if s.contains('.') {
            s.truncate(s.trim_end_matches('0').trim_end_matches('.').len());
        }
        if s == "-0" {
            return "0".into();
        }
        s
    }
    fn begin(&mut self) {
        self.pending = None;
        self.editing = true;
        self.edit = TextEdit::new(self.number());
        self.edit.anchor = 0;
        self.edit.focus = self.edit.text.len();
    }
    fn finish(&mut self, commit: bool) {
        if !self.editing {
            return;
        }
        if commit && let Ok(v) = self.edit.text.trim().parse() {
            self.set(v);
        }
        self.editing = false;
    }
    /// Call from the app tick. Keep the drag target mounted through the double-click window.
    pub fn tick(&mut self, key: &str, tx: &mut Tx) {
        if self.pending.is_some_and(|t| tx.clock() >= t) {
            self.begin();
            tx.focus_when_shown(format!("{key}-input"), false);
        }
    }
    fn drag(&mut self, d: &Drag, tx: &mut Tx) {
        if d.cancelled() {
            if let Some(start) = self.start.take() {
                self.value = start;
            }
            self.pending = None;
            return;
        }
        if matches!(d.phase, Phase::Down) {
            self.gesture = DragDeadband::start(0., Input::from_drag(d));
            self.start = Some(self.value);
            self.pending = None;
            self.moved = false;
            return;
        }
        let Some(start) = self.start else { return };
        let m = tx.mods();
        let scale = if m.shift {
            0.1
        } else if m.alt {
            10.
        } else {
            1.
        };
        if let Some(DragOutcome::Drag(_)) = self.gesture.scaled(d.dx, scale, &[], true) {
            self.moved = true;
            // Quantize on the fine lattice even after Shift is released.
            let steps = (f64::from(self.gesture.handle_value()) / 4. * 10.).round() / 10.;
            self.set(start + steps * self.step);
        }
        if matches!(d.phase, Phase::Up) {
            self.start = None;
            if !self.moved {
                if d.clicks >= 2 {
                    self.value = self.reset;
                } else {
                    let due = tx.clock() + tx.double_click_interval();
                    self.pending = Some(due);
                    tx.wake_at(due);
                }
            }
        }
    }
    pub fn build<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        label: &str,
        access: impl Fn(&mut S) -> &mut Self + 'static,
    ) -> El {
        self.on_change(p, key, label, access, |_, _| {})
    }
    pub fn on_change<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        label: &str,
        access: impl Fn(&mut S) -> &mut Self + 'static,
        change: impl Fn(&mut S, f64) + 'static,
    ) -> El {
        let access = Rc::new(access);
        let read = access.clone();
        let change = Rc::new(change);
        let change = move |s: &mut S, before: f64| {
            let value = read(s).value;
            if before != value {
                change(s, value);
            }
        };
        let commit = change.clone();
        let set = change.clone();
        let drag = change.clone();
        let id = key.to_owned();
        let drag_id = id.clone();
        let font = p.tabular(p.row_title());
        let base = surface::control_field(
            row().key(id.clone()).h(30.).px(8.).center_y(),
            p,
            p.m.radii.sm,
            self.editing,
        );
        if self.editing {
            let edit = access.clone();
            let input = access.clone();
            return base.child(
                text_input(&self.edit, font)
                    .key(format!("{key}-input"))
                    .single_line()
                    .color(p.text())
                    .label(label.to_owned())
                    .grow(1.)
                    .on_edit(move |s: &mut S| &mut edit(s).edit)
                    .on_input_key(move |s: &mut S, e, tx| {
                        if !matches!(e.key, Key::Escape | Key::Enter) {
                            return false;
                        }
                        let old = input(s).value;
                        input(s).finish(e.key == Key::Enter);
                        commit(s, old);
                        tx.focus(id.clone(), true);
                        true
                    })
                    .on_focus_change(move |s: &mut S, on, _| {
                        if !on {
                            let old = access(s).value;
                            access(s).finish(true);
                            change(s, old);
                        }
                    }),
            );
        }
        let display = format!("{}{}", self.number(), self.unit);
        let base = crate::interact::focus_ring(crate::motion::tactile_press(base, p), p, 1.);
        let set_value = access.clone();
        let focus = access.clone();
        let drag_value = access.clone();
        base.role("spinbutton")
            .range_value(self.value, self.min, self.max)
            .range_step(self.step)
            .on_set_value(move |s: &mut S, v, _| {
                let old = set_value(s).value;
                set_value(s).set(v);
                set(s, old);
            })
            .on_focus_change(move |s: &mut S, on, _| {
                if !on {
                    focus(s).pending = None
                }
            })
            .focusable(true)
            .label(format!("{label}: {display}"))
            .cursor(Cursor::ResizeEw)
            .on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                let n = drag_value(s);
                let old = n.value;
                if matches!(d.phase, Phase::Down) {
                    n.key.clone_from(&drag_id);
                }
                n.drag(d, tx);
                drag(s, old);
            })
            .on_key(move |s: &mut S, e, tx| {
                let n = access(s);
                let old = n.value;
                let step = n.step
                    * if e.mods.shift {
                        0.1
                    } else if e.mods.alt {
                        10.
                    } else {
                        1.
                    };
                match e.key {
                    Key::Up | Key::Right => n.set(n.value + step),
                    Key::Down | Key::Left => n.set(n.value - step),
                    Key::Home => n.set(n.min),
                    Key::End => n.set(n.max),
                    Key::Enter | Key::Text(_)
                        if e.key == Key::Enter || matches!(&e.key,Key::Text(t) if t==" ") =>
                    {
                        n.begin();
                        tx.focus_when_shown(format!("{id}-input"), true);
                    }
                    _ => return false,
                }
                change(s, old);
                true
            })
            .gap(5.)
            .child(
                rune::canvas(
                    rune::Shape::new()
                        .stroke(vec![[3., 1.], [0., 4.], [3., 7.]], 1., p.muted())
                        .stroke(vec![[7., 1.], [10., 4.], [7., 7.]], 1., p.muted())
                        .view_box(10., 8.),
                )
                .size(10., 8.)
                .a11y_hidden(),
            )
            .child(
                text(display)
                    .font(font)
                    .color(p.text())
                    .truncate()
                    .a11y_hidden(),
            )
    }
}

impl crate::Tickable for ScrubNumber {
    fn deadline(&self) -> Option<f64> {
        self.pending
    }
    fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        if let Some(due) = self.pending {
            if now >= due {
                self.begin();
                tx.focus_when_shown(format!("{}-input", self.key), false);
                return true;
            }
            tx.wake_at(due);
        }
        false
    }
}

pub struct Rating(pub u8);
impl Rating {
    pub fn build<S: 'static>(
        self,
        p: Paint,
        key: &str,
        choose: impl Fn(&mut S, u8) + 'static,
    ) -> El {
        let value = self.0.min(5);
        let choose = Rc::new(choose);
        let click = choose.clone();
        let set = choose.clone();
        let lights = std::array::from_fn::<_, 5, _>(|i| {
            rune::Live::new(if i < value as usize { 1f32 } else { 0. })
        });
        let show = lights.clone();
        let reset = lights.clone();
        let index = |x: f32| ((x / 24.).floor() as u8).min(4) + 1;
        let mut stars = row()
            .size(120., 26.)
            .key(key.to_owned())
            .role("slider")
            .range_value(value.into(), 0., 5.)
            .range_step(1.)
            .label(format!("Rating: {value} of 5"))
            .focusable(true)
            .on_set_value(move |s: &mut S, v, _| {
                if v.is_finite() {
                    set(s, v.round().clamp(0., 5.) as u8)
                }
            })
            .on_pointer_move_local(move |_: &mut S, e, tx| {
                for (i, l) in show.iter().enumerate() {
                    l.set(if i < index(e.x) as usize { 1. } else { 0. });
                }
                tx.live_only();
            })
            .on_hover_change(move |_: &mut S, on, tx| {
                if !on {
                    for (i, l) in reset.iter().enumerate() {
                        l.set(if i < value as usize { 1. } else { 0. });
                    }
                    tx.live_only();
                }
            })
            .on_drag(move |s: &mut S, d: &mut Drag, _| {
                if matches!(d.phase, Phase::Up)
                    && !d.cancelled()
                    && d.x >= 0.
                    && d.x < 120.
                    && d.y >= 0.
                    && d.y < 26.
                {
                    let i = index(d.x);
                    click(s, if i == value { 0 } else { i });
                }
            })
            .on_key(move |s: &mut S, e, _| {
                choose(
                    s,
                    match &e.key {
                        Key::Left | Key::Down => value.saturating_sub(1),
                        Key::Right | Key::Up => (value + 1).min(5),
                        Key::Home => 0,
                        Key::End => 5,
                        Key::Enter => value,
                        Key::Text(t) if t == " " => value,
                        _ => return false,
                    },
                );
                true
            });
        let points: Vec<_> = (0..=10)
            .map(|i| {
                let a = i as f32 * std::f32::consts::PI / 5.;
                let r = if i % 2 == 0 { 9. } else { 4.2 };
                [10. + r * a.sin(), 10. - r * a.cos()]
            })
            .collect();
        for light in lights {
            stars = stars.child(
                el().size(24., 26.)
                    .center()
                    .a11y_hidden()
                    .child(
                        rune::canvas(
                            rune::Shape::new()
                                .stroke(points.clone(), 1.3, p.muted())
                                .view_box(20., 20.),
                        )
                        .size(20., 20.),
                    )
                    .child(
                        rune::canvas(
                            rune::Shape::new()
                                .fill(points.clone(), p.accent())
                                .view_box(20., 20.),
                        )
                        .absolute(2., 3.)
                        .size(20., 20.)
                        .live_opacity(&light),
                    ),
            );
        }
        crate::interact::focus_ring(crate::motion::tactile_press(stars, p), p, 1.)
    }
}

#[derive(Clone, Copy, Hash)]
pub enum Aspect {
    Poster,
    Landscape,
}
impl Aspect {
    fn height(self, w: f32) -> f32 {
        match self {
            Self::Poster => w * 1.5,
            Self::Landscape => w * 9. / 16.,
        }
    }
}
pub struct MediaCard {
    pub id: String,
    pub title: String,
    pub artwork: El,
    pub progress: f32,
}
impl MediaCard {
    pub fn build(self, p: Paint, aspect: Aspect, width: f32, selected: bool) -> El {
        self.build_with(p, aspect, width, selected, None, None)
    }
    pub fn build_with(
        self,
        p: Paint,
        aspect: Aspect,
        width: f32,
        selected: bool,
        subtitle: Option<El>,
        badge: Option<El>,
    ) -> El {
        let h = aspect.height(width);
        let r = p.round(p.m.radii.md);
        let progress = if self.progress.is_finite() {
            self.progress.clamp(0., 1.)
        } else {
            0.
        };
        let art = el()
            .size(width, h)
            .clip_rounded(r)
            .fill(p.spec.bg_card)
            .child(self.artwork.w_full().h_full())
            .children(badge.map(|b| b.absolute(6., 6.)));
        let art = if progress > 0. {
            art.child(
                el().absolute(0., h - 4.)
                    .size(width, 4.)
                    .fill(rune::Color::BLACK.alpha(0.55))
                    .child(el().size(width * progress, 4.).fill(p.accent_fill())),
            )
        } else {
            art
        };
        let art = if selected {
            art.child(
                el().absolute(0., 0.)
                    .size(width, h)
                    .radius(r)
                    .border(2., p.accent()),
            )
        } else {
            art
        };
        let card = col()
            .key(self.id)
            .w(width)
            .gap(6.)
            .role("gridcell")
            .a11y_selected(selected)
            .label(format!("{}, {:.0}%", self.title, 100. * progress))
            .child(art)
            .child(
                text(self.title)
                    .w_full()
                    .truncate()
                    .font(p.strong())
                    .color(if selected { p.accent() } else { p.text() }),
            );
        crate::motion::tactile_press(card.children(subtitle), p)
    }
}
/// `cursor` indexes the caller's current projection. `open` receives the stable media id.
pub struct PosterGrid {
    pub width: f32,
    pub min_card: f32,
    pub aspect: Aspect,
    pub len: usize,
    pub cursor: usize,
}
type ContextAction<S> = Rc<dyn Fn(&mut S, &str, rune::PointerPress)>;
type Slot<S> = Rc<dyn Fn(&S, usize) -> El>;
/// Optional projection metadata. Bump revision when a stable index acquires new data.
pub struct GridOptions<S> {
    revision: u64,
    rtl: bool,
    page: usize,
    context: Option<ContextAction<S>>,
    subtitle: Option<Slot<S>>,
    badge: Option<Slot<S>>,
    caption: f32,
}
impl<S> Default for GridOptions<S> {
    fn default() -> Self {
        Self {
            revision: 0,
            rtl: false,
            page: 3,
            context: None,
            subtitle: None,
            badge: None,
            caption: 0.,
        }
    }
}
impl<S> GridOptions<S> {
    pub fn revision(mut self, v: u64) -> Self {
        self.revision = v;
        self
    }
    pub fn rtl(mut self, v: bool) -> Self {
        self.rtl = v;
        self
    }
    pub fn page_rows(mut self, v: usize) -> Self {
        self.page = v;
        self
    }
    pub fn on_context_menu(
        mut self,
        f: impl Fn(&mut S, &str, rune::PointerPress) + 'static,
    ) -> Self {
        self.context = Some(Rc::new(f));
        self
    }
    pub fn subtitle(mut self, height: f32, f: impl Fn(&S, usize) -> El + 'static) -> Self {
        self.caption = height.max(0.) + 6.;
        self.subtitle = Some(Rc::new(f));
        self
    }
    pub fn badge(mut self, f: impl Fn(&S, usize) -> El + 'static) -> Self {
        self.badge = Some(Rc::new(f));
        self
    }
}
fn navigate(
    i: usize,
    count: usize,
    cols: usize,
    key: &Key,
    rtl: bool,
    page: usize,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let nav = match key {
        Key::Left => Nav::Left,
        Key::Right => Nav::Right,
        Key::Up => Nav::Up,
        Key::Down => Nav::Down,
        Key::Home => Nav::Home,
        Key::End => Nav::End,
        Key::PageUp => Nav::PageUp,
        Key::PageDown => Nav::PageDown,
        _ => return None,
    };
    let next = GridFocus2D(RovingFocus {
        current: Some(i),
        rtl,
        page,
        wrap: false,
    })
    .navigate(nav, count, cols, |_| true)?;
    if next == i || (matches!(nav, Nav::Left | Nav::Right) && next / cols != i / cols) {
        None
    } else {
        Some(next)
    }
}
impl PosterGrid {
    /// Start a responsive grid; use `measured` for the available width or assign `width` explicitly.
    pub fn new(min_card: f32, aspect: Aspect, len: usize, cursor: usize) -> Self {
        Self {
            width: min_card,
            min_card,
            aspect,
            len,
            cursor,
        }
    }
    /// Recalculate the navigation stride without a paint context after reflow.
    pub fn columns(&self, gap: f32) -> usize {
        let gap = gap.max(0.);
        ((self.width.max(1.) + gap) / (self.min_card.max(48.) + gap))
            .floor()
            .max(1.) as usize
    }

    /// Column count, card width and virtual row stride. Use this for custom
    /// cells (e.g. a secondary caption, selection gestures or context menu).
    pub fn geometry(&self, p: Paint, gap: f32, caption: f32) -> (usize, f32, f32) {
        let gap = gap.max(0.);
        let w = self.width.max(1.);
        let cols = self.columns(gap);
        let width = ((w + gap) / cols as f32 - gap).max(1.);
        let h = self.aspect.height(width) + p.strong().line_height + 6. + gap;
        (cols, width, h + caption.max(0.))
    }

    pub fn measured<S>(mut self, cx: &rune::Cx<S>, key: &str) -> Self {
        self.width = cx
            .layout_with(key, |r| (r[2] * 4.).floor() / 4.)
            .unwrap_or(self.width.max(self.min_card));
        self
    }
    pub fn build<S: 'static>(
        self,
        p: Paint,
        key: &str,
        card: impl Fn(&S, usize) -> MediaCard + 'static,
        select: impl Fn(&mut S, usize) + 'static,
        open: impl Fn(&mut S, &str) + 'static,
    ) -> El {
        self.build_with(p, key, GridOptions::default(), card, select, open)
    }
    pub fn build_with<S: 'static>(
        self,
        p: Paint,
        key: &str,
        options: GridOptions<S>,
        card: impl Fn(&S, usize) -> MediaCard + 'static,
        select: impl Fn(&mut S, usize) + 'static,
        open: impl Fn(&mut S, &str) + 'static,
    ) -> El {
        let grid = Self {
            width: (self.width * 4.).floor() / 4.,
            ..self
        };
        let (cols, width, h) = grid.geometry(p, 14., options.caption);
        let card = Rc::new(card);
        let make = card.clone();
        let select = Rc::new(select);
        let pick = select.clone();
        let open = Rc::new(open);
        let launch = open.clone();
        let gap = 14.;
        let id = key.to_owned();
        let scroll = format!("{id}-scroll");
        let prefix = id.clone();
        let rows = id.clone();
        let cursor = self.cursor.min(self.len.saturating_sub(1));
        let list = col()
            .key(format!("{id}-rows"))
            .w_full()
            .growth(rune::GrowthSpec::default())
            .virtual_rows_version((
                id.as_str(),
                cols,
                self.len,
                cursor,
                (self.width * 4.).floor() as i64,
                self.aspect,
                p.theme,
                p.dark(),
                p.density,
                options.revision,
                (
                    p.reduced_motion,
                    p.hair.to_bits(),
                    options.caption.to_bits(),
                    options.badge.is_some(),
                    options.context.is_some(),
                ),
            ))
            .virtual_rows(
                self.len.div_ceil(cols),
                h,
                move |_: &S, i| format!("{prefix}-row-{i}").into(),
                move |s: &S, i| {
                    let mut line = row()
                        .key(format!("{rows}-row-{i}"))
                        .role("row")
                        .gap(gap)
                        .h(h)
                        .pt(3.);
                    for at in i * cols..((i + 1) * cols).min(self.len) {
                        let item = make(s, at);
                        let item_id = item.id.clone();
                        let root = rows.clone();
                        let select = pick.clone();
                        let open = launch.clone();
                        let mut cell = item.build_with(
                            p,
                            self.aspect,
                            width,
                            at == cursor,
                            options.subtitle.as_ref().map(|f| f(s, at)),
                            options.badge.as_ref().map(|f| f(s, at)),
                        );
                        if let Some(context) = options.context.clone() {
                            let id = item_id.clone();
                            cell = cell
                                .on_secondary_press(move |s: &mut S, pt, _| context(s, &id, pt));
                        }
                        if !p.reduced_motion && p.spec.motion != crate::MotionProfile::Instant {
                            let gate = Rc::new(std::cell::Cell::new(PointerGate::default()));
                            let park = gate.clone();
                            let lift = rune::Live::new([0., 0.]);
                            let reset = lift.clone();
                            let wheel = lift.clone();
                            let scroll_gate = park.clone();
                            cell = cell
                                .live_offset(&lift)
                                .on_wheel(move |_: &mut S, _: rune::WheelEvent, tx: &mut Tx| {
                                    let mut g = scroll_gate.get();
                                    g.park();
                                    scroll_gate.set(g);
                                    wheel.set([0., 0.]);
                                    tx.live_only();
                                    false
                                })
                                .on_pointer_move_local(move |_: &mut S, e, tx| {
                                    let mut g = gate.get();
                                    if g.moved([e.window_x, e.window_y]) {
                                        lift.set([0., -2.]);
                                    }
                                    gate.set(g);
                                    tx.live_only();
                                })
                                .on_hover_change(move |_: &mut S, on, tx| {
                                    if !on {
                                        let mut g = park.get();
                                        g.park();
                                        park.set(g);
                                        reset.set([0., 0.]);
                                    }
                                    tx.live_only();
                                });
                        }
                        line = line.child(
                            cell.on_press(move |s: &mut S, tx: &mut Tx| {
                                tx.focus(root.clone(), false);
                                select(s, at);
                            })
                            .on_double_press(move |s: &mut S| open(s, &item_id)),
                        );
                    }
                    line
                },
            );
        crate::interact::focus_ring(col().key(id.clone()), p, 1.)
            .role("grid")
            .focusable(true)
            .on_key(move |s: &mut S, e, tx| {
                if (e.key == Key::Enter || matches!(&e.key,Key::Text(t) if t==" ")) && self.len > 0
                {
                    let item = card(s, cursor);
                    open(s, &item.id);
                    return true;
                }
                if let Some(next) =
                    navigate(cursor, self.len, cols, &e.key, options.rtl, options.page)
                {
                    select(s, next);
                    tx.scroll_center_unless_visible_in_instant(
                        format!("{id}-scroll"),
                        format!("{id}-row-{}", next / cols),
                    );
                    return true;
                }
                false
            })
            .child(
                col()
                    .key(scroll)
                    .scroll(ScrollSpec::default())
                    .grow(1.)
                    .min_h(0.)
                    .child(list),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ragged_grid() {
        assert_eq!(navigate(1, 20, 4, &Key::PageDown, false, 2), Some(9));
        assert_eq!(navigate(1, 20, 4, &Key::Left, true, 2), Some(2));
        assert_eq!(navigate(3, 6, 4, &Key::Down, false, 3), Some(5));
        assert_eq!(navigate(4, 6, 4, &Key::Left, false, 3), None);
        assert_eq!(navigate(0, 0, 1, &Key::End, false, 3), None);
    }
    #[test]
    fn progress_and_selection_are_overlays() {
        let p = Paint::new(true, crate::Density::Standard, 1.);
        let card = |progress, selected| {
            MediaCard {
                id: "m".into(),
                title: "Film".into(),
                artwork: el(),
                progress,
            }
            .build(p, Aspect::Poster, 120., selected)
        };
        for progress in [0., -1., f32::NAN] {
            assert_eq!(card(progress, false).children[0].children.len(), 1);
        }
        assert_eq!(card(0.5, true).children[0].children.len(), 3);
    }
    #[test]
    fn decimal_and_factory_reset() {
        let mut n = ScrubNumber::new(1.3000000000000003, 0., 5., 0.1)
            .unwrap()
            .default_value(2.)
            .unit(" mm");
        n.begin();
        assert_eq!(n.edit.text, "1.3");
        assert_eq!(n.reset, 2.);
    }
    #[test]
    fn invalid_edits_never_poison_the_value() {
        let mut n = ScrubNumber::new(1., 0., 2., 0.1).unwrap();
        for input in ["NaN", "inf", "x"] {
            n.begin();
            n.edit.text = input.into();
            n.finish(true);
            assert_eq!(n.value(), 1.);
        }
        n.begin();
        n.edit.text = "12".into();
        n.finish(true);
        assert_eq!(n.value(), 2.);
    }
}
#[cfg(test)]
mod runtime_tests {
    use super::*;
    use rune::{Cx, Env, KeyEvent, Runtime};
    fn view(n: &ScrubNumber, _: &mut Cx<ScrubNumber>) -> El {
        col().size(240., 52.).child(
            n.build(
                Paint::new(true, crate::Density::Standard, 1.),
                "size",
                "Size",
                |n: &mut ScrubNumber| n,
            )
            .w(220.),
        )
    }
    #[test]
    fn single_click_edits_after_the_native_double_click_deadline() {
        let n = ScrubNumber::new(5., 0., 100., 1.).unwrap();
        let mut rt = Runtime::new(n, view, (240., 52.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("size");
        rt.frame(0.6);
        rt.update(|n, tx| n.tick("size", tx));
        rt.frame(0.1);
        assert!(rt.presented("size-input").is_some());
        rt.update(|n, _| n.edit.text = "25".into());
        rt.frame(0.1);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Default::default(),
        });
        rt.frame(0.1);
        assert_eq!(rt.state.value(), 25.);
    }
    #[test]
    fn escape_rolls_back_a_captured_drag() {
        let mut rt = Runtime::new(
            ScrubNumber::new(10., 0., 100., 1.).unwrap(),
            view,
            (240., 52.),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.pointer_down(40., 15.);
        rt.pointer_move(80., 15.);
        rt.frame(0.1);
        assert_eq!(rt.state.value(), 20.);
        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Default::default(),
        });
        rt.frame(0.2);
        assert_eq!(rt.state.value(), 10.);
    }
    #[test]
    fn shift_changes_only_future_travel() {
        let mut rt = Runtime::new(
            ScrubNumber::new(10., 0., 100., 1.).unwrap(),
            view,
            (240., 52.),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.pointer_down(40., 15.);
        rt.pointer_move(80., 15.);
        rt.frame(0.01);
        assert_eq!(rt.state.value(), 20.);
        rt.physical_input(rune::PhysicalInput::Modifiers(rune::Mods {
            shift: true,
            ..Default::default()
        }));
        rt.pointer_move(84., 15.);
        rt.frame(0.01);
        assert!((rt.state.value() - 20.1).abs() < 1e-6);
        rt.physical_input(rune::PhysicalInput::Modifiers(rune::Mods::default()));
        rt.pointer_move(88., 15.);
        rt.frame(0.01);
        assert!((rt.state.value() - 21.1).abs() < 1e-6);
    }
    #[test]
    fn tick_group_remembers_the_input_key() {
        let mut rt = Runtime::new(
            ScrubNumber::new(1., 0., 2., 0.1).unwrap(),
            view,
            (240., 52.),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.click("size");
        rt.frame(0.6);
        rt.update(|n, tx| {
            crate::Tickable::tick(n, tx.clock(), tx);
        });
        rt.frame(0.01);
        assert!(rt.presented("size-input").is_some());
    }
    #[test]
    fn double_click_resets_instead_of_editing() {
        let mut n = ScrubNumber::new(10., 0., 100., 1.).unwrap();
        n.set(90.);
        let mut rt = Runtime::new(n, view, (240., 52.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("size");
        rt.frame(0.1);
        rt.click("size");
        rt.frame(0.2);
        assert_eq!(rt.state.value(), 10.);
        assert!(rt.state.pending.is_none());
    }
}

#[cfg(test)]
mod media_tests {
    use super::*;
    use rune::{Cx, Env, KeyEvent, Runtime};
    #[derive(Default)]
    struct Gallery {
        cursor: usize,
        opened: String,
    }
    fn view(s: &Gallery, _: &mut Cx<Gallery>) -> El {
        let grid = PosterGrid {
            width: 480.,
            min_card: 100.,
            aspect: Aspect::Poster,
            len: 10_002,
            cursor: s.cursor,
        };
        grid.build(
            Paint::new(true, crate::Density::Standard, 2.),
            "gallery",
            |_: &Gallery, i| MediaCard {
                id: format!("media-{i}"),
                title: i.to_string(),
                artwork: el(),
                progress: 0.2,
            },
            |s, i| s.cursor = i,
            |s, id| s.opened = id.into(),
        )
        .size(480., 320.)
    }
    #[test]
    fn grid_projection_invalidates_cached_rows() {
        #[derive(Default)]
        struct Model {
            rev: u64,
            cursor: usize,
            wide: bool,
            resized: bool,
            dark: bool,
            roomy: bool,
            theme: bool,
        }
        let mut rt = Runtime::new(
            Model::default(),
            |s: &Model, _| {
                let p = Paint::themed(
                    if s.theme {
                        crate::DirectionTheme::WarmPaper
                    } else {
                        crate::DirectionTheme::Lens
                    },
                    s.dark,
                    if s.roomy {
                        crate::Density::Roomy
                    } else {
                        crate::Density::Standard
                    },
                    1.,
                );
                PosterGrid {
                    width: if s.resized { 490. } else { 480. },
                    min_card: 100.,
                    aspect: if s.wide {
                        Aspect::Landscape
                    } else {
                        Aspect::Poster
                    },
                    len: 1000,
                    cursor: s.cursor,
                }
                .build_with(
                    p,
                    "tiles",
                    GridOptions::default().revision(s.rev),
                    |s: &Model, i| MediaCard {
                        id: format!("tile-{i}"),
                        title: i.to_string(),
                        artwork: el().key(format!(
                            "art-{i}-{}",
                            s.rev
                                + s.cursor as u64
                                + s.wide as u64
                                + s.resized as u64
                                + s.dark as u64
                                + s.roomy as u64
                                + s.theme as u64
                        )),
                        progress: 0.,
                    },
                    |_, _| {},
                    |_, _| {},
                )
                .size(500., 320.)
            },
            (500., 320.),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        for i in 1..=7 {
            rt.update(|s, _| match i {
                1 => s.rev += 1,
                2 => s.cursor = 1,
                3 => s.wide = true,
                4 => s.resized = true,
                5 => s.dark = true,
                6 => s.roomy = true,
                _ => s.theme = true,
            });
            rt.frame(0.02);
            assert!(
                rt.presented(&format!("art-0-{i}")).is_some(),
                "stale row at {i}"
            );
        }
    }
    #[test]
    fn click_selects_without_opening() {
        let mut rt = Runtime::new(Gallery::default(), view, (480., 320.), Env::new(true, 1.));
        rt.frame(0.);
        rt.click("media-1");
        rt.frame(0.01);
        assert_eq!(rt.state.cursor, 1);
        assert!(rt.state.opened.is_empty());
    }
    #[test]
    fn end_reveals_the_final_ragged_row_and_opens_the_right_id() {
        let mut rt = Runtime::new(Gallery::default(), view, (480., 320.), Env::new(true, 2.));
        rt.frame(0.);
        rt.update(|_, tx| tx.focus("gallery", true));
        rt.frame(0.1);
        assert!(rt.presented("media-10001").is_none());
        rt.key(KeyEvent {
            key: Key::End,
            mods: Default::default(),
        });
        rt.frame(0.2);
        rt.frame(0.3);
        assert_eq!(rt.state.cursor, 10001);
        assert!(rt.presented("media-10001").is_some());
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Default::default(),
        });
        rt.frame(0.4);
        assert_eq!(rt.state.opened, "media-10001");
    }
}
