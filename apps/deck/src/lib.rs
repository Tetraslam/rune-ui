#![forbid(unsafe_code)]
mod board;
mod detail;
pub mod model;
use model::*;
use rune::{AppSpec, Cx, El, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, el, row, text};
use rune_ui::{
    confirm_button::{HoldButton, HoldState},
    popover::{ContextEntry, ContextItem},
    prefs::History,
    *,
};
#[derive(PartialEq)]
enum Overlay {
    None,
    Summary,
    Archive,
    New,
}
pub struct Deck {
    pub ws: WorkspaceState,
    cycle: Cycle,
    next: usize,
    history: History<model::Change>,
    drag: Option<(usize, Option<usize>)>,
    search: SearchBarState,
    filter: &'static str,
    label: String,
    panel: bool,
    title: InlineEdit,
    tags: TagInput,
    points: ScrubNumber,
    overlay: Overlay,
    menu: ContextMenu,
    hold: HoldState,
    draft: TextEdit,
}
fn estimate(value: usize) -> ScrubNumber {
    ScrubNumber::new(value as f64, 1., 8., 1.)
        .unwrap_or_else(|| unreachable!())
        .decimals(0)
        .unit(" pt")
}
impl Default for Deck {
    fn default() -> Self {
        let mut s = Self {
            ws: WorkspaceState::from_env(DirectionTheme::BraunFunctionalism, false),
            cycle: Cycle {
                issues: seed(),
                active: None,
                lane: 1,
            },
            next: 428,
            history: History::default(),
            drag: None,
            search: SearchBarState::new(),
            filter: "All",
            label: String::new(),
            panel: true,
            title: InlineEdit::new(""),
            tags: TagInput::default(),
            points: estimate(1),
            overlay: Overlay::None,
            menu: ContextMenu::default(),
            hold: HoldState::default(),
            draft: TextEdit::new(""),
        };
        s.select(Some(418));
        s
    }
}
const MENU: [(&str, &str); 5] = [
    ("next", "Move to Next Column"),
    ("prev", "Move to Previous Column"),
    ("urgent", "Set Urgent"),
    ("done", "Set Done"),
    ("duplicate", "Duplicate"),
];
impl Deck {
    fn clear(&mut self) {
        self.search = SearchBarState::new();
        self.filter = "All";
        self.label.clear();
        self.reconcile()
    }
    fn dismiss(&mut self, tx: &mut Tx) {
        self.hold.abort(tx);
        self.overlay = Overlay::None;
        self.focus(tx)
    }
    fn run(&mut self, id: &str, tx: &mut Tx) {
        match id {
            "next" => self.move_to(self.cycle.lane + 1, tx),
            "prev" => self.move_to(self.cycle.lane.saturating_sub(1), tx),
            "done" => self.move_to(3, tx),
            "urgent" => self.edit("Set urgent", tx, |i| i.priority = 0),
            "duplicate" => self.add(true, tx),
            "undo" | "redo" => self.replay(id == "redo", tx),
            "commands" => self.ws.palette.open(),
            "inspector" => self.panel = !self.panel,
            "summary" => self.overlay = Overlay::Summary,
            "archive" if self.issues().iter().any(|i| i.lane == 3) => {
                self.overlay = Overlay::Archive
            }
            "create" => {
                self.draft = TextEdit::new("");
                self.overlay = Overlay::New;
                tx.focus_when_shown("draft", true)
            }
            "clear" => self.clear(),
            _ => {
                self.ws.run_builtin(id, tx);
            }
        }
    }
    fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let dirty = self.ws.tick(now, tx, &mut [&mut self.points]) | self.hold.tick(now, tx);
        dirty | self.flush_edits(tx)
    }
    // A pointer press may blur an editor and replace the selection before poll.
    fn flush_edits(&mut self, tx: &Tx) -> bool {
        let Some(i) = self.selected() else {
            return false;
        };
        // Editors own their drafts. Commit a scrub once, on release, and advance
        // to the next legal estimate even for a single arrow step from 5 or 8.
        let raw = self.points.value().round() as usize;
        let points = if self.points.is_busy() || raw == i.points {
            i.points
        } else if raw > i.points {
            POINTS.into_iter().find(|&n| n >= raw).unwrap_or(8)
        } else {
            POINTS.into_iter().rev().find(|&n| n <= raw).unwrap_or(1)
        };
        let title = self.title.value.trim();
        let title = if title.is_empty() {
            i.title.as_str()
        } else {
            title
        };
        let changed = i.title != title || i.labels != self.tags.tags || i.points != points;
        let normalize = self.title.value != title
            || (!self.points.is_busy() && self.points.value() != points as f64);
        if !changed && !normalize {
            return false;
        }
        let title = title.to_owned();
        if !self.points.is_busy() {
            self.points.set(points as f64)
        }
        self.title.value.clone_from(&title);
        if changed {
            let tags = self.tags.tags.clone();
            self.edit("Edit issue", tx, |i| {
                i.title = title;
                i.labels = tags;
                i.points = points
            })
        }
        true
    }
}
fn key(s: &mut Deck, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.drag.is_some() {
        if e.key == Key::Escape {
            s.drag = None
        }
        return true;
    }
    if s.overlay != Overlay::None || s.menu.is_open() {
        return false;
    }
    // Reserve bare brackets for triage. Ctrl+Alt+[ / ] still changes theme.
    let bracket = matches!(&e.key,Key::Text(k) if k=="[" || k=="]")
        && !e.mods.ctrl
        && !e.mods.cmd
        && !e.mods.alt;
    if !bracket
        && s.ws
            .handle_key::<Deck>(e, tx.text_focused(), tx, || "commands".into(), |_, _| {})
    {
        return true;
    }
    if tx.text_focused() || s.ws.palette.is_open() || s.points.is_busy() || e.mods.alt {
        return false;
    }
    if e.is_command('z')
        || ((e.mods.ctrl || e.mods.cmd)
            && matches!(&e.key,Key::Text(t)if t.eq_ignore_ascii_case("z")))
    {
        s.replay(e.mods.shift, tx);
        return true;
    }
    if e.mods.ctrl || e.mods.cmd {
        return false;
    }
    let k = match &e.key {
        Key::Left => "h",
        Key::Right => "l",
        Key::Down => "j",
        Key::Up => "k",
        Key::Text(t) => t.as_str(),
        _ => return false,
    };
    match k {
        "h" | "H" | "[" => s.navigate(-1, 0, e.mods.shift || k == "[", tx),
        "l" | "L" | "]" => s.navigate(1, 0, e.mods.shift || k == "]", tx),
        "j" | "J" => s.navigate(0, 1, e.mods.shift, tx),
        "k" | "K" => s.navigate(0, -1, e.mods.shift, tx),
        "/" => s.search.open_and_focus("search-input", tx),
        "c" | "C" => s.run("create", tx),
        " " => s.run("summary", tx),
        _ => return false,
    }
    true
}
fn action(id: &'static str, label: &str) -> Button {
    Button::new(label)
        .key(id)
        .size(ButtonSize::Small)
        .tone(ButtonTone::Ghost)
        .on_press_tx(move |s: &mut Deck, tx| s.run(id, tx))
}
fn space() -> El {
    el().grow(1.)
}
fn meta(p: Paint, t: impl Into<String>) -> El {
    text(t.into()).font(p.meta()).color(p.muted()).nowrap()
}
fn view(s: &Deck, cx: &mut Cx<Deck>) -> El {
    cx.keyboard_focus_only();
    let p = s.ws.paint(cx);
    let main = row()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .child(board::lanes(s, p))
        .children(s.panel.then(|| detail::panel(s, p).key("inspector-panel")));
    let body = col()
        .w_full()
        .h_full()
        .fill(p.spec.bg_window)
        .child(board::header(s, p))
        .child(p.divider().key("header-rule"))
        .child(board::filters(s, p))
        .child(p.divider().key("filter-rule"))
        .child(main)
        .child(p.divider().key("foot-rule"))
        .child(board::footer(s, p));
    AppFrame::new("Deck", s, lens!(Deck=>ws), body)
        .no_sidebar()
        .header_idiomatic()
        .fill_body(true)
        .focus_return("commands")
        .commands(
            MENU.into_iter()
                .chain([
                    ("summary", "Cycle summary"),
                    ("archive", "Archive done…"),
                    ("create", "New issue"),
                    ("inspector", "Toggle inspector"),
                    ("undo", "Undo"),
                    ("redo", "Redo"),
                    ("clear", "Clear filters"),
                ])
                .map(|(id, t)| PaletteItem::new(id, t, "Cycle 14"))
                .collect(),
            Deck::run,
        )
        .overlays(|p, layers| detail::overlays(s, p, layers))
        .build(cx)
}
pub fn spec() -> AppSpec<Deck> {
    AppSpec {
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        min_size: Some((1200., 740.)),
        on_key: Some(key),
        poll: Some(Deck::tick),
        scenes: &[
            ("board", |_| {}),
            ("triage-filter", |s| {
                s.filter = "Urgent";
                s.reconcile()
            }),
            ("cycle-sheet", |s| s.overlay = Overlay::Summary),
            ("archive-guard", |s| s.overlay = Overlay::Archive),
            ("new-issue", |s| s.overlay = Overlay::New),
        ],
        ..AppSpec::new("Deck", (1280., 800.), Deck::default, view)
    }
}
pub fn app() -> rune::App<Deck> {
    rune::App::new(spec()).prewarm_shaders(reactive_field::shaders())
}
