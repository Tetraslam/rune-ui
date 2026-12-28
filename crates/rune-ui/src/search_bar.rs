//! Expandable or persistent toolbar search & filter bar with `/` shortcut hint, clear control,
//! and optional filter syntax hint strip.

use std::rc::Rc;

use rune::{El, Key, TextEdit, Tx, icon, row, text, text_input};

use crate::icons;
use crate::surface;
use crate::theme::Paint;

/// Host-owned state for a [`SearchBar`].
#[derive(Clone, Debug, Default)]
pub struct SearchBarState {
    pub open: bool,
    pub edit: TextEdit,
}

impl SearchBarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn query(&self) -> &str {
        self.edit.text.trim()
    }

    pub fn is_active(&self) -> bool {
        self.open || !self.edit.text.is_empty()
    }

    pub fn open_and_focus(&mut self, input_key: &str, tx: &mut Tx) {
        self.open = true;
        tx.focus_when_shown(input_key.to_owned(), false);
    }

    pub fn clear_and_close(&mut self, tx: &mut Tx) {
        self.open = false;
        self.edit = TextEdit::new("");
        tx.blur();
    }
}

type ChangeCb<S> = Rc<dyn Fn(&mut S, &str)>;

/// Toolbar search bar: collapses to a compact trigger pill with `/` hint when idle, expands to
/// an editable field on click or `/`, clears on Escape, and commits on Enter.
pub struct SearchBar<S: 'static> {
    key: String,
    state: SearchBarState,
    access: Rc<dyn Fn(&mut S) -> &mut SearchBarState>,
    placeholder: String,
    syntax_hint: Option<String>,
    width: f32,
    always_open: bool,
    shortcut_hint: &'static str,
    on_change: Option<ChangeCb<S>>,
}

impl<S: 'static> SearchBar<S> {
    pub fn new(
        key: impl Into<String>,
        state: &SearchBarState,
        access: impl Fn(&mut S) -> &mut SearchBarState + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            state: state.clone(),
            access: Rc::new(access),
            placeholder: "Search…".to_owned(),
            syntax_hint: None,
            width: 210.0,
            always_open: false,
            shortcut_hint: "/",
            on_change: None,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn syntax_hint(mut self, hint: impl Into<String>) -> Self {
        self.syntax_hint = Some(hint.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn always_open(mut self, always: bool) -> Self {
        self.always_open = always;
        self
    }

    pub fn shortcut_hint(mut self, key: &'static str) -> Self {
        self.shortcut_hint = key;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn build(self, p: Paint) -> El {
        let input_key = format!("{}-input", self.key);
        let active = self.always_open || self.state.is_active();
        let access_focus = Rc::clone(&self.access);
        let access_open = Rc::clone(&self.access);
        let access_edit = Rc::clone(&self.access);
        let access_key = Rc::clone(&self.access);
        let access_clear = Rc::clone(&self.access);
        let access_change = Rc::clone(&self.access);
        let on_change_edit = self.on_change.clone();
        let on_change_esc = self.on_change.clone();
        let on_change_clear = self.on_change.clone();

        if active {
            let has_text = !self.state.edit.text.is_empty();
            let mut input_row = surface::control_field(
                row().key(self.key.clone()).w(self.width).min_w(110.0).shrink().h(30.0).px(9.0).gap(7.0).center_y(),
                p,
                p.m.radii.md,
                self.state.edit.focused,
            )
            .children(crate::input::leading_icon(p, &icons::SEARCH, p.muted()))
            .child(
                crate::surface::caret(text_input(&self.state.edit, p.row_title()), p, p.row_title())
                    .key(input_key.clone())
                    .cursor(rune::Cursor::Text)
                    .single_line()
                    .h(28.0)
                    .align_y(rune::Align::Center)
                    .label(self.placeholder.clone())
                    .placeholder(self.syntax_hint.filter(|_| self.state.open).unwrap_or(self.placeholder), p.faint())
                    .on_focus_change(move |s: &mut S, focused, _| access_focus(s).open = focused)
                    .color(p.text())
                    .grow(1.0)
                    .min_w(0.0)
                    .on_edit(move |s: &mut S| &mut access_edit(s).edit)
                    .on_input_change(move |s: &mut S, _| {
                        let q = access_change(s).query().to_owned();
                        if let Some(ref cb) = on_change_edit {
                            cb(s, &q);
                        }
                    })
                    .on_input_key(move |s: &mut S, ev, tx| match ev.key {
                        Key::Escape => {
                            access_key(s).clear_and_close(tx);
                            if let Some(ref cb) = on_change_esc {
                                cb(s, "");
                            }
                            true
                        }
                        Key::Enter => {
                            access_key(s).open = false;
                            tx.blur();
                            true
                        }
                        _ => false,
                    }),
            );

            if !has_text && !self.state.edit.focused && !self.shortcut_hint.is_empty() {
                let fade = if crate::ornament::glides(p) {
                    rune::Transition::opacity().springs(crate::motion::REDUCED)
                } else {
                    rune::Transition::none()
                };
                let hint = surface::mini_caps(p, "search-hint", &[self.shortcut_hint], 18.0)
                    .cursor(rune::Cursor::Pointer)
                    .transition(fade)
                    .on_press(move |s: &mut S, tx: &mut Tx| {
                        access_open(s).open_and_focus(&input_key, tx);
                    });
                input_row = input_row.child(hint);
            } else if has_text {
                input_row = input_row.child(
                    p.corner(row().key("search-clear").size(24.0, 24.0).center(), p.m.radii.xs)
                        .role("button")
                        .label("Clear search")
                        .cursor(rune::Cursor::Pointer)
                        .focusable(true)
                        .hover_fill(p.k.c.hover)
                        .on_press(move |s: &mut S, tx: &mut Tx| {
                            access_clear(s).clear_and_close(tx);
                            if let Some(ref cb) = on_change_clear {
                                cb(s, "");
                            }
                        })
                        .child(icon(&icons::CLOSE, 11.0).color(p.muted()).a11y_hidden()),
                );
            }
            input_row
        } else {
            let focus_key = input_key.clone();
            surface::control_field(
                row().key(self.key.clone()).w(self.width).min_w(110.0).shrink().h(30.0).px(9.0).gap(7.0).center_y(),
                p,
                p.m.radii.md,
                false,
            )
            .role("button").cursor(rune::Cursor::Pointer).label(self.placeholder.clone()).focusable(true).hover_fill(p.k.c.hover)
            .focus_ring(crate::interact::ring(p).0, crate::interact::ring_offset(p, 0.0), crate::interact::ring(p).2)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                access_open(s).open_and_focus(&focus_key, tx);
            })
            .children(crate::input::leading_icon(p, &icons::SEARCH, p.faint()))
            .child(text(self.placeholder).key("search-label").font(p.description()).color(p.muted()).grow(1.0).truncate())
            .child(surface::mini_caps(p, "search-hint", &[self.shortcut_hint], 18.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Density;
    use rune::{App, AppSpec, Cx, Env, col};

    #[test]
    fn computah_omits_leading_glyphs() {
        for dark in [false, true] {
            let p = Paint::themed(crate::DirectionTheme::Computah, dark, Density::Standard, 1.);
            assert!(crate::input::leading_icon(p, &icons::REPLY, p.muted()).is_none());
            for open in [true, false] {
                let bar = SearchBar::new("search", &SearchBarState::new(), |s| s)
                    .always_open(open).build(p);
                assert!(bar.children.iter().all(|c| c.vis.icon.is_none()));
            }
        }
    }

    #[test]
    fn persistent_hint_tracks_focus_and_text() {
        let view = |s: &SearchBarState, _: &mut Cx<SearchBarState>| {
            let p = Paint::new(false, Density::Standard, 1.0).with_reduced_motion(true);
            col().instant_changes().child(SearchBar::new("search", s, |s| s).always_open(true).build(p))
        };
        let spec = AppSpec::new("search", (300.0, 100.0), SearchBarState::default, view);
        let mut rt = App::new(spec).headless_runtime((300.0, 100.0), Env::new(false, 1.0));
        rt.frame(0.0);
        assert!(rt.find("search-hint").is_some_and(|(x, _)| x > 180.0));
        rt.click("search-input");
        rt.frame(0.0);
        assert!(rt.find("search-hint").is_none());
        rt.key(rune::KeyEvent { key: Key::Text("a".into()), mods: rune::Mods::default() });
        rt.frame(0.0);
        assert!(rt.presented("search-input").unwrap().0[3] >= 28.);
        let [_, _, w, h] = rt.presented("search-clear").unwrap().0;
        assert!(w >= 24. && h >= 24.);
        assert!(rt.elements().iter().any(|e| e.role == "button" && e.label.as_deref() == Some("Clear search")));
        rt.click("search-clear");
        rt.frame(0.0);
        assert!(rt.find("search-hint").is_some());
    }
}
