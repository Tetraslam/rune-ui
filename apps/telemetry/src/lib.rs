//! Replay a synthetic write path. No control in this console talks to a real cluster.
#![forbid(unsafe_code)]
mod logs;
mod overview;
mod trace;

use rune::{AppSpec, Cx, El, Key, KeyEvent, Tx, col, el, row, text};
use rune_ui::{
    AppShell, Button, CommandPalette, Density, DirectionTheme, ModalPanel, ModalSheet, Paint,
    PaletteItem, PaletteState, ShellStyle, SidebarState, TabBar, TabItem,
    confirm_button::{HoldButton, HoldState},
    fonts,
    theme::ModalWidth,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Incident {
    Clear,
    Alarm,
    Halted,
}

pub struct App {
    theme: DirectionTheme,
    dark: bool,
    rail: SidebarState,
    palette: PaletteState,
    view: &'static str,
    second: usize,
    incident: Incident,
    decision: bool,
    hold: HoldState,
    playing: Option<f64>,
    elapsed: f64,
    fleet: overview::Fleet,
    stream: logs::Stream,
    trace: trace::Trace,
}
impl Default for App {
    fn default() -> Self {
        let mut rail = SidebarState::new(200.);
        rail.toggle();
        Self {
            theme: std::env::var("RUNE_THEME")
                .ok()
                .and_then(|s| DirectionTheme::from_id(&s))
                .unwrap_or(DirectionTheme::EvangelionNerv),
            dark: !matches!(
                std::env::var("RUNE_DARK").as_deref(),
                Ok("0" | "false" | "light")
            ),
            rail,
            palette: PaletteState::default(),
            view: "overview",
            second: 0,
            incident: Incident::Clear,
            decision: false,
            hold: Default::default(),
            playing: None,
            elapsed: 0.,
            fleet: Default::default(),
            stream: Default::default(),
            trace: Default::default(),
        }
    }
}
const VIEWS: [(&str, &str); 3] = [
    ("overview", "Overview"),
    ("waterfall", "Trace waterfall"),
    ("logs", "Live logs"),
];
impl App {
    /// Pick the appearance before the first frame without changing process-wide environment.
    pub fn appearance(&mut self, theme: DirectionTheme, dark: bool) {
        self.theme = theme;
        self.dark = dark;
    }

    fn go(&mut self, id: &str) {
        if let Some((id, _)) = VIEWS.iter().find(|(k, _)| *k == id) {
            self.view = id;
        }
    }
    fn review(&mut self, _: &mut Tx) {
        self.decision = self.incident == Incident::Alarm;
    }
    fn dismiss(&mut self, tx: &mut Tx) {
        self.hold.abort(tx);
        self.decision = false;
    }
    fn toggle_replay(&mut self, tx: &mut Tx) {
        if let Some(start) = self.playing.take() {
            self.elapsed += tx.clock() - start;
            tx.cancel_wake(REPLAY);
        } else {
            self.playing = Some(tx.clock());
            tx.wake_at_key(REPLAY, tx.clock() + 1. / 30.);
        }
    }
    fn set_incident(&mut self, incident: Incident) {
        self.incident = incident;
        self.stream.incident(incident);
        self.fleet.sort(incident);
    }
}
fn command(s: &mut App, id: &str, _: &mut Tx) {
    match id {
        "alarm" => {
            s.set_incident(Incident::Alarm);
            s.view = "overview";
        }
        "reset" => {
            s.set_incident(Incident::Clear);
            s.view = "overview";
        }
        "mode" => s.dark = !s.dark,
        _ => {
            if let Some(theme) = DirectionTheme::from_id(id) {
                s.theme = theme;
            } else {
                s.go(id)
            }
        }
    }
}
fn key(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.decision {
        return false;
    }
    if ev.is_command('k') {
        s.palette.toggle();
        return true;
    }
    if s.palette.is_open() {
        return false;
    }
    if let Key::Text(k) = &ev.key {
        if ev.mods.ctrl
            && let Some(index) = ["1", "2", "3"].iter().position(|id| *id == k)
        {
            s.go(VIEWS[index].0);
            return true;
        }
        if k == "/" && (s.view != "logs" || !s.stream.search.open) {
            s.view = "logs";
            s.stream.search.open_and_focus("filter-input", tx);
            return true;
        }
    }
    false
}
const REPLAY: rune::WakeKey = rune::WakeKey::new(0x72656c6179);
fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let changed = s.decision && s.hold.tick(now, tx);
    let Some(start) = s.playing else {
        return changed;
    };
    let elapsed = s.elapsed + (now - start).max(0.);
    let second = elapsed as usize;
    let advanced = s.second != second;
    s.second = second;
    let hz = if s.view == "logs" { 30. } else { 1. };
    tx.wake_at_key(REPLAY, now + (((elapsed * hz).floor() + 1.) / hz - elapsed));
    let appended = s.stream.tick(elapsed);
    changed || (s.view == "overview" && advanced) || (s.view == "logs" && appended)
}
fn grouped(n: usize) -> String {
    if n < 1000 {
        n.to_string()
    } else {
        format!("{},{:03}", grouped(n / 1000), n % 1000)
    }
}
// Stable, independently addressable replay samples, including after log eviction.
fn sample(index: usize, channel: usize) -> usize {
    let mut x = (index as u64).wrapping_add((channel as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    (x ^ (x >> 31)) as usize
}
// Kit controls don't expose individual target geometry through their builders.
fn target(mut node: El, key: &str, style: fn(El) -> El) -> El {
    if node.key_ref() == Some(key) {
        return style(node);
    }
    for child in &mut node.children {
        *child = target(std::mem::replace(child, el()), key, style);
    }
    node
}
fn rule(p: Paint) -> El {
    el().h(p.hair.max(1.)).w_full().fill(p.spec.border)
}
fn space() -> El {
    el().grow(1.)
}
fn tag(p: Paint, t: impl Into<String>) -> El {
    text(t.into()).font(p.label()).color(p.muted()).nowrap()
}
fn view(s: &App, cx: &mut Cx<App>) -> El {
    cx.keyboard_focus_only();
    let p = Paint::from_cx_themed(cx, s.theme, Some(s.dark), Density::Compact);
    let [w, h] = cx.layout_size("body").unwrap_or([1264., 784.]);
    let tabs = TabBar::new(
        "views",
        VIEWS.map(|(id, t)| TabItem::new(id, t)).into(),
        s.view,
    )
    .on_pick(|s: &mut App, id| s.go(id))
    .build(p);
    let head = row()
        .w_full()
        .px(20.)
        .h(54.)
        .center_y()
        .gap(20.)
        .child(text("Relay").font(p.title()).color(p.text()))
        .children((w > 960.).then(|| tag(p, "EDGE · IAD-03")))
        .child(tabs.shrink().min_w(0.))
        .child(space())
        .children((w > 980.).then(|| {
            tag(
                p,
                if s.playing.is_some() {
                    "REPLAY · 1×"
                } else {
                    "REPLAY · PAUSED"
                },
            )
        }))
        .child(
            Button::new(if s.playing.is_some() { "Pause" } else { "Play" })
                .key("play")
                .on_press_tx(App::toggle_replay)
                .build(p),
        )
        .child(
            Button::new("Commands")
                .key("commands")
                .shortcut("Ctrl+K")
                .on_press(|s: &mut App| s.palette.open())
                .build(p)
                .child(rune_ui::surface::mini_caps(
                    p,
                    "command-hint",
                    &["Ctrl", "K"],
                    18.,
                )),
        );
    let content = match s.view {
        "waterfall" => trace::body(s, p, w, cx.layout_size("split-primary")),
        "logs" => logs::body(s, p, w),
        _ => overview::body(
            s,
            p,
            w,
            h,
            cx.layout_size("lag").map_or(156., |size| size[1]),
        ),
    };
    let body = col()
        .w_full()
        .h_full()
        .child(head)
        .child(rule(p))
        .child(col().grow(1.).min_h(0.).w_full().child(content.key(s.view)));
    let shell = AppShell::new("Relay", body)
        .fill_body(true)
        .header(false)
        .style(ShellStyle::FlushHairline)
        .sidebar_toggle(false)
        .sidebar(&s.rail, |s: &mut App| &mut s.rail)
        .build(p);
    let mut layers = vec![];
    if s.decision {
        let halt = HoldButton::new("approve", "Hold to halt writes", s.hold, |s: &mut App| {
            &mut s.hold
        })
        .on_confirm(|s, tx| {
            if s.decision && s.incident == Incident::Alarm {
                s.set_incident(Incident::Halted);
                s.dismiss(tx);
            }
        })
        .build(p);
        let card = ModalPanel::alert("halt", "Halt writes to IAD-03?", ModalWidth::Medium)
            .description("INC-4891 · Journal replica 07 is 92 s behind the leader.")
            .body(rule(p))
            .body(
                text("New writes will queue at the edge. Reads stay online.")
                    .font(p.strong())
                    .color(p.text())
                    .wrap(),
            )
            .body(
                text("Replay queued batches once storage catches up.")
                    .font(p.row_title())
                    .color(p.muted())
                    .wrap(),
            )
            .button(
                Button::new("Keep running")
                    .shortcut("Esc")
                    .key("deny")
                    .on_press_tx(App::dismiss)
                    .build(p)
                    .child(rune_ui::surface::mini_caps(p, "escape-hint", &["Esc"], 18.)),
            )
            .button(halt)
            .build(p);
        ModalSheet::new("decision", card)
            .bounds(rune_ui::ScrimBounds::Window)
            .on_close_tx(App::dismiss)
            .focus_return("lag-action")
            .mount(p, &mut layers);
    } else if s.palette.is_open() {
        let mut items: Vec<_> = VIEWS
            .map(|(id, t)| PaletteItem::new(id, t, "Navigate"))
            .into();
        items.push(if s.incident == Incident::Clear {
            PaletteItem::new("alarm", "Simulate replica lag", "Replay")
        } else {
            PaletteItem::new("reset", "Restore healthy cluster", "Replay")
        });
        items.push(PaletteItem::new(
            "mode",
            "Toggle light / dark",
            "Appearance",
        ));
        items.extend(
            DirectionTheme::VANGUARD
                .iter()
                .map(|t| PaletteItem::new(t.id(), t.label(), "Direction")),
        );
        CommandPalette::new(&s.palette, items, |s: &mut App| &mut s.palette, command)
            .focus_return("commands")
            .mount(p, &mut layers);
    }
    rune_kit::root(shell, layers)
}
pub fn spec() -> AppSpec<App> {
    AppSpec {
        min_size: Some((840., 620.)),
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        poll: Some(poll),
        on_key: Some(key),
        scenes: &[
            ("rest", |_| {}),
            ("alarm", |s| s.set_incident(Incident::Alarm)),
            ("waterfall", |s| s.view = "waterfall"),
            ("logs", |s| s.view = "logs"),
            ("decision", |s| {
                s.set_incident(Incident::Alarm);
                s.review(&mut Tx::default());
            }),
        ],
        ..AppSpec::new("Relay", (1280., 800.), App::default, view)
    }
}
pub fn app() -> rune::App<App> {
    rune::App::new(spec())
}
