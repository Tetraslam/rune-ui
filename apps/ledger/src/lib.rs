#![forbid(unsafe_code)]
use rune_ui::popover::{ContextEntry, ContextItem};
pub mod formula;
mod grid;
pub mod model;
mod report;
use formula::*;
use model::{Sheet, TABS};
use rune::{AppSpec, Cx, El, Key, KeyEvent, TextEdit, Tx, col, el, row, text};
use rune_ui::{
    confirm_button::{HoldButton, HoldState},
    prefs::History,
    *,
};
use std::sync::Arc;
// History shares untouched sheets. A multi-sheet reset still has one undo boundary.
type Book = [Arc<Sheet>; 3];
fn defaults() -> Book {
    std::array::from_fn(|i| Arc::new(Sheet::new(i)))
}
#[derive(Clone)]
struct Change {
    before: Book,
    after: Book,
    tab: usize,
    cell: usize,
}
#[derive(PartialEq)]
enum Overlay {
    None,
    Report,
    Reset,
}
pub struct Ledger {
    pub ws: WorkspaceState,
    book: Book,
    pub tab: usize,
    pub active: usize,
    anchor: usize,
    history: History<Change>,
    draft: TextEdit,
    editing: bool,
    in_bar: bool,
    overlay: Overlay,
    pane: SplitState,
    hold: HoldState,
    menu: ContextMenu,
    sample: Option<usize>,
}
impl Default for Ledger {
    fn default() -> Self {
        Self {
            ws: WorkspaceState::from_env(DirectionTheme::BraunFunctionalism, false),
            book: defaults(),
            tab: 0,
            active: 23,
            anchor: 23,
            history: History::default(),
            draft: TextEdit::new(""),
            editing: false,
            in_bar: false,
            overlay: Overlay::None,
            pane: SplitState::new(354., 320., 396.),
            hold: HoldState::default(),
            menu: ContextMenu::default(),
            sample: None,
        }
    }
}
const ACTIONS: [(&str, &str); 5] = [
    ("edit", "Edit Formula"),
    ("currency", "Format as Currency"),
    ("percent", "Format as Percent"),
    ("clear", "Clear Cell"),
    ("row", "Reset Row"),
];
impl Ledger {
    pub fn sheet(&self) -> &Sheet {
        &self.book[self.tab]
    }
    fn choose(&mut self, i: usize, extend: bool) {
        self.editing = false;
        self.sample = None;
        self.active = i;
        if !extend {
            self.anchor = i
        }
    }
    fn pick(&mut self, id: &str) {
        if let Some(t) = TABS.iter().position(|x| x.0 == id) {
            self.tab = t;
            self.choose(23, false);
            self.sample = None
        }
    }
    fn start(&mut self) {
        self.anchor = self.active;
        self.draft = TextEdit::new(&self.sheet().raw[self.active]);
        self.draft.anchor = 0;
        self.draft.focus = self.draft.text.len();
        self.in_bar = false;
        self.editing = true
    }
    fn begin(&mut self, tx: &mut Tx) {
        self.start();
        tx.focus("editor", true)
    }
    fn commit(&mut self, label: &str, after: Book, tx: &mut Tx) {
        if after == self.book {
            return;
        }
        let before = std::mem::replace(&mut self.book, after.clone());
        self.history.commit(
            label,
            Change {
                before,
                after,
                tab: self.tab,
                cell: self.active,
            },
            None,
            tx.clock(),
        )
    }
    fn replay(&mut self, redo: bool) {
        let e = if redo {
            self.history.redo()
        } else {
            self.history.undo()
        };
        if let Some(e) = e {
            let c = &e.ops[0];
            self.book = if redo { &c.after } else { &c.before }.clone();
            self.tab = c.tab;
            let cell = c.cell;
            self.choose(cell, false)
        }
    }
    fn run(&mut self, id: &str, tx: &mut Tx) {
        self.editing = false;
        match id {
            "fleet" | "training" | "econ" => self.pick(id),
            "edit" => self.begin(tx),
            "report" => self.overlay = Overlay::Report,
            "reset" => self.overlay = Overlay::Reset,
            "commands" => self.ws.palette.open(),
            "panel" => self.pane.toggle(),
            "theme" => self.ws.step_theme(1),
            "dark" => self.ws.toggle_dark(tx),
            "undo" | "redo" => self.replay(id == "redo"),
            "currency" | "percent" | "integer" | "decimal" | "clear" | "row" | "save" => {
                let mut next = self.book.clone();
                let page = Arc::make_mut(&mut next[self.tab]);
                let i = self.active;
                match id {
                    "save" => page.raw[i] = self.draft.text.clone(),
                    "row" => {
                        let base = i / COLS * COLS;
                        let initial = Sheet::new(self.tab);
                        for j in base..base + COLS {
                            page.raw[j] = initial.raw[j].clone();
                            page.formats[j] = initial.formats[j]
                        }
                    }
                    _ => {
                        for j in rect(self.anchor, i) {
                            match id {
                                "clear" => page.raw[j].clear(),
                                "currency" => page.formats[j] = Format::Currency,
                                "percent" => page.formats[j] = Format::Percent,
                                "decimal" => page.formats[j] = Format::Decimal,
                                _ => page.formats[j] = Format::Integer,
                            }
                        }
                    }
                }
                page.refresh();
                self.commit(id, next, tx);
                tx.focus(address(i), false)
            }
            _ => {
                self.ws.run_builtin(id, tx);
            }
        }
    }
    fn dismiss(&mut self, tx: &mut Tx) {
        self.hold.abort(tx);
        self.overlay = Overlay::None;
        tx.focus("reset", true)
    }
}
fn key(s: &mut Ledger, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.overlay != Overlay::None || s.menu.is_open() {
        return false;
    }
    if s.editing {
        return grid::editor_key(s, e, tx);
    }
    if s.ws
        .handle_key::<Ledger>(e, tx.text_focused(), tx, || "commands".into(), |_, _| {})
    {
        return true;
    }
    if s.ws.palette.is_open() || tx.text_focused() || e.mods.alt {
        return false;
    }
    if e.key == Key::Command('z')
        || ((e.mods.ctrl || e.mods.cmd)
            && matches!(&e.key,Key::Text(t) if t.eq_ignore_ascii_case("z")))
    {
        s.replay(e.mods.shift);
        return true;
    }
    if e.mods.ctrl || e.mods.cmd {
        return false;
    }
    grid::navigate(s, e, tx)
}
fn action(id: &'static str, title: &str) -> Button {
    Button::new(title)
        .size(ButtonSize::Small)
        .tone(ButtonTone::Ghost)
        .key(id)
        .min_width(32.)
        .on_press_tx(move |s: &mut Ledger, tx| s.run(id, tx))
}
fn space() -> El {
    el().grow(1.)
}
fn view(s: &Ledger, cx: &mut Cx<Ledger>) -> El {
    cx.keyboard_focus_only();
    let p = s.ws.paint(cx);
    let head = row()
        .w_full()
        .h(60.)
        .center_y()
        .px(20.)
        .gap(8.)
        .child(el().w(5.).h(23.).fill(p.accent()))
        .child(text("Ledger").font(p.headline()).color(p.text()).nowrap())
        .child(el().w(14.))
        .child(
            TabBar::new(
                "tabs",
                TABS.map(|(k, t)| TabItem::new(k, t)).into(),
                TABS[s.tab].0,
            )
            .on_pick(Ledger::pick)
            .build(p),
        )
        .child(space())
        .child(
            action("theme", s.ws.theme.label())
                .icon(&icons::CHEVRON_UP_DOWN)
                .label("Next theme")
                .build(p),
        )
        .child(
            action("dark", if p.dark() { "Light" } else { "Dark" })
                .icon(if p.dark() { &icons::SUN } else { &icons::MOON })
                .build(p),
        )
        .child(
            action("commands", "Commands")
                .shortcut_caps(&["Ctrl", "K"])
                .build(p),
        )
        .child({
            let button = action("report", "Report").tone(ButtonTone::Primary);
            let button = if p.theme == DirectionTheme::RetroClassicMac {
                button.shortcut("Space").min_width(88.)
            } else {
                button.shortcut_caps(&["Space"])
            };
            let button = button.build(p);
            if p.theme == DirectionTheme::BraunFunctionalism && p.dark() {
                button.fill(p.text())
            } else {
                button
            }
        });
    let split = SplitPane::new(
        "workbook",
        grid::table(s, p),
        report::panel(s, p, s.pane.width, false, cx.window_size().1),
        &s.pane,
        |s: &mut Ledger| &mut s.pane,
    )
    .collapse_when_compact(false)
    .build(p);
    let body = col()
        .w_full()
        .h_full()
        .fill(p.spec.bg_window)
        .child(head)
        .child(p.divider().key("head-rule"))
        .child(grid::bar(s, p))
        .child(p.divider().key("bar-rule"))
        .child(col().grow(1.).min_h(0.).w_full().child(split))
        .child(p.divider())
        .child(grid::status(s, p));
    let mut layers = vec![];
    match s.overlay {
        Overlay::Report => report::mount(s, p, &mut layers),
        Overlay::Reset => {
            let mut hold = HoldButton::new("confirm", "Hold to reset", s.hold, |s: &mut Ledger| {
                &mut s.hold
            })
            .hold_duration(0.55)
            .on_confirm(|s, tx| {
                if s.overlay == Overlay::Reset {
                    s.commit("Reset workbook", defaults(), tx);
                    s.dismiss(tx)
                }
            })
            .build(p)
            .min_w(128.);
            // Keep the native hold gesture, wash and locked knockout. The resting
            // danger ink needs more contrast on the tinted face than on plain paper.
            if hold.vis.fill.a < 1. {
                hold = hold.border(1.5, p.danger());
                for child in &mut hold.children {
                    if child.text.as_ref().is_some_and(|t| t.color == p.danger()) {
                        *child = std::mem::replace(child, el()).color(color::mix_srgb(
                            p.danger(),
                            p.text(),
                            0.45,
                        ));
                    }
                }
            }
            let card = ModalPanel::alert("guard", "Reset workbook?", ModalWidth::Medium)
                .description("Restore all three sheets to defaults. You can undo this.")
                .button(
                    Button::new("Cancel")
                        .key("cancel")
                        .on_press_tx(Ledger::dismiss)
                        .build(p),
                )
                .button(hold)
                .build(p);
            ModalSheet::new("modal", card)
                .bounds(ScrimBounds::Window)
                .on_close_tx(Ledger::dismiss)
                .mount(p, &mut layers)
        }
        Overlay::None if s.menu.is_open() => {
            let items = ACTIONS.map(|(id, name)| {
                ContextEntry::item(
                    ContextItem::new(name)
                        .key(id)
                        .on_select_tx(move |s: &mut Ledger, tx| s.run(id, tx)),
                )
            });
            s.menu.mount(
                p,
                "actions",
                items.into(),
                |s: &mut Ledger| &mut s.menu,
                &mut layers,
            )
        }
        Overlay::None if s.ws.palette.is_open() => {
            let mut items = ACTIONS
                .into_iter()
                .chain([
                    ("integer", "Format as Integer"),
                    ("decimal", "Format as Decimal"),
                    ("report", "Open report"),
                    ("panel", "Toggle model panel"),
                    ("reset", "Reset workbook…"),
                    ("undo", "Undo"),
                    ("redo", "Redo"),
                ])
                .map(|(id, label)| PaletteItem::new(id, label, "Workbook"))
                .collect::<Vec<_>>();
            items.extend(TABS.map(|(id, name)| PaletteItem::new(id, name, "Sheets")));
            items.extend(s.ws.appearance_items());
            CommandPalette::new(
                &s.ws.palette,
                items,
                |s: &mut Ledger| &mut s.ws.palette,
                Ledger::run,
            )
            .focus_return("commands")
            .mount(p, &mut layers)
        }
        _ => {}
    }
    rune_kit::root(body, layers)
}
pub fn spec() -> AppSpec<Ledger> {
    AppSpec {
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        min_size: Some((1160., 740.)),
        on_key: Some(key),
        poll: Some(|s: &mut Ledger, now, tx| s.ws.tick(now, tx, &mut []) | s.hold.tick(now, tx)),
        scenes: &[
            ("sheet", |_| {}),
            ("formula-edit", |s| {
                s.start();
                s.draft.anchor = s.draft.focus;
            }),
            ("range-stats", |s| {
                s.anchor = 9;
                s.active = 53
            }),
            ("report-sheet", |s| s.overlay = Overlay::Report),
            ("reset-guard", |s| s.overlay = Overlay::Reset),
        ],
        ..AppSpec::new("Ledger", (1280., 800.), Ledger::default, view)
    }
}
pub fn app() -> rune::App<Ledger> {
    rune::App::new(spec()).prewarm_shaders(rune_ui::reactive_field::shaders())
}
