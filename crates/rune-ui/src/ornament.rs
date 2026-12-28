//! The small drawn things a direction is recognised by: how it sets a section label, rules a
//! divider, marks an unread row, shapes a selection, and prints the window's ground. Components
//! draw these instead of deciding for themselves, so a direction's [`Idiom`](crate::Idiom) reads
//! the same in a list, a sidebar, a menu and a settings page.

use rune::{Color, El, col, el, row, text};

use crate::color::mix_srgb;
use crate::material::{self, Print, Texture};
use crate::theme::{Divider, Marker, Paint, Selection};


/// `points` as a whole number of device pixels, never less than one.
fn device(p: Paint, points: f32) -> f32 {
    if p.hair > 0.0 { (points / p.hair).round().max(1.0) * p.hair } else { points }
}

fn rule(p: Paint, key: &str, texture: Texture, color: Color, height: f32) -> El {
    let base = el().key(key.to_owned()).h(height).a11y_hidden();
    match material::overlay(Print::new(texture, color, 1.0), p.hair, 0.0) {
        Some(layer) => base.child(layer),
        None => base.fill(color),
    }
}


/// A horizontal divider across its parent, in the direction's rule. A hairline is exactly one
/// device pixel, and dots are whole device pixels, so neither blurs at 1.25x or 1.5x.
pub fn divider(p: Paint, key: &str) -> El {
    divider_in(p, key, p.line)
}

/// [`divider`] in `color`.
pub fn divider_in(p: Paint, key: &str, color: Color) -> El {
    let height = divider_height(p);
    match p.spec.idiom.divider {
        Divider::Dotted => rule(p, key, Texture::DotRule, p.spec.border_strong, height).w_full(),
        _ => el().key(key.to_owned()).w_full().h(height).fill(color).a11y_hidden(),
    }
}

/// A register of labelled fields, ruled above and below and between: each fact under its own
/// small label, as a drawing's title block records them. The last field takes the room that is
/// left.
pub fn register(p: Paint, key: &str, fields: &[(&str, String)]) -> El {
    let hair = p.hair;
    let rule = p.spec.border_strong;
    let last = fields.len().saturating_sub(1);
    let mut cells = row().key(key.to_owned()).w_full().border_sides([hair, 0.0, hair, 0.0], rule);
    for (i, (label, value)) in fields.iter().enumerate() {
        let mut cell = col()
            .key(format!("field-{i}"))
            .py(6.0)
            .pr(14.0)
            .pl(if i == 0 { 0.0 } else { 10.0 })
            .gap(1.0)
            .min_w(0.0)
            .child(text(p.format_label(label)).font(p.label()).color(p.faint()).truncate())
            .child(text(value.clone()).font(p.tabular(p.row_title())).color(p.text()).truncate());
        if i > 0 {
            cell = cell.border_sides([0.0, 0.0, 0.0, hair], rule);
        }
        cells = cells.child(if i == last { cell.grow(1.0).shrink() } else { cell.w(if i == 0 { 46.0 } else { 148.0 }) });
    }
    cells
}

/// A dotted leader that takes whatever room its row has left, sitting on the copy's baseline.
/// It gives way entirely when the copy needs the room: a stub of three dots says nothing.
pub fn leader(p: Paint, color: Color) -> El {
    rule(p, "leader", Texture::DotRule, color, device(p, 1.0)).grow(1.0).shrink().min_w(0.0).mt(7.0)
}

/// How tall [`divider`] draws, for layouts that reserve its room.
pub fn divider_height(p: Paint) -> f32 {
    match p.spec.idiom.divider {
        Divider::Dotted => device(p, 1.0),
        _ => p.hair,
    }
}

/// A section label keyed `key` at heading `level`, in the direction's label face and case.
pub fn section_label(p: Paint, key: &str, title: &str, level: u32) -> El {
    text(p.format_label(title))
        .key(key.to_owned())
        .role("heading")
        .level(level)
        .font(p.label())
        .color(p.label_ink())
        .nowrap()
}

/// Whether a section label wants its row's whole width. No direction rules its labels.
pub fn label_spans(_: Paint) -> bool {
    false
}

/// The mark before a row: filled in `color` when `live` (unread, active), quiet otherwise.
/// Sits in a 16-point slot.
pub fn marker(p: Paint, color: Color, live: bool) -> El {
    let quiet = p.faint().alpha(0.55);
    let slot = row().key("marker").w(16.0).h(16.0).center().a11y_hidden();
    let d = if live { 7.0 } else { 4.0 };
    let round = if p.spec.idiom.marker == Marker::Square { 0.0 } else { d / 2.0 };
    let mark = el().size(d, d).radius(round).fill(if live { color } else { quiet });
    slot.child(mark)
}

/// The inks copy takes on a selected row: `(primary, secondary)`.
pub fn selected_inks(p: Paint) -> (Color, Color) {
    let ink = p.spec.select_ink;
    let muted = p.spec.select_muted;
    let visible = mix_srgb(p.spec.select_fill, muted, muted.a);
    if selection_is_solid(p) && crate::color::wcag(visible, p.spec.select_fill) < 4.5 {
        (ink, ink)
    } else { (ink, muted) }
}

/// How long a selection takes to glide from one row to the next: quick enough to hold a key
/// down, slow enough to see where it went.
pub fn glide_spring(p: Paint) -> rune::Spring {
    if glides(p) { crate::motion::LEAD } else { rune::Spring::NONE }
}

/// Whether a selected row can travel. Its ink stays in the foreground.
pub fn row_glides(p: Paint) -> bool {
    glides(p)
}

/// Whether this direction moves its selection or cuts to it.
pub fn glides(p: Paint) -> bool {
    !p.reduced_motion && p.spec.motion != crate::theme::MotionProfile::Instant
}

/// Dresses `row` (not yet given its content) as the selected one, in the direction's selection
/// idiom. Call it before adding children: the shapes it draws go underneath them.
pub fn selected(row: El, p: Paint, radius: f32) -> El {
    selected_gliding(row, p, radius, None)
}

/// [`selected`], with the selection's shapes shared across every row that names the same
/// `glide` id: when the selection moves, they fly from the old row to the new one instead of
/// vanishing and reappearing. Directions that cut (and reduced motion) land at once.
pub fn selected_gliding(row: El, p: Paint, radius: f32, glide: Option<&str>) -> El {
    let shapes = selection_shapes(p, radius, |key| el().key(key).absolute(0., 0.).w_full().h_full().inert().a11y_hidden());
    // A standalone row does not know its position in a virtual list. Keep
    // its flight in place and paint the destination *before* all its peers.
    // For a shared parent, `SelectionTrack` owns the persistent frames.
    let flying = glide.filter(|_| glides(p));
    let row = if flying.is_some() { row.paint_order(-1) } else { row.motion(rune::Spring::NONE) };
    shapes.into_iter().fold(row, |row, (part, shape)| {
        row.child(match flying {
            Some(id) => shape.matched(format!("{id}-{part}")).matched_in_place()
                .matched_motion(crate::motion::LEAD).animated_changes(),
            None => shape.transition(rune::Transition::none()),
        })
    })
}

/// How much accent a lit cell adds to Dither's selected row.
fn grain_strength(p: Paint) -> f32 {
    if p.dark() { 0.10 } else { 0.12 }
}

fn selection_shapes(p: Paint, radius: f32, under: impl Fn(&'static str) -> El) -> Vec<(&'static str, El)> {
    let s = p.spec;
    let fill = s.select_fill;
    if p.theme == crate::DirectionTheme::Dither && !selection_is_solid(p) {
        // An ordered field under clean text, feathered so no cell is cut at the row's
        // edge, and faint enough that copy still reads where a cell is lit.
        let print = Print::new(Texture::Warp, s.accent, grain_strength(p));
        return vec![("select-grain", p.corner(under("select-grain"), radius).fill(fill)
            .children(material::overlay(print, p.hair, radius).map(|grain| grain.mask_fade_x(8., 8.))))];
    }
    match s.idiom.selection {
        Selection::Invert => vec![("select-block", p.corner(under("select-block"), radius.min(s.radii.sm)).fill(fill))],
        Selection::Bar => vec![
            ("select-wash", under("select-wash").fill(fill)),
            ("select-bar", under("select-bar").child(el().absolute(0., 0.).h_full()
                .w(2.).fill(s.accent))),
        ],
        Selection::Outline => {
            let bw = s.border_width.max(1.0);
            let lined = p.corner(under("select-outline"), radius).fill(fill).border(bw, s.border_strong);
            vec![("select-outline", lined)]
        }
        _ => vec![("select-wash", p.corner(under("select-wash"), radius).fill(fill))],
    }
}

/// A common grid for variable-height rows, including section headers. The
/// selected frame occupies the same cell as its label, below every row.
pub struct SelectionTrack {
    viewport: El,
    rows: El,
    next: usize,
}

impl SelectionTrack {
    pub fn new(rows: El) -> Self {
        Self { viewport: rows, rows: col().key("tracks").w_full().grid_columns(&[rune::GridTrack::new(0., 1.)]), next: 0 }
    }

    /// Keep row identities within one projection. A different tab replaces the collection.
    pub fn projection(mut self, key: &str, p: Paint) -> Self {
        self.rows = self.rows.key(format!("tracks-{key}")).transition(rune::Transition::none());
        if glides(p) { self.rows = self.rows.animated_changes().motion(crate::motion::FOLD).child_exit_motion(rune::Curve::tween(0.05, rune::Easing::EASE_OUT)); }
        self
    }

    pub fn push(mut self, row: El) -> Self {
        self.rows = self.rows.child(row.grid_place(0, 1, self.next, 1));
        self.next += 1;
        self
    }

    pub fn selection(mut self, p: Paint, key: impl Into<String>, margin: f32) -> Self {
        let key = key.into();
        // Spring the painted frames themselves: a full-size child resolves
        // against the target width, not the stretched presentation width.
        let shapes = selection_shapes(p, p.m.radii.md, |_| el().mx(margin).grid_place(0, 1, self.next, 1));
        for (i, (part, shape)) in shapes.into_iter().enumerate() {
            let id = if i == 0 { key.clone() } else { format!("{key}-{part}") };
            self.rows = self.rows.child(crate::motion::underlay(shape.key(id), p));
        }
        self
    }

    pub fn build(self) -> El { self.viewport.child(self.rows) }
}

/// Lights `row` as the highlighted one in a menu, palette or picker: the direction's selection
/// colour where its idiom is solid (Computah's inverted line), a quiet wash everywhere else.
/// The row may already contain its copy.
pub fn highlighted(row: El, p: Paint) -> El {
    let s = p.spec;
    match s.idiom.selection {
        Selection::Invert => row.fill(s.select_fill),
        Selection::Outline => row.fill(s.select_fill).border(s.border_width.max(1.0), s.border_strong),
        _ => row.fill(highlight_wash(p)),
    }
}

/// The fill [`highlighted`] lays down, for hover states that must match it.
pub fn highlight_wash(p: Paint) -> Color {
    if selection_is_solid(p) || p.spec.idiom.selection == Selection::Outline {
        p.spec.select_fill
    } else {
        crate::surface::tint(p, 0.085, 0.06)
    }
}

/// Whether the selection idiom knocks copy out of a solid colour (so icons and counts on the
/// row must take the selection's ink).
pub fn selection_is_solid(p: Paint) -> bool {
    p.spec.idiom.selection == Selection::Invert
}

/// The colours a tag is cut from: its wash and rim as a capsule, its ink, and its signal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagColors {
    pub wash: Color,
    pub rim: (Color, Color),
    pub ink: Color,
    pub signal: Color,
    /// Whether the tag carries a status or accent (a neutral tag has no signal to lay solid).
    pub toned: bool,
}

/// The shape and content of one tag.
pub struct TagSpec {
    pub key: String,
    pub label: String,
    pub font: rune::TextStyle,
    pub height: f32,
    pub px: f32,
    /// The capsule's corner in the pill idiom.
    pub radius: f32,
    /// A leading signal dot.
    pub dot: bool,
    /// A bare count: idioms without a container set the figure alone.
    pub count: bool,
    pub lead: Option<El>,
    pub trail: Option<El>,
}

/// Use paper or ink, falling back to black or white on mid-tone signals.
pub fn ink_on(p: Paint, fill: Color) -> Color {
    let (paper, ink) = (p.spec.bg_card, p.spec.ink);
    let (light, dark) = if p.dark() { (ink, paper) } else { (paper, ink) };
    let (a, b) = (crate::color::wcag(light, fill), crate::color::wcag(dark, fill));
    if a.max(b) < 4.5 {
        return if crate::color::wcag(Color::WHITE, fill) >= 4.5 { Color::WHITE } else { Color::BLACK };
    }
    if a >= b { light } else { dark }
}

/// A badge, status pill or count in the direction's badge idiom.
pub fn tag(p: Paint, colors: TagColors, spec: TagSpec) -> El {
    use crate::theme::BadgeStyle;
    let style = p.spec.idiom.badge;
    let mut spec = spec;
    if p.spec.type_voice.label_uppercase {
        spec.label = spec.label.to_uppercase();
    }
    let dot_of = |color: Color| el().key("dot").size(6.0, 6.0).radius(3.0).fill(color).a11y_hidden();
    let label_of = |copy: String, ink: Color| text(copy).key("label").font(spec.font).color(ink).nowrap();
    let shell = row().key(spec.key.clone()).h(spec.height).center().gap(5.0);

    if style == BadgeStyle::Plain {
        let ink = if colors.toned || !spec.count { colors.ink } else { p.muted() };
        return shell
            .children((spec.dot && colors.toned && !spec.count).then(|| dot_of(colors.signal)))
            .children(spec.lead)
            .child(label_of(spec.label, ink))
            .children(spec.trail);
    }

    let (fill, rim, radius, width) = if style == BadgeStyle::Outline {
        let line = if colors.toned { colors.signal } else { p.spec.border_strong };
        (Color::TRANSPARENT, (line, line), p.m.radii.xs, 1.0)
    } else {
        (colors.wash, colors.rim, spec.radius, crate::surface::RIM)
    };
    p.corner(shell.min_w(spec.height).px(spec.px), radius)
        .fill(fill)
        .border_gradient(width, rim.0, rim.1)
        .children(spec.dot.then(|| dot_of(colors.signal)))
        .children(spec.lead)
        .child(label_of(spec.label, colors.ink))
        .children(spec.trail)
}

/// The window ground's atmosphere: either its live field or its print, as an inert
/// full-window layer. Put it first among the window's children.
pub fn backdrop(p: Paint) -> Vec<El> {
    // An atmosphere already carries its own print: laying the ground print too would draw
    // Drafting's grid twice.
    crate::atmosphere::layer_for(p, p.renderer)
        .or_else(|| material::overlay(p.spec.material.ground, p.hair, 0.0).map(|print| print.key("ground-print")))
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn every_direction_draws_its_ornaments_in_both_appearances() {
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.0);
                let _ = section_label(p, "label", "Today", 2);
                let _ = divider(p, "rule");
                let _ = marker(p, p.spec.accent, true);
                let _ = marker(p, p.spec.accent, false);
                let _ = selected(row().key("row"), p, p.m.radii.md);
                let _ = backdrop(p);
                assert!(divider_height(p) >= 0.0);
            }
        }
    }

    #[test]
    fn solid_selections_read_on_their_own_fill() {
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.0);
                let (ink, muted) = selected_inks(p);
                let fill = p.spec.select_fill;
                let lit = theme == DirectionTheme::Dither;
                let ground = if lit { mix_srgb(fill, p.spec.accent, grain_strength(p)) } else { fill };
                let on = crate::color::wcag(ink, ground);
                assert!(on >= 4.5, "{} dark={dark}: selected ink {on:.2}", theme.id());
                let quiet = crate::color::wcag(muted, ground);
                assert!(quiet >= 4.5, "{} dark={dark}: selected secondary {quiet:.2}", theme.id());
            }
        }
    }

    #[test]
    fn computah_inverts_its_selection_and_dots_its_dividers() {
        for dark in [false, true] {
            let p = Paint::themed(DirectionTheme::Computah, dark, Density::Standard, 1.25);
            assert_eq!(p.spec.idiom.selection, Selection::Invert);
            assert_eq!(p.spec.idiom.divider, Divider::Dotted);
            assert!(selection_is_solid(p));
            assert_eq!(highlight_wash(p), p.spec.select_fill);
        }
    }

    #[test]
    fn rules_are_whole_device_pixels() {
        for theme in DirectionTheme::ALL {
            for scale in [1.0, 1.25, 1.5, 2.0] {
                let p = Paint::themed(theme, false, Density::Standard, scale);
                let px = divider_height(p) * scale;
                assert!((px - px.round()).abs() < 1e-3, "{} at {scale}: {px}", theme.id());
            }
        }
    }
}
