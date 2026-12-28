//! Theme-native text field and multi-line / rich composer primitives.

use std::rc::Rc;

use rune::{Block, Color, El, Icon, Key, Mark, RichStyle, TextEdit, Tx, col, el, icon, row, text, text_input};

use crate::badge::AttachmentChip;
use crate::button::{Button, ButtonSize, ButtonTone};
use crate::color::mix_srgb;
use crate::modal::field_error;
use crate::surface::{self, SurfaceLevel};
use crate::theme::Paint;

type SubmitCb<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

pub(crate) fn leading_icon(p: Paint, glyph: &'static Icon, ink: Color) -> Option<El> {
    (p.theme != crate::DirectionTheme::Computah).then(|| icon(glyph, 14.).color(ink).a11y_hidden())
}

/// A single-line themed text input with optional label, leading icon, placeholder, and inline
/// validation error ([`field_error`]).
pub struct TextField<S: 'static> {
    key: String,
    value: TextEdit,
    access: Rc<dyn Fn(&mut S) -> &mut TextEdit>,
    label: Option<String>,
    placeholder: String,
    icon: Option<&'static Icon>,
    error: Option<String>,
    on_submit: Option<SubmitCb<S>>,
}

impl<S: 'static> TextField<S> {
    pub fn new(
        key: impl Into<String>,
        value: &TextEdit,
        access: impl Fn(&mut S) -> &mut TextEdit + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            value: value.clone(),
            access: Rc::new(access),
            label: None,
            placeholder: String::new(),
            icon: None,
            error: None,
            on_submit: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    pub fn error(mut self, err: Option<impl Into<String>>) -> Self {
        self.error = err.map(Into::into);
        self
    }

    pub fn on_submit(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }

    pub fn build(self, p: Paint) -> El {
        let access = Rc::clone(&self.access);
        let on_submit = self.on_submit.clone();
        let mut input = crate::surface::caret(text_input(&self.value, p.row_title()), p, p.row_title())
            .key(format!("{}-input", self.key))
            .cursor(rune::Cursor::Text)
            .single_line()
            .caret_blink(false)
            .min_h(28.0)
            .align_y(rune::Align::Center)
            .label(self.label.clone().unwrap_or_else(|| self.placeholder.clone()))
            .placeholder(self.placeholder, rune_kit::legible_on_all(p.faint(), &[surface::control_fill(p, self.value.focused)], 4.6))
            .color(p.text())
            .grow(1.0)
            .min_w(0.0)
            .on_edit(move |s: &mut S| access(s));

        if let Some(submit) = on_submit {
            input = input.on_input_key(move |s: &mut S, ev, tx| {
                if ev.key == Key::Enter {
                    submit(s, tx);
                    true
                } else {
                    false
                }
            });
        }

        let mut field = surface::control_field(
            row().key(format!("{}-box", self.key)).w_full().h(34.0).px(10.0).gap(8.0).center_y(),
            p,
            p.m.radii.md,
            self.value.focused,
        );
        if let Some(glyph) = self.icon {
            field = field.children(leading_icon(p, glyph, p.muted()));
        }
        field = field.child(input);

        let mut wrap = col().key(self.key.clone()).w_full().gap(5.0);
        if let Some(lbl) = self.label {
            wrap = wrap.child(text(p.format_label(&lbl)).font(p.label()).color(p.muted()));
        }
        wrap.child(
            col()
                .w_full()
                .child(field)
                .child(field_error(p, format!("{}-err", self.key), self.error.as_deref())),
        )
    }
}

/// One attachment shown in a [`Composer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposerAttachment {
    pub id: String,
    pub filename: String,
    pub size_label: String,
}

/// Host-owned state for a [`Composer`].
#[derive(Clone, Debug)]
pub struct ComposerState {
    pub body: TextEdit,
    pub show_format: bool,
    pub attachments: Vec<ComposerAttachment>,
}

impl Default for ComposerState {
    fn default() -> Self {
        Self { body: TextEdit::new("").rich(), show_format: false, attachments: Vec::new() }
    }
}

impl ComposerState {
    pub fn new(initial: impl Into<String>) -> Self {
        Self { body: TextEdit::new(initial.into()).rich(), show_format: false, attachments: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.body.text.trim().is_empty() && self.attachments.is_empty()
    }
}

/// Returns a theme-native [`RichStyle`] matching `p`.
pub fn rich_style(p: Paint) -> RichStyle {
    RichStyle {
        code_fg: Some(p.text()),
        code_bg: mix_srgb(p.spec.bg_card, p.spec.ink, if p.dark() { 0.14 } else { 0.08 }),
        code_block_bg: mix_srgb(p.spec.bg_card, p.spec.ink, if p.dark() { 0.10 } else { 0.05 }),
        link: p.accent(),
        quote_bar: p.spec.accent.alpha(0.60),
        marker: Some(p.muted()),
    }
}

/// Multi-line rich composer card with optional expandable formatting toolbar (`Aa`),
/// removable attachment chips, `⌘↵` keyboard shortcut hint, and submit button.
pub struct Composer<S: 'static> {
    key: String,
    state: ComposerState,
    access: Rc<dyn Fn(&mut S) -> &mut ComposerState>,
    placeholder: String,
    submit_label: String,
    min_height: f32,
    footer: bool,
    on_submit: Option<SubmitCb<S>>,
}

impl<S: 'static> Composer<S> {
    pub fn new(
        key: impl Into<String>,
        state: &ComposerState,
        access: impl Fn(&mut S) -> &mut ComposerState + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            state: state.clone(),
            access: Rc::new(access),
            placeholder: "Write a reply…".to_owned(),
            submit_label: "Send".to_owned(),
            min_height: 76.0,
            footer: true,
            on_submit: None,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn submit_label(mut self, label: impl Into<String>) -> Self {
        self.submit_label = label.into();
        self
    }

    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height;
        self
    }

    pub fn on_submit(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }

    /// Whether the composer carries its own footer (format toggle, shortcut and send button).
    /// A sheet that already ends in Send and Discard wants the editor alone; the shortcut
    /// still sends.
    pub fn footer(mut self, show: bool) -> Self {
        self.footer = show;
        self
    }

    pub fn build(self, p: Paint) -> El {
        let input_key = format!("{}-body", self.key);
        let access_edit = Rc::clone(&self.access);
        let access_toggle = Rc::clone(&self.access);
        let access_edit_key = Rc::clone(&self.access);
        let on_submit_key = self.on_submit.clone();
        let on_submit_btn = self.on_submit.clone();

        let editor = crate::surface::caret(text_input(&self.state.body, p.reading()), p, p.reading())
            .key(input_key.clone())
            .cursor(rune::Cursor::Text)
            .label(self.placeholder.clone())
            .wrap()
            .rich_style(rich_style(p))
            .caret_blink(false)
            .placeholder(self.placeholder, rune_kit::legible_on_all(p.faint(), &[p.spec.bg_card], 4.6))
            .color(p.text())
            .w_full()
            .min_h(self.min_height)
            .px(12.0)
            .py(10.0)
            .on_edit(move |s: &mut S| &mut access_edit(s).body)
            .on_input_key(move |s: &mut S, ev, tx| {
                if (ev.mods.cmd || ev.mods.ctrl) && ev.key == Key::Enter {
                    if let Some(ref cb) = on_submit_key && !access_edit_key(s).is_empty() {
                        cb(s, tx);
                    }
                    true
                } else {
                    false
                }
            });

        // Keep the field texture behind the editor without an idle opacity loop.
        let mut card = surface::apply(col().key(self.key.clone()).w_full(), p, SurfaceLevel::Card, p.m.radii.lg)
            .children(crate::material::overlay(p.spec.material.field, p.hair, p.m.radii.lg))
            .child(editor);

        let strip = self.state.show_format.then(|| format_strip(p, &self.state, &input_key, Rc::clone(&self.access)));
        let fold = col().key("format-fold").w_full().clip_y().children(strip);
        card = card.child(if p.reduced_motion { fold } else { fold.motion(p.spec.motion.disclosure_springs().enter) });

        if !self.state.attachments.is_empty() {
            let mut chips = row().key("attachments").px(12.0).pb(8.0).gap(6.0).flex_wrap();
            for att in &self.state.attachments {
                let id = att.id.clone();
                let access_rm = Rc::clone(&self.access);
                chips = chips.child(
                    AttachmentChip::new(format!("att-{}", att.id), att.filename.clone())
                        .size_label(att.size_label.clone())
                        .on_remove(move |s: &mut S| {
                            access_rm(s).attachments.retain(|a| a.id != id);
                        })
                        .build(p),
                );
            }
            card = card.child(chips);
        }

        if !self.footer {
            return card;
        }

        let fmt_btn = Button::new("Aa")
            .key("toggle-format")
            .size(ButtonSize::Small)
            .tone(if self.state.show_format { ButtonTone::Neutral } else { ButtonTone::GhostMuted })
            .on_press(move |s: &mut S| {
                let st = access_toggle(s);
                st.show_format = !st.show_format;
            })
            .build(p);

        let submit_disabled = self.state.is_empty();
        let mut send_btn = Button::new(self.submit_label)
            .key("composer-submit")
            .size(ButtonSize::Small)
            .tone(ButtonTone::Primary)
            .disabled(submit_disabled);
        if let Some(cb) = on_submit_btn {
            send_btn = send_btn.on_press_tx(move |s: &mut S, tx: &mut Tx| cb(s, tx));
        }

        let cmd_key = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };
        let footer = row()
            .key("composer-footer")
            .w_full()
            .px(10.0)
            .py(8.0)
            .gap(8.0)
            .center_y()
            .border_sides([p.hair.max(0.5), 0.0, 0.0, 0.0], p.spec.border)
            .child(fmt_btn)
            .child(el().grow(1.0))
            .child(surface::mini_caps(p, "send-hint", &[cmd_key, "↵"], 18.0))
            .child(send_btn.build(p));

        card.child(footer)
    }
}

fn format_strip<S: 'static>(
    p: Paint,
    state: &ComposerState,
    body_key: &str,
    access: Rc<dyn Fn(&mut S) -> &mut ComposerState>,
) -> El {
    let cur_block = state.body.active_block();
    let mk_btn = |label: &'static str, active: bool| {
        let name = match label {
            "B" => "Bold", "I" => "Italic", "U" => "Underline", "S" => "Strikethrough",
            "</>" => "Inline code", "Code" => "Code block", other => other,
        };
        p.corner(
            row().h(24.0).min_w(26.0).px(7.0).center(),
            p.m.radii.xs,
        )
        .key(format!("{body_key}-format-{}", if label == "</>" { "inline-code" } else { label }))
        .role("button").label(name).checked(active)
        .focusable(true)
        .focus_ring(crate::interact::ring(p).0, crate::interact::ring_offset(p, 0.0), crate::interact::ring(p).2)
        .fill(if active { mix_srgb(p.spec.bg_card, p.spec.accent, 0.18) } else { Color::TRANSPARENT })
        .hover_fill(p.k.c.hover)
        .child(text(label).font(if active { p.strong() } else { p.tag() }).color(if active { p.accent() } else { p.muted() }))
    };

    let mark_btn = |label: &'static str, mark: Mark| {
        let active = state.body.has_mark(&mark);
        let access = Rc::clone(&access);
        let key = body_key.to_owned();
        mk_btn(label, active).on_press(move |s: &mut S, tx: &mut Tx| {
            access(s).body.toggle_mark(mark.clone());
            tx.focus(key.clone(), false);
        })
    };

    let block_btn = |label: &'static str, block: Block| {
        let active = cur_block.same_kind(block);
        let access = Rc::clone(&access);
        let key = body_key.to_owned();
        mk_btn(label, active).on_press(move |s: &mut S, tx: &mut Tx| {
            access(s).body.toggle_block(block);
            tx.focus(key.clone(), false);
        })
    };

    row()
        .key("format-strip")
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(3.0)
        .center_y()
        .border_sides([p.hair.max(0.5), 0.0, 0.0, 0.0], p.spec.border)
        .child(mark_btn("B", Mark::Bold))
        .child(mark_btn("I", Mark::Italic))
        .child(mark_btn("U", Mark::Underline))
        .child(mark_btn("S", Mark::Strike))
        .child(mark_btn("</>", Mark::Code))
        .child(el().w(1.0).h(14.0).mx(4.0).fill(p.spec.border))
        .child(block_btn("List", Block::Bullet(0)))
        .child(block_btn("Quote", Block::Quote))
        .child(block_btn("Code", Block::Code))
}
