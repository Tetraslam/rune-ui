//! Local, single-line edits. Keep these controllers in application state.
use crate::{Badge, Paint, interact, surface};
use rune::{El, Key, TextEdit, Tx, row, text, text_input};
use std::rc::Rc;

pub struct InlineEdit {
    pub value: String,
    draft: TextEdit,
    editing: bool,
}
impl InlineEdit {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            draft: TextEdit::new(""),
            editing: false,
        }
    }
    pub fn is_editing(&self) -> bool {
        self.editing
    }
    /// Select the current value for replacement. Request focus with
    /// `tx.focus_when_shown(format!("{key}-input"), true)` in the same action.
    pub fn begin(&mut self) {
        self.draft = TextEdit::new(&self.value);
        self.draft.anchor = 0;
        self.draft.focus = self.value.len();
        self.editing = true
    }
    fn finish(&mut self, commit: bool) -> Option<String> {
        if !std::mem::take(&mut self.editing) || !commit || self.value == self.draft.text {
            return None;
        }
        self.value.clone_from(&self.draft.text);
        Some(self.value.clone())
    }
    pub fn build<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        label: &str,
        access: fn(&mut S) -> &mut Self,
    ) -> El {
        self.on_commit(p, key, label, access, |_, _| {})
    }
    /// The callback fires once per changed value. Blur never steals the new target's focus.
    pub fn on_commit<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        label: &str,
        access: fn(&mut S) -> &mut Self,
        commit: impl Fn(&mut S, String) + 'static,
    ) -> El {
        let id = key.to_owned();
        let input = format!("{key}-input");
        let base = row().w_full().center_y().h(32.).px(6.);
        if !self.editing {
            let begin = move |s: &mut S, tx: &mut Tx| {
                access(s).begin();
                tx.focus_when_shown(input.clone(), true)
            };
            return interact::focus_ring(
                base.key(id)
                    .label(format!("{label}: {}", self.value))
                    .focusable(true)
                    .hover_fill(p.k.c.hover)
                    .radius(p.round(4.)),
                p,
                1.,
            )
            .child(
                text(&self.value)
                    .font(p.strong())
                    .color(p.text())
                    .truncate()
                    .a11y_hidden(),
            )
            .on_press(begin.clone())
            .on_key(move |s: &mut S, e, tx| {
                if e.key != Key::Enter {
                    return false;
                }
                begin(s, tx);
                true
            });
        }
        let commit = Rc::new(commit);
        let blur = commit.clone();
        surface::control_field(base, p, p.m.radii.sm, true).child(
            text_input(&self.draft, p.strong())
                .key(input)
                .label(label.to_owned())
                .single_line()
                .color(p.text())
                .grow(1.)
                .min_w(0.)
                .on_edit(move |s: &mut S| &mut access(s).draft)
                .on_input_key(move |s: &mut S, e, tx| {
                    if !matches!(e.key, Key::Escape | Key::Enter) {
                        return false;
                    }
                    if let Some(v) = access(s).finish(e.key == Key::Enter) {
                        commit(s, v)
                    }
                    tx.focus_when_shown(id.clone(), true);
                    true
                })
                .on_focus_change(move |s: &mut S, on, _| {
                    if !on && let Some(v) = access(s).finish(true) {
                        blur(s, v)
                    }
                }),
        )
    }
}

pub struct TagInput {
    pub tags: Vec<String>,
    draft: TextEdit,
}
impl Default for TagInput {
    fn default() -> Self {
        Self {
            tags: vec![],
            draft: TextEdit::new(""),
        }
    }
}
impl TagInput {
    pub fn new(tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut st = Self::default();
        for tag in tags {
            st.add(&tag.into())
        }
        st
    }
    fn add(&mut self, s: &str) {
        let s = s.trim();
        if !s.is_empty() && !self.tags.iter().any(|t| t == s) {
            self.tags.push(s.to_owned())
        }
    }
    // Also split paste and IME commits. Leave the last unfinished token editable.
    fn tokenize(&mut self, all: bool) {
        if !all && !self.draft.text.contains(',') {
            return;
        }
        let text = std::mem::take(&mut self.draft.text);
        let mut parts = text.split(',');
        let rest = if all {
            ""
        } else {
            parts.next_back().unwrap_or_default()
        };
        for part in parts {
            self.add(part)
        }
        self.draft = TextEdit::new(rest);
        self.draft.focus = rest.len();
        self.draft.anchor = rest.len();
    }
    pub fn build<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        label: &str,
        access: fn(&mut S) -> &mut Self,
    ) -> El {
        let mut field = row()
            .key(format!("{key}-field"))
            .w_full()
            .flex_wrap()
            .center_y()
            .padding(5.)
            .gap(5.);
        for tag in &self.tags {
            let token = tag.clone();
            let id = key.to_owned();
            let remove = move |s: &mut S, tx: &mut Tx| {
                access(s).tags.retain(|t| *t != token);
                tx.focus(id.clone(), true)
            };
            let name = format!("{key}-{tag}");
            use crate::theme::BadgeStyle;
            let chip = match p.spec.idiom.badge {
                BadgeStyle::Bracket => row().key(name).center_y()
                    .child(text(format!("[{}", tag.to_uppercase())).font(p.tag()).color(p.text()).nowrap())
                    .child(row().key("remove").role("button").label(format!("Remove {tag}"))
                        .size(24., 24.).center().hover_fill(p.k.c.hover).on_press(remove)
                        .child(text("×]").font(p.tag()).color(p.text()).nowrap().a11y_hidden())),
                style => {
                    let chip = Badge::new(tag).key(name).on_remove(remove).build(p);
                    if matches!(style, BadgeStyle::Dot | BadgeStyle::Plain) {
                        p.corner(chip.h(26.).pl(7.).pr(2.), p.m.radii.sm)
                            .fill(crate::color::mix_srgb(p.spec.bg_control, p.text(), 0.06))
                            .border(p.hair, p.spec.border_strong)
                    } else { chip }
                }
            };
            field = field.child(chip.label(format!("Remove {tag}")))
        }
        let input = text_input(&self.draft, p.row_title())
            .key(key.to_owned())
            .label(label.to_owned())
            .color(p.text())
            .single_line()
            .grow(1.)
            .min_w(if self.draft.text.is_empty() { 24. } else { 72. })
            .h(24.)
            .on_edit(move |s: &mut S| &mut access(s).draft)
            .on_input_change(move |s: &mut S, _| access(s).tokenize(false))
            .on_input_key(move |s: &mut S, e, _| {
                let st = access(s);
                match &e.key {
                    Key::Enter if !st.draft.text.is_empty() => st.tokenize(true),
                    Key::Backspace if st.draft.text.is_empty() => return st.tags.pop().is_some(),
                    _ => return false,
                }
                true
            });
        surface::control_field(
            field.child(interact::focus_ring(input, p, 0.)),
            p,
            p.m.radii.sm,
            false,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, KeyEvent, Mods, Runtime};
    fn key(key: Key) -> KeyEvent {
        KeyEvent {
            key,
            mods: Mods::default(),
        }
    }
    type Model = (InlineEdit, usize, TagInput);
    #[test]
    fn empty_tag_draft_shares_the_chip_line() {
        use crate::DirectionTheme::*;
        for theme in [IlluminatedManuscript, Lens, RisographZine] {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, crate::Density::Standard, 1.25);
                let mut rt = Runtime::new(
                    (TagInput::new(["vulkan", "a11y", "perf"]), p),
                    |s, _| rune::col().w(312.).child(s.0.build(s.1, "tags", "Labels", |s: &mut (TagInput, Paint)| &mut s.0)),
                    (312., 120.), Env::new(dark, 1.25),
                );
                rt.frame(0.);
                let [x, y, w, h] = rt.presented("tags").unwrap().0;
                let [left, top, _, height] = rt.presented("tags-vulkan").unwrap().0;
                assert!((y + h / 2. - top - height / 2.).abs() < 1., "{theme:?} {dark}");
                assert!(x > left && w >= 23.);
            }
        }
    }
    fn mount() -> Runtime<Model> {
        let mut rt = Runtime::new(
            (InlineEdit::new("Before"), 0, TagInput::default()),
            |s, _| {
                let p = Paint::new(false, crate::Density::Standard, 1.);
                rune::col()
                    .w_full()
                    .child(s.0.on_commit(
                        p,
                        "title",
                        "Title",
                        |s: &mut Model| &mut s.0,
                        |s, _| s.1 += 1,
                    ))
                    .child(s.2.build(p, "tags", "Tags", |s: &mut Model| &mut s.2))
            },
            (420., 200.),
            Env::new(false, 1.),
        );
        rt.frame(0.);
        rt
    }
    #[test]
    fn external_rename() {
        let mut rt = mount();
        rt.update(|s, tx| {
            s.0.begin();
            tx.focus_when_shown("title-input", true);
        });
        rt.frame(0.01);
        rt.key(key(Key::Text("New".into())));
        rt.key(key(Key::Enter));
        rt.frame(0.02);
        assert_eq!(rt.state.0.value, "New");
        assert_eq!(rt.state.1, 1);
    }
    #[test]
    fn rename_and_revert() {
        let mut rt = mount();
        rt.click("title");
        rt.frame(0.02);
        rt.frame(0.02);
        for (i, k) in [Key::Escape, Key::Enter].into_iter().enumerate() {
            if i == 1 {
                rt.key(key(Key::Enter));
                rt.frame(0.02);
                rt.frame(0.02);
            }
            assert!(rt.state.0.is_editing());
            rt.key(key(Key::Text("After".into())));
            rt.frame(0.02);
            rt.key(key(k));
            rt.frame(0.02);
            rt.frame(0.02);
            assert_eq!(rt.state.1, i);
            assert_eq!(rt.state.0.value, ["Before", "After"][i]);
            assert_eq!(rt.presented_focus_key(), Some("title"));
        }
        rt.click("title");
        rt.frame(0.02);
        rt.frame(0.02);
        rt.key(key(Key::Text("Blur".into())));
        rt.frame(0.02);
        rt.click("tags");
        rt.frame(0.02);
        rt.frame(0.02);
        assert_eq!(rt.state.0.value, "Blur");
        assert_eq!(rt.state.1, 2);
        assert_eq!(rt.presented_focus_key(), Some("tags"));
    }
    #[test]
    fn comma_keeps_unfinished_token_and_deduplicates() {
        let mut st = TagInput::new(["alpha", " alpha ", ""]);
        st.draft = TextEdit::new("alpha,,β, tea");
        st.tokenize(false);
        assert_eq!(st.tags, ["alpha", "β"]);
        assert_eq!(st.draft.text, " tea");
        st.tokenize(true);
        assert_eq!(st.tags, ["alpha", "β", "tea"]);
    }
    #[test]
    fn tokens() {
        let mut rt = mount();
        rt.click("tags");
        rt.frame(0.02);
        for k in [
            Key::Text("one, two,one,three".into()),
            Key::Enter,
            Key::Backspace,
        ] {
            rt.key(key(k));
            rt.frame(0.02);
        }
        assert_eq!(rt.state.2.tags, ["one", "two"]);
        rt.click("remove");
        rt.frame(0.02);
        assert_eq!(rt.state.2.tags.len(), 1);
    }
}
