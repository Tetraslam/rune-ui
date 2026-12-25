//! The settings page: a responsive shell (a resizable, collapsible sidebar beside the content
//! pane at `>= 800` pt, a compact top bar below `800` pt, framed in a [`ShellStyle`]), titled
//! sections of raised cards, rows on one text rail, inline selects, and feathered disclosures.

mod controls;
mod nav;
mod shell;
mod shell_style;
mod sidebar;

pub use controls::DISCLOSURE_FEATHER;
pub use controls::DISCLOSURE_SPRING;
pub use controls::SettingsDisclosure;
pub use controls::SettingsSelect;
pub use nav::NavItem;
pub use nav::SidebarSection;
pub use nav::nav_group;
pub use shell::SettingsShell;
pub use shell::scroll_body;
pub use shell_style::ShellStyle;
pub use sidebar::COLLAPSED_SLOT;
pub use sidebar::SIDEBAR_MAX;
pub use sidebar::SIDEBAR_MIN;
pub use sidebar::SIDEBAR_SPRING;
pub use sidebar::SidebarState;
pub use sidebar::TRAFFIC_LIGHTS_END;

use rune::{El, Icon, LiveRegion, Transition, Tx, TxHandler, col, el, icon, row, text};
use rune_headless::ShortcutRecorderState;
use rune_kit::{State, Switch};

use crate::shortcut_recorder::problem;
use crate::surface::{self, SurfaceLevel};
use crate::theme::{Paint, SECTION_LABEL_LINE, Tone};

/// Wires a row's toggle onto its [`Switch`] once the row is built (the row's state type is
/// known only where the handler is given).
type AttachSwitch = Box<dyn FnOnce(Switch) -> Switch>;
/// The same toggle as press handlers, for directions that draw the switch as a check box.
type SwitchActs = Box<dyn FnOnce() -> rune_headless::Acts>;

enum RowKind {
    Static,
    Switch { on: bool, attach: AttachSwitch, acts: SwitchActs },
    Press { role: &'static str, chevron: bool, handler: TxHandler },
}

/// How a direction says on and off. A pill switch is a studio idiom; the other traditions have
/// their own control for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SwitchLook {
    /// The kit's pill switch: studio, bloom and gel directions.
    Pill,
    /// A square check box, standing before what it checks: the bevelled and pixel operating
    /// systems, and a direction that is drawn by hand.
    Check,
    /// A square slide in a ruled track, ink when on: print, instruments, hard shadows.
    Slide,
    /// `[x]` and `[ ]`, typed: directions that write their controls.
    Written,
}

fn switch_look(p: Paint) -> SwitchLook {
    if matches!(p.theme, crate::DirectionTheme::BraunFunctionalism | crate::DirectionTheme::FrutigerAero
        | crate::DirectionTheme::SwissTypographic | crate::DirectionTheme::TufteDataInk) {
        return SwitchLook::Slide;
    }
    use crate::theme::SurfaceStyle;
    if surface::KeyLook::of(p) == surface::KeyLook::Written {
        return SwitchLook::Written;
    }
    if p.spec.sketch {
        return SwitchLook::Check;
    }
    match p.spec.surface_style {
        SurfaceStyle::BevelClassic | SurfaceStyle::PixelStep => SwitchLook::Check,
        SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline | SurfaceStyle::HardOffset => SwitchLook::Slide,
        SurfaceStyle::StudioLit | SurfaceStyle::SoftBloom | SurfaceStyle::AquaGloss => SwitchLook::Pill,
    }
}

/// The frame every drawn switch stands in: a hit row with the direction's keyboard ring.
fn switch_root(p: Paint, face: El) -> El {
    let (width, _, color) = crate::interact::ring(p);
    row().key("check-root").focus_ring(width, crate::interact::ring_offset(p, 1.0), color).child(face.a11y_hidden())
}

/// A square check box in the direction's own field: sunk into a bevel, ruled in pixels, or
/// drawn by hand.
fn check_box(p: Paint, on: bool) -> El {
    const SIDE: f32 = 15.0;
    let s = p.spec;
    let field = el().key("check-box").size(SIDE, SIDE).center().fill(s.bg_well.unwrap_or(s.bg_control));
    let field = if s.sketch {
        field.children(crate::sketch::frame(p, s.border_strong))
    } else if s.surface_style == crate::theme::SurfaceStyle::BevelClassic {
        surface::bevel(field, p, false)
    } else {
        field.border(s.border_width.max(1.0), s.border_strong)
    };
    switch_root(p, field.children(on.then(|| icon(&crate::icons::CHECK, 11.0).key("check").color(s.ink).a11y_hidden())))
}

/// A slide: a ruled track with a square knob, paper when off and ink when on.
fn slide(p: Paint, on: bool) -> El {
    const W: f32 = 34.0;
    const H: f32 = 18.0;
    let s = p.spec;
    let bw = s.border_width.clamp(1.0, 2.0);
    let gel = s.surface_style == crate::theme::SurfaceStyle::AquaGloss;
    let r = if gel { H / 2.0 } else { p.m.radii.sm.min(3.0) };
    if p.theme == crate::DirectionTheme::TufteDataInk {
        let rule = row().key("rule-check").size(20., H).center().border_sides([0., 0., p.hair, 0.], s.border_strong);
        return switch_root(p, rule.children(on.then(|| icon(&crate::icons::CHECK, 13.).color(p.accent()))));
    }
    let swiss = p.theme == crate::DirectionTheme::SwissTypographic;
    let signal = if !on { s.border_strong } else if swiss { s.ink } else { s.accent };
    let knob = H - 2.0 * bw - 4.0;
    // The knob is laid out, not placed: centred in the track's height, at one end or the other.
    let mut track = p.corner(row().key("slide-track").size(W, H).px(bw + 2.0).center_y(), r).fill(if on { signal } else { s.bg_control }).border(bw, signal);
    if gel {
        let base = if on { signal } else { s.bg_control };
        track = track.gradient(crate::color::mix_srgb(base, rune::Color::WHITE, 0.45), base);
    }
    if s.surface_style == crate::theme::SurfaceStyle::HardOffset {
        track = track.box_shadow(rune::Shadow { x: 2.0, y: 2.0, blur: 0.0, color: s.shadow_color, ..rune::Shadow::default() });
    }
    let track = if on { track.justify_end() } else { track };
    let thumb = p.corner(el().key("slide-knob").size(knob, knob), (r - 1.0).max(0.0)).fill(if on { s.bg_control } else { s.ink });
    let thumb = if gel {
        thumb.radius(knob / 2.0)
            .gradient(rune::Color::WHITE, crate::color::srgb(0xbadcf4))
            .border(0.5, crate::color::srgb(0x24577c).alpha(0.65))
            .box_shadow(rune::Shadow { y: 1.0, blur: 2.0, color: rune::Color::BLACK.alpha(0.48), ..rune::Shadow::default() })
    } else { thumb };
    let tick = on.then(|| icon(&crate::icons::CHECK, 11.0).absolute(4.0, 3.5).color(if swiss { s.bg_control } else { s.accent_on }).a11y_hidden());
    switch_root(p, track.children(tick).child(thumb))
}

/// `[x]` or `[ ]`, as a plain-text document writes a choice.
fn written_box(p: Paint, on: bool) -> El {
    let font = rune::TextStyle { family: p.spec.type_voice.mono_family, ..p.row_title() };
    let mark = text(if on { "[x]" } else { "[ ]" }).key("written-box").font(font)
        .color(if on { p.accent() } else { p.muted() }).group_color(p.spec.bg_panel).nowrap();
    switch_root(p, mark).center().px(2.).h(24.).hover_group().hover_fill(p.text())
}

/// One setting row inside a [`SettingsCard`].
pub struct SettingsRow {
    key: String,
    title: String,
    icon: Option<&'static Icon>,
    tag: Option<El>,
    line: Option<(String, Tone)>,
    controls: Vec<El>,
    kind: RowKind,
    disabled: bool,
    highlighted: bool,
}

impl SettingsRow {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon: None,
            tag: None,
            line: None,
            controls: Vec::new(),
            kind: RowKind::Static,
            disabled: false,
            highlighted: false,
        }
    }

    /// A 16-point glyph on the rows' shared icon spine.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// A small chip after the title ("Beta", a count).
    pub fn tag(mut self, tag: El) -> Self {
        self.tag = Some(tag);
        self
    }

    /// What the setting does, in muted copy under the title.
    pub fn description(self, copy: impl Into<String>) -> Self {
        self.status(copy, Tone::Muted)
    }

    /// A live state under the title ("Synced 2 minutes ago") in `tone`.
    pub fn status(mut self, copy: impl Into<String>, tone: Tone) -> Self {
        self.line = Some((copy.into(), tone));
        self
    }

    /// Why the setting isn't working, in the danger colour.
    pub fn problem(self, copy: impl Into<String>) -> Self {
        self.status(copy, Tone::Danger)
    }

    /// Shows `state`'s active refusal in danger tone when a shortcut was rejected, otherwise
    /// `description` in muted copy.
    pub fn description_or_problem(self, state: &ShortcutRecorderState, description: impl Into<String>) -> Self {
        match problem(state) {
            Some(msg) => self.problem(msg),
            None => self.description(description),
        }
    }

    /// Disables an atomic switch or pressable row (dims title/icon, disables the switch, and
    /// suppresses hover/press/focus interaction).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Briefly washes the row in a subtle accent tint (for inline Settings search jump-to-row).
    pub fn highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
        self
    }

    /// A trailing control. Two at most read well: a quiet action and the main control.
    pub fn control(mut self, control: El) -> Self {
        self.controls.push(control);
        self
    }

    /// Ends the row with an accessible switch, named by the row's title and described by its
    /// line, that calls `on_toggle` with the toggled `bool` value. Only the switch itself takes
    /// the pointer and focus: the row's words and empty space stay inert, so a stray click on the
    /// copy never flips a setting.
    pub fn switch<S: 'static>(self, on: bool, on_toggle: impl Fn(&mut S, bool) + 'static) -> Self {
        self.switch_tx(on, move |s, next, _| on_toggle(s, next))
    }

    /// [`Self::switch`] with [`Tx`].
    pub fn switch_tx<S: 'static>(mut self, on: bool, on_toggle: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        let next = !on;
        let toggle = std::rc::Rc::new(on_toggle);
        let boxed = std::rc::Rc::clone(&toggle);
        let attach: AttachSwitch =
            Box::new(move |switch| switch.on_toggle_tx(move |s: &mut S, tx: &mut Tx| toggle(s, next, tx)));
        let acts: SwitchActs = Box::new(move || {
            let mut acts = rune_headless::Acts::new();
            acts.press_tx(move |s: &mut S, tx: &mut Tx| boxed(s, next, tx));
            acts
        });
        self.kind = RowKind::Switch { on, attach, acts };
        self
    }

    /// Makes the entire row an interactive button with hover/press feedback and focus ring.
    pub fn on_press<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_press_tx(move |s, _| f(s))
    }

    /// [`Self::on_press`] with [`Tx`].
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.kind = RowKind::Press { role: "button", chevron: false, handler: TxHandler::new(f) };
        self
    }

    /// Makes the entire row an interactive navigation/external link (`role="link"`, trailing
    /// chevron, hover/press feedback, focus ring).
    pub fn link<S: 'static>(self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.link_handler(TxHandler::new(f))
    }

    /// Type-erased counterpart to [`Self::link`].
    pub fn link_handler(mut self, handler: TxHandler) -> Self {
        self.kind = RowKind::Press { role: "link", chevron: true, handler };
        self
    }

    pub fn build(self, p: Paint) -> El {
        let m = p.m;
        let described = self.line.is_some();
        let atomic = matches!(self.kind, RowKind::Press { .. });
        let is_switch = matches!(self.kind, RowKind::Switch { .. });
        let stacked = p.layout.stacked_rows;
        // Keep switch and link rows horizontal even at <520pt (a switch or chevron never needs
        // its own line); stack container rows whose controls would otherwise cramp copy.
        let use_stack = stacked && !atomic && !is_switch && !self.controls.is_empty();
        let title_key = format!("{}-title", self.key);

        let title_ink = if self.disabled { p.muted() } else { p.text() };
        let mut title = text(self.title.clone()).key(title_key.clone()).font(p.row_title()).color(title_ink);
        // A whole-row button or link, or a switch, speaks the title as its own name.
        if atomic || is_switch {
            title = title.a11y_hidden();
        }
        let title_line = match self.tag {
            None => title,
            Some(tag) => row().key("title-line").gap(6.0).center_y().child(title).child(tag),
        };
        let said = self.line.as_ref().map(|(copy, _)| copy.clone());
        let line_el = self.line.map(|(copy, tone)| {
            let mut line = text(copy).key("line").font(p.description()).color(p.tone(tone)).wrap();
            if atomic || is_switch {
                line = line.a11y_hidden();
            } else if tone == Tone::Danger {
                line = line.live_region(LiveRegion::Polite);
            }
            line
        });
        let mut copy = col().key("copy").gap(2.0).child(title_line).children(line_el);
        if use_stack {
            copy = copy.w_full();
        } else {
            copy = copy.min_w(0.0).grow(1.0).shrink();
        }

        let has_icon = self.icon.is_some();
        let lead = match self.icon {
            None => copy,
            Some(glyph) => {
                let mut lead = row().key("lead").gap(m.icon_lead - m.icon);
                if use_stack {
                    lead = lead.w_full();
                } else {
                    lead = lead.min_w(m.icon_lead).grow(1.0).shrink();
                }
                let icon_ink = if self.disabled { p.k.c.icon_faint } else { p.k.c.icon_base };
                let glyph = icon(glyph, m.icon).key("icon").color(icon_ink).a11y_hidden();
                // Level with the title's words: beside a lone title, on the title's line above a
                // description, never between the two.
                if described {
                    lead.items_start().child(glyph.mt(2.0)).child(copy)
                } else {
                    lead.center_y().child(glyph).child(copy)
                }
            }
        };

        let mut controls = self.controls;
        let kind = match self.kind {
            RowKind::Switch { on, attach, acts } => {
                let look = switch_look(p);
                let mut switch = if look != SwitchLook::Pill {
                    // Not every tradition has a pill switch: each says on and off its own way.
                    let face = match look {
                        SwitchLook::Slide => slide(p, on),
                        SwitchLook::Written => written_box(p, on),
                        _ => check_box(p, on),
                    };
                    rune_headless::Switch::new(on, face)
                        .disabled(self.disabled)
                        .with_acts(if self.disabled { rune_headless::Acts::new() } else { acts() })
                        .label(self.title.clone())
                        .build()
                        .key("switch")
                } else {
                    let mut sw = Switch::new(on).label(self.title.clone()).hide_label();
                    if self.disabled {
                        sw = sw.state(State::Disabled);
                    } else {
                        sw = attach(sw);
                    }
                    sw.build(p.k).key("switch")
                };
                if let Some(said) = said.clone() {
                    switch = switch.description(said);
                }
                controls.push(controls::switch_slot(switch));
                None
            }
            RowKind::Press { role, chevron, handler } => {
                if chevron {
                    controls.push(icon(p.k.glyph.caret_right, 16.0).key("chevron").color(p.k.c.icon_faint).a11y_hidden());
                }
                Some((role, handler))
            }
            RowKind::Static => None,
        };

        let trailing = match controls.len() {
            0 => None,
            1 => controls.pop(),
            _ => Some(row().key("controls").gap(8.0).center_y().flex_wrap().children(controls)),
        };

        let mut built = if use_stack {
            let indent = if has_icon { m.icon_lead } else { 0.0 };
            col()
                .key(self.key)
                .w_full()
                .min_h(if described { m.row_h_described } else { m.row_h })
                .px(m.row_px)
                .py(m.row_py + 2.0)
                .gap(8.0)
                .child(lead)
                .children(trailing.map(|ctrl| row().key("stacked-controls").pl(indent).w_full().child(ctrl)))
        } else {
            let shell = row()
                .key(self.key)
                .w_full()
                .min_h(if described { m.row_h_described } else { m.row_h })
                .px(m.row_px)
                .py(m.row_py)
                .center_y();
            if is_switch && matches!(switch_look(p), SwitchLook::Check | SwitchLook::Written) {
                // A check box stands immediately before what it checks, as in every dialog of
                // the systems that have one.
                // On the label's own line: the box belongs to the title, not to the middle of
                // the title and its explanation.
                shell.gap(10.0).items_start().children(trailing.map(|check| check.mt(if described { 1.0 } else { 0.0 }))).child(lead)
            } else {
                shell.gaps(8.0, m.row_gap).justify_between().child(lead).children(trailing)
            }
        };

        if self.highlighted {
            built = built.fill(p.spec.accent.alpha(0.12));
        }

        match kind {
            // A switch row is inert around its switch, which carries the name and description.
            None if is_switch => {}
            None => {
                built = built.role("group").labelled_by(title_key);
                if let Some(said) = said {
                    built = built.description(said);
                }
            }
            Some((role, handler)) => {
                built = built.role(role).label(self.title);
                if self.disabled {
                    built = built.disabled(true);
                } else {
                    built = p.k.interactive(built)
                        .focusable(true)
                        .focus_ring(crate::interact::ring(p).0, crate::interact::ring_offset(p, -2.0), crate::interact::ring(p).2)
                        .on_press(handler);
                }
                if let Some(said) = said {
                    built = built.description(said);
                }
            }
        }
        built
    }
}

/// A hairline between a card's rows, running edge to edge across the card to meet its rim.
/// [`SettingsCard`] and [`SettingsDisclosure`] share it, so every divider in a card matches.
pub(crate) fn card_divider(p: Paint, key: String) -> El {
    el().key(key).h(p.hair.max(0.5)).mx(0.0).fill(p.spec.border).a11y_hidden()
}

/// A lifted capsule of rows with edge-to-edge hairlines between them. The card has no padding:
/// rows reach its edges and take its corners, so a row's fill is full-bleed.
pub struct SettingsCard {
    key: String,
    rows: Vec<El>,
}

impl SettingsCard {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into(), rows: Vec::new() }
    }

    pub fn row(mut self, row: El) -> Self {
        self.rows.push(row);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = El>) -> Self {
        self.rows.extend(rows);
        self
    }

    pub fn build(self, p: Paint) -> El {
        let radius = p.m.radii.lg;
        let last = self.rows.len().saturating_sub(1);
        if p.spec.open_forms {
            // Ruled off on the open page: a firm rule above the group, hairlines between its
            // rows, and the paper itself for a ground.
            let hair = p.hair.max(0.5);
            let mut group = col().key(self.key).border_sides([p.spec.border_width.max(1.0), 0.0, hair, 0.0], p.spec.border_strong);
            for (index, row) in self.rows.into_iter().enumerate() {
                if index > 0 {
                    group = group.child(card_divider(p, format!("sep{index}")));
                }
                group = group.child(row);
            }
            return group;
        }
        if p.spec.idiom.block == crate::theme::Block::Clipping {
            // A slip of paper taped to the page, like everything else that is mounted here.
            let seed = self.key.len();
            let mut slip = col().key(self.key);
            for (index, row) in self.rows.into_iter().enumerate() {
                if index > 0 {
                    slip = slip.child(card_divider(p, format!("sep{index}")));
                }
                slip = slip.child(row);
            }
            return surface::block(slip, p, seed);
        }
        let mut card = surface::apply(col().key(self.key), p, SurfaceLevel::Card, radius);
        for (index, row) in self.rows.into_iter().enumerate() {
            if index > 0 {
                card = card.child(card_divider(p, format!("sep{index}")));
            }
            let top = if index == 0 { radius } else { 0.0 };
            let bottom = if index == last { radius } else { 0.0 };
            let row = row.corners([p.round(top), p.round(top), p.round(bottom), p.round(bottom)]);
            card = card.child(if p.spec.continuous_corners { row.continuous_corners() } else { row });
        }
        card
    }
}

/// A titled card of rows, with an optional accessory (a caption or a small control) on the
/// label's line, ending where the rows' controls do.
pub struct SettingsSection {
    key: String,
    title: String,
    caption: Option<String>,
    accessory: Option<El>,
    card: SettingsCard,
    below: Vec<El>,
}

impl SettingsSection {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            caption: None,
            accessory: None,
            card: SettingsCard::new("card"),
            below: Vec::new(),
        }
    }

    pub fn accessory(mut self, accessory: El) -> Self {
        self.accessory = Some(accessory);
        self
    }

    /// Quiet copy on the label's line (painted inside [`Self::build`]).
    pub fn caption(mut self, copy: impl Into<String>) -> Self {
        self.caption = Some(copy.into());
        self
    }

    pub fn row(mut self, row: El) -> Self {
        self.card = self.card.row(row);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = El>) -> Self {
        self.card = self.card.rows(rows);
        self
    }

    /// Free content under the card, on the card edge (a note, a preview).
    pub fn below(mut self, content: El) -> Self {
        self.below.push(content);
        self
    }

    pub fn build(self, p: Paint) -> El {
        let accessory = self.accessory.or_else(|| self.caption.map(|copy| caption(p, copy)));
        col()
            .key(self.key)
            .gap(p.m.label_gap)
            .child(section_header(p, &self.title, accessory))
            .child(self.card.build(p))
            .children(self.below)
    }
}

/// A section's label line on its own, on the text rail, for content laid out under it.
pub fn section_header(p: Paint, title: &str, accessory: Option<El>) -> El {
    row()
        .key("header")
        // One height whether or not the label carries an accessory, so groups standing side
        // by side begin on the same line.
        .h(SECTION_LABEL_LINE.max(30.0))
        .mx(p.m.row_px)
        .gap(8.0)
        .center_y()
        .child(p.section_label(title).grow(1.0))
        .children(accessory)
}

/// Quiet copy for a section label's line.
pub fn caption(p: Paint, copy: impl Into<String>) -> El {
    text(copy.into()).key("caption").font(p.meta()).color(p.muted())
}

/// A settings page: its sections, `section_gap` apart. Picking another pane swaps the page on the
/// next frame: the old one never lingers, fading, over the new one's words.
pub fn page(p: Paint, key: impl Into<String>, sections: impl IntoIterator<Item = El>) -> El {
    let sections: Vec<El> = sections.into_iter().collect();
    let page = col().key(key.into()).gap(p.m.section_gap).transition(Transition::none());
    if p.spec.idiom.block != crate::theme::Block::Tile || p.layout.stacked_rows || sections.len() < 3 {
        return page.children(sections);
    }
    // A grid of tiles: the first group runs the full width, the rest stand two abreast, so the
    // page is composed of different spans instead of one stack of equal slabs.
    let mut sections = sections.into_iter();
    let mut page = page.children(sections.next());
    let mut pair = 0;
    while let Some(left) = sections.next() {
        let cell = |section: El| col().grow(1.0).shrink().min_w(0.0).w(0.0).child(section);
        let mut line = row().key(format!("pair-{pair}")).w_full().gap(p.m.section_gap).items_start().child(cell(left));
        line = line.children(sections.next().map(cell));
        page = page.child(line);
        pair += 1;
    }
    page
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
