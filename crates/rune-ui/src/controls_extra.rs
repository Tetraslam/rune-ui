//! Direct manipulation controls and a row-virtualized media browser.
pub use crate::Segmented as SegmentedToggle;
use crate::{Paint, surface};
use rune::{Cursor, Drag, El, Key, Phase, ScrollSpec, TextEdit, Tx, col, el, row, text, text_input};
pub use rune_kit::Slider;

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
    fn begin(&mut self) {
        self.pending = None;
        self.editing = true;
        self.edit = TextEdit::new(self.value.to_string());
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
            self.start = Some(self.value);
            self.pending = None;
            self.moved = false;
            return;
        }
        let Some(start) = self.start else { return };
        self.moved |= d.dx.abs() >= 3.;
        if self.moved {
            let m = d.press_mods();
            let scale = if m.shift {
                0.1
            } else if m.alt {
                10.
            } else {
                1.
            };
            self.set(start + (d.dx as f64 / 4.).round() * self.step * scale);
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
    pub fn build<S: 'static>(&self, p: Paint, key: &str, label: &str, access: fn(&mut S) -> &mut Self) -> El {
        let id = key.to_owned();
        let font = p.tabular(p.row_title());
        let base = surface::control_field(
            row().key(id.clone()).h(30.).px(8.).center_y(),
            p,
            p.m.radii.sm,
            self.editing,
        );
        if self.editing {
            return base.child(
                text_input(&self.edit, font)
                    .key(format!("{key}-input"))
                    .single_line()
                    .color(p.text())
                    .label(label.to_owned())
                    .grow(1.)
                    .on_edit(move |s: &mut S| &mut access(s).edit)
                    .on_input_key(move |s: &mut S, e, tx| {
                        if !matches!(e.key, Key::Escape | Key::Enter) {
                            return false;
                        }
                        access(s).finish(e.key == Key::Enter);
                        tx.focus(id.clone(), true);
                        true
                    })
                    .on_focus_change(move |s: &mut S, on, _| {
                        if !on {
                            access(s).finish(true)
                        }
                    }),
            );
        }
        base.role("spinbutton")
            .range_value(self.value, self.min, self.max)
            .range_step(self.step)
            .on_set_value(move |s: &mut S, v, _| access(s).set(v))
            .on_focus_change(move |s: &mut S, on, _| {
                if !on {
                    access(s).pending = None
                }
            })
            .focusable(true)
            .label(format!("{label}: {}", self.value))
            .focus_ring(1., 1., p.accent())
            .cursor(Cursor::ResizeEw)
            .on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| access(s).drag(d, tx))
            .on_key(move |s: &mut S, e, tx| {
                let n = access(s);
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
                    Key::Enter => {
                        n.begin();
                        tx.focus_when_shown(format!("{id}-input"), true);
                    }
                    _ => return false,
                }
                true
            })
            .child(text(self.value.to_string()).font(font).color(p.text()).truncate())
    }
}

pub struct Rating(pub u8);
impl Rating {
    pub fn build<S: 'static>(self, p: Paint, key: &str, choose: fn(&mut S, u8)) -> El {
        let value = self.0.min(5);
        let mut stars = row()
            .key(key.to_owned())
            .role("slider")
            .range_value(value as f64, 0., 5.)
            .range_step(1.)
            .on_set_value(move |s: &mut S, v, _| {
                if v.is_finite() {
                    choose(s, v.round().clamp(0., 5.) as u8)
                }
            })
            .label(format!("Rating: {value} of 5"))
            .focusable(true)
            .focus_ring(1., 1., p.accent())
            .on_key(move |s: &mut S, e, _| {
                choose(
                    s,
                    match e.key {
                        Key::Left | Key::Down => value.saturating_sub(1),
                        Key::Right | Key::Up => (value + 1).min(5),
                        Key::Home => 0,
                        Key::End => 5,
                        _ => return false,
                    },
                );
                true
            });
        for i in 1..=5 {
            stars = stars.child(
                el().key(i.to_string())
                    .size(24., 26.)
                    .center()
                    .hover(p.spec.accent.alpha(0.12))
                    .on_press(move |s: &mut S| choose(s, if i == value { 0 } else { i }))
                    .child(
                        text(if i <= value { "★" } else { "☆" })
                            .font(p.strong())
                            .color(if i <= value { p.accent() } else { p.muted() }),
                    ),
            );
        }
        stars
    }
}

#[derive(Clone, Copy)]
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
            .child(self.artwork.w_full().h_full());
        let art = if progress > 0. {
            art.child(
                el().absolute(0., h - 4.)
                    .size(width, 4.)
                    .fill(p.accent_on())
                    .child(el().size(width * progress, 4.).fill(p.accent_fill())),
            )
        } else { art };
        let art = if selected {
            art.child(el().absolute(0., 0.).size(width, h).radius(r).border(2., p.accent()))
        } else { art };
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
        if p.reduced_motion || p.spec.motion == crate::MotionProfile::Instant {
            card
        } else {
            card.hover_scale(1.024)
        }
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
fn navigate(i: usize, count: usize, cols: usize, key: &Key) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let last = count - 1;
    let i = i.min(last);
    Some(match key {
        Key::Home => 0,
        Key::End => last,
        Key::Left if !i.is_multiple_of(cols) => i - 1,
        Key::Right if i % cols + 1 < cols => (i + 1).min(last),
        Key::Up if i >= cols => i - cols,
        Key::Down if i / cols < last / cols => (i + cols).min(last),
        _ => return None,
    })
}
impl PosterGrid {
    /// Recalculate the navigation stride without a paint context after reflow.
    pub fn columns(&self, gap: f32) -> usize {
        let gap = gap.max(0.);
        ((self.width.max(1.) + gap) / (self.min_card.max(48.) + gap)).floor().max(1.) as usize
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

    pub fn build<S: 'static>(
        self,
        p: Paint,
        key: &str,
        card: fn(&S, usize) -> MediaCard,
        select: fn(&mut S, usize),
        open: fn(&mut S, &str),
    ) -> El {
        let (cols, width, h) = self.geometry(p, 14., 0.);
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
            .virtual_rows_version((id.as_str(), cols, self.len))
            .virtual_rows(
                self.len.div_ceil(cols),
                h,
                move |_: &S, i| format!("{prefix}-row-{i}").into(),
                move |s: &S, i| {
                    let mut line = row().key(format!("{rows}-row-{i}")).role("row").gap(gap).h(h);
                    for at in i * cols..((i + 1) * cols).min(self.len) {
                        let item = card(s, at);
                        let item_id = item.id.clone();
                        let root = rows.clone();
                        line = line.child(item.build(p, self.aspect, width, at == cursor).on_press(
                            move |s: &mut S, tx: &mut Tx| {
                                tx.focus(root.clone(), false);
                                select(s, at);
                                open(s, &item_id);
                            },
                        ));
                    }
                    line
                },
            );
        col()
            .key(id.clone())
            .role("grid")
            .focusable(true)
            .focus_ring(1., 1., p.accent())
            .on_key(move |s: &mut S, e, tx| {
                if e.key == Key::Enter && self.len > 0 {
                    let item = card(s, cursor);
                    open(s, &item.id);
                    return true;
                }
                if let Some(next) = navigate(cursor, self.len, cols, &e.key) {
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
        assert_eq!(navigate(3, 6, 4, &Key::Down), Some(5));
        assert_eq!(navigate(4, 6, 4, &Key::Left), None);
        assert_eq!(navigate(0, 0, 1, &Key::End), None);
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
