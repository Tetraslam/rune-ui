//! A session-local reading desk. File handles stay local, including virtual files.
#![forbid(unsafe_code)]
mod essay;
mod intake;
use intake::Lab;
use rune::{AppSpec, Cx, El, Key, KeyEvent, TextStyle, Tx, col, row, text};
use rune_ui::{
    AppFrame, Button, ButtonSize, ButtonTone, ComposerState, DirectionTheme, NavItem, Paint,
    PaletteItem, SidebarSection, TagInput, TreeView, WorkspaceState, fonts, icons, lens,
    popover::HoverPath,
    reactive_field,
    tree::{Node, TreeModel},
};

type Entry = (&'static str, &'static str, &'static str);
const DOCUMENTS: &[Entry] = &[
    ("Essays", "essay", "The price of a bit"),
    ("Field notes", "notes", "Reading journal"),
    ("Datasets", "curve", "context-length.csv"),
];
const SHADERS: &[Entry] = &[
    ("Shaders", "intake", "Bayer warp"),
    ("Shaders", "ink", "Ink reveal"),
    ("Shaders", "optical", "Optical specular"),
];

fn index() -> impl Iterator<Item = Entry> {
    DOCUMENTS.iter().chain(SHADERS).copied()
}

pub struct Folio {
    ws: WorkspaceState,
    tree: TreeModel<Node>,
    page: &'static str,
    path: HoverPath,
    tags: TagInput,
    sample: Option<usize>,
    journal: ComposerState,
    lab: Lab,
}
impl Default for Folio {
    fn default() -> Self {
        let mut tree = TreeModel::new().key("vault");
        for (group, id, name) in index() {
            if !tree.contains(group) {
                tree.insert_branch(None, group, Node::new(group));
            }
            tree.insert(Some(group), id, Node::new(name));
        }
        tree.expand_all();
        tree.select("essay");
        Self {
            tree,
            ws: WorkspaceState::from_env(DirectionTheme::TufteDataInk, false),
            page: "essay",
            tags: TagInput::default(),
            path: HoverPath::default().open_delay(0.),
            sample: None,
            journal: ComposerState::default(),
            lab: Lab::default(),
        }
    }
}
impl Folio {
    fn go(&mut self, id: &str) {
        if let Some((_, page, _)) = index().find(|item| item.1 == id) {
            self.tree.expand_to(page);
            self.tree.select(page);
            self.path.close_from(0);
            self.page = page;
            self.lab.motion = Default::default();
        }
    }
}
// AppFrame currently accepts only flat NavItems. Keep the native tree's arrow keys,
// expansion and virtual viewport in the shell's navigation slot.
fn append(node: &mut El, key: &str, item: &mut Option<El>) -> bool {
    if node.key_ref() == Some(key) {
        node.extend_children(item.take());
        return true;
    }
    for child in &mut node.children {
        if append(child, key, item) {
            node.flags.propagate_from(child.flags);
            return true;
        }
    }
    false
}
fn navigation(s: &Folio, compact: bool) -> SidebarSection {
    let primary = if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl"
    };
    let mut section = SidebarSection::new("files", "").item(
        NavItem::new("search", &icons::SEARCH, "Find")
            .utility(true)
            .shortcut(&[primary, "K"])
            .on_press(|s: &mut Folio| s.ws.palette.open()),
    );
    if compact {
        for (_, id, name) in index() {
            section = section.item(
                NavItem::new(id, &icons::FILE, name)
                    .selected(s.page == id)
                    .on_press(move |s: &mut Folio| s.go(id)),
            );
        }
    }
    section
}
fn footer(s: &Folio, p: Paint) -> El {
    let name = if s.ws.sidebar.width < 215. {
        ""
    } else {
        s.ws.theme.label()
    };
    let (icon, mode) = if p.dark() {
        (&icons::SUN, "Light mode")
    } else {
        (&icons::MOON, "Dark mode")
    };
    row()
        .center_y()
        .child(
            Button::new(name)
                .key("direction")
                .label("Change theme")
                .icon(&icons::PALETTE)
                .tone(ButtonTone::GhostMuted)
                .size(ButtonSize::Small)
                .on_press_tx(|s: &mut Folio, tx| {
                    s.ws.palette.open();
                    s.ws.run_builtin("direction", tx);
                })
                .build(p),
        )
        .child(rune::el().grow(1.))
        .child(
            Button::icon_only("mode", icon, mode)
                .tone(ButtonTone::GhostMuted)
                .on_press_tx(|s: &mut Folio, tx| s.ws.toggle_dark(tx))
                .build(p),
        )
}
fn title(p: Paint, copy: &str, size: f32) -> El {
    text(copy)
        .font(TextStyle {
            size,
            line_height: size * 1.12,
            tracking: -size * 0.035,
            ..p.headline()
        })
        .color(p.text())
        .wrap()
}
fn label(p: Paint, copy: &str) -> El {
    text(p.format_label(copy)).font(p.label()).color(p.accent())
}
fn view(s: &Folio, cx: &mut Cx<Folio>) -> El {
    let p = s.ws.paint(cx);
    let sidebar = &s.ws.sidebar;
    let room = cx.window_size().0
        - if !p.layout.compact_nav && sidebar.open {
            sidebar.width
        } else {
            0.
        };
    let mut layers = vec![];
    let body = match s.page {
        "essay" | "notes" | "curve" => essay::view(s, p, room, cx, &mut layers),
        _ => intake::view(s, p, cx.renderer_kind(), room, &mut layers),
    };
    let items = index()
        .take_while(|_| s.ws.palette.is_open())
        .map(|(group, id, name)| PaletteItem::new(id, name, group))
        .collect();
    let mut frame = AppFrame::new("Folio", s, lens!(Folio => ws), body)
        .header_idiomatic()
        .fill_body(true)
        .nav_sections([navigation(s, p.layout.compact_nav)])
        .commands(items, |s, id, _| s.go(id))
        .focus_return("search")
        .overlays(move |_, out| out.extend(layers))
        .build(cx);
    if !p.layout.compact_nav {
        let tree = TreeView::new(|s: &Folio| &s.tree, |s| &mut s.tree)
            .configure(|t| t.on_select(|s, id, _| s.go(id)))
            .build(p, s);
        // The shell's flexible spacer occupies exactly the lane above the footer.
        append(&mut frame, "spacer", &mut Some(tree));
    }
    let slot = if p.layout.compact_nav {
        "nav"
    } else {
        "sidebar-inner"
    };
    append(&mut frame, slot, &mut Some(footer(s, p)));
    frame
}
fn on_key(s: &mut Folio, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.lab.preview.is_some() {
        return false;
    }
    let typing = tx.text_focused();
    if s.ws
        .handle_key::<Folio>(e, typing, tx, || "search".into(), |_, _| {})
    {
        return true;
    }
    if s.ws.palette.is_open() || typing {
        return false;
    }
    if e.key == Key::Escape {
        return s.path.peel();
    }
    e.is_command('z')
        && matches!(s.page, "intake" | "ink" | "optical")
        && s.lab.restore(s.page, e.mods.shift)
}
fn poll(s: &mut Folio, now: f64, tx: &mut Tx) -> bool {
    let [a, b, c, d] = &mut s.lab.controls;
    s.ws.tick(now, tx, &mut [a, b, c, d, &mut s.path, &mut s.lab.motion])
}
pub fn spec() -> AppSpec<Folio> {
    AppSpec {
        min_size: Some((520., 440.)),
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        poll: Some(poll),
        on_key: Some(on_key),
        scenes: &[
            ("essay", |s| s.go("essay")),
            ("citation-popover", |s| {
                s.go("essay");
                s.path.open(0, "shannon", 0.);
                s.path.open(1, "entropy", 0.);
            }),
            ("intake", |s| s.go("intake")),
            ("ink", |s| s.go("ink")),
            ("optical", |s| s.go("optical")),
            ("intake-hover", |s| {
                s.go("intake");
                s.lab.motion = reactive_field::DropMotion::hovered();
            }),
            ("intake-staged", |s| {
                s.go("intake");
                s.lab.stage_scene();
            }),
        ],
        ..AppSpec::new("Folio", (1280., 800.), Folio::default, view)
    }
}
pub fn app() -> rune::App<Folio> {
    rune::App::new(spec()).prewarm_shaders(reactive_field::shaders())
}

#[cfg(test)]
mod tests {
    use super::*;
    use DirectionTheme::*;
    #[test]
    fn direction_matrix() {
        for theme in [
            EditorialGrandeur,
            WarmPaper,
            TufteDataInk,
            Painterly,
            FrutigerAero,
            Lens,
            LiveDither,
            BraunFunctionalism,
        ] {
            for dark in [false, true] {
                for &(name, scene) in spec().scenes {
                    let mut state = Folio {
                        ws: WorkspaceState::new(theme, dark),
                        ..Default::default()
                    };
                    scene(&mut state);
                    let mut rt =
                        rune::Runtime::new(state, view, (1280., 800.), rune::Env::new(dark, 2.));
                    rt.frame(0.);
                    if name == "essay" && matches!(theme, FrutigerAero | Lens) {
                        assert!(
                            rt.elements()
                                .iter()
                                .any(|e| e.path.contains("/reading-sheet/read-essay/")
                                    && e.path.contains("/lead/")),
                            "{theme:?} dark={dark}: prose outside sheet"
                        );
                    }
                    let key = match name {
                        "citation-popover" => "entropy-card",
                        "essay" => "shannon-trigger",
                        "intake-staged" => "zone-submit",
                        "ink" => "ink",
                        "optical" => "light",
                        _ => "zone",
                    };
                    assert!(
                        rt.elements().iter().any(|e| e.key.as_deref() == Some(key)
                            && e.rect[2] > 0.
                            && e.rect[3] > 0.),
                        "{theme:?} dark={dark} {name}"
                    );
                    if name == "citation-popover" {
                        let rect = |key: &str| {
                            rt.elements()
                                .into_iter()
                                .find(|e| e.key.as_deref() == Some(key))
                                .unwrap_or_else(|| panic!("missing {key}"))
                                .rect
                        };
                        let first = rect("shannon-card");
                        let last = rect("entropy-card");
                        let table = rect("table-start");
                        assert!(
                            first[1] + first[3] <= last[1] + 1. && last[1] + last[3] < table[1],
                            "{theme:?}: {first:?} {last:?} {table:?}"
                        );
                        assert!(
                            rect("shannon-trigger")[3] >= 24. && rect("entropy-trigger")[3] >= 24.
                        );
                    }
                }
            }
        }
    }
}
