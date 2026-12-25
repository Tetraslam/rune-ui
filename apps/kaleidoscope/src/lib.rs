#![forbid(unsafe_code)]
mod art;
mod catalog;
mod player;
mod view;
use catalog::*;
use player::Player;
use rune::{AppSpec, Key, KeyEvent, PointerPress, TextEdit, Tx};
use rune_ui::{
    behaviors::{
        Command, CommandRegistry, Context, Dispatch, GridFocus2D, Nav, RangeMode, Selection, Stroke,
    },
    layers::{DismissReason, Layer, LayerKind, LayerStack, ModalScope},
    prefs::{Breakpoint, BreakpointMemory},
    *,
};
struct AppPrefs {
    theme: DirectionTheme,
    dark: bool,
    large: BreakpointMemory<bool>,
    filters: [usize; 3],
}
struct Edition {
    title: String,
    favorite: bool,
    position: f32,
    tracks: [usize; 2],
    episode: usize,
}
pub struct Library {
    prefs: AppPrefs,
    sidebar: SidebarState,
    detail: SplitState,
    search: SearchBarState,
    pickers: [PickerState; 5],
    section: usize,
    facet: usize,
    editions: Vec<Edition>,
    queue: Vec<usize>,
    projection: Vec<usize>,
    projection_rev: u64,
    selection: Selection<usize>,
    width: f32,
    height: f32,
    player: Player,
    preview: physics::HoverIntent<usize>,
    menu: ContextMenu,
    layers: LayerStack,
    edit: TextEdit,
    editing: usize,
    commands: CommandRegistry<&'static str>,
    palette: PaletteState,
    toasts: ToastHost,
}
impl Default for Library {
    fn default() -> Self {
        let theme = std::env::var("RUNE_THEME")
            .ok()
            .and_then(|v| DirectionTheme::from_id(&v))
            .unwrap_or(DirectionTheme::Lens);
        let dark = !matches!(
            std::env::var("RUNE_DARK").as_deref(),
            Ok("0" | "light" | "false")
        );
        let mut commands = CommandRegistry::default();
        for (key, label) in [
            ("[", "Previous direction"),
            ("]", "Next direction"),
            ("T", "Toggle light / dark"),
            ("/", "Search library"),
            ("F", "Toggle favorite"),
            ("Q", "Add to queue"),
            ("I", "Toggle inspector"),
            ("W", "Toggle watched"),
            ("E", "Edit metadata"),
        ] {
            assert!(
                commands
                    .register(Command::new(key, label, [Stroke::plain(key)]))
                    .is_ok()
            );
        }
        let mut layers = LayerStack::default();
        assert!(
            layers
                .push(None, Layer::new("transport", LayerKind::Persistent))
                .is_some()
        );
        let mut detail = SplitState::new(320., 284., 440.);
        detail.open = false;
        let mut s = Self {
            prefs: AppPrefs {
                theme,
                dark,
                large: BreakpointMemory([false; 4]),
                filters: [0; 3],
            },
            sidebar: SidebarState::new(214.),
            detail,
            search: SearchBarState::new(),
            pickers: Default::default(),
            section: 0,
            facet: 0,
            editions: FILMS
                .iter()
                .enumerate()
                .map(|(i, f)| Edition {
                    title: f.title.into(),
                    favorite: matches!(i % 10, 0 | 3 | 7),
                    position: duration(i)
                        * match i % 11 {
                            0 => 0.367,
                            4 => 0.75,
                            7 => 0.21,
                            9 => 1.,
                            _ => 0.,
                        },
                    tracks: [0; 2],
                    episode: 0,
                })
                .collect(),
            queue: vec![3, 1, 5, 7, 36],
            projection: vec![],
            projection_rev: 0,
            selection: Selection::default(),
            width: 1000.,
            height: 590.,
            player: Player::default(),
            preview: Default::default(),
            menu: ContextMenu::default(),
            layers,
            edit: TextEdit::new(""),
            editing: 0,
            commands,
            palette: PaletteState::default(),
            toasts: ToastHost::new(),
        };
        s.refresh();
        s
    }
}
impl Library {
    pub fn selected(&self) -> Option<usize> {
        self.selection.cursor
    }
    pub fn picked(&self) -> usize {
        self.selection.picked.len()
    }
    pub fn playing(&self) -> bool {
        self.player.playing
    }
    pub fn visible(&self) -> &[usize] {
        &self.projection
    }
    pub fn columns(&self) -> usize {
        view::layout(self).columns(18.)
    }
    fn in_section(&self, id: usize, scope: usize) -> bool {
        let t = self.editions[id].position;
        match scope {
            0 => id < SERIES,
            1 => id >= SERIES,
            2 => t > 0. && t < duration(id),
            3 => true,
            _ => self.queue.contains(&id),
        }
    }
    fn refresh(&mut self) {
        let query = self.search.query().to_lowercase();
        let [genre, year, sort] = self.prefs.filters;
        let mut rows: Vec<_> = if self.section == 4 {
            self.queue.clone()
        } else {
            (0..COUNT).collect()
        };
        rows.retain(|&i| {
            let e = &self.editions[i];
            let f = &FILMS[i];
            self.in_section(i, self.section)
                && (match self.facet {
                    1 => e.position == 0.,
                    2 => hdr(i),
                    3 => e.favorite,
                    _ => true,
                })
                && (genre == 0 || genre == f.genre)
                && (year == 0 || f.year / 10 == 203 - year)
                && (query.is_empty()
                    || [
                        e.title.as_str(),
                        CREDITS[i % 12].0,
                        CREDITS[i % 12].1,
                        GENRES[f.genre],
                    ]
                    .iter()
                    .any(|t| t.to_lowercase().contains(&query)))
        });
        match sort {
            1 => rows.sort_by_key(|&i| &self.editions[i].title),
            2 => rows.sort_by_key(|&i| std::cmp::Reverse(FILMS[i].year)),
            3 => rows.sort_by_key(|&i| FILMS[i].minutes),
            _ => {
                if self.section == 3 {
                    rows.sort_by_key(|&i| FILMS[i].genre)
                }
            }
        }
        self.selection.reconcile(&self.projection, &rows);
        self.selection.cursor = self.selection.cursor.or_else(|| rows.first().copied());
        if self.projection != rows {
            self.projection_rev += 1;
            self.projection = rows;
        }
    }
    fn hover(&mut self, id: usize, on: bool, tx: &mut Tx) {
        if self.detail.open
            || self.menu.is_open()
            || self.palette.is_open()
            || self.layers.hit("metadata").is_some()
        {
            self.preview.cancel();
            return;
        }
        self.preview.open_delay = if self.preview.open().is_some() {
            0.13
        } else {
            0.54
        };
        self.preview.close_delay = 0.22;
        self.preview.update(on.then_some(id), 0., tx.clock());
        self.preview.tick(tx.clock(), tx);
    }
    fn go(&mut self, section: usize) {
        self.preview.cancel();
        self.section = section;
        self.facet = 0;
        self.search = SearchBarState::new();
        self.prefs.filters = [0; 3];
        self.selection = Selection::default();
        self.detail.open = false;
        self.refresh()
    }
    fn pick(&mut self, id: usize, shift: bool, add: bool) {
        self.preview.cancel();
        self.selection
            .click(&self.projection, &id, shift, add, RangeMode::Replace)
    }
    fn close(&mut self, name: &str) {
        if let Some(id) = self.layers.hit(name) {
            self.layers.close(id, DismissReason::Imperative, 0.);
        }
    }
    fn toggle_queue(&mut self) {
        if self.layers.hit("queue").is_some() {
            self.close("queue")
        } else {
            self.layers.push(
                self.layers.hit("metadata"),
                Layer::new(
                    "queue",
                    LayerKind::Popover {
                        eat_outside_press: false,
                    },
                ),
            );
        }
    }
    fn run(&mut self, key: &str, tx: &mut Tx) {
        match key {
            "[" | "]" => {
                let all = DirectionTheme::VANGUARD;
                let i = all
                    .iter()
                    .position(|&v| v == self.prefs.theme)
                    .unwrap_or_default();
                self.prefs.theme = all[(i + if key == "[" { all.len() - 1 } else { 1 }) % all.len()]
            }
            "T" => self.prefs.dark = !self.prefs.dark,
            "/" => self.search.open_and_focus("find-input", tx),
            "I" => self.detail.toggle(),
            _ => {
                if let Some(i) = SECTIONS.iter().position(|&x| x == key) {
                    self.go(i);
                    return;
                }
                if let Some(theme) = DirectionTheme::from_id(key) {
                    self.prefs.theme = theme;
                    return;
                }
                let Some(id) = self.selected() else { return };
                let targets = if self.selection.picked.contains(&id) {
                    self.projection
                        .iter()
                        .copied()
                        .filter(|i| self.selection.picked.contains(i))
                        .collect()
                } else {
                    vec![id]
                };
                match key {
                    "play" => self.play(id),
                    "edit" | "E" => {
                        self.editing = id;
                        self.edit = TextEdit::new(&self.editions[id].title);
                        self.layers.push(
                            None,
                            Layer::new(
                                "metadata",
                                LayerKind::Modal {
                                    scope: ModalScope::ContentInset,
                                },
                            ),
                        );
                        tx.focus_when_shown("rename", true)
                    }
                    "F" => {
                        let next = !self.editions[id].favorite;
                        for i in targets {
                            self.editions[i].favorite = next
                        }
                    }
                    "watched" | "W" => {
                        let next = self.editions[id].position < duration(id);
                        for i in targets {
                            self.editions[i].position = if next { duration(i) } else { 0. }
                        }
                    }
                    "Q" => {
                        let before = self.queue.len();
                        for i in targets {
                            if !self.queue.contains(&i) {
                                self.queue.push(i)
                            }
                        }
                        let n = self.queue.len() - before;
                        self.toasts.push(
                            Toast::new(if n == 0 {
                                "Already queued".into()
                            } else {
                                format!("Added {n} to Up Next")
                            }),
                            tx,
                        );
                    }
                    _ => {}
                }
                self.refresh();
            }
        }
    }
}
fn key(s: &mut Library, e: &KeyEvent, tx: &mut Tx) -> bool {
    if e.key == Key::Escape && s.preview.open().is_some() {
        s.preview.cancel();
        return true;
    }
    if s.menu.is_open()
        || s.pickers.iter().any(PickerState::is_open)
        || s.layers.hit("metadata").is_some()
    {
        return false;
    }
    if e.is_command('k') || e.mods.ctrl && matches!(&e.key,Key::Text(t) if t=="k") {
        s.close("queue");
        s.palette.toggle();
        return true;
    }
    if s.palette.is_open() || s.search.edit.focused || s.layers.hit("queue").is_some() {
        return false;
    }
    if e.is_command('b') {
        s.sidebar.toggle();
        return true;
    }
    if let Key::Text(t) = &e.key {
        if t == " " && e.mods.is_empty() {
            s.toggle();
            return true;
        }
        if let Dispatch::Run(action) =
            s.commands
                .press_named(t, e.mods, Context::default(), false, tx.clock())
        {
            s.run(action, tx);
            return true;
        }
    }
    if tx.focused().is_some_and(|f| f != "grid") {
        return false;
    }
    let rows = &s.projection;
    if s.selection.select_all_key(rows, e, Context::default()) {
        return true;
    }
    let nav = match e.key {
        Key::Left => Nav::Left,
        Key::Right => Nav::Right,
        Key::Up => Nav::Up,
        Key::Down => Nav::Down,
        Key::Home => Nav::Home,
        Key::End => Nav::End,
        Key::Enter => {
            if let Some(id) = s.selected() {
                s.play(id);
            }
            return true;
        }
        Key::Escape => {
            s.detail.open = false;
            s.selection.picked.clear();
            return true;
        }
        _ => return false,
    };
    let mut grid = GridFocus2D::default();
    grid.0.current = rows.iter().position(|i| Some(*i) == s.selected());
    if let Some(at) = grid.navigate(nav, rows.len(), s.columns(), |_| true) {
        s.pick(rows[at], e.mods.shift, false);
        tx.scroll_center_unless_visible_in_instant("shelf", format!("line-{}", at / s.columns()));
    }
    true
}
pub fn spec() -> AppSpec<Library> {
    AppSpec {
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        min_size: Some((860., 580.)),
        on_key: Some(key),
        poll: Some(player::tick),
        scenes: &[
            ("library", |_| {}),
            ("inspector", |s| s.detail.open = true),
            ("queue", |s| s.toggle_queue()),
            ("context-menu", |s| {
                s.menu.open(PointerPress { x: 337., y: 273. })
            }),
            ("palette", |s| s.palette.open()),
            ("empty-search", |s| {
                s.search.edit = TextEdit::new("Callisto Station");
                s.refresh()
            }),
            ("series", |s| {
                s.go(1);
                s.detail.open = true
            }),
            ("edit", |s| s.run("edit", &mut Tx::default())),
        ],
        ..AppSpec::new(
            "Kaleidoscope",
            (1280., 800.),
            Library::default,
            view::window,
        )
    }
}
pub fn app() -> rune::App<Library> {
    rune::App::new(spec())
}

#[cfg(test)]
mod perf_tests {
    use super::*;

    #[test]
    fn playback_updates_at_second_boundaries_without_reindexing() {
        let mut s = Library::default();
        let rev = s.projection_rev;
        s.seek(5000.25);
        s.toggle();
        let mut tx = Tx::default();
        let changes = (0..=7200)
            .filter(|&i| player::tick(&mut s, i as f64 / 120., &mut tx))
            .count();
        assert_eq!(changes, 60);
        assert!((s.position() - 5060.25).abs() < 0.01);
        s.refresh();
        assert_eq!(s.projection_rev, rev);
        s.facet = 1;
        s.refresh();
        assert_eq!(s.projection_rev, rev + 1);
        s.refresh();
        assert_eq!(s.projection_rev, rev + 1);
    }
}
