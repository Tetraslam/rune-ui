//! Settings keyboard navigation. The focused control is the cursor: Tab, pointer
//! focus, picker dismissal and arrow navigation never maintain competing indices.
use crate::{Paint, SettingEntry, SettingsSearch, SettingsSearchState};
use rune::{El, Key, KeyEvent, Tx, el};
use std::rc::Rc;

#[derive(Default)]
pub struct SettingsNav {
    pub search: SettingsSearchState,
    return_row: Option<String>,
}

/// A visible row and (optionally) the specific child that should take focus.
/// The default is Rune's first focusable descendant or the row itself.
struct Stop {
    entry: SettingEntry,
    control: Option<String>,
}

impl Stop {
    fn land(&self, tx: &mut Tx) {
        let row = &self.entry.row_key;
        if let Some(key) = &self.control {
            tx.focus_in(row, key, true);
        } else {
            tx.focus(row, true);
        }
        tx.scroll_into_view(row);
    }
}

/// Register enabled rows in display order, then put [`SettingsKeys::build`]'s
/// search field in the header. Mount only on the active page. Buttons, switches
/// and pickers retain their own Enter/Space handlers and accessible focus rings.
pub struct SettingsKeys<'a, S> {
    nav: &'a SettingsNav,
    access: fn(&mut S) -> &mut SettingsNav,
    stops: Vec<Stop>,
}

impl SettingsNav {
    pub fn keys<S>(&self, access: fn(&mut S) -> &mut Self) -> SettingsKeys<'_, S> {
        SettingsKeys {
            nav: self,
            access,
            stops: Vec::new(),
        }
    }
}

impl<S: 'static> SettingsKeys<'_, S> {
    pub fn row(&mut self, entry: SettingEntry) {
        self.stops.push(Stop { entry, control: None });
    }

    pub fn control(&mut self, entry: SettingEntry, key: impl Into<String>) {
        self.stops.push(Stop {
            entry,
            control: Some(key.into()),
        });
    }

    /// Install a sibling key layer before focused widgets handle arrows. Return
    /// false from `step` to defer horizontal keys to the native control.
    pub fn build(
        self,
        p: Paint,
        layer: &mut Vec<El>,
        enabled: bool,
        step: impl Fn(&mut S, &str, isize, &mut Tx) -> bool + 'static,
    ) -> El {
        let access = self.access;
        let entries = self.stops.iter().map(|stop| stop.entry.clone()).collect();
        let stops = Rc::new(self.stops);
        let jumps = Rc::clone(&stops);
        let mut bar = SettingsSearch::new(
            "settings-search",
            &self.nav.search,
            entries,
            move |s| &mut access(s).search,
            move |_, _, row, tx| {
                if let Some(stop) = jumps.iter().find(|stop| stop.entry.row_key == row) {
                    stop.land(tx);
                }
            },
        )
        .placeholder("Search settings")
        .fluid(130., 230.)
        .build(p, layer);
        // The kit wraps its editable node in a non-focusable field. Expose the
        // combobox on the editor, without creating a second tab stop.
        fn editor(node: &mut El, active: bool) {
            match node.key_ref() {
                Some("settings-search-input") => *node = std::mem::replace(node, el()).role("group"),
                Some("input") => {
                    *node = std::mem::replace(node, el())
                        .min_h(24.)
                        .align_y(rune::Align::Center)
                        .cursor(rune::Cursor::Text)
                        .role("combobox")
                        .label("Search settings")
                        .expanded(active);
                    if active {
                        *node = std::mem::replace(node, el()).controls("settings-search-results");
                    }
                }
                _ => {}
            }
            for child in &mut node.children {
                editor(child, active);
            }
        }
        editor(&mut bar, self.nav.search.is_active());
        if enabled {
            layer.push(
                el().key("settings-keys")
                    .absolute(0., 0.)
                    .key_layer(move |s: &mut S, ev: &KeyEvent, tx| {
                        if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.shift {
                            return false;
                        }
                        let nav = access(s);
                        if ev.key == Key::Escape && (tx.focus_within("settings-search") || nav.search.is_active()) {
                            nav.search.clear();
                            let previous = stops
                                .iter()
                                .find(|stop| Some(&stop.entry.row_key) == nav.return_row.as_ref());
                            if let Some(stop) = previous.or(stops.first()) {
                                stop.land(tx);
                            } else {
                                tx.blur();
                            }
                            return true;
                        }
                        if tx.text_focused() {
                            return false;
                        }
                        let current = stops.iter().position(|stop| tx.focus_within(&stop.entry.row_key));
                        let key = match &ev.key {
                            Key::Up => "k",
                            Key::Down => "j",
                            Key::Left => "h",
                            Key::Right => "l",
                            Key::Text(t) => t.as_str(),
                            _ => return false,
                        };
                        match key {
                            "/" => {
                                nav.return_row = current.map(|i| stops[i].entry.row_key.clone());
                                tx.focus("settings-search-input", true);
                            }
                            "j" | "k" if !stops.is_empty() => {
                                let last = stops.len() - 1;
                                let next = if key == "j" {
                                    current.map_or(0, |i| (i + 1).min(last))
                                } else {
                                    current.map_or(last, |i| i.saturating_sub(1))
                                };
                                stops[next].land(tx);
                            }
                            "h" | "l" => {
                                let Some(at) = current else { return false };
                                return step(s, &stops[at].entry.row_key, if key == "l" { 1 } else { -1 }, tx);
                            }
                            _ => return false,
                        }
                        true
                    }),
            );
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Density, DirectionTheme, SettingsRow};
    use rune::{Cx, Env, Mods, Runtime, col};

    #[derive(Default)]
    struct Host {
        theme: DirectionTheme,
        nav: SettingsNav,
        on: bool,
        opened: bool,
        choice: isize,
    }

    #[test]
    fn settings_keys_drive_the_real_controls_and_return_from_search() {
        for theme in DirectionTheme::ALL {
            let mut rt = Runtime::new(
                Host { theme, ..Host::default() },
                move |s, _: &mut Cx<Host>| {
                    let p = Paint::themed(s.theme, false, Density::Standard, 1.);
                    let mut layer = Vec::new();
                    let mut keys = s.nav.keys(|s: &mut Host| &mut s.nav);
                    keys.row(SettingEntry::new("general", "General", "sync", "Sync"));
                    keys.row(SettingEntry::new("general", "General", "more", "Frequency"));
                    let bar = keys.build(p, &mut layer, true, |s, row, by, _| {
                        if row != "more" {
                            return false;
                        }
                        s.choice += by;
                        true
                    });
                    let sync = SettingsRow::new("sync", "Sync")
                        .switch(s.on, |s: &mut Host, on| s.on = on)
                        .build(p);
                    let more = SettingsRow::new("more", "Frequency")
                        .link(|s: &mut Host, _| s.opened = true)
                        .build(p);
                    rune_kit::root(col().child(bar).child(sync).child(more), layer)
                },
                (480., 300.),
                Env::new(false, 1.),
            );
            rt.frame(0.);
            let press = |rt: &mut Runtime<Host>, key| {
                rt.key(KeyEvent { key, mods: Mods::NONE });
                rt.frame(0.01);
            };
            press(&mut rt, Key::Down);
            press(&mut rt, Key::Text(" ".into()));
            assert!(rt.state.on, "{theme:?}");
            press(&mut rt, Key::Down);
            press(&mut rt, Key::Right);
            assert_eq!(rt.state.choice, 1);
            press(&mut rt, Key::Text("/".into()));
            press(&mut rt, Key::Text("j".into()));
            assert_eq!(rt.state.nav.search.query().text, "j");
            press(&mut rt, Key::Escape);
            assert_eq!(rt.presented_focus_key(), Some("more"));
            press(&mut rt, Key::Enter);
            assert!(rt.state.opened);
        }
    }
}
