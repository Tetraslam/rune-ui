//! Replay a synthetic write path. No control in this console talks to a real cluster.
#![forbid(unsafe_code)]
mod logs;
mod overview;
mod trace;

use rune::{AppSpec, Cx, El, Key, KeyEvent, Tx, col, el, row, text};
use rune_ui::{
    AppShell, CommandPalette, DecisionCard, Density, DirectionTheme, ModalSheet, Paint,
    PaletteItem, PaletteState, SettleGuard, ShellStyle, SidebarState, TabBar, TabItem, fonts,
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
    decision: Option<SettleGuard>,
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
            decision: None,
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
    fn review(&mut self, tx: &mut Tx) {
        if self.incident == Incident::Alarm && self.decision.is_none() {
            let mut guard = SettleGuard::new();
            guard.arm_tx(tx);
            self.decision = Some(guard);
        }
    }
    fn halt(&mut self) {
        if self.incident == Incident::Alarm
            && self.decision.as_ref().is_some_and(SettleGuard::is_ready)
        {
            self.incident = Incident::Halted;
            self.decision = None;
        }
    }
}
fn command(s: &mut App, id: &str, _: &mut Tx) {
    match id {
        "alarm" => {
            s.incident = Incident::Alarm;
            s.view = "overview";
        }
        "reset" => {
            s.incident = Incident::Clear;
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
    if s.decision.is_some() {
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
fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let mut changed = s.decision.as_mut().is_some_and(|g| g.tick(now));
    let second = now as usize;
    if s.second != second {
        s.second = second;
        changed |= s.view == "overview";
    }
    tx.wake_at((second + 1) as f64);
    if s.view == "logs" {
        changed |= s.stream.tick(now, tx);
    }
    changed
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
fn action(p: Paint, k: &str, t: impl Into<String>, f: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    let t = t.into();
    row()
        .key(k.to_owned())
        .role("button")
        .label(t.clone())
        .focusable(true)
        .focus_ring(1., 2., p.accent())
        .center()
        .px(12.)
        .h(30.)
        .border(1., p.spec.border_strong)
        .hover(p.k.c.hover)
        .press(p.k.c.pressed)
        .on_press(f)
        .child(text(t).font(p.strong()).color(p.accent()))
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
        .child(text("Relay").font(p.title()).color(p.accent()))
        .children((w > 960.).then(|| tag(p, "EDGE  /  IAD-03")))
        .child(el().w(410.).child(tabs))
        .child(space())
        .children((w > 1020.).then(|| tag(p, "SIMULATION")))
        .child(action(p, "commands", "Commands   Ctrl K", |s, _| {
            s.palette.open()
        }));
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
        .child(col().grow(1.).min_h(0.).w_full().child(content));
    let shell = AppShell::new("Relay", body)
        .fill_body(true)
        .header(false)
        .style(ShellStyle::FlushHairline)
        .sidebar_toggle(false)
        .sidebar(&s.rail, |s: &mut App| &mut s.rail)
        .build(p);
    let mut layers = vec![];
    if let Some(g) = &s.decision {
        let card = DecisionCard::new("halt", "Halt writes to IAD-03?")
            .fact("Incident", "INC-4891  /  Replica lag")
            .fact("Impact", "New writes queue at the edge. Reads stay online.")
            .fact(
                "Recovery",
                "Replay queued batches after storage catches up.",
            )
            .deny_label("Keep running")
            .approve_label("Halt writes")
            .approve_tone(rune_ui::ButtonTone::Danger)
            .settle_ready(g.is_ready())
            .on_approve(|s: &mut App, _| s.halt())
            .on_deny(|s: &mut App, _| s.decision = None)
            .build_for_sheet(p);
        ModalSheet::new("decision", card)
            .bounds(rune_ui::ScrimBounds::Window)
            .on_close(|s: &mut App| s.decision = None)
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
            ("alarm", |s| s.incident = Incident::Alarm),
            ("waterfall", |s| s.view = "waterfall"),
            ("logs", |s| s.view = "logs"),
            ("decision", |s| {
                s.incident = Incident::Alarm;
                s.review(&mut Tx::default());
            }),
        ],
        ..AppSpec::new("Relay", (1280., 800.), App::default, view)
    }
}
pub fn app() -> rune::App<App> {
    rune::App::new(spec())
}
