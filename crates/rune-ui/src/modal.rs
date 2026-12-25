//! The one modal shell. A modal is a small page in three layers: a header (an optional tinted
//! emblem, the title and a line of description) on the text rail, a body whose cards sit at the
//! page's card edge and scroll when the window is short, and a footer band, grounded on a
//! hairline and a faint tray, whose buttons end on the control rail. The footer's default button
//! closes it, as do Escape and (for non-alert modals) a press outside; a reference sheet can also
//! carry a close button beside its title ([`ModalPanel::close_button`]). It is an
//! [`SurfaceLevel::Overlay`] surface on its own rounder corner ([`MODAL_RADIUS`]), lit like the
//! command palette and toasts, and it rises a few points into place from its centre over a fading
//! scrim ([`motion::modal_panel`], [`motion::modal_scrim`]).
//! A form's fields say what's wrong under themselves ([`field_error`]), folding the message open
//! in place while the whole sheet reflows around it on one spring ([`motion::FOLD`]).

use rune::{
    Color, El, Icon, ScrollFade, ScrollSpec, Shadow, Spring, SpringPair, TextStyle, Transition, Tx, TxHandler, col, el, icon,
    row, text,
};
use rune_headless::Dialog;
use rune_kit::Kit;

use crate::theme::Corners as _;
use crate::motion;
use crate::settings::{ShellStyle, SidebarState};
use crate::surface::{self, SurfaceLevel};
use crate::theme::{MODAL, ModalWidth, Paint, Tone};

/// A modal's outer corner, drawn continuous: rounder than the window's panel behind it (and
/// matching the command palette's), so the sheet reads as an object of its own over the page.
pub const MODAL_RADIUS: f32 = 14.0;
/// The scrim's black, as `(dark, light)`: deep enough in dark that the sheet floats on real
/// depth, light enough on paper that the page behind stays legible rather than muddy.
pub const SCRIM: (f32, f32) = (0.58, 0.24);

/// How far a modal's scrolling body reaches past its cards on every side. A scroll area clips to
/// its own box, and a raised card's 0.5-point ring and soft drops sit just outside the card: with
/// the clip on the card's edge the straight runs of the ring were cut while its rounded corners,
/// which curve inside the box, survived as stray arcs. The body bleeds out by this much and pads
/// back in, so cards keep their rail and their whole edge.
const BODY_BLEED: f32 = 8.0;
/// How deep tall content dissolves at the body's edges, each only while rows are hidden past it.
const BODY_FADE: f32 = 16.0;
/// The room above the title, and under the body when no footer follows it.
const HEADER_TOP: f32 = 22.0;
const BODY_BOTTOM: f32 = 22.0;
/// The room between the body and the footer band's hairline.
const BODY_TO_FOOTER: f32 = 20.0;
/// The footer band's vertical padding and the gap between its buttons.
const FOOTER_PY: f32 = 14.0;
const FOOTER_GAP: f32 = 8.0;
/// The footer band's tray, as `(dark, light)` black: a breath darker than the sheet, so the
/// actions sit on a ledge of their own.
const TRAY: (f32, f32) = (0.16, 0.028);
/// The title: a step above field labels and body copy, set a touch heavier on paper where thin
/// strokes wash out.
const TITLE_SIZE: f32 = 15.0;
const TITLE_LINE: f32 = 21.0;
const TITLE_WEIGHT: (f32, f32) = (560.0, 600.0);
const TITLE_TRACKING: f32 = -0.16;
/// Between the title and its description.
const TITLE_GAP: f32 = 4.0;
/// The header's emblem: a top-lit squircle medallion, its corner, its glyph and the gap to the
/// words beside it.
const EMBLEM: f32 = 34.0;
const EMBLEM_RADIUS: f32 = 9.0;
const EMBLEM_GLYPH: f32 = 16.0;
const EMBLEM_GAP: f32 = 14.0;
/// The close button's hit area, its glyph, and the width of the glyph's ink (the cross).
const CLOSE: f32 = 24.0;
const CLOSE_GLYPH: f32 = 14.0;
const CLOSE_INK: f32 = 8.0;
/// How far the close button sinks while pressed.
const PRESS_SCALE: f32 = 0.97;

/// A field error's glyph, the gap after it, and its words' inset: a field's own text inset, so
/// the message starts where the field's words do.
const ERROR_GLYPH: f32 = 12.0;
const ERROR_GAP: f32 = 6.0;
const ERROR_INSET: f32 = 8.0;
/// The room between a field and its message, inside the fold so a field without one takes none.
const ERROR_TOP: f32 = 6.0;
/// How deep the fold's moving edge feathers.
const ERROR_FEATHER: f32 = 8.0;
/// A leaving message stays opaque until this share of its exit is left, then fades: by then the
/// fold's falling edge has cut it away.
const ERROR_FADE_LAST: f32 = 0.05;

/// A small alert: a ring with an exclamation mark, drawn in the message's ink.
static ALERT: Icon = Icon {
    name: "field-alert",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 7.5v5.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="16.6" r="1.25" fill="currentColor"/>"#,
};

/// A translucent neutral: white at `dark` in dark mode, black at `light` in light mode.
fn tint(k: &Kit, dark: f32, light: f32) -> Color {
    if k.dark { k.light(dark) } else { k.dark_a(light) }
}

/// The modal title's type: 15/21, tracked in, 560 in dark and 600 on paper.
pub fn title_font(p: Paint) -> TextStyle {
    let weight = if p.dark() { TITLE_WEIGHT.0 } else { TITLE_WEIGHT.1 };
    let face = p.title();
    // A direction with a display face of its own titles its sheets in it, at its own weight.
    if face.family != rune::tok::Family::Sans {
        return TextStyle { size: face.size.max(TITLE_SIZE), ..face }.lh(face.line_height.max(TITLE_LINE));
    }
    TextStyle { size: TITLE_SIZE, weight, ..face }.lh(TITLE_LINE).tracking(TITLE_TRACKING)
}

/// The scrim's colour for `p`'s appearance ([`SCRIM`]).
pub fn scrim(p: Paint) -> Color {
    if rack_focus(p) {
        return if p.dark() { crate::color::srgb(0x071324).alpha(0.52) } else { crate::color::srgb(0xf6e9d0).alpha(0.22) };
    }
    Color::BLACK.alpha(if p.dark() { SCRIM.0 } else { SCRIM.1 })
}

fn rack_focus(p: Paint) -> bool {
    p.theme == crate::DirectionTheme::Lens && !p.reduced_motion
}

/// What a modal's scrim covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrimBounds {
    /// The whole window, sidebar included.
    Window,
    /// Only the content panel: the sidebar stays visible and genuinely interactive beside it
    /// (via `El::modal_scope("panel")`), collapsing cleanly to full-window when `< 800` pt wide.
    #[default]
    ContentInset,
}

/// A modal's panel: a header on the text rail (an optional emblem, the title, a description),
/// body content at the card edge, a focus shield so empty-space clicks never blur fields, and an
/// optional footer band.
pub struct ModalPanel {
    key: String,
    title: String,
    description: Option<String>,
    emblem: Option<(&'static Icon, Tone)>,
    width: ModalWidth,
    role: &'static str,
    body: Vec<El>,
    footer: Vec<El>,
    footer_lead: Option<El>,
    close: Option<TxHandler>,
}

impl ModalPanel {
    pub fn new(key: impl Into<String>, title: impl Into<String>, width: ModalWidth) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            emblem: None,
            width,
            role: "dialog",
            body: Vec::new(),
            footer: Vec::new(),
            footer_lead: None,
            close: None,
        }
    }

    /// An urgent confirmation dialog (`role="alertdialog"`). Backdrop clicks never dismiss it.
    pub fn alert(key: impl Into<String>, title: impl Into<String>, width: ModalWidth) -> Self {
        Self { role: "alertdialog", ..Self::new(key, title, width) }
    }

    /// One short paragraph under the title, on the text rail (linked via `aria-describedby`).
    pub fn description(mut self, copy: impl Into<String>) -> Self {
        self.description = Some(copy.into());
        self
    }

    /// A leading emblem beside the title: `glyph` at 16 points on a 34-point squircle washed in
    /// `tone`, lit from above. For confirmations and alerts, where the sheet's kind should read
    /// before its words do.
    pub fn icon(mut self, glyph: &'static Icon, tone: Tone) -> Self {
        self.emblem = Some((glyph, tone));
        self
    }

    /// Paragraphs and alert content follow the description rail. Cards and sections
    /// keep their own internal padding and start at the card edge.
    pub fn body(mut self, content: El) -> Self {
        self.body.push(content);
        self
    }

    /// A footer button, in order; the last is the default action.
    pub fn button(mut self, button: El) -> Self {
        self.footer.push(button);
        self
    }

    /// A close button on the title's line, its glyph ending on the control rail. For sheets a
    /// person reads and leaves (a shortcut reference); an alert keeps to its footer's choices.
    pub fn close_button<S: 'static>(mut self, close: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| close(s)));
        self
    }

    /// Close with access to the same transaction, for example to hand focus back.
    pub fn close_button_tx<S: 'static>(mut self, close: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.close = Some(TxHandler::new(close));
        self
    }

    /// Quiet content at the footer's start (a hint, a "Don't ask again" switch).
    pub fn footer_lead(mut self, lead: El) -> Self {
        self.footer_lead = Some(lead);
        self
    }

    pub fn build(mut self, p: Paint) -> El {
        let m = p.m;
        let desc_key = format!("{}-description", self.key);
        let has_desc = self.description.is_some();
        let has_footer = !self.footer.is_empty() || self.footer_lead.is_some();
        // Directions whose windows carry a caption bar or a sign band give a sheet one too.
        let captioned = matches!(p.spec.idiom.header, crate::theme::HeaderStyle::TitleBar | crate::theme::HeaderStyle::Band);
        let caption = captioned.then(|| caption_bar(p, &self.title));
        let heading = self.heading(p, &desc_key, captioned);
        let body = (!self.body.is_empty()).then(|| {
            col()
                .key("modal-body")
                .shrink()
                .min_h(0.0)
                .mx(-BODY_BLEED)
                .my(-BODY_BLEED)
                .padding(BODY_BLEED)
                .scroll(ScrollSpec { stick_bottom: false })
                .scroll_fade(ScrollFade::strength(BODY_FADE).linear())
                .gap(MODAL.gap)
                .children(self.body.into_iter().map(|item| {
                    if self.role == "alertdialog" || item.text.is_some() {
                        let lead = if self.emblem.is_some() { EMBLEM + EMBLEM_GAP } else { 0. };
                        col().pl(m.row_px + lead).pr(m.row_px).child(item)
                    } else {
                        item
                    }
                }))
        });
        // Header and body share one column on the card edge; it gives way first on a short
        // window, so the body scrolls while the footer band stays whole.
        let content = col()
            .key("modal-content")
            .w_full()
            .shrink()
            .min_h(0.0)
            .pt(if captioned { HEADER_TOP - 6.0 } else { HEADER_TOP })
            .px(m.card_edge())
            .pb(if has_footer { BODY_TO_FOOTER } else { BODY_BOTTOM })
            .gap(MODAL.gap)
            .child(heading)
            .children(body);
        let footer = has_footer.then(|| footer_band(p, self.footer_lead, self.footer));

        let mut panel = col()
            .key(self.key)
            .role(self.role)
            .label(self.title)
            .w_full()
            .max_w(self.width.px())
            .rounded_for(p, MODAL_RADIUS)
            // Its rim and shadows come from the sheet that mounts it.
            .fill(SurfaceLevel::Overlay.fill(p))
            // Keep focused controls active when clicking empty panel space (with tx.live_only()).
            .child(Dialog::focus_shield())
            .children((self.role == "alertdialog" && p.theme == crate::DirectionTheme::EvangelionNerv)
                .then(|| crate::nerv_instruments::hazard(p)))
            .children(caption)
            .child(content)
            .children(footer);
        if has_desc {
            panel = panel.described_by(desc_key);
        }
        panel
    }

    /// The title (with the close button on its line, if any) over the description, on the text
    /// rail, beside the emblem when there is one.
    fn heading(&mut self, p: Paint, desc_key: &str, captioned: bool) -> El {
        // Under a caption bar the title is already said; the heading keeps its place for the
        // close button and the description.
        let title = text(if captioned { String::new() } else if p.theme == crate::DirectionTheme::RawText {
            format!("# {}", self.title)
        } else { self.title.clone() })
            .key("title")
            .role("heading")
            .level(1)
            .font(title_font(p))
            .color(p.text());
        let title = if captioned { title.h(0.0).a11y_hidden() } else { title };
        let title = match self.close.take() {
            Some(close) => row()
                .key("title-row")
                .w_full()
                .gap(8.0)
                .center_y()
                .child(title.grow(1.0).shrink().truncate())
                .child(close_button(p, close)),
            None => title,
        };
        let description = self.description.clone().map(|copy| {
            text(copy).key(desc_key.to_owned()).font(p.description()).color(p.muted()).wrap()
        });
        let words = col().key("heading-words").gap(TITLE_GAP).child(title).children(description);
        let Some((glyph, tone)) = self.emblem else {
            return words.key("heading").mx(p.m.row_px);
        };
        // The emblem centres on the title's line, or on the title and a one-line description
        // together; a description that wraps runs on below it.
        let block = if self.description.is_some() { TITLE_LINE + TITLE_GAP + p.description().line_height } else { TITLE_LINE };
        let lift = (EMBLEM - block) / 2.0;
        row()
            .key("heading")
            .mx(p.m.row_px)
            .gap(EMBLEM_GAP)
            .items_start()
            .child(emblem(p, glyph, tone).mt((-lift).max(0.0)))
            .child(words.grow(1.0).shrink().min_w(0.0).mt(lift.max(0.0)))
    }
}

/// A sheet's caption: the window's own caption bar or sign band, carrying the title.
fn caption_bar(p: Paint, title: &str) -> El {
    let s = p.spec;
    let bevelled = s.surface_style == crate::theme::SurfaceStyle::BevelClassic;
    let inset = if bevelled { 3.0 } else { 0.0 };
    let bar = row()
        .key("caption-bar")
        .w_full()
        .h(28.0)
        .px(p.m.card_edge() + p.m.row_px - inset)
        .center_y()
        .fill(s.header_fill)
        .child(text(p.format_title(title)).key("caption").font(p.title()).color(s.header_ink).truncate().a11y_hidden());
    let bar = if s.surface_style == crate::theme::SurfaceStyle::AquaGloss {
        bar.gradient(
            crate::color::mix_srgb(s.header_fill, Color::WHITE, 0.30),
            crate::color::mix_srgb(s.header_fill, Color::BLACK, 0.14),
        )
    } else {
        bar
    };
    row().key("caption-frame").w_full().px(inset).pt(inset).child(bar)
}

/// The footer band: a hairline, then the actions on a faint tray that runs to the sheet's
/// rounded foot, its buttons ending on the control rail. It sits half a point inside the sheet's
/// rim, on a concentric corner, so the rim stays whole around it.
fn footer_band(p: Paint, lead: Option<El>, buttons: Vec<El>) -> El {
    let rail = p.m.card_edge() + p.m.row_px;
    let inset = surface::RIM;
    let foot = (p.round(MODAL_RADIUS) - inset).max(0.0);
    let tray = Color::BLACK.alpha(if p.dark() { TRAY.0 } else { TRAY.1 });
    let actions = row()
        .key("footer-actions")
        .w_full()
        .px(rail - inset)
        .py(FOOTER_PY)
        .gap(FOOTER_GAP)
        .center_y()
        .child(match lead {
            Some(lead) => lead.grow(1.0).shrink(),
            None => el().key("footer-space").grow(1.0),
        })
        .children(buttons);
    let band = col()
        .key("footer")
        .mx(inset)
        .mb(inset)
        .corners([0.0, 0.0, foot, foot]);
    let band = if p.spec.continuous_corners && foot > 0.0 { band.continuous_corners() } else { band };
    band
        .fill(tray)
        .child(el().key("footer-rule").w_full().h(p.hair.max(0.5)).fill(p.k.c.border_muted).a11y_hidden())
        .child(actions)
}

/// The header's emblem: `glyph` on a squircle washed in `tone`'s signal, with a top-lit rim of the
/// same hue (brighter along the top in dark, settling deeper along the bottom on paper) and, in
/// dark, a half-point catch-light inside its top edge.
fn emblem(p: Paint, glyph: &'static Icon, tone: Tone) -> El {
    let mark = p.tone_mark(tone);
    let (wash, top, bottom) = if p.dark() { (0.15, 0.38, 0.14) } else { (0.10, 0.16, 0.30) };
    let medallion = row()
        .key("emblem")
        .size(EMBLEM, EMBLEM)
        .center()
        .rounded_for(p, EMBLEM_RADIUS)
        .fill(mark.alpha(wash))
        .border_gradient(surface::RIM, mark.alpha(top), mark.alpha(bottom))
        .a11y_hidden()
        .child(icon(glyph, EMBLEM_GLYPH).key("glyph").color(mark));
    if p.dark() {
        medallion.box_shadow(Shadow { y: 0.5, color: Color::WHITE.alpha(0.07), inset: true, ..Shadow::default() })
    } else {
        medallion
    }
}

/// A field's inline error, placed straight after the field (no gap: the fold carries its own
/// top room). With a `message` it folds open under the field, a quiet 12-point danger line behind
/// a small alert glyph, its words starting where the field's do; with `None` it folds shut to
/// nothing. The message is an alert, so assistive technology reads it as it appears.
///
/// The message keeps its natural height inside a clipped fold whose edge feathers only while it
/// moves, and the fold, the sheet around it and everything below travel together on
/// [`motion::FOLD`] (the sheet that mounts it moves on the same spring), so no edge lags another
/// or turns back. Opening, the message is uncovered from the top as it fades in; closing, it
/// stays whole and in place, cut by the fold's rising edge, and fades only in the last instant.
/// Under Reduce Motion the layout lands at once and the message fades.
///
/// ```ignore
/// col().key("name").child(label).child(input).child(field_error(p, "name-error", s.name_error.as_deref()))
/// ```
pub fn field_error(p: Paint, key: impl Into<String>, message: Option<&str>) -> El {
    let presence = if p.reduced_motion {
        Transition::opacity().springs(motion::REDUCED)
    } else {
        Transition::asymmetric(Transition::opacity(), Transition::identity().fade_last(ERROR_FADE_LAST))
            .springs(SpringPair::new(motion::FOLD, motion::FOLD))
    };
    let content = message.map(|copy| {
        let ink = p.danger();
        let line = p.description();
        // On the first line's centre, however the message wraps.
        let lift = ((line.line_height - ERROR_GLYPH) / 2.0).max(0.0);
        row()
            .key("message")
            .w_full()
            .pt(ERROR_TOP)
            .pl(ERROR_INSET)
            .gap(ERROR_GAP)
            .items_start()
            .role("alert")
            .label(copy.to_owned())
            .transition(presence)
            .child(icon(&ALERT, ERROR_GLYPH).key("glyph").color(p.tone_mark(Tone::Danger)).mt(lift).a11y_hidden())
            .child(text(copy.to_owned()).key("copy").font(line).color(ink).wrap().grow(1.0).shrink().min_w(0.0).a11y_hidden())
    });
    let fold = col().key(key.into()).w_full().children(content);
    if p.reduced_motion {
        return fold;
    }
    fold.clip_fade(0.0, 0.0, 0.0, ERROR_FEATHER).clip_fade_while_moving().motion(motion::FOLD)
}

/// The close button: a quiet rounded square that washes on hover, its glyph pulled out so the
/// ink, not the hit area, ends on the control rail.
fn close_button(p: Paint, close: TxHandler) -> El {
    let k = p.k;
    let c = &k.c;
    let button = k.interactive_with(
        row()
            .key("close")
            .role("button")
            .label("Close")
            .size(CLOSE, CLOSE)
            .mr(-(CLOSE - CLOSE_INK) / 2.0)
            .center()
            .rounded_for(p, p.m.radii.md)
            .focusable(true)
            .focus_ring(crate::interact::ring(p).0, crate::interact::ring_offset(p, 0.0), crate::interact::ring(p).2)
            .on_press(close)
            .child(icon(k.glyph.close, CLOSE_GLYPH).key("glyph").color(c.icon_muted).a11y_hidden()),
        tint(k, 0.07, 0.05),
        tint(k, 0.11, 0.08),
    )
    .keyboard_focus_only();
    if p.reduced_motion { button } else { button.press_scale(PRESS_SCALE) }
}

/// Mounts a [`ModalPanel`] on `layer` over a scrim with overlay motion, optional `ContentInset`
/// modal scoping (`El::modal_scope("panel")`), outside-click policy, in-flight dismissal lock,
/// and `focus_return`.
pub struct ModalSheet {
    key: String,
    panel: El,
    bounds: ScrimBounds,
    click_outside: bool,
    close_disabled: bool,
    focus_return: Option<String>,
    close: Option<TxHandler>,
    sidebar: Option<SidebarState>,
    shell: ShellStyle,
}

impl ModalSheet {
    pub fn new(key: impl Into<String>, panel: El) -> Self {
        Self {
            key: key.into(),
            panel,
            bounds: ScrimBounds::ContentInset,
            click_outside: true,
            close_disabled: false,
            focus_return: None,
            close: None,
            sidebar: None,
            shell: ShellStyle::default(),
        }
    }

    /// Follows a live sidebar: a `ContentInset` scrim starts where the content pane does, at
    /// the sidebar's current width or the window's edge (or inset) when it is collapsed.
    pub fn sidebar(mut self, sidebar: &SidebarState) -> Self {
        self.sidebar = Some(*sidebar);
        self
    }

    /// The shell the modal opens over, so a `ContentInset` scrim takes its content pane's
    /// shape: the floating panel's rounded inset box, or the full-bleed pane.
    pub fn shell(mut self, style: ShellStyle) -> Self {
        self.shell = style;
        self
    }

    pub fn bounds(mut self, bounds: ScrimBounds) -> Self {
        self.bounds = bounds;
        self
    }

    /// Whether clicking outside the panel dismisses it (`true` by default; pass `false` for
    /// destructive/alert confirmations).
    pub fn click_outside(mut self, enabled: bool) -> Self {
        self.click_outside = enabled;
        self
    }

    /// Locks Escape and outside-click dismissal while an async action is in flight while keeping
    /// the modal focus trap active.
    pub fn close_disabled(mut self, disabled: bool) -> Self {
        self.close_disabled = disabled;
        self
    }

    /// Element key that receives focus back when the modal closes.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        if !key.trim().is_empty() {
            self.focus_return = Some(key);
        }
        self
    }

    pub fn on_close<S: 'static>(mut self, close: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| close(s)));
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, close: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.close = Some(TxHandler::new(close));
        self
    }

    /// Route native dismissals through this view's shared layer host.
    pub fn mount_in(
        self,
        p: Paint,
        layer: &mut Vec<El>,
        host: &crate::layers::LayerHost,
        parent: Option<crate::layers::LayerId>,
    ) -> Option<crate::layers::LayerId> {
        use crate::layers::*;
        let scope = if self.bounds == ScrimBounds::ContentInset && !p.layout.compact_nav {
            ModalScope::ContentInset
        } else {
            ModalScope::Window
        };
        let mut entry = Layer::new(format!("{}-layer", self.key), LayerKind::Modal { scope });
        if let Some(key) = &self.focus_return {
            entry.focus_return = FocusReturn::Key(key.clone());
        }
        let mut mounted = vec![];
        self.mount(p, &mut mounted);
        let id = host.bind(parent, entry, mounted.last_mut()?)?;
        layer.extend(mounted);
        Some(id)
    }

    pub fn mount(self, p: Paint, layer: &mut Vec<El>) {
        let m = p.m;
        let outside = self.click_outside && self.panel.role_name() != "alertdialog";
        let panel = surface::apply_fill(self.panel, p, SurfaceLevel::Overlay, MODAL_RADIUS, SurfaceLevel::Overlay.fill(p).alpha(1.0));
        // When the shell has collapsed its sidebar (< 800 pt), ContentInset spans the full window
        // so there is never an un-scrimmed phantom sidebar strip on the left.
        let scoped = self.bounds == ScrimBounds::ContentInset && !p.layout.compact_nav;
        let (left, inset, radius) = if scoped {
            self.shell.content_frame(self.sidebar.as_ref(), m.sidebar_w)
        } else {
            (0.0, 0.0, 0.0)
        };
        let pin = |e: El| e.pin(Some(left), Some(inset), Some(inset), Some(inset));

        // Scrim is purely visual; Rune's `.modal_handler(...)` owns outside-click dismissal so
        // clicking the backdrop never double-invokes `close`.
        let cut = motion::arrival(p) == motion::Arrival::Cut && !p.reduced_motion;
        let scrim_motion = if cut { Transition::opacity().springs(motion::POP_PRESS) } else { motion::modal_scrim(p) };
        let backdrop = pin(el().key(format!("{}-scrim", self.key)))
                .role("none")
                .rounded_for(p, radius)
                .fill(scrim(p))
                .transition(scrim_motion)
                .a11y_hidden();
        layer.push(if rack_focus(p) { backdrop.backdrop_blur(12.0) } else { backdrop });

        let mut modal_panel = panel.shrink().min_h(0.0);
        if motion::arrival(p) == motion::Arrival::Cut {
            // A direction that cuts shows the whole sheet in one frame, fields and all: nothing
            // inside it fades up through what lies behind.
            modal_panel = modal_panel.instant_changes();
        }
        modal_panel = match (self.close_disabled, self.close) {
            (false, Some(close)) => modal_panel.modal_handler(outside, close),
            _ => modal_panel.modal_trap(),
        };
        if scoped {
            modal_panel = modal_panel.modal_scope("panel");
        }
        if let Some(ret) = self.focus_return {
            modal_panel = modal_panel.focus_return(ret);
        }

        // The layer is what mounts and unmounts, and a removed subtree leaves on its root's
        // transition, so the panel's motion lives here. Even padding and `center()` put the
        // panel's centre on the layer's, so scaling the layer about its centre (0.5, 0.5) grows
        // and shrinks the panel about its own. Inside, every reflow (a field's error folding
        // open) moves on one spring, so the sheet's edges and what's in it travel together;
        // under Reduce Motion it lands at once.
        let mut presence = motion::modal_panel(p);
        if cut {
            presence = Transition::scale(0.96).springs(motion::POP_PRESS);
            presence.insertion.opacity = 1.0;
        } else if !p.reduced_motion && presence.insertion.scale == 1.0 {
            presence.insertion.scale = 0.96;
        }
        if !p.reduced_motion {
            // A sheet can be dismissed as soon as the controls are usable. Finish the
            // entrance before the slower glass profile would leave a partial reversal.
            if presence.springs.enter.duration > motion::SWIFT.enter.duration {
                presence.springs = motion::SWIFT;
            }
            presence.removal.reveal = Transition::reveal(rune::Edge::Top).removal.reveal;
            presence = presence.fade_last(0.01);
        }
        let sheet = pin(col().key(format!("{}-layer", self.key)))
            .role("none")
            .padding(MODAL.margin)
            .center()
            .transition(presence)
            .child(modal_panel);
        layer.push(sheet.motion(if p.reduced_motion { Spring::NONE } else { motion::FOLD }));
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime};

    use super::*;
    use crate::theme::{Density, PANEL_RADIUS};

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn alert_paragraphs_share_the_description_rail() {
        for theme in [crate::DirectionTheme::RetroWin95, crate::DirectionTheme::BraunFunctionalism] {
            let mut rt = Runtime::new(theme, |theme, _| {
                let p = Paint::themed(*theme, false, Density::Standard, 1.);
                col().child(ModalPanel::alert("merge", "Merge?", ModalWidth::Medium)
                    .description("Squash commits.")
                    .body(text("Checks passed.").key("detail").wrap())
                    .build(p))
            }, (600., 400.), Env::new(false, 1.));
            rt.frame(0.);
            assert_eq!(rt.presented("merge-description").unwrap().0[0], rt.presented("detail").unwrap().0[0]);
        }
    }
    const MESSAGE: &str = "A workspace needs a name.";

    #[test]
    fn lens_scrim_returns_to_the_static_scrim_under_reduced_motion() {
        for dark in [true, false] {
            let p = Paint::themed(crate::DirectionTheme::Lens, dark, Density::Standard, 2.);
            assert!(rack_focus(p));
            assert_eq!(scrim(p).a, if dark { 0.52 } else { 0.22 });
            let still = p.with_reduced_motion(true);
            assert!(!rack_focus(still));
            assert_eq!(scrim(still), scrim(Paint::new(dark, Density::Standard, 2.)));
        }
    }

    #[test]
    fn builds_open_and_shut_in_both_appearances_and_under_reduce_motion() {
        for dark in [false, true] {
            for reduced in [false, true] {
                let p = Paint::new(dark, Density::Standard, 2.0).with_reduced_motion(reduced);
                let _ = field_error(p, "name-error", Some(MESSAGE));
                let _ = field_error(p, "name-error", None);
            }
        }
    }

    #[test]
    fn the_glyph_sits_on_the_first_line() {
        let p = Paint::new(true, Density::Standard, 2.0);
        assert!(ERROR_GLYPH <= p.description().line_height, "the glyph fits the message's line");
        assert_eq!(ERROR_INSET, 8.0, "words start where a field's do");
    }

    #[test]
    fn every_header_and_footer_shape_builds() {
        for dark in [false, true] {
            for reduced in [false, true] {
                let p = Paint::new(dark, Density::Compact, 2.0).with_reduced_motion(reduced);
                for tone in [Tone::Danger, Tone::Warning, Tone::Accent, Tone::Neutral] {
                    let _ = ModalPanel::alert("a", "Sign out?", ModalWidth::Narrow)
                        .icon(p.k.glyph.close, tone)
                        .description("Your other devices stay signed in.")
                        .button(el().key("ok"))
                        .build(p);
                }
                let _ = ModalPanel::new("b", "Shortcuts", ModalWidth::Wide)
                    .icon(p.k.glyph.close, Tone::Muted)
                    .close_button(|_: &mut ()| {})
                    .footer_lead(text("Hint"))
                    .build(p);
                let _ = ModalPanel::new("c", "Bare", ModalWidth::Medium).body(el()).build(p);
            }
        }
    }

    #[test]
    fn the_title_leads_the_sheet_and_the_corner_is_its_own() {
        for profile in Density::ALL {
            for dark in [false, true] {
                let p = Paint::new(dark, profile, 2.0);
                let title = title_font(p);
                assert!(title.size > p.row_title().size && title.size > p.label().size, "{profile:?}");
                assert_eq!((title.size, title.line_height, title.tracking), (15.0, 21.0, -0.16));
                assert!(MODAL_RADIUS > p.m.radii.xl.min(PANEL_RADIUS), "rounder than the panel behind it");
            }
        }
        let weight = |dark| title_font(Paint::new(dark, Density::Standard, 2.0)).weight;
        assert!(weight(false) > weight(true), "a touch heavier on paper");
        assert!(scrim(Paint::new(true, Density::Standard, 2.0)).a > scrim(Paint::new(false, Density::Standard, 2.0)).a);
    }

    struct Form {
        error: Option<&'static str>,
        reduced: bool,
    }

    fn view(s: &Form, _: &mut Cx<Form>) -> El {
        let p = Paint::new(true, Density::Standard, 2.0).with_reduced_motion(s.reduced);
        let fields = col()
            .key("fields")
            .w_full()
            .child(el().key("field").w_full().h(32.0))
            .child(field_error(p, "error", s.error))
            .child(el().key("below").w_full().h(20.0));
        let panel = ModalPanel::new("sheet", "Rename workspace", ModalWidth::Medium)
            .body(fields)
            .button(el().key("save").size(64.0, 28.0))
            .build(p);
        let mut layer = Vec::new();
        ModalSheet::new("modal", panel).bounds(ScrimBounds::Window).mount(p, &mut layer);
        col().key("root").w_full().h_full().children(layer)
    }

    fn runtime(reduced: bool) -> Runtime<Form> {
        let mut rt = Runtime::new(Form { error: None, reduced }, view, (900.0, 700.0), Env::new(true, 2.0));
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(DT);
        rt
    }

    fn rect(rt: &Runtime<Form>, key: &str) -> [f32; 4] {
        rt.presented(key).map(|(r, _)| r).unwrap_or_else(|| panic!("{key} is drawn"))
    }

    /// Sets the error as a press would and samples a second at 60 Hz: the sheet's height, where
    /// the row below the field sits, and the sheet's bottom edge.
    fn run(rt: &mut Runtime<Form>, error: Option<&'static str>) -> Vec<[f32; 3]> {
        rt.update(|s, tx| {
            s.error = error;
            tx.animated();
        });
        (0..60)
            .map(|_| {
                rt.frame(DT);
                let sheet = rect(rt, "sheet");
                [sheet[3], rect(rt, "below")[1], sheet[1] + sheet[3]]
            })
            .collect()
    }

    fn assert_glides(frames: &[[f32; 3]], from: [f32; 3], rising: bool, phase: &str) {
        let to = frames[frames.len() - 1];
        for track in 0..3 {
            let mut last = from[track];
            for (at, frame) in frames.iter().enumerate() {
                let step = frame[track] - last;
                let forward = if rising { step >= -0.01 } else { step <= 0.01 };
                assert!(forward, "{phase}: track {track} turned back at frame {at}: {last} -> {}", frame[track]);
                last = frame[track];
            }
            let travel = (to[track] - from[track]).abs();
            assert!(travel > 8.0, "{phase}: track {track} moved only {travel}");
            // Neither a jump nor a crawl: under half the way after one frame, all of it by 0.6 s.
            let first = (frames[0][track] - from[track]).abs();
            assert!(first < travel * 0.5, "{phase}: track {track} jumped {first} of {travel} in one frame");
            assert!((frames[36][track] - to[track]).abs() < 0.5, "{phase}: track {track} still moving at 0.6 s");
        }
    }

    #[test]
    fn the_error_folds_open_and_shut_with_the_sheet_in_one_monotonic_glide() {
        let mut rt = runtime(false);
        let sheet = rect(&rt, "sheet");
        let shut = [sheet[3], rect(&rt, "below")[1], sheet[1] + sheet[3]];

        let opening = run(&mut rt, Some(MESSAGE));
        assert_glides(&opening, shut, true, "opening");
        let open = opening[opening.len() - 1];
        assert!(rt.find("message").is_some(), "the message shows");

        let closing = run(&mut rt, None);
        assert_glides(&closing, open, false, "closing");
        let end = closing[closing.len() - 1];
        for track in 0..3 {
            assert!((end[track] - shut[track]).abs() < 0.5, "track {track} comes back to rest: {end:?} vs {shut:?}");
        }
    }

    #[test]
    fn under_reduce_motion_the_error_lands_at_once() {
        let mut rt = runtime(true);
        let shut = rect(&rt, "sheet")[3];
        let opening = run(&mut rt, Some(MESSAGE));
        let open = opening[opening.len() - 1][0];
        assert!(open > shut + 8.0, "the message takes room");
        assert!((opening[0][0] - open).abs() < 0.5, "the sheet is whole on the first frame");
    }
}
