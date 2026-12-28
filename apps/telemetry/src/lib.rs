//! Replay a synthetic write path. No control in this console talks to a real cluster.
#![forbid(unsafe_code)]
mod logs;
mod overview;
mod trace;

use rune::{AppSpec, Cx, El, Key, KeyEvent, Tx, col, el, row, text};
use rune_ui::{
    AppShell, Button, CommandPalette, DirectionTheme, ModalPanel, ModalSheet, Paint, PaletteItem,
    TabBar, TabItem, WorkspaceState,
    confirm_button::{HoldButton, HoldState},
    fonts,
    layers::ModalScope,
    theme::ModalWidth,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Incident {
    Clear,
    Alarm,
    Halted,
}

pub struct App {
    ws: WorkspaceState,
    view: &'static str,
    second: usize,
    incident: Incident,
    hold: HoldState,
    playing: Option<f64>,
    elapsed: f64,
    fleet: overview::Fleet,
    stream: logs::Stream,
    trace: trace::Trace,
}
impl Default for App {
    fn default() -> Self {
        let mut ws = WorkspaceState::from_env(DirectionTheme::Studio, true);
        ws.sidebar.open = false;
        Self {
            ws,
            view: "overview",
            second: 0,
            incident: Incident::Clear,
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
        self.ws.set_theme(theme);
        self.ws.specimen_palette = self.ws.specimen_palette.for_dark(dark);
        self.ws.dark = Some(dark);
    }

    fn go(&mut self, id: &str) {
        if let Some((id, _)) = VIEWS.iter().find(|(k, _)| *k == id) {
            self.view = id;
        }
    }
    fn reviewing(&self) -> bool {
        self.ws.layers.hit("decision").is_some()
    }
    fn review(&mut self, _: &mut Tx) {
        if self.incident == Incident::Alarm {
            self.ws
                .open_modal("decision", "lag-action", ModalScope::Window);
        }
    }
    fn dismiss(&mut self, tx: &mut Tx) {
        self.hold.abort(tx);
        self.ws
            .close_modal("decision", tx, |_: &App| "trace".into());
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
fn command(s: &mut App, id: &str, tx: &mut Tx) {
    if s.ws.run_builtin(id, tx) {
        return;
    }
    let incident = match id {
        "alarm" => Incident::Alarm,
        "reset" => Incident::Clear,
        _ => return s.go(id),
    };
    s.set_incident(incident);
    s.view = "overview";
}
fn key(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // Leave Escape to the active hold, then the modal sheet.
    if s.reviewing() {
        return false;
    }
    let typing = s.view == "logs" && s.stream.search.open;
    if s.ws
        .handle_key::<App>(ev, typing, tx, || "commands".into(), |_, _| {})
    {
        // Relay has tabs instead of a navigation rail.
        s.ws.sidebar.open = false;
        return true;
    }
    if s.ws.palette.is_open() {
        return false;
    }
    if let Key::Text(k) = &ev.key {
        if ev.mods.ctrl
            && let Some(index) = ["1", "2", "3"].iter().position(|id| *id == k)
        {
            s.go(VIEWS[index].0);
            return true;
        }
        if k == "/" && !typing {
            s.view = "logs";
            s.stream.search.open_and_focus("filter-input", tx);
            return true;
        }
    }
    false
}
const REPLAY: rune::WakeKey = rune::WakeKey::new(0x72656c6179);
fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let changed = s.ws.tick(now, tx, &mut []) | s.hold.tick(now, tx);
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
fn target(mut node: El, key: &str, style: impl Fn(El) -> El + Copy) -> El {
    if node.key_ref() == Some(key) {
        return style(node);
    }
    for child in &mut node.children {
        *child = target(std::mem::replace(child, el()), key, style);
    }
    node
}
// Preserve Relay's automation keys and native shortcut hints alongside the visible caps.
fn action(p: Paint, button: Button, hint: &'static str, keys: &[&str]) -> El {
    let button = button.shortcut(keys.join("+")).shortcut_caps(keys).build(p);
    target(button, "shortcut", |caps| caps.key(hint))
}
// Measure the fixed parent, not the trimmed viewport, so the remainder stays
// constant on relayout.
fn row_trim(cx: &Cx<App>, slot: &str, stride: f32, header: f32) -> f32 {
    cx.layout_with(slot, move |r| (r[3] - header).max(0.) % stride)
        .unwrap_or_default()
}
fn rule(p: Paint) -> El {
    el().h(p.hair.max(1.)).w_full().fill(p.spec.border)
}
fn space() -> El {
    el().grow(1.)
}
fn tag(p: Paint, t: impl AsRef<str>) -> El {
    text(p.format_label(t.as_ref()))
        .font(p.label())
        .color(p.muted())
        .nowrap()
}
// Cached views outlive a direction change, so their version has to name the colours they were
// drawn in. Specimen swaps whole palettes under one theme id.
fn stock(p: Paint) -> [u32; 16] {
    let bits = |c: rune::Color| [c.r, c.g, c.b, c.a].map(f32::to_bits);
    let [a, b, c, d] = [p.spec.bg_panel, p.text(), p.muted(), p.accent()].map(bits);
    std::array::from_fn(|i| [a, b, c, d][i / 4][i % 4])
}
fn view(s: &App, cx: &mut Cx<App>) -> El {
    cx.keyboard_focus_only();
    let p = s.ws.paint(cx);
    let [w, h] = cx.layout_size("body").unwrap_or([1264., 784.]);
    let tabs = TabBar::new(
        "views",
        VIEWS.map(|(id, t)| TabItem::new(id, t)).into(),
        s.view,
    )
    .on_pick(|s: &mut App, id| s.go(id))
    .build(p);
    let play = if s.playing.is_some() { "Pause" } else { "Play" };
    let head = row()
        .w_full()
        .px(20.)
        .h(54.)
        .center_y()
        .gap(20.)
        .child(text("Relay").font(p.title()).color(p.text()))
        .children((w > 960.).then(|| text("iad-03").font(p.mono()).color(p.muted()).nowrap()))
        .child(tabs.shrink().min_w(0.))
        .child(space())
        .child(
            Button::new(play)
                .key("play")
                .on_press_tx(App::toggle_replay)
                .build(p),
        )
        .child(action(
            p,
            Button::new("Commands")
                .key("commands")
                .on_press(|s: &mut App| s.ws.palette.open()),
            "command-hint",
            &["Ctrl", "K"],
        ));
    let content = match s.view {
        "waterfall" => trace::body(s, p, w, cx),
        "logs" => logs::body(s, p, w),
        _ => overview::body(s, p, w, h, cx),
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
        .style(s.ws.shell)
        .sidebar_toggle(false)
        .sidebar(&s.ws.sidebar, |s: &mut App| &mut s.ws.sidebar)
        .build(p);
    let mut layers = vec![];
    if s.reviewing() {
        let halt = HoldButton::new("approve", "Hold to halt writes", s.hold, |s: &mut App| {
            &mut s.hold
        })
        .on_confirm(|s, tx| {
            if s.reviewing() && s.incident == Incident::Alarm {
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
            .button(action(
                p,
                Button::new("Keep running")
                    .key("deny")
                    .on_press_tx(App::dismiss),
                "escape-hint",
                &["Esc"],
            ))
            .button(halt)
            .build(p);
        ModalSheet::new("decision", card)
            .bounds(rune_ui::ScrimBounds::Window)
            .on_close_tx(App::dismiss)
            .mount(p, &mut layers);
    } else if s.ws.palette.is_open() {
        let mut items: Vec<_> = VIEWS
            .map(|(id, t)| PaletteItem::new(id, t, "Navigate"))
            .into();
        items.push(if s.incident == Incident::Clear {
            PaletteItem::new("alarm", "Simulate replica lag", "Replay")
        } else {
            PaletteItem::new("reset", "Clear the incident", "Replay")
        });
        items.extend(s.ws.appearance_items());
        CommandPalette::new(
            &s.ws.palette,
            items,
            |s: &mut App| &mut s.ws.palette,
            command,
        )
        .restore_focus_on_run(true)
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
