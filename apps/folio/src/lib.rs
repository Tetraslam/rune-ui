//! A session-local reading desk. File handles stay local, including virtual files.
#![forbid(unsafe_code)]
mod essay;
mod intake;
use intake::Lab;
use rune::{AppSpec, Cx, El, Key, KeyEvent, TextStyle, Tx, col, row, text};
use rune_ui::{
    AppShell, Button, ButtonSize, ButtonTone, CommandPalette, ComposerState, DirectionTheme, Paint,
    PaletteItem, PaletteState, SidebarState, TreeView, fonts,
    popover::HoverPath,
    reactive_field,
    tree::{Node, TreeModel},
};

const INDEX: &[(&str, &str, &str)] = &[
    ("Essays", "essay", "The price of a bit"),
    ("Field notes", "notes", "Reading journal"),
    ("Datasets", "curve", "context-length.csv"),
    ("Shaders", "intake", "Bayer warp"),
    ("Shaders", "ink", "Ink reveal"),
    ("Shaders", "optical", "Optical specular"),
];

pub struct Folio {
    theme: DirectionTheme,
    dark: bool,
    sidebar: SidebarState,
    tree: TreeModel<Node>,
    page: String,
    palette: PaletteState,
    path: HoverPath,
    now: f64,
    sample: Option<usize>,
    journal: ComposerState,
    lab: Lab,
}
impl Default for Folio {
    fn default() -> Self {
        let mut tree = TreeModel::new().key("vault");
        for &(group, id, name) in INDEX {
            if !tree.contains(group) {
                tree.insert_branch(None, group, Node::new(group));
            }
            tree.insert(Some(group), id, Node::new(name));
        }
        tree.expand_all();
        tree.select("essay");
        Self {
            theme: std::env::var("RUNE_THEME")
                .ok()
                .and_then(|id| DirectionTheme::from_id(&id))
                .unwrap_or(DirectionTheme::TufteDataInk),
            dark: matches!(
                std::env::var("RUNE_DARK").as_deref(),
                Ok("1" | "true" | "dark")
            ),
            sidebar: SidebarState::new(220.),
            tree,
            page: "essay".into(),
            palette: PaletteState::default(),
            path: HoverPath::default().open_delay(0.),
            now: 0.,
            sample: None,
            journal: ComposerState::default(),
            lab: Lab::default(),
        }
    }
}
impl Folio {
    fn go(&mut self, id: &str) {
        if !self.tree.contains(id) || self.tree.is_branch(id) {
            return;
        }
        self.tree.expand_to(id);
        self.tree.select(id);
        self.path.close_from(0);
        self.page = id.into();
        self.lab.motion = Default::default();
    }
    fn command(&mut self, id: &str, tx: &mut Tx) {
        if let Some(theme) = DirectionTheme::from_id(id) {
            self.theme = theme;
        } else if id == "appearance" {
            self.dark = !self.dark;
        } else {
            self.go(id);
        }
        tx.instant();
    }
}
fn action(p: Paint, key: &str, label: &str, run: impl Fn(&mut Folio, &mut Tx) + 'static) -> El {
    use rune_ui::icons;
    let button = Button::new(label);
    let button = match key {
        "search" => button
            .icon(&icons::SEARCH)
            .shortcut(if cfg!(target_os = "macos") {
                "⌘ K"
            } else {
                "Ctrl K"
            }),
        "direction" => button.icon(&icons::PALETTE),
        "mode" => button.icon(if p.dark() { &icons::SUN } else { &icons::MOON }),
        _ => button,
    };
    button
        .tone(ButtonTone::GhostMuted)
        .size(ButtonSize::Small)
        .label(match key {
            "search" => "Find in vault",
            "mode" if p.dark() => "Light mode",
            "mode" => "Dark mode",
            "direction" => "Change theme",
            _ => label,
        })
        .key(key)
        .on_press_tx(run)
        .build(p)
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
    cx.keyboard_focus_only();
    let p = Paint::from_cx_themed(cx, s.theme, Some(s.dark), s.theme.recommended_density());
    let mut layers = vec![];
    let width = cx.window_size().0;
    let room = width
        - if !p.layout.compact_nav && s.sidebar.open {
            s.sidebar.width
        } else {
            0.
        };
    let body = match s.page.as_str() {
        "essay" | "notes" | "curve" => essay::view(s, p, room, &mut layers),
        _ => intake::view(s, p, cx.renderer_kind(), room),
    };
    let nav = if p.layout.compact_nav {
        INDEX
            .iter()
            .map(|&(_, id, name)| action(p, id, name, move |s, _| s.go(id)))
            .collect()
    } else {
        let tree = TreeView::new(|s: &Folio| &s.tree, |s| &mut s.tree)
            .configure(|t| t.on_select(|s, id, _| s.go(id)))
            .build(p, s);
        vec![col().h((cx.window_size().1 - 124.).min(380.)).child(tree)]
    };
    let search = || action(p, "search", "Find", |s, _| s.palette.open());
    let foot = || {
        row()
            .center_y()
            .child(action(
                p,
                "direction",
                if s.sidebar.width < 215. {
                    ""
                } else {
                    s.theme.label()
                },
                |s, _| {
                    s.palette.open();
                    s.palette.push_step(rune_ui::PaletteStep::new(
                        "directions",
                        "Direction",
                        directions(),
                    ));
                },
            ))
            .child(rune::el().grow(1.))
            .child(action(p, "mode", "", |s, _| s.dark = !s.dark))
    };
    let window = AppShell::new("Folio", body)
        .style(s.theme.recommended_shell())
        .fill_body(true)
        .sidebar_top(18.)
        .header(false)
        .head(row().h(44.).child(search()))
        .nav(nav)
        .compact_head(search())
        .compact_foot(foot())
        .foot(foot())
        .sidebar(&s.sidebar, |s: &mut Folio| &mut s.sidebar)
        .build(p);
    if s.palette.is_open() {
        let mut items: Vec<_> = INDEX
            .iter()
            .map(|&(group, id, name)| PaletteItem::new(id, name, group))
            .collect();
        items.push(PaletteItem::new(
            "appearance",
            "Toggle dark mode",
            "Appearance",
        ));
        items.extend(directions());
        CommandPalette::new(
            &s.palette,
            items,
            |s: &mut Folio| &mut s.palette,
            Folio::command,
        )
        .placeholder("Search files and directions")
        .focus_return("search")
        .mount(p, &mut layers);
    }
    rune_kit::root(window, layers)
}
fn directions() -> Vec<PaletteItem> {
    DirectionTheme::VANGUARD
        .iter()
        .map(|t| PaletteItem::new(t.id(), t.label(), "Direction"))
        .collect()
}
fn on_key(s: &mut Folio, e: &KeyEvent, tx: &mut Tx) -> bool {
    if e.is_command('k') {
        s.palette.toggle();
        return true;
    }
    if s.palette.is_open() {
        return false;
    }
    if e.key == Key::Escape {
        return s.path.peel();
    }
    if e.is_command('b') {
        s.sidebar.toggle();
        return true;
    }
    if e.is_command('z') && matches!(s.page.as_str(), "intake" | "ink" | "optical") {
        return s.lab.restore(&s.page, e.mods.shift, tx.clock());
    }
    false
}
fn poll(s: &mut Folio, now: f64, tx: &mut Tx) -> bool {
    s.now = now;
    s.path.tick(now) | s.lab.tick(now, tx)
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
            Lens,
            LiveDither,
            BraunFunctionalism,
        ] {
            for dark in [false, true] {
                for &(name, scene) in spec().scenes {
                    let mut state = Folio {
                        theme,
                        dark,
                        ..Default::default()
                    };
                    scene(&mut state);
                    let mut rt =
                        rune::Runtime::new(state, view, (1280., 800.), rune::Env::new(dark, 2.));
                    rt.frame(0.);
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
