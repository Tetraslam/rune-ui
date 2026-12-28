//! A segmented control whose selection moves like a bead of liquid metal: a raised pill in a
//! recessed groove that stretches toward the segment you pick and gathers in behind itself.
//!
//! - **One light.** The groove is cut into the card (shadowed along its top inner edge, a
//!   catch of light along its bottom); the pill sits proud of it with the same top-lit rim and
//!   contact shadow as every control ([`crate::surface`]), on a corner concentric with the
//!   groove's.
//! - **Liquid travel.** The pill shares its segment's grid cell, so layout places it exactly
//!   wherever the segment is (equal, label-protecting or content-sized segments alike) and it
//!   never misaligns on the first frame. When it moves, its leading edge springs on
//!   [`motion::LEAD`] and its trailing edge on [`motion::TRAIL`]: it stretches, then settles
//!   whole. Under Reduce Motion it lands at once.
//! - **Pointer glides, keyboard lands.** A click animates; `←` `→` `↑` `↓` `Home` `End`, `Space`
//!   and `Return` pick in the frame they're pressed, the way a native radio group answers keys.
//! - **Off, whole or in part.** `disabled` dims the control and takes it out of the pointer,
//!   the Tab order and the arrow keys; `segment_disabled` does the same to one segment, whose
//!   neighbours step over it as a native radio group does. A segment can carry a tooltip
//!   (`segment_help`) for a label that truncates in a narrow column.
//! - **Accessible.** A WAI-ARIA `radiogroup` of `radio` segments with `aria-checked`, one tab
//!   stop on the checked segment, focus rings only for the keyboard.
//!
//! ```ignore
//! Segmented::new("density", &["Utility", "Vault", "Workspace"], Some(s.profile.index()))
//!     .label("Density")
//!     .width(Some(sidebar_w))
//!     .compact(sidebar_w < 200.0)
//!     .on_pick(|s: &mut App, index, _| s.profile = DensityProfile::from_index(index))
//!     .build(p)
//! ```

use std::rc::Rc;

use rune::{
    Color, Direction, El, GridTrack, Key, KeyEvent, KeyHandler, Mods, Shadow, Spring,
    TextStyle, Tx, TxHandler, el, row, text,
};
use rune_headless::{Segmented as RadioSegments, SegmentedItem};

use crate::theme::Corners as _;
use crate::motion;

use crate::theme::Paint;

/// Between the groove's edge and the pill: the pill's corner is the groove's less this.
pub const INSET: f32 = 2.0;
/// A segment's side padding in a [`Segmented::compact`] control: every density's label still
/// reads whole in a sidebar dragged down to its narrowest, in every profile.
pub const COMPACT_PX: f32 = 3.0;
/// How far an off segment, or a disabled control's pill, steps back from the light.
const DISABLED_DIM: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Width {
    /// Each segment exactly as wide as its label needs.
    Fit,
    /// A fixed width in points, shared equally while every label fits its share.
    Points(f32),
    /// The parent's width, shared equally.
    Fill,
}

type PressWire = Box<dyn Fn(usize) -> TxHandler>;
type KeyWire = Box<dyn Fn(Nav) -> KeyHandler>;

/// The caller's pick, wired once for presses and once for keys.
struct Pick {
    press: PressWire,
    keys: KeyWire,
}

/// What a key handler needs to know about the control: its segments' keys, which of them are
/// on, and the selection.
#[derive(Clone)]
struct Nav {
    keys: Rc<[String]>,
    on: Rc<[bool]>,
    selected: Option<usize>,
}

impl Nav {
    /// The segment a key picks, from the focused segment (or the selection), or `None` to let
    /// the key pass on. An off segment is never focused or selected, so a key only lands on one
    /// that is on.
    fn target(&self, ev: &KeyEvent, tx: &Tx) -> Option<usize> {
        let focused = tx.focused().and_then(|k| self.keys.iter().position(|key| key == k));
        step_enabled(focused.or(self.selected), &self.on, ev, tx.key_direction())
    }

    /// Lands `index` this frame: focus follows the pick, as in a native radio group.
    fn land(&self, index: usize, tx: &mut Tx) {
        tx.instant();
        if let Some(key) = self.keys.get(index) {
            tx.focus(key.clone(), true);
        }
    }
}

/// The segment a plain key moves a radio group's selection to, from `from` among `count`:
/// `→`/`↓` the next and `←`/`↑` the previous (wrapping, mirrored for `←`/`→` right to left),
/// `Home` the first, `End` the last, `Space`/`Return` the one it's on. `None` for any other key,
/// a key with a modifier (a window shortcut), or an empty control.
pub fn step(from: Option<usize>, count: usize, ev: &KeyEvent, dir: Direction) -> Option<usize> {
    walk(from, count, ev, dir, &|_| true)
}

/// [`step`] over the segments `on`, as a native radio group steps over its disabled items: the
/// arrows and `Home`/`End` land on the nearest segment that's on, and `Space`/`Return` pick only
/// the segment they're on. `None` when every segment is off.
pub fn step_enabled(from: Option<usize>, on: &[bool], ev: &KeyEvent, dir: Direction) -> Option<usize> {
    walk(from, on.len(), ev, dir, &|i| on[i])
}

/// The walk behind [`step`] and [`step_enabled`], over the segments `on` admits.
fn walk(from: Option<usize>, count: usize, ev: &KeyEvent, dir: Direction, on: &dyn Fn(usize) -> bool) -> Option<usize> {
    if count == 0 || ev.mods != Mods::default() {
        return None;
    }
    let first = (0..count).find(|&i| on(i))?;
    let last = (0..count).rev().find(|&i| on(i))?;
    let cursor = from.filter(|&i| i < count);
    // A cursor on an off segment (a value that exists but can't be picked) still points the way:
    // the arrows move on from where it sits to the next segment that is on.
    let at = cursor.filter(|&i| on(i));
    let forward = |i: usize| (1..=count).map(|d| (i + d) % count).find(|&j| on(j));
    let back = |i: usize| (1..=count).map(|d| (i + count - d) % count).find(|&j| on(j));
    let next = || cursor.and_then(forward).or(Some(first));
    let prev = || cursor.and_then(back).or(Some(last));
    // Space or Return picks the segment it's on: an off one picks nothing, and with no cursor
    // at all the first segment that's on.
    let press = || at.or(if cursor.is_none() { Some(first) } else { None });
    let rtl = dir == Direction::Rtl;
    match &ev.key {
        Key::Right if rtl => prev(),
        Key::Left if rtl => next(),
        Key::Right | Key::Down => next(),
        Key::Left | Key::Up => prev(),
        Key::Home => Some(first),
        Key::End => Some(last),
        Key::Enter => press(),
        Key::Text(t) if t == " " => press(),
        _ => None,
    }
}

/// A row of mutually exclusive segments over a sliding, stretching selection pill.
pub struct Segmented {
    key: String,
    labels: Vec<String>,
    selected: Option<usize>,
    label: Option<String>,
    width: Width,
    compact: bool,
    floor: f32,
    disabled: bool,
    /// The segments that are off on their own, by index.
    off: Vec<usize>,
    /// A segment's hover help (and description), by index.
    help: Vec<(usize, String)>,
    pick: Option<Pick>,
}

impl Segmented {
    /// A control keyed `key` with one segment per label; `selected` out of range selects none.
    pub fn new<L: AsRef<str>>(key: impl Into<String>, labels: &[L], selected: Option<usize>) -> Self {
        let labels: Vec<String> = labels.iter().map(|l| l.as_ref().to_owned()).collect();
        let selected = selected.filter(|&i| i < labels.len());
        Self {
            key: key.into(),
            labels,
            selected,
            label: None,
            width: Width::Fit,
            compact: false,
            floor: 0.0,
            disabled: false,
            off: Vec::new(),
            help: Vec::new(),
            pick: None,
        }
    }

    /// The accessible name of the choice the segments make ("Density").
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A fixed width in points, shared equally while every label fits its share (a label that
    /// wouldn't keeps its own width and the rest share what's left); `None` fills the parent.
    /// Without either, each segment is as wide as its label ([`Self::fit`]).
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = match width {
            Some(w) if w.is_finite() && w > 0.0 => Width::Points(w),
            Some(_) => self.width,
            None => Width::Fill,
        };
        self
    }

    /// Each segment exactly as wide as its label (the default).
    pub fn fit(mut self) -> Self {
        self.width = Width::Fit;
        self
    }

    /// Tighter side padding ([`COMPACT_PX`]) for a narrow column, such as a sidebar dragged in.
    /// The least each segment is wide. Give controls stacked in one form the same floor and
    /// they share their columns instead of each finding its own.
    pub fn columns(mut self, min: f32) -> Self {
        self.floor = min.max(0.0);
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Disables the whole control: every segment dims, nothing answers the pointer, Tab skips
    /// the group, and the arrow keys and `Space`/`Return` do nothing to it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Disables one segment by index, as a native radio group's item does: it dims and never
    /// answers the pointer, Tab or the arrow keys, which step over it to the next segment that's
    /// on. A selected segment can be off (a value that exists but can't be changed to) and keeps
    /// the pill. Out-of-range indices are ignored.
    pub fn segment_disabled(mut self, index: usize, disabled: bool) -> Self {
        if index >= self.labels.len() {
            return self;
        }
        match (disabled, self.off.iter().position(|&off| off == index)) {
            (true, None) => self.off.push(index),
            (false, Some(at)) => {
                self.off.swap_remove(at);
            }
            _ => {}
        }
        self
    }

    /// A hover help for one segment, for a label that can truncate in a narrow column: shown as
    /// a tooltip and, unless it repeats the segment's own label, read as its description.
    pub fn segment_help(mut self, index: usize, help: impl Into<String>) -> Self {
        if index >= self.labels.len() {
            return self;
        }
        let help = help.into();
        match self.help.iter_mut().find(|(at, _)| *at == index) {
            Some(slot) => slot.1 = help,
            None => self.help.push((index, help)),
        }
        self
    }

    /// Whether segment `index` is on, the whole control's switch included.
    fn on(&self, index: usize) -> bool {
        !self.disabled && !self.off.contains(&index)
    }

    /// The help for segment `index`, when it has one.
    fn help_for(&self, index: usize) -> Option<&str> {
        self.help.iter().find(|(at, _)| *at == index).map(|(_, copy)| copy.as_str())
    }

    /// Called with the segment's index when one is picked, by pointer or keyboard. A pointer pick
    /// glides the pill there; a key pick lands it in the same frame.
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        let press_f = f.clone();
        let press: PressWire = Box::new(move |i| {
            let f = press_f.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, i, tx))
        });
        let keys: KeyWire = Box::new(move |nav: Nav| {
            let f = f.clone();
            KeyHandler::new(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| match nav.target(ev, tx) {
                Some(i) => {
                    nav.land(i, tx);
                    f(s, i, tx);
                    true
                }
                None => false,
            })
        });
        self.pick = Some(Pick { press, keys });
        self
    }

    /// A segment's side padding.
    fn padding_x(&self, p: Paint) -> f32 {
        if self.compact { COMPACT_PX } else { p.m.segment_px }
    }

    /// The width each segment needs to show its label whole, set in the selected weight so a
    /// pick never moves a boundary.
    pub(crate) fn needs(&self, p: Paint) -> Vec<f32> {
        let font = selected_font(p);
        let pad = 2.0 * self.padding_x(p);
        self.labels.iter().map(|label| {
            (crate::fonts::measure_cached(font, label).ceil() + pad).max(self.floor)
        }).collect()
    }

    /// The room a fixed width leaves the segments inside the groove.
    fn room(w: f32) -> f32 {
        (w - 2.0 * INSET).max(0.0)
    }

    /// Whether every label reads whole: always for [`Self::fit`] and a filling control (whose
    /// width layout decides), and at a fixed width when the labels together fit inside it.
    pub fn labels_fit(&self, p: Paint) -> bool {
        match self.width {
            Width::Points(w) => self.needs(p).iter().sum::<f32>() <= Self::room(w) + 0.01,
            Width::Fit | Width::Fill => true,
        }
    }

    /// The grid's columns: content-sized for [`Self::fit`], equal shares for a filling control,
    /// and equal shares that never cut a label for a fixed width that holds them all (equal
    /// shares that cut them when it can't).
    pub(crate) fn tracks(&self, p: Paint) -> Vec<GridTrack> {
        let needs = self.needs(p);
        match self.width {
            Width::Fit => needs.into_iter().map(GridTrack::fixed).collect(),
            Width::Points(w) if needs.iter().sum::<f32>() <= Self::room(w) + 0.01 => needs.into_iter().map(|n| GridTrack::new(n, 1.0)).collect(),
            Width::Points(_) | Width::Fill => needs.iter().map(|_| GridTrack::new(0.0, 1.0)).collect(),
        }
    }

    fn segment_key(&self, i: usize) -> String {
        format!("{}-{i}", self.key)
    }

    pub fn build(self, p: Paint) -> El {
        let c = &p.k.c;
        let look = SegLook::of(p);
        let height = p.m.row_h_compact.max(26.);
        let inset_y = if look == SegLook::Ruled {
            0.
        } else {
            INSET.min((height - 26.) / 2.)
        };
        let inner_h = height - 2.0 * inset_y;
        let inner_r = (p.m.radii.md - INSET).max(0.0);
        let pad = self.padding_x(p);
        let on: Rc<[bool]> = (0..self.labels.len()).map(|i| self.on(i)).collect();
        let knocked = look == SegLook::Blocks;

        let mut groove = row().key(self.key.clone()).h(height).px(INSET).py(inset_y).grid_columns(&self.tracks(p));
        groove = match self.width {
            Width::Points(w) => groove.w(w),
            Width::Fill => groove.w_full(),
            Width::Fit => groove,
        };
        groove = recess(groove, p);
        if let Some(sel) = self.selected {
            // The moving box tracks the full hit target. Keep a concentric
            // groove around its painted face even at compact densities.
            let selection = if look == SegLook::Tray && inset_y < INSET {
                el().h(inner_h).py(INSET - inset_y).a11y_hidden()
                    .child(pill(p, height - 2. * INSET, inner_r).w_full())
            } else {
                pill(p, inner_h, inner_r)
            };
            let selection = if p.reduced_motion || p.spec.motion == crate::theme::MotionProfile::Instant {
                selection.motion(Spring::NONE)
            } else {
                selection.motion(motion::LEAD).lead(motion::LEAD, motion::TRAIL)
            };
            let selection = selection.key(format!("{}-pill", self.key)).grid_place(sel, 1, 0, 1);
            // A disabled control keeps its value visible, one step back from the light.
            groove = groove.child(p.k.disabled_dim_alpha(selection, self.disabled, DISABLED_DIM));
        }
        let keys: Rc<[String]> = (0..self.labels.len()).map(|i| self.segment_key(i)).collect();
        let nav = Nav { keys: keys.clone(), on: on.clone(), selected: self.selected };
        // A disabled control answers no keys at all; the headless group also leaves Tab.
        if !self.disabled {
            groove = match &self.pick {
                Some(pick) => groove.on_key_handler((pick.keys)(nav)),
                // Without a pick, the keys still walk focus along the segments.
                None => groove.on_key_handler(KeyHandler::any(move |ev, tx| match nav.target(ev, tx) {
                    Some(i) => {
                        nav.land(i, tx);
                        true
                    }
                    None => false,
                })),
            };
        }

        let items = self.labels.iter().enumerate().map(|(i, label)| {
            let checked = self.selected == Some(i);
            let live = on[i];
            let help = self.help_for(i).map(str::to_owned);
            let mut ink = text(label.clone())
                .key("label")
                .font(if checked { selected_font(p) } else { p.row_title() })
                .color(if !checked { c.text_muted } else if knocked { p.spec.select_ink } else { c.text_base })
                .truncate()
                .a11y_hidden();
            if !checked {
                ink = ink.group_color(c.text_base);
            }
            let mut seg = row()
                .key(keys[i].clone())
                .grid_place(i, 1, 0, 1)
                .h(inner_h)
                .min_w(0.0)
                .px(pad)
                .center_y()
                .rounded_for(p, inner_r)
                .keyboard_focus_only();
            seg = crate::interact::focus_ring(seg, p, 0.);
            // An off segment doesn't light under the pointer, as a native disabled item doesn't.
            if live {
                let (enter, exit) = crate::interact::hover_curves(p);
                seg = seg.hover_group().hover_motion(enter, exit);
            }
            if let Some(help) = &help {
                seg = seg.help(help.clone());
            }
            let seg = seg.justify_center();
            let seg = p.k.disabled_dim_alpha(seg.child(ink), !live, DISABLED_DIM);
            let mut item = SegmentedItem::new(keys[i].clone(), label.clone()).visual(seg).disabled(!live);
            if let Some(help) = help {
                // A tooltip that only repeats the label mustn't echo as its description.
                item = item.description(if help.trim() == label.trim() { String::new() } else { help });
            }
            match &self.pick {
                Some(pick) if live => item.on_select_handler((pick.press)(i)),
                _ => item,
            }
        });
        let mut group = RadioSegments::new(self.key.clone()).selected_opt(self.selected).container(groove).items(items);
        group = group.disabled(self.disabled);
        if let Some(label) = self.label {
            group = group.label(label);
        }
        group.build()
    }
}

/// The selected segment's type: the row title's size, a step heavier.
/// How a direction offers a few exclusive choices. The sliding pill in a groove is a studio
/// control; other traditions have their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegLook {
    Tray,
    Ruled,
    Blocks,
}

impl SegLook {
    pub fn of(p: Paint) -> Self {
        use crate::DirectionTheme::*;
        match p.theme {
            Studio | Dither => Self::Tray,
            Editorial | Drafting | Specimen => Self::Ruled,
            Computah => Self::Blocks,
        }
    }
}

fn selected_font(p: Paint) -> TextStyle {
    TextStyle { weight: p.strong().weight, ..p.row_title() }
}

fn recess(groove: El, p: Paint) -> El {
    match SegLook::of(p) {
        SegLook::Blocks => groove.border(p.hair, p.text()),
        SegLook::Ruled => groove,
        SegLook::Tray => {
            let fill = if p.dark() {
                crate::color::mix_srgb(p.spec.bg_window, Color::BLACK, 0.25)
            } else {
                crate::color::mix_srgb(p.spec.bg_panel, p.spec.ink, 0.065)
            };
            p.corner(groove, p.m.radii.md).fill(fill).border(p.hair, p.line)
                .box_shadow(Shadow {
                    y: 1., blur: 2., inset: true,
                    color: p.shadow.alpha(if p.dark() { 0.28 } else { 0.06 }),
                    ..Shadow::default()
                })
        }
    }
}

fn pill(p: Paint, h: f32, radius: f32) -> El {
    let base = el().h(h).a11y_hidden();
    match SegLook::of(p) {
        SegLook::Blocks => base.fill(p.spec.select_fill),
        SegLook::Ruled => base.child(el().key("underline").pin(Some(0.), None, Some(0.), Some(0.))
            .h(2. * p.hair).fill(p.accent())),
        SegLook::Tray => p.corner(base, radius).fill(p.spec.bg_control).border(p.hair, p.edge)
            .shadow(2., 5., p.shadow.alpha(if p.dark() { 0.18 } else { 0.06 }))
            .shadow(1., 1.5, p.shadow.alpha(if p.dark() { 0.34 } else { 0.08 })),
    }
}

#[test]
fn compact_rules_meet_the_rail_without_shrinking_targets() {
    for theme in [crate::DirectionTheme::Drafting, crate::DirectionTheme::Specimen] {
        let mut rt = rune::Runtime::new(theme, |theme, _| {
            let p = Paint::themed(*theme, false, crate::Density::Compact, 1.);
            rune::col().child(Segmented::new("view", &["ISO", "TOP"], Some(0)).build(p))
        }, (300., 100.), rune::Env::new(false, 1.));
        rt.frame(0.);
        assert!(rt.presented("view-0").unwrap().0[3] >= 26.);
        let bottom = |key| {
            let rect = rt.presented(key).unwrap().0;
            rect[1] + rect[3]
        };
        assert_eq!(bottom("view"), bottom("underline"));
    }
}

#[cfg(test)]
#[path = "segmented_tests.rs"]
mod tests;
