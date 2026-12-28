//! The one drawing of a shortcut's keys: a paper cap, eighteen points tall with a five-point
//! corner, standing on a one-point lip, in a tray that holds the chord together. A held key goes
//! down onto the page; the key's bounds never change, so a chord never shifts the layout around it.
//!
//! Specimen and Drafting rule their keys instead, and Computah frames them flat
//! ([`crate::surface::KeyLook`]).

use rune::{Edge, El, Shortcut, Spring, SpringPair, Transition, col, row, text};

use crate::surface::{self, KBD_H, KBD_RADIUS};
use crate::theme::{KEYS, Paint};

/// How big a key is: `Small` in a row's tray and a recorder, `Large` in an explainer or a
/// keyboard strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KeySize {
    #[default]
    Small,
    Large,
}

impl KeySize {
    pub const fn height(self) -> f32 {
        match self {
            Self::Small => KBD_H,
            Self::Large => 24.0,
        }
    }

    /// A one-glyph key is square.
    pub const fn min_width(self) -> f32 {
        self.height()
    }

    /// How far a held key goes down: the height of its lip.
    pub const fn travel(self) -> f32 {
        1.0
    }

    /// Beside the legend on the face.
    pub const fn face_px(self) -> f32 {
        match self {
            Self::Small => 5.0,
            Self::Large => 8.0,
        }
    }

    pub const fn cap_radius(self) -> f32 {
        match self {
            Self::Small => KBD_RADIUS,
            Self::Large => 6.0,
        }
    }

    /// Concentric with the caps inside it.
    pub const fn tray_radius(self) -> f32 {
        self.cap_radius() + KEYS.tray_pad
    }

    /// A recorder's hover and listening fill, round the tray.
    pub const fn button_radius(self) -> f32 {
        self.tray_radius() + KEYS.focus_pad
    }

    pub const fn tray_h(self) -> f32 {
        self.height() + 2.0 * KEYS.tray_pad
    }

    /// The legend's point size.
    pub const fn legend_px(self) -> f32 {
        match self {
            Self::Small => 10.5,
            Self::Large => 13.0,
        }
    }

    /// How far down a legend draws so its ink, not its line box, sits on the face's centre.
    /// Letters, digits and most symbols already do; the control caret is drawn at cap height
    /// and would otherwise ride two points high.
    pub fn legend_nudge(self, legend: &str) -> f32 {
        let em = match legend {
            "⌃" => 0.16,
            _ => 0.0,
        };
        em * self.legend_px()
    }
}

// The concentric radius table: cap, tray, recorder.
const _: () = assert!(KeySize::Small.cap_radius() == 5.0 && KeySize::Small.height() == 18.0);
const _: () = assert!(KeySize::Small.tray_radius() == 8.0 && KeySize::Small.button_radius() == 10.0);
const _: () = assert!(KeySize::Small.tray_h() == 24.0 && KeySize::Large.tray_h() == 30.0);

/// A face sinks fast and comes back up a little slower, both without bounce.
pub const KEY_DOWN: Spring = Spring::new(0.08, 0.0);
pub const KEY_UP: Spring = Spring::new(0.14, 0.0);
/// The old legend is gone before the key's width closes over it.
const LEGEND_OUT: Spring = Spring::new(0.1, 0.0);

/// `spring` for a key's travel and a tray's width, or none under Reduce Motion: a press lands at
/// once and a tray takes its new width in the same frame.
pub fn key_motion(p: Paint, spring: Spring) -> Spring {
    if p.reduced_motion { Spring::NONE } else { spring }
}

/// One key in a tray whose keys can be down: which key it is, its legend, and whether it is
/// down. A key keeps its place by its id, so when a chord changes only its last key, the others
/// stay where they are and that key's legend rolls over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub id: String,
    pub legend: String,
    pub down: bool,
}

impl Held {
    pub fn new(id: impl Into<String>, legend: impl Into<String>, down: bool) -> Self {
        Self { id: id.into(), legend: legend.into(), down }
    }
}

/// A chord's legends as one line of text: glyphs run together ("⇧⌘K"), names join with "+"
/// ("Ctrl+Shift+K").
pub fn chord_text(legends: &[String]) -> String {
    if legends.iter().all(|legend| legend.chars().count() == 1) { legends.concat() } else { legends.join("+") }
}

/// One key. `down` puts it flat on the page. Set a `min_w` on it for a wide key (a space bar);
/// the legend stays centred on the face.
pub fn keycap(p: Paint, key: impl Into<String>, label: &str, size: KeySize, down: bool) -> El {
    cap(p, key.into(), label, size, down, false)
}

fn cap(p: Paint, key: String, label: &str, size: KeySize, down: bool, rolls: bool) -> El {
    let legend = text(label.to_owned())
        .font(surface::kbd_font(p, size.legend_px()))
        .color(if down { p.text() } else { p.ink2 })
        .offset(0.0, size.legend_nudge(label))
        .nowrap()
        .a11y_hidden();
    let legend = if rolls {
        legend.key(format!("legend-{label}")).transition(roll_for(p).springs(SpringPair::new(KEY_UP, LEGEND_OUT)))
    } else {
        legend.key("legend")
    };
    let mut face = row().key("cap").min_w(size.min_width()).h(size.height()).px(size.face_px()).center();
    if rolls {
        face = face.clip_rounded(p.round(size.cap_radius()));
    }
    let face = surface::kbd(face, p, size.cap_radius(), down)
        .offset(0.0, if down { size.travel() } else { 0.0 })
        .motion(key_motion(p, if down { KEY_DOWN } else { KEY_UP }))
        .child(legend);
    col().key(key).label(label.to_owned()).h(size.height()).child(face)
}

/// The tray's paint on any row: a tint a step off the page inside one hairline. A recorder's
/// field is one long well.
pub fn well(p: Paint, el: El, radius: f32) -> El {
    p.corner(el, radius).clip_rounded(p.round(radius)).fill(surface::tint(p, 0.04, 0.03)).border(p.hair, p.line)
}

/// The tray a chord's keys rest in. The well clips its keys, so while it springs to a new
/// chord's width they never poke out.
pub fn tray(p: Paint, key: impl Into<String>, size: KeySize, keys: impl IntoIterator<Item = El>) -> El {
    well(p, row().key(key.into()).padding(KEYS.tray_pad).gap(KEYS.gap).center_y(), size.tray_radius()).children(keys)
}

/// A chord's keys at rest in one tray. Keys a new chord adds rise into the well and keys it drops
/// leave through its top.
pub fn keycaps(p: Paint, key: impl Into<String>, size: KeySize, legends: &[String]) -> El {
    tray(
        p,
        key,
        size,
        legends
            .iter()
            .enumerate()
            .map(|(index, legend)| keycap(p, format!("keycap{index}"), legend, size, false).transition(roll_for(p))),
    )
    .label(chord_text(legends))
}

/// A shortcut's keys at rest, as the current keyboard layout labels them.
pub fn chord(p: Paint, key: impl Into<String>, size: KeySize, shortcut: &Shortcut) -> El {
    keycaps(p, key, size, &shortcut.keycaps())
}

/// Keys that stay put from one chord to the next, for a tray or a field: a key the next chord
/// adds springs in between its neighbours as they part, one it drops leaves as they close up.
/// Under Reduce Motion keys only fade in and out.
pub fn held_caps(p: Paint, size: KeySize, keys: &[Held]) -> impl Iterator<Item = El> {
    let arrive = if p.reduced_motion { Transition::opacity() } else { Transition::scale(0.96) };
    keys.iter().map(move |held| {
        cap(p, format!("keycap-{}", held.id), &held.legend, size, held.down, true)
            .transition(arrive.springs(SpringPair::new(KEY_UP, KEY_DOWN)))
    })
}

/// A tray of [`held_caps`] whose width follows its keys.
pub fn tray_held(p: Paint, key: impl Into<String>, size: KeySize, keys: &[Held]) -> El {
    tray(p, key, size, held_caps(p, size, keys)).motion(key_motion(p, KEY_UP))
}

/// Quiet copy in a tray's slot, as tall as a tray so swapping it for keys never moves the row.
pub fn tray_placeholder(p: Paint, key: impl Into<String>, size: KeySize, copy: &str) -> El {
    row()
        .key(key.into())
        .h(size.tray_h())
        .px(8.0)
        .center()
        .child(text(copy.to_owned()).key("placeholder").font(p.row_title()).color(p.faint()))
}

/// An empty tray's outline: a dashed hairline exactly where the tray would sit, around quiet
/// copy ("Record shortcut"), so the slot reads as a place keys go.
pub fn tray_empty(p: Paint, key: impl Into<String>, size: KeySize, copy: &str) -> El {
    let empty = row()
        .key(key.into())
        .h(size.tray_h())
        .px(10.0)
        .center();
    p.corner(empty, size.tray_radius())
        .border(p.hair, p.edge)
        .border_dash(3.0, 2.5)
        .child(text(copy.to_owned()).key("placeholder").font(p.description()).color(p.muted()))
}

/// In from the bottom, out through the top, inside the tray's clip.
pub fn roll() -> Transition {
    Transition::push(Edge::Bottom)
}

/// [`roll`], or a plain fade under Reduce Motion.
pub fn roll_for(p: Paint) -> Transition {
    if p.reduced_motion { Transition::opacity() } else { roll() }
}
