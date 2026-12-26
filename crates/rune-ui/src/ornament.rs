//! The small drawn things a direction is recognised by: how it sets a section label, rules a
//! divider, marks an unread row, shapes a selection, and prints the window's ground. Components
//! draw these instead of deciding for themselves, so a direction's [`Idiom`](crate::Idiom) reads
//! the same in a list, a sidebar, a menu and a settings page.

use rune::{Color, El, canvas, col, el, row, text};

use crate::color::mix_srgb;
use crate::material::{self, Print, Texture};
use crate::theme::{Divider, LabelStyle, Marker, Paint, Selection};

/// The lean of a slab, in radians: one family of angles for every leaning thing.
pub const LEAN: f32 = -1.2_f32.to_radians();
/// How far off level a stamp or a highlighter stroke sits, in radians.
pub const TILT: f32 = -0.012;

fn rule(p: Paint, key: &str, texture: Texture, color: Color, height: f32) -> El {
    let base = el().key(key.to_owned()).h(height).a11y_hidden();
    match material::overlay(Print::new(texture, color, 1.0), p.hair, 0.0) {
        Some(layer) => base.child(layer),
        None => base.fill(color),
    }
}

/// One tooth per repeat. Mirror the cut at the trailing edge of the roll.
pub(crate) fn tear_edges(p: Paint) -> [El; 2] {
    thread_local! {
        static CUT: [rune::Pixels; 2] = [false, true].map(|bottom| {
            let mut rgba = Vec::with_capacity(12 * 6 * 4);
            for y in 0..6 {
                let depth = if bottom { 5 - y } else { y };
                for x in 0_i32..12 {
                    let edge = x.min(11 - x);
                    rgba.extend([255, 255, 255, if edge >= depth { 255 } else { 0 }]);
                }
            }
            rune::Pixels::from_rgba(12, 6, rgba)
        });
    }
    [false, true].map(|bottom| {
        el().key(if bottom { "cut-bottom" } else { "cut-top" })
            .pin(Some(0.), (!bottom).then_some(0.), Some(0.), bottom.then_some(0.))
            .h(3.).inert().a11y_hidden()
            .pixels_tile(&CUT.with(|cut| cut[usize::from(bottom)].clone()), [6., 3.])
            .pixels_tint(p.spec.border)
    })
}

/// A horizontal divider across its parent, in the direction's rule.
pub fn divider(p: Paint, key: &str) -> El {
    divider_in(p, key, p.spec.border)
}

/// [`divider`] in `color`.
pub fn divider_in(p: Paint, key: &str, color: Color) -> El {
    let hair = p.hair.max(0.5);
    let strong = p.spec.border_strong;
    if p.spec.sketch {
        return crate::sketch::rule(p, key, strong, divider_height(p));
    }
    match p.spec.idiom.divider {
        Divider::Hair => el().key(key.to_owned()).w_full().h(hair).fill(color).a11y_hidden(),
        Divider::Dotted => rule(p, key, Texture::DotRule, strong, 1.5).w_full(),
        Divider::Dashed => rule(p, key, Texture::DashRule, strong, 1.0).w_full(),
        Divider::Double => col()
            .key(key.to_owned())
            .w_full()
            .gap(2.0)
            .a11y_hidden()
            .child(el().key("upper").w_full().h(1.0).fill(strong))
            .child(el().key("lower").w_full().h(hair).fill(strong)),
        Divider::Thick => {
            let line = if p.theme == crate::DirectionTheme::KineticMenu && p.dark() { p.spec.border } else { strong };
            el().key(key.to_owned()).w_full().h(2.0).fill(line).a11y_hidden()
        }
        Divider::None => el().key(key.to_owned()).w_full().h(0.0).a11y_hidden(),
    }
}

/// A register of labelled fields, ruled above and below and between: each fact under its own
/// small label, as a catalogue card or a specimen label records them. The last field takes the
/// room that is left.
pub fn register(p: Paint, key: &str, fields: &[(&str, String)]) -> El {
    let archive = p.theme == crate::DirectionTheme::MuseumArchive;
    let hair = if archive { 0.5 } else { p.hair.max(0.5) };
    let rule = p.spec.border_strong;
    let last = fields.len().saturating_sub(1);
    let mut cells = row().key(key.to_owned()).w_full().border_sides([hair, 0.0, hair, 0.0], rule);
    for (i, (label, value)) in fields.iter().enumerate() {
        let accession = archive && i == 0;
        let mut cell = col()
            .key(format!("field-{i}"))
            .py(if archive { 2.0 } else { 6.0 })
            .pr(if archive { 6. } else { 14. })
            .pl(if i == 0 && !archive { 0.0 } else { 10.0 })
            .gap(if archive { 0.5 } else { 1.0 })
            .min_w(0.0)
            .child(text(p.format_label(label)).font(p.label()).color(p.faint()).truncate())
            .child(text(value.clone()).font(p.tabular(if accession { p.mono() } else { p.row_title() }))
                .color(if accession { p.accent() } else { p.text() }).truncate());
        if accession {
            cell = cell.fill(p.spec.bg_sidebar);
        }
        if i > 0 {
            cell = cell.border_sides([0.0, 0.0, 0.0, hair], rule);
        }
        // Keep the accession aligned across cards, but leave the widest
        // measure for the last field (often a complete attachment name).
        cells = cells.child(if accession {
            cell.w(if label.len() <= 3 { 46. } else { 84. })
        } else if archive {
            let weight = if i == last { 2. } else if i == 1 { 1.45 } else { 1. };
            cell.w(0.).grow(weight).shrink()
        } else if i == last {
            cell.grow(1.).shrink()
        } else {
            cell.w(if i == 0 { 46. } else { 148. })
        });
    }
    cells
}

/// A dotted leader that takes whatever room its row has left, sitting on the copy's baseline.
pub fn leader(p: Paint, color: Color) -> El {
    // It gives way entirely when the copy needs the room: a stub of three dots says nothing.
    let line = if p.theme == crate::DirectionTheme::ArtDeco {
        el().key("leader").h(1.5).a11y_hidden()
            .child(rule(p, "dots", Texture::DotRule, color, 1.5).pin(Some(7.), Some(0.), Some(7.), None))
    } else {
        rule(p, "leader", Texture::DotRule, color, 1.5)
    };
    line.grow(1.0).shrink().min_w(0.0).mt(7.0)
}

/// A route bullet: a disc in one of the direction's line colours carrying `title`'s initial.
/// The colour is the destination's own: it comes from the name, so it never changes with order.
pub fn route_bullet(p: Paint, title: &str, size: f32) -> El {
    const LINES: [u32; 6] = [0xc72b20, 0x00773f, 0x0039a6, 0xff821c, 0x983689, 0x93cf55];
    // Spread so that a short list of places rarely shares a line.
    let pick = (title.bytes().next().map_or(0, usize::from) * 2 + title.len()) % LINES.len();
    let fill = crate::color::srgb(LINES[pick]);
    let initial = title.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    let font = rune::TextStyle::new((size * 0.62).round(), 700.0).family(p.spec.type_voice.body_family).lh(size);
    row()
        .key("route-bullet")
        .size(size, size)
        .radius(size / 2.0)
        .center()
        .fill(fill)
        .a11y_hidden()
        // Black lettering where the line's colour is too light to carry white, as the signs do.
        .child(text(initial).font(font).color(if crate::color::wcag(Color::WHITE, fill) >= 4.5 { Color::WHITE } else { Color::BLACK }))
}

/// How tall [`divider`] draws, for layouts that reserve its room.
pub fn divider_height(p: Paint) -> f32 {
    if p.spec.sketch {
        return 2.0;
    }
    match p.spec.idiom.divider {
        Divider::Hair => p.hair.max(0.5),
        Divider::Dotted => 1.5,
        Divider::Dashed => 1.0,
        Divider::Double => 3.0 + p.hair.max(0.5),
        Divider::Thick => 2.0,
        Divider::None => 0.0,
    }
}

/// Section captions are not document titles: reserve the Markdown heading for the page.
pub fn label_copy(p: Paint, title: &str) -> String {
    let cased = p.format_label(title);
    match p.spec.idiom.label {
        LabelStyle::Bracket => format!("[ {cased} ]"),
        LabelStyle::Markdown | LabelStyle::BoxRule => title.to_lowercase(),
        LabelStyle::Rubric => format!("\u{b6} {cased}"),
        _ => cased,
    }
}

/// A section label keyed `key` at heading `level`, in the direction's own form. Forms that rule
/// a line take the width they are given; give them `.grow(1.0)` in a row.
pub fn section_label(p: Paint, key: &str, title: &str, level: u32) -> El {
    let ink = p.label_ink();
    let font = p.label();
    let heading = |color: Color| {
        text(label_copy(p, title)).key("label-text").role("heading").level(level).font(font).color(color).nowrap()
    };
    let hair = p.hair.max(0.5);
    match p.spec.idiom.label {
        LabelStyle::Plain | LabelStyle::Bracket | LabelStyle::Markdown | LabelStyle::Rubric => heading(ink).key(key.to_owned()),
        LabelStyle::Rule if p.theme == crate::DirectionTheme::MuseumArchive => row()
            .key(key.to_owned())
            .center_y()
            .min_w(0.)
            .child(row().key("accession").px(5.).center_y()
                .border(0.5, p.spec.border_strong).child(heading(ink)))
            .child(el().key("registration").grow(1.).min_w(6.).h(6.)
                .border_sides([0.5, 0.5, 0., 0.], p.spec.border_strong).inert().a11y_hidden()),
        LabelStyle::Rule => row()
            .key(key.to_owned())
            .gap(10.0)
            .center_y()
            .min_w(0.0)
            .child(heading(ink))
            .child(el().key("rule").grow(1.0).min_w(8.0).h(hair).fill(p.spec.border_strong).a11y_hidden()),
        // Drawn with rules, not typed: a string of box characters would break at any width.
        LabelStyle::BoxRule => row()
            .key(key.to_owned())
            .gap(8.0)
            .center_y()
            .min_w(0.0)
            .child(el().key("lead-rule").w(14.0).h(1.0).fill(p.spec.border_strong).a11y_hidden())
            .child(heading(ink))
            .child(el().key("rule").grow(1.0).min_w(8.0).h(1.0).fill(p.spec.border_strong).a11y_hidden()),
        LabelStyle::Band => row()
            .key(key.to_owned())
            .h(20.0)
            .px(8.0)
            .center_y()
            .min_w(0.0)
            .fill(p.spec.header_fill)
            .child(heading(p.spec.header_ink)),
        LabelStyle::Tag => row().key(key.to_owned()).center_y().min_w(0.0).child(
            row()
                .key("cell")
                .h(18.0)
                .px(6.0)
                .center_y()
                .border(1.0, p.spec.border_strong)
                .child(heading(ink)),
        ),
        LabelStyle::Leaders => row()
            .key(key.to_owned())
            .gap(8.0)
            .center_y()
            .min_w(0.0)
            .child(rule(p, "lead", Texture::DotRule, p.spec.border_strong, 1.5).grow(1.0).min_w(8.0))
            .child(heading(ink))
            .child(rule(p, "trail", Texture::DotRule, p.spec.border_strong, 1.5).grow(1.0).min_w(8.0)),
        LabelStyle::Overline => col()
            .key(key.to_owned())
            .gap(5.0)
            .min_w(0.0)
            .child(el().key("rule").w(28.0).h(2.0).fill(p.spec.border_strong).a11y_hidden())
            .child(heading(ink)),
        LabelStyle::Bullet => row()
            .key(key.to_owned())
            .gap(7.0)
            .center_y()
            .min_w(0.0)
            // Where the accent is kept for what is live, a heading's bullet is plain ink.
            .child(el().key("bullet").size(7.0, 7.0).fill(if p.spec.idiom.quiet_marks { p.spec.ink } else { p.spec.accent }).a11y_hidden())
            .child(heading(ink)),
    }
}

/// Whether the direction's section label rules a line and so wants its row's whole width.
pub fn label_spans(p: Paint) -> bool {
    matches!(p.spec.idiom.label, LabelStyle::Rule | LabelStyle::Leaders | LabelStyle::Band)
}

/// The mark before a row: filled in `color` when `live` (unread, active), quiet otherwise.
/// Sits in a 16-point slot.
pub fn marker(p: Paint, color: Color, live: bool) -> El {
    let quiet = p.faint().alpha(0.55);
    let slot = row().key("marker").w(16.0).h(16.0).center().a11y_hidden();
    let mark = match p.spec.idiom.marker {
        Marker::Dot => {
            let d = if live { 7.0 } else { 4.0 };
            el().size(d, d).radius(d / 2.0).fill(if live { color } else { quiet })
        }
        Marker::Square => {
            let d = if live { 7.0 } else { 4.0 };
            el().size(d, d).fill(if live { color } else { quiet })
        }
        Marker::Bar => el().size(3.0, if live { 14.0 } else { 6.0 }).fill(if live { color } else { quiet }),
        Marker::Diamond => {
            let d = if live { 6.5 } else { 4.0 };
            el().size(d, d).fill(if live { color } else { quiet }).rotate(std::f32::consts::FRAC_PI_4)
        }
        Marker::Ring => {
            if live {
                el().size(8.0, 8.0).radius(4.0).fill(color)
            } else {
                el().size(8.0, 8.0).radius(4.0).border(1.25, quiet)
            }
        }
        Marker::Glyph(glyph) => {
            if live {
                text(glyph).font(p.strong()).color(color)
            } else {
                el().size(3.0, 3.0).fill(quiet)
            }
        }
    };
    slot.child(mark)
}

/// The same triangle in outline: where the pointer would land.
pub(crate) fn pointer_hollow(color: Color) -> El {
    let shape = rune::Shape::new().stroke(vec![[0.6, 0.8], [5.2, 4.5], [0.6, 8.2], [0.6, 0.8]], 1.0, color).view_box(6.0, 9.0);
    canvas(shape).size(6.0, 9.0).a11y_hidden()
}

/// A small solid triangle pointing at what is chosen.
pub(crate) fn pointer(color: Color) -> El {
    let shape = rune::Shape::new().fill(vec![[0.0, 0.0], [6.0, 4.5], [0.0, 9.0]], color).view_box(6.0, 9.0);
    canvas(shape).size(6.0, 9.0).a11y_hidden()
}

/// The inks copy takes on a selected row: `(primary, secondary)`.
pub fn selected_inks(p: Paint) -> (Color, Color) {
    if p.spec.idiom.selection == Selection::Gloss { return (Color::WHITE, Color::WHITE); }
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
    let row = if p.spec.idiom.selection == Selection::Brackets { row.pl(p.m.sidebar_px.max(13.) + 3.) } else { row };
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

fn selection_shapes(p: Paint, radius: f32, under: impl Fn(&'static str) -> El) -> Vec<(&'static str, El)> {
    let s = p.spec;
    let fill = s.select_fill;
    match s.idiom.selection {
        Selection::Marker if p.theme == crate::DirectionTheme::LiveDither => vec![("select-grain", under("select-grain")
            .fill(mix_srgb(s.bg_panel, s.accent, if p.dark() { 0.30 } else { 0.12 }))
            .mask_fade_y(6., 6.).mask_fade_x(8., 8.).child(crate::surface::bayer(p, 0.14)))],
        Selection::Marker if p.theme == crate::DirectionTheme::Painterly => vec![("select-pigment", under("select-pigment").mask_fade_x(12., 12.).mask_fade_y(6., 6.)
            .fill(s.accent.alpha(if p.dark() { 0.13 } else { 0.08 }))
            .child(crate::reactive_field::ink_in(p, p.renderer, 0.77).layer_opacity(0.26))
            .child(el().pin(Some(2.), None, Some(2.), Some(5.)).h(p.hair).fill(s.accent.alpha(0.24))))],
        Selection::Wash => vec![("select-wash", p.corner(under("select-wash"), radius).fill(fill))],
        Selection::Invert => vec![("select-block", p.corner(under("select-block"), radius.min(s.radii.sm)).fill(fill))],
        Selection::Bar => vec![
            ("select-wash", under("select-wash").fill(fill)),
            ("select-bar", under("select-bar").child(el().absolute(0., 0.).h_full()
                .w(if p.theme == crate::DirectionTheme::WarmPaper { 2. } else { 3. }).fill(s.accent))),
        ],
        Selection::Outline => {
            let bw = s.border_width.max(1.0);
            let lined = p.corner(under("select-outline"), radius).fill(fill).border(bw, s.border_strong);
            vec![("select-outline", lined)]
        }
        Selection::Slab => vec![
            ("select-backing", under("select-backing").fill(s.shadow_color).slant(LEAN).offset(2.0, 2.0)),
            ("select-slab", under("select-slab").fill(fill).slant(LEAN)
                .border_sides([0., 0., 0., 4.], s.shadow_color)),
        ],
        Selection::Rules if p.theme == crate::DirectionTheme::EditorialGrandeur => vec![("select-rules",
            under("select-rules").fill(fill).border_sides([p.hair, 0., p.hair, 2.], s.accent))],
        Selection::Rules if p.theme == crate::DirectionTheme::ArtDeco => vec![("select-rules",
            under("select-rules").fill(fill).border_sides([1., 0., 1., 2.], s.border_strong))],
        Selection::Rules => {
            let hair = p.hair.max(0.5);
            vec![("select-rules", under("select-rules").border_sides([hair, 0.0, hair, 0.0], s.border_strong))]
        }
        Selection::Cursor => vec![(
            "select-cursor",
            under("select-cursor").w(10.).center().child(pointer(s.ink)),
        )],
        Selection::Marker if s.sketch => vec![(
            "select-stroke",
            under("select-stroke").py(4.).px(2.).child(el().w_full().h_full().fill(fill)
                .children(crate::sketch::underline(p, "pencil", s.accent))),
        )],
        Selection::Marker if p.theme == crate::DirectionTheme::RisographZine => vec![("select-drums",
            under("select-drums").py(3.).px(2.).child(el().w_full().h_full().fill(fill)
                .border_sides([0., 1.2, 1.2, 0.], crate::color::srgb(if p.dark() { 0xff85bd } else { 0x2d1678 }))))],
        Selection::Marker => vec![(
            "select-stroke",
            under("select-stroke").py(4.).px(2.).child(el().w_full().h_full().radius(3.0).fill(fill).rotate(TILT)),
        )],
        Selection::Brackets => {
            // Four corners in the accent over the faintest tint: the row is held, not boxed.
            let (arm, w) = (7.0, s.border_width.max(1.0));
            let corner = |key: &'static str, l: Option<f32>, t: Option<f32>, r: Option<f32>, b: Option<f32>, sides: [f32; 4]| {
                (key, under(key).child(el().pin(l, t, r, b).size(arm, arm).border_sides(sides, s.accent)))
            };
            vec![
                ("select-wash", under("select-wash").fill(fill)),
                corner("select-tl", Some(0.0), Some(0.0), None, None, [w, 0.0, 0.0, w]),
                corner("select-tr", None, Some(0.0), Some(0.0), None, [w, w, 0.0, 0.0]),
                corner("select-br", None, None, Some(0.0), Some(0.0), [0.0, w, w, 0.0]),
                corner("select-bl", Some(0.0), None, None, Some(0.0), [0.0, 0.0, w, w]),
            ]
        }
        Selection::Gloss => vec![("select-gel", crate::surface::aqua_gel(under("select-gel"), p, radius))],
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
/// colour where its idiom is solid (a 1995 menu's navy bar, a terminal's inverse block), a
/// quiet wash everywhere else. The row may already contain its copy.
pub fn highlighted(row: El, p: Paint) -> El {
    let s = p.spec;
    match s.idiom.selection {
        Selection::Invert | Selection::Slab => row.fill(s.select_fill),
        Selection::Gloss => crate::surface::aqua_gel(row, p, p.m.radii.sm),
        Selection::Outline => row.fill(s.select_fill).border(s.border_width.max(1.0), s.border_strong),
        _ => row.fill(highlight_wash(p)),
    }
}

/// The fill [`highlighted`] lays down, for hover states that must match it.
pub fn highlight_wash(p: Paint) -> Color {
    if p.spec.idiom.selection == Selection::Gloss {
        crate::surface::sapphire(p)
    } else if selection_is_solid(p) || p.spec.idiom.selection == Selection::Outline {
        p.spec.select_fill
    } else {
        crate::surface::tint(p, 0.085, 0.06)
    }
}

/// Whether the selection idiom knocks copy out of a solid colour (so icons and counts on the
/// row must take the selection's ink).
pub fn selection_is_solid(p: Paint) -> bool {
    matches!(p.spec.idiom.selection, Selection::Invert | Selection::Slab | Selection::Gloss)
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
    /// A leading signal dot (the dot idiom always draws one for a toned tag).
    pub dot: bool,
    /// A bare count: idioms without a container set the figure alone.
    pub count: bool,
    pub lead: Option<El>,
    pub trail: Option<El>,
}

/// Use paper or ink, falling back to black or white on mid-tone signals.
pub fn ink_on(p: Paint, fill: Color) -> Color {
    use crate::DirectionTheme::{Neobrutalism, Pico8, TransitSignage};
    let (paper, ink) = (p.spec.bg_card, p.spec.ink);
    let (light, dark) = if p.dark() { (ink, paper) } else { (paper, ink) };
    let (a, b) = (crate::color::wcag(light, fill), crate::color::wcag(dark, fill));
    if matches!(p.theme, TransitSignage | Neobrutalism | Pico8) && a.max(b) < 4.5 {
        return if crate::color::wcag(Color::WHITE, fill) >= 4.5 { Color::WHITE } else { Color::BLACK };
    }
    if a >= b { light } else { dark }
}

/// A badge, status pill or count in the direction's badge idiom. Returns the element and the
/// ink its content was set in (for an icon or a remove button drawn beside the label).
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
    let bare = matches!(style, BadgeStyle::Bracket | BadgeStyle::Dot | BadgeStyle::Plain);

    if bare {
        let ink = if colors.toned || !spec.count { colors.ink } else { p.muted() };
        let copy = match style {
            BadgeStyle::Bracket => format!("[{}]", spec.label),
            _ => spec.label.clone(),
        };
        let wants_dot = (spec.dot || style == BadgeStyle::Dot) && colors.toned && !spec.count;
        let ink = if style == BadgeStyle::Dot && !spec.count { p.muted() } else { ink };
        return shell
            .children(wants_dot.then(|| dot_of(colors.signal)))
            .children(spec.lead)
            .child(label_of(copy, ink))
            .children(spec.trail);
    }

    let (fill, ink, rim, radius, rotate) = match style {
        BadgeStyle::Outline => {
            let line = if colors.toned { colors.signal } else { p.spec.border_strong };
            (Color::TRANSPARENT, colors.ink, (line, line), p.m.radii.xs, 0.0)
        }
        BadgeStyle::Solid => {
            let fill = if colors.toned { colors.signal } else { mix_srgb(p.spec.bg_card, p.spec.ink, 0.16) };
            let line = if p.spec.border_width >= 1.5 { p.spec.border_strong } else { fill };
            let round = if p.m.radii.md == 0.0 { 0.0 } else { spec.radius.min(p.m.radii.sm.max(3.0)) };
            (fill, ink_on(p, fill), (line, line), round, 0.0)
        }
        BadgeStyle::Stamp => {
            let line = if colors.toned { colors.ink } else { p.muted() };
            (Color::TRANSPARENT, line, (line, line), 2.0, if spec.count { 0.0 } else { -2.0 * TILT })
        }
        _ => (colors.wash, colors.ink, colors.rim, spec.radius, 0.0),
    };
    let bw = match style {
        BadgeStyle::Stamp => 1.25,
        BadgeStyle::Outline => 1.0,
        BadgeStyle::Solid => p.spec.border_width.max(0.5),
        _ => crate::surface::RIM,
    };
    let cased = if style == BadgeStyle::Stamp { spec.label.to_uppercase() } else { spec.label.clone() };
    let mut chip = p
        .corner(shell.min_w(spec.height).px(spec.px), radius)
        .fill(fill)
        .border_gradient(bw, rim.0, rim.1)
        .children((spec.dot && style == BadgeStyle::Pill).then(|| dot_of(colors.signal)))
        .children(spec.lead)
        .child(label_of(cased, ink))
        .children(spec.trail);
    if rotate != 0.0 {
        chip = chip.rotate(rotate);
    }
    chip
}

/// The ink a tag's own content (an icon beside its label) should take in this idiom.
pub fn tag_ink(p: Paint, colors: TagColors) -> Color {
    use crate::theme::BadgeStyle;
    match p.spec.idiom.badge {
        BadgeStyle::Solid => {
            let fill = if colors.toned { colors.signal } else { mix_srgb(p.spec.bg_card, p.spec.ink, 0.16) };
            ink_on(p, fill)
        }
        _ => colors.ink,
    }
}

/// The window ground's atmosphere: its backdrop gradient, its light, and its print, each an
/// inert full-window layer. Put them first among the window's children.
pub fn backdrop(p: Paint) -> Vec<El> {
    let m = p.spec.material;
    let layer = |key: &str| el().key(key.to_owned()).absolute(0.0, 0.0).w_full().h_full().inert().a11y_hidden();
    let mut layers = Vec::new();
    if let Some((top, bottom)) = m.backdrop {
        layers.push(layer("backdrop").gradient(top, bottom));
    }
    if let Some(glow) = m.glow {
        let strength = if p.dark() { 0.22 } else { 0.85 };
        layers.push(layer("glow").radial_gradient(
            [0.86, 0.0],
            [560., 360.],
            [(0.0, glow.alpha(strength)), (0.45, glow.alpha(strength * 0.35)), (1.0, glow.alpha(0.0))],
        ));
    }
    layers.extend(crate::atmosphere::layer_for(p, p.renderer));
    if let Some(print) = material::overlay(m.ground, p.hair, 0.0) {
        layers.push(print.key("ground-print"));
    }
    layers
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
                let ground = if p.spec.idiom.selection == Selection::Gloss { crate::surface::sapphire(p) } else { p.spec.select_fill };
                let on = crate::color::wcag(ink, ground);
                assert!(on >= 4.5, "{} dark={dark}: selected ink {on:.2}", theme.id());
                let quiet = crate::color::wcag(muted, ground);
                assert!(quiet >= 4.5, "{} dark={dark}: selected secondary {quiet:.2}", theme.id());
            }
        }
    }

    #[test]
    fn labels_follow_the_idiom() {
        let raw = Paint::themed(DirectionTheme::RawText, false, Density::Standard, 2.0);
        assert_eq!(label_copy(raw, "Today"), "today");
        assert_eq!(raw.format_title("Article"), "# Article");
        let paper = Paint::themed(DirectionTheme::WarmPaper, false, Density::Standard, 2.0);
        assert_eq!(label_copy(paper, "Today"), "Today");
    }
}
