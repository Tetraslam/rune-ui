//! A local review of a pinned patch. No network writes.
#![forbid(unsafe_code)]
mod checks;
mod diff;
use rune::{AppSpec, Cx, El, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, el, row, text};
use rune_ui::{
    confirm_button::{HoldButton, HoldState},
    tree::{TreeItem, TreeModel},
    *,
};

const TABS: [(&str, &str); 3] = [
    ("unified", "Unified"),
    ("split", "Side-by-side"),
    ("checks", "Checks"),
];
const TITLE: &str = "Replace CPU wash strips with world-space WGSL granulation";
#[derive(Default)]
struct Thread {
    replies: Vec<String>,
    resolved: bool,
    draft: Option<TextEdit>,
}
struct Fold {
    start: usize,
    end: usize,
    expanded: bool,
}
struct File {
    path: &'static str,
    start: usize,
    lines: Vec<&'static str>,
    plus: usize,
    minus: usize,
    threads: Vec<Thread>,
    folds: Vec<Fold>,
}
fn patch() -> Vec<File> {
    let mut files = Vec::new();
    for block in include_str!("review.patch")
        .trim_start_matches('@')
        .split("\n@")
    {
        let mut lines = block.lines();
        let Some((path, start)) = lines.next().and_then(|l| l.split_once(' ')) else {
            unreachable!()
        };
        let lines: Vec<_> = lines.collect();
        let count = |mark| lines.iter().filter(|l| l.starts_with(mark)).count();
        // Preserve a line of context on either side of each long gap.
        let mut folds = vec![];
        let mut last = None;
        let mut threads = vec![Thread::default()];
        for (i, line) in lines.iter().enumerate() {
            if line.starts_with(['+', '-']) {
                if let Some(prev) = last
                    && i > prev + 6
                {
                    folds.push(Fold {
                        start: prev + 2,
                        end: i - 1,
                        expanded: false,
                    });
                    threads.push(Thread::default());
                }
                last = Some(i);
            }
        }
        files.push(File {
            path,
            start: start.parse().unwrap_or_else(|_| unreachable!()),
            plus: count('+'),
            minus: count('-'),
            lines,
            threads,
            folds,
        });
    }
    files
}
#[derive(Default, PartialEq)]
enum Overlay {
    #[default]
    None,
    Keys,
    Plate,
    Merge,
}
struct PathEntry {
    name: &'static str,
    changes: Option<(usize, usize)>,
}
pub struct Meridian {
    ws: WorkspaceState,
    pane: SplitState,
    tree: TreeModel<PathEntry>,
    search: SearchBarState,
    files: Vec<File>,
    file: usize,
    hunk: usize,
    tab: &'static str,
    title: InlineEdit,
    labels: TagInput,
    overlay: Overlay,
    hold: HoldState,
    merged: bool,
    checks: checks::Tables,
}
impl Default for Meridian {
    fn default() -> Self {
        let mut s = Self {
            ws: WorkspaceState::from_env(DirectionTheme::RawText, true),
            pane: SplitState::new(348., 320., 430.),
            tree: TreeModel::new(),
            search: SearchBarState::new(),
            files: patch(),
            file: 0,
            hunk: 0,
            tab: "unified",
            title: InlineEdit::new(TITLE),
            labels: TagInput::new(["vulkan", "a11y", "perf"]),
            overlay: Overlay::None,
            hold: HoldState::default(),
            merged: false,
            checks: Default::default(),
        };
        s.ws.sidebar.open = false;
        s.filter("");
        s
    }
}
impl Meridian {
    pub fn appearance(&mut self, theme: DirectionTheme, dark: bool) {
        self.ws.set_theme(theme);
        self.ws.dark = Some(dark);
    }
    fn filter(&mut self, q: &str) {
        let mut tree = TreeModel::new().key("files");
        let q = q.to_lowercase();
        for f in &self.files {
            if !f.path.to_lowercase().contains(&q) {
                continue;
            }
            let mut group = None;
            if f.path != "Cargo.toml" {
                if !tree.contains("src") {
                    tree.insert_branch(
                        None,
                        "src",
                        PathEntry {
                            name: "src",
                            changes: None,
                        },
                    );
                }
                group = Some("src");
            }
            let name = if let Some((dir, name)) = f.path.split_once('/') {
                if !tree.contains(dir) {
                    tree.insert_branch(
                        group,
                        dir,
                        PathEntry {
                            name: dir,
                            changes: None,
                        },
                    );
                }
                group = Some(dir);
                name
            } else {
                f.path
            };
            tree.insert(
                group,
                f.path,
                PathEntry {
                    name,
                    changes: Some((f.plus, f.minus)),
                },
            );
        }
        tree.expand_all();
        tree.select(self.files[self.file].path);
        self.tree = tree;
    }
    fn pick(&mut self, id: &str) {
        if let Some((tab, _)) = TABS.iter().find(|t| t.0 == id) {
            self.tab = tab;
        }
    }
    fn go(&mut self, id: &str, tx: &mut Tx) {
        if self.ws.run_builtin(id, tx) {
            return;
        }
        self.pick(id);
        if let Some(i) = self.files.iter().position(|f| f.path == id) {
            self.file = i;
            self.hunk = 0;
            if self.tab == "checks" {
                self.tab = "unified";
            }
            self.tree.expand_to(id);
            self.tree.select(id);
            self.tree.reveal(id, tx);
            tx.scroll_to_instant("patch", 0., 0.);
        }
    }
    fn compose(&mut self, h: usize, tx: &mut Tx) {
        self.hunk = h;
        self.files[self.file].threads[h]
            .draft
            .get_or_insert_with(|| TextEdit::new(""));
        tx.focus_when_shown(format!("reply-{h}"), false);
    }
    fn dismiss(&mut self, tx: &mut Tx) {
        self.overlay = Overlay::None;
        self.hold.abort(tx);
    }
}
fn key(s: &mut Meridian, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.overlay != Overlay::None {
        return false;
    }
    let typing = tx.text_focused();
    if s.ws
        .handle_key::<Meridian>(e, typing, tx, || "commands".into(), |_, _| {})
    {
        s.ws.sidebar.open = false;
        return true;
    }
    if typing || s.ws.palette.is_open() || e.mods.ctrl || e.mods.cmd || e.mods.alt {
        return false;
    }
    let Key::Text(k) = &e.key else { return false };
    match k.as_str() {
        "j" | "k" => {
            let len = s.files.len();
            for step in 1..=len {
                let i = (s.file + if k == "j" { step } else { len - step }) % len;
                let path = s.files[i].path;
                if s.tree.contains(path) {
                    s.go(path, tx);
                    break;
                }
            }
        }
        "n" | "p" if s.tab != "checks" => {
            let count = s.files[s.file].threads.len();
            s.hunk = (s.hunk + if k == "n" { 1 } else { count - 1 }) % count;
            tx.scroll_center(format!("hunk-{}", s.hunk));
        }
        "u" => s.tab = "unified",
        "s" => s.tab = "split",
        "c" if s.tab != "checks" => s.compose(s.hunk, tx),
        "/" => s.search.open_and_focus("filter-input", tx),
        "?" => s.overlay = Overlay::Keys,
        "T" => s.ws.toggle_dark(tx),
        _ => return false,
    }
    true
}
fn rule(p: Paint) -> El {
    el().w_full().h(p.hair).fill(p.spec.border)
}
fn space() -> El {
    el().grow(1.)
}
fn meta(p: Paint, t: impl Into<String>) -> El {
    text(t.into()).font(p.meta()).color(p.muted()).nowrap()
}
fn action(k: &str, t: &str) -> Button {
    Button::new(t)
        .key(k)
        .size(ButtonSize::Small)
        .tone(ButtonTone::GhostMuted)
}
fn selected_stat(p: Paint, ink: rune::Color) -> rune::Color {
    if p.theme == DirectionTheme::RetroWin95 {
        return rune::Color::WHITE;
    }
    if p.theme == DirectionTheme::EvangelionNerv {
        // The light tree uses a darker cursor than the theme's accent fill.
        return if p.dark() {
            p.accent_on()
        } else {
            rune::Color::WHITE
        };
    }
    if ornament::selection_is_solid(p) {
        return ornament::selected_inks(p).0;
    }
    // Allow for the tree's contrast-enhanced selection wash.
    let ink = rune_kit::legible_on_all(ink, &[p.spec.bg_sidebar], 6.5);
    diff::ink(ink, p.spec.select_fill)
}
fn stats(p: Paint, a: usize, d: usize, selected: bool) -> El {
    let count = |label: String, c| {
        row()
            .w(36.)
            .justify_end()
            .child(text(label).font(p.tabular(p.meta())).color(if selected {
                selected_stat(p, c)
            } else {
                diff::ink(c, p.spec.bg_panel)
            }))
    };
    row()
        .center_y()
        .children((a > 0).then(|| count(format!("+{a}"), p.success())))
        .children((d > 0).then(|| count(format!("−{d}"), p.danger())))
}
// TagInput currently exposes no per-token target configuration.
fn labels(s: &Meridian, p: Paint) -> El {
    fn targets(node: &mut El, tag: &str) {
        let name = node
            .key_ref()
            .and_then(|k| k.strip_prefix("labels-"))
            .unwrap_or(tag)
            .to_owned();
        if node.key_ref() == Some("remove") {
            *node = std::mem::replace(node, el())
                .key(format!("remove-{name}"))
                .size(24., 24.)
                .label(format!("Remove {name}"));
        }
        for child in &mut node.children {
            targets(child, &name);
        }
    }
    let mut field = s
        .labels
        .build(p, "labels", "Review labels", |s: &mut Meridian| {
            &mut s.labels
        });
    targets(&mut field, "");
    field
}
fn merge_affordance(button: El, p: Paint) -> El {
    if p.theme == DirectionTheme::TufteDataInk {
        button.border_sides([1., 0., 1., 0.], p.text())
    } else {
        button
    }
}
fn sidebar(s: &Meridian, p: Paint) -> El {
    let roomy = p.density == Density::Roomy;
    let search = SearchBar::new("filter", &s.search, |s: &mut Meridian| &mut s.search)
        .always_open(true)
        .placeholder("Filter changed files")
        .shortcut_hint("/")
        .on_change(|s, q| s.filter(q))
        .width(s.pane.width - 40.)
        .build(p);
    let tree = TreeView::from_model(lens!(Meridian=>tree), |n| n.name)
        .row(move |n, r| {
            let item = TreeItem::new(n.name);
            let Some((plus, minus)) = n.changes else {
                return item.icon(&icons::FOLDER);
            };
            let mark = match (plus, minus) {
                (0, _) => "D",
                (_, 0) => "A",
                _ => "M",
            };
            item.icon(&icons::FILE).trailing(
                row()
                    .role("group")
                    .label(format!("{plus} additions, {minus} deletions, {mark}"))
                    .center_y()
                    .gap(6.)
                    .child(stats(p, plus, minus, r.selected).a11y_hidden())
                    .child(
                        text(mark)
                            .a11y_hidden()
                            .font(p.mono())
                            .color(if r.selected {
                                selected_stat(p, p.muted())
                            } else {
                                p.muted()
                            }),
                    ),
            )
        })
        .configure(|t| t.on_select(|s, id, tx| s.go(id, tx)))
        .build(p, s);
    let matches = s.files.iter().filter(|f| s.tree.contains(f.path)).count();
    let plus = s.files.iter().map(|f| f.plus).sum::<usize>();
    let minus = s.files.iter().map(|f| f.minus).sum::<usize>();
    let removed = if p.theme == DirectionTheme::GameBoyDmg {
        color::mix_srgb(p.spec.bg_sidebar, p.danger(), 0.55)
    } else {
        p.danger()
    };
    let track = SegmentedTrack::new("changes")
        .label("Patch composition")
        .height(5.)
        .segment("Added", plus as f32, p.success())
        .segment("Removed", minus as f32, removed)
        .build(p);
    col()
        .w_full()
        .h_full()
        .fill(p.spec.bg_panel)
        .child(
            col()
                .w_full()
                .px(18.)
                .py(if roomy { 8. } else { 12. })
                .gap(10.)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(text("Changed files").font(p.strong()).color(p.text()))
                        .child(
                            row()
                                .ml(8.)
                                .px(6.)
                                .h(20.)
                                .center()
                                .radius(p.round(10.))
                                .border(p.hair, p.spec.border)
                                .fill(p.spec.bg_control)
                                .child(
                                    text(matches.to_string())
                                        .key("file-count")
                                        .font(p.tabular(p.meta()))
                                        .color(p.muted()),
                                ),
                        )
                        .child(space())
                        .child(stats(p, plus, minus, false)),
                )
                .child(track)
                .child(search),
        )
        .children((matches == 0).then(|| meta(p, "No matching paths").ml(18.)))
        .child(col().px(8.).grow(1.).min_h(0.).child(tree))
        .child(rule(p))
        .child(
            col()
                .w_full()
                .px(18.)
                .py(if roomy { 10. } else { 14. })
                .gap(if roomy { 7. } else { 11. })
                .child(p.section_label("Labels"))
                .child(labels(s, p))
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(meta(p, "Attachment"))
                        .child(space())
                        .child(
                            action("plate", "wash-diff.png")
                                .on_press(|s: &mut Meridian| s.overlay = Overlay::Plate)
                                .build(p),
                        ),
                )
                .child(rule(p))
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(10.)
                        .child(
                            ProgressRing::new("ci", 11. / 12.)
                                .accent(p.spec.status.warning.signal)
                                .label("11 of 12 checks passed")
                                .build(p),
                        )
                        .child(text("11/12 passed").font(p.strong()).color(p.text()))
                        .child(space())
                        .child(
                            action("inspect", "View checks")
                                .on_press(|s: &mut Meridian| s.tab = "checks")
                                .build(p),
                        ),
                )
                .child(meta(p, "Metal snapshots pending · optional"))
                .child(if s.merged {
                    text("Merged into main")
                        .key("merged")
                        .font(p.strong())
                        .color(p.success())
                } else {
                    merge_affordance(
                        Button::new("Merge pull request…")
                            .key("merge")
                            .on_press(|s: &mut Meridian| s.overlay = Overlay::Merge)
                            .build(p)
                            .w_full(),
                        p,
                    )
                }),
        )
}
fn view(s: &Meridian, cx: &mut Cx<Meridian>) -> El {
    cx.keyboard_focus_only();
    let p = s.ws.paint(cx);
    let width = cx.window_size().0;
    let head = row()
        .w_full()
        .px(18.)
        .gap(12.)
        .h(52.)
        .center_y()
        .child(text("rune-ui").font(p.title()).color(p.text()))
        .child(text("#418").font(p.mono()).color(p.accent()))
        .child(
            row().grow(1.).min_w(0.).child(s.title.build(
                p,
                "title",
                "Pull request title",
                |s: &mut Meridian| &mut s.title,
            )),
        )
        .child(
            action("commands", "Commands")
                .shortcut_caps(&["Ctrl", "K"])
                .on_press(|s: &mut Meridian| s.ws.palette.open())
                .build(p),
        )
        .child(
            action("keys", "?")
                .min_width(30.)
                .label("Keyboard shortcuts")
                .on_press(|s: &mut Meridian| s.overlay = Overlay::Keys)
                .build(p),
        );
    let tabs = TabBar::new("views", TABS.map(|(k, t)| TabItem::new(k, t)).into(), s.tab)
        .on_pick(Meridian::pick)
        .build(p);
    let bar = row()
        .w_full()
        .center_y()
        .h(48.)
        .px(18.)
        .child(tabs)
        .child(space())
        .children((width > 1070.).then(|| meta(p, "main  ←  gpu/world-grain     ·     7b3e8ad")));
    let content = if s.tab == "checks" {
        checks::view(s, p, width - s.pane.width, cx)
    } else {
        diff::view(s, p, cx)
    };
    let left = col()
        .w_full()
        .h_full()
        .child(bar)
        .child(rule(p))
        .child(content);
    let split = SplitPane::new(
        "review",
        left,
        sidebar(s, p),
        &s.pane,
        |s: &mut Meridian| &mut s.pane,
    )
    .collapse_when_compact(false)
    .build(p);
    let body = col()
        .w_full()
        .h_full()
        .fill(p.spec.bg_panel)
        .child(head)
        .child(rule(p))
        .child(col().w_full().grow(1.).min_h(0.).child(split));
    let shell = AppShell::new("Meridian", body)
        .fill_body(true)
        .header(false)
        .style(s.ws.shell)
        .sidebar_toggle(false)
        .sidebar(&s.ws.sidebar, |s: &mut Meridian| &mut s.ws.sidebar)
        .build(p);
    let mut layers = vec![];
    if s.overlay == Overlay::Plate {
        QuickLook::new(
            "preview",
            diff::plate(),
            "wash-diff.png",
            |s: &mut Meridian| s.overlay = Overlay::None,
        )
        .meta("CPU strips   /   WGSL granulation")
        .focus_return("plate")
        .mount(p, &mut layers);
    } else if s.overlay != Overlay::None {
        let card = if s.overlay == Overlay::Merge {
            let hold = HoldButton::new("confirm", "Hold to merge", s.hold, |s: &mut Meridian| {
                &mut s.hold
            })
            .hold_duration(0.55)
            .on_confirm(|s, tx| {
                if s.overlay == Overlay::Merge && !s.merged {
                    s.merged = true;
                    s.dismiss(tx);
                    s.ws.toasts
                        .push(Toast::success("Merged #418 into main"), tx);
                }
            })
            .build(p);
            ModalPanel::alert("guard", "Merge #418 into main?", ModalWidth::Medium)
                .description("Squash 4 commits from gpu/world-grain at 7b3e8ad.")
                .body(
                    text("Metal snapshots are still running. All required checks passed.")
                        .font(p.row_title())
                        .color(p.text())
                        .wrap(),
                )
                .button(
                    Button::new("Cancel")
                        .key("cancel")
                        .on_press_tx(Meridian::dismiss)
                        .build(p),
                )
                .button(merge_affordance(hold, p))
                .build(p)
        } else {
            ShortcutSheet::new("shortcuts", "Keyboard shortcuts")
                .section(
                    "Review",
                    &[
                        (&["J", "K"], "Next / previous file"),
                        (&["N", "P"], "Next / previous hunk"),
                        (&["U", "S"], "Unified / side-by-side"),
                        (&["C"], "Comment on hunk"),
                        (&["/"], "Filter files"),
                    ],
                )
                .section(
                    "Workspace",
                    &[
                        (&["Ctrl", "K"], "Commands"),
                        (&["[", "]"], "Previous / next theme"),
                        (&["T"], "Toggle light and dark"),
                    ],
                )
                .close_button_tx(Meridian::dismiss)
                .build(p)
        };
        ModalSheet::new("modal", card)
            .bounds(ScrimBounds::Window)
            .on_close_tx(Meridian::dismiss)
            .mount(p, &mut layers);
    } else if s.ws.palette.is_open() {
        let mut items = s.ws.appearance_items();
        items.extend(TABS.map(|(k, t)| PaletteItem::new(k, t, "Review")));
        items.extend(
            s.files
                .iter()
                .map(|f| PaletteItem::new(f.path, f.path, "Files")),
        );
        CommandPalette::new(
            &s.ws.palette,
            items,
            |s: &mut Meridian| &mut s.ws.palette,
            Meridian::go,
        )
        .focus_return("commands")
        .mount(p, &mut layers);
    }
    ToastOverlay::new(&s.ws.toasts, |s: &mut Meridian| &mut s.ws.toasts).mount(p, cx, &mut layers);
    rune_kit::root(shell, layers)
}
pub fn spec() -> AppSpec<Meridian> {
    AppSpec {
        min_size: Some((1024., 720.)),
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        poll: Some(|s, now, tx| s.ws.tick(now, tx, &mut []) | s.hold.tick(now, tx)),
        on_key: Some(key),
        scenes: &[
            ("unified", |_| {}),
            ("split", |s| s.tab = "split"),
            ("checks", |s| s.tab = "checks"),
            ("merge-guard", |s| s.overlay = Overlay::Merge),
            ("comment-thread", |s| {
                s.files[0].threads[0].draft = Some(TextEdit::new(""))
            }),
        ],
        ..AppSpec::new("Meridian", (1280., 800.), Meridian::default, view)
    }
}
pub fn app() -> rune::App<Meridian> {
    rune::App::new(spec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtering_preserves_the_shader_path_and_only_its_ancestors() {
        let mut review = Meridian::default();
        review.filter("SHADER");
        assert_eq!(review.tree.parent("gpu/shader.rs"), Some("gpu"));
        assert_eq!(review.tree.parent("gpu"), Some("src"));
        assert_eq!(review.tree.visible_len(), 3);
        review.filter("cargo");
        assert_eq!(review.tree.visible_len(), 1);
        assert!(review.tree.contains("Cargo.toml"));
    }
}
