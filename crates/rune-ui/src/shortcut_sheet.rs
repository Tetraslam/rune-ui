//! A keyboard reference backed by the same registry that dispatches shortcuts.
use crate::{ModalPanel, ModalWidth, Paint, behaviors::CommandRegistry, ornament, surface};
use rune::{El, Tx, col, row, text};

struct Section {
    title: String,
    bindings: Vec<(Vec<String>, String)>,
}

/// Each section forms one column. Narrow panels wrap whole columns, never individual keycaps.
pub struct ShortcutSheet {
    panel: ModalPanel,
    sections: Vec<Section>,
}

impl ShortcutSheet {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            panel: ModalPanel::new(key, title, ModalWidth::Wide),
            sections: Vec::new(),
        }
    }

    pub fn close_button_tx<S: 'static>(
        mut self,
        close: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> Self {
        self.panel = self.panel.close_button_tx(close);
        self
    }

    pub fn from_registry<I>(self, commands: &CommandRegistry<I>, title: &str) -> Self {
        self.add(
            title,
            commands.available(Default::default()).map(|cmd| {
                (
                    cmd.keycaps()
                        .into_iter()
                        .flatten()
                        .map(str::to_owned)
                        .collect(),
                    cmd.label.to_owned(),
                )
            }),
        )
    }

    pub fn section(self, title: &str, bindings: &[(&[&str], &str)]) -> Self {
        self.add(
            title,
            bindings.iter().map(|&(caps, label)| {
                (
                    caps.iter().map(|k| k.to_string()).collect(),
                    label.to_owned(),
                )
            }),
        )
    }

    fn add(mut self, title: &str, bindings: impl Iterator<Item = (Vec<String>, String)>) -> Self {
        let bindings: Vec<_> = bindings.collect();
        if !bindings.is_empty() {
            self.sections.push(Section {
                title: title.into(),
                bindings,
            });
        }
        self
    }

    pub fn build(self, p: Paint) -> El {
        let mut body = row()
            .key("shortcut-columns")
            .w_full()
            .px(p.m.row_px)
            .gap(18.)
            .items_start()
            .flex_wrap();
        for (i, section) in self.sections.into_iter().enumerate() {
            let mut column = col()
                .key(format!("shortcut-group-{i}"))
                .w(164.)
                .grow(1.)
                .shrink()
                .min_w(0.)
                .gap(2.)
                .child(ornament::section_label(p, "section-label", &section.title, 3).mb(6.));
            for (j, (keys, what)) in section.bindings.into_iter().enumerate() {
                column = column.child(
                    row()
                        .key(format!("shortcut-{i}-{j}"))
                        .w_full()
                        .min_h(26.)
                        .gap(8.)
                        .center_y()
                        .role("group")
                        .label(format!("{what}, {}", keys.join(" ")))
                        .child(
                            text(what)
                                .key("description")
                                .truncate()
                                .font(p.row_title())
                                .color(p.text())
                                .grow(1.)
                                .shrink()
                                .min_w(0.)
                                .a11y_hidden(),
                        )
                        .child(surface::mini_caps(p, "caps", &keys, 18.)),
                );
            }
            body = body.child(column);
        }
        self.panel.body(body).build(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::behaviors::{Command, Stroke};
    use rune::{App, AppSpec, Cx, Env};

    #[test]
    fn reference_combines_registered_chords_and_static_keys() {
        let size = (900., 600.);
        let spec = AppSpec::new(
            "keys",
            size,
            || (),
            |_: &(), cx: &mut Cx<()>| {
                let mut commands = CommandRegistry::default();
                commands
                    .register(Command::new(
                        1,
                        "Inbox",
                        [Stroke::plain("G"), Stroke::plain("I")],
                    ))
                    .unwrap();
                ShortcutSheet::new("keys", "Keys")
                    .from_registry(&commands, "Go to")
                    .section("Mail", &[(&["Ctrl", "K"], "Search the entire workspace including every archived message and attachment")])
                    .build(Paint::from_cx(cx, Some(false), crate::Density::Standard))
            },
        );
        let mut rt = App::new(spec).headless_runtime(size, Env::new(false, 1.));
        rt.frame(0.);
        for label in [
            "Inbox, G I",
            "Search the entire workspace including every archived message and attachment, Ctrl K",
        ] {
            assert!(
                rt.elements()
                    .iter()
                    .any(|e| e.label.as_deref() == Some(label))
            );
        }
        let [x, _, w, _] = rt.presented("shortcut-1-0/description").unwrap().0;
        let [caps, _, _, _] = rt.presented("shortcut-1-0/caps").unwrap().0;
        assert!(x + w + 8. <= caps);
        assert!(rt.find("shortcut-group-1").unwrap().0 > rt.find("shortcut-group-0").unwrap().0);
    }
}
