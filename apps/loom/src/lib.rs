#![forbid(unsafe_code)]
mod canvas;
pub mod graph;
mod ink;
mod inspector;
use graph::*;
use rune::{AppSpec, Cx, El, Key, KeyEvent, Tx, col, el, row, text};
use rune_ui::{
    confirm_button::{HoldButton, HoldState},
    popover::{ContextEntry, ContextItem},
    prefs::History,
    *,
};
type Pt = [f32; 2];
const IDS: [&str; N] = [
    "embed",
    "norm",
    "qkv",
    "attention",
    "out",
    "residual",
    "mlp",
    "loss",
    "adam",
];
const FIELDS: [(&str, &str); 4] = [
    ("batch", "Batch"),
    ("sequence", "Seq len"),
    ("width", "d_model"),
    ("heads", "Heads"),
];
const MENU: [(&str, &str); 4] = [
    ("remat", "Toggle Activation Ckpt"),
    ("fuse", "Toggle Kernel Fusion"),
    ("upstream", "Focus Upstream"),
    ("restore", "Reset Node Position"),
];
#[derive(Clone, Copy, PartialEq)]
enum Sheet {
    None,
    Memory,
    Reset,
}
#[derive(Clone, Copy, PartialEq)]
struct Snapshot {
    cfg: Config,
    pos: [Pt; N],
}
#[derive(Clone, Copy)]
struct Change {
    before: Snapshot,
    after: Snapshot,
}
pub struct Loom {
    pub ws: WorkspaceState,
    pub selected: usize,
    pub pos: [Pt; N],
    pub zoom: f32,
    pub pan: Pt,
    cfg: Config,
    fields: [ScrubNumber; 4],
    wires: rune::LiveShape,
    frame: [Pt; 2],
    history: History<Change>,
    drag: Option<(Option<usize>, Pt)>,
    hover: Option<usize>,
    panel: bool,
    step_chart: bool,
    menu: ContextMenu,
    sheet: Sheet,
    hold: HoldState,
}
impl Default for Loom {
    fn default() -> Self {
        let cfg = Config::preset(0);
        Self {
            ws: WorkspaceState::from_env(DirectionTheme::BraunFunctionalism, false),
            selected: 3,
            pos: canvas::HOME,
            zoom: 1.,
            pan: [0.; 2],
            cfg,
            fields: controls(cfg),
            wires: rune::LiveShape::new(rune::Shape::with_capacity(660)),
            frame: canvas::bounds(&canvas::HOME),
            history: History::default(),
            drag: None,
            hover: None,
            panel: true,
            step_chart: false,
            menu: ContextMenu::default(),
            sheet: Sheet::None,
            hold: HoldState::default(),
        }
    }
}
fn controls(cfg: Config) -> [ScrubNumber; 4] {
    std::array::from_fn(|i| {
        let (lo, hi, step) = [
            (1., 128., 1.),
            (512., 32768., 512.),
            (1024., 8192., 128.),
            (8., 64., 4.),
        ][i];
        ScrubNumber::new(cfg.dims[i] as f64, lo, hi, step)
            .unwrap_or_else(|| unreachable!())
            .decimals(0)
    })
}
impl Loom {
    // Fields own the live preview. Poll commits the dimensions once the
    // scrub or text edit releases, leaving cfg as the undo baseline.
    fn config(&self) -> Config {
        Config {
            dims: self.fields.each_ref().map(|n| n.value().round() as u64),
            ..self.cfg
        }
    }
    pub fn model(&self) -> Model {
        self.config().estimate()
    }
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            cfg: self.config(),
            pos: self.pos,
        }
    }
    fn apply(&mut self, s: Snapshot) {
        self.cfg = s.cfg;
        self.fields = controls(s.cfg);
        self.pos = s.pos;
    }
    fn record(&mut self, before: Snapshot, action: &str, tx: &Tx) {
        let after = self.snapshot();
        if before != after {
            self.history
                .commit(action, Change { before, after }, None, tx.clock())
        }
    }
    fn select(&mut self, i: usize, tx: &mut Tx) {
        self.selected = i;
        tx.focus_when_shown(IDS[i], true)
    }
    fn cancel_drag(&mut self) {
        if let Some((id, old)) = self.drag.take() {
            if let Some(i) = id {
                self.pos[i] = old
            } else {
                self.pan = old
            }
        }
    }
    fn preset(&mut self, i: usize) {
        self.apply(Snapshot {
            cfg: Config::preset(i),
            pos: canvas::HOME,
        });
        self.selected = if i == 1 { 6 } else { 3 };
        self.fit()
    }
    fn fit(&mut self) {
        self.frame = canvas::bounds(&self.pos);
        self.zoom = 1.;
        self.pan = [0.; 2]
    }
    fn dismiss(&mut self, tx: &mut Tx) {
        self.hold.abort(tx);
        self.sheet = Sheet::None;
        tx.focus_when_shown("reset", true)
    }
    fn run(&mut self, id: &str, tx: &mut Tx) {
        let i = self.selected;
        let before = self.snapshot();
        match id {
            "undo" | "redo" => {
                if let Some(e) = if id == "redo" {
                    self.history.redo()
                } else {
                    self.history.undo()
                } {
                    let c = e.ops[0];
                    self.apply(if id == "redo" { c.after } else { c.before })
                }
                return;
            }
            "theme" => self.ws.step_theme(1),
            "dark" => self.ws.toggle_dark(tx),
            "commands" => self.ws.palette.open(),
            "memory" => self.sheet = Sheet::Memory,
            "reset" => self.sheet = Sheet::Reset,
            "toggle-inspector" => self.panel = !self.panel,
            "fit" => self.fit(),
            "in" => self.zoom = (self.zoom * 1.2).min(3.),
            "out-zoom" => self.zoom = (self.zoom / 1.2).max(0.45),
            "flash" => self.cfg.flash ^= true,
            "checkpoint" => self.cfg.checkpoint ^= true,
            "device" => self.cfg.h200 ^= true,
            "remat" if i != 8 => self.cfg.remat[i] ^= true,
            "bypass" if matches!(i, 1 | 6) => self.cfg.bypass[i] ^= true,
            "fuse" => self.cfg.fuse[i] ^= true,
            "restore" => self.pos[i] = canvas::HOME[i],
            "upstream" => self.select(i.saturating_sub(1), tx),
            "downstream" => self.select((i + 1).min(N - 1), tx),
            _ => {
                if let Some(j) = PRESETS.iter().position(|x| x.0 == id) {
                    self.preset(j)
                } else if let Some(j) = DTYPES.iter().position(|x| *x == id) {
                    self.cfg.dtype = j
                } else {
                    self.ws.run_builtin(id, tx);
                }
            }
        }
        self.record(before, id, tx)
    }
}
fn key(s: &mut Loom, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.drag.is_some() {
        if e.key == Key::Escape {
            s.cancel_drag()
        }
        return true;
    }
    if s.sheet != Sheet::None || s.menu.is_open() {
        return false;
    }
    if s.ws
        .handle_key::<Loom>(e, tx.text_focused(), tx, || "commands".into(), |_, _| {})
    {
        return true;
    }
    if tx.text_focused() || s.ws.palette.is_open() || s.fields.iter().any(ScrubNumber::is_busy) {
        return false;
    }
    if e.is_command('z')
        || ((e.mods.ctrl || e.mods.cmd)
            && matches!(&e.key,Key::Text(t) if t.eq_ignore_ascii_case("z")))
    {
        s.run(if e.mods.shift { "redo" } else { "undo" }, tx);
        return true;
    }
    if e.mods.ctrl || e.mods.cmd || e.mods.alt {
        return false;
    }
    let delta = match &e.key {
        Key::Left | Key::Up => N - 1,
        Key::Down | Key::Right => 1,
        Key::Tab => {
            if e.mods.shift {
                N - 1
            } else {
                1
            }
        }
        Key::Text(t) => match t.as_str() {
            "j" => 1,
            "k" => N - 1,
            " " => {
                s.run("memory", tx);
                return true;
            }
            "0" => {
                s.fit();
                return true;
            }
            "+" | "=" => {
                s.run("in", tx);
                return true;
            }
            "-" => {
                s.run("out-zoom", tx);
                return true;
            }
            _ => return false,
        },
        _ => return false,
    };
    s.select((s.selected + delta) % N, tx);
    true
}
fn action(id: &'static str, title: &str) -> Button {
    Button::new(title)
        .key(id)
        .size(ButtonSize::Small)
        .tone(ButtonTone::Neutral)
        .min_width(30.)
        .on_press_tx(move |s: &mut Loom, tx| s.run(id, tx))
}
fn space() -> El {
    el().grow(1.)
}
fn toggle(p: Paint, id: &'static str, label: &str, on: bool) -> Button {
    let b = action(id, label).active(on && p.theme != DirectionTheme::RetroClassicMac);
    if on { b.icon(&icons::CHECK) } else { b }
}
fn precision(p: Paint, selected: usize) -> El {
    // Preserve stable individual command keys and native Win95 latching.
    row()
        .gap(2.)
        .center_y()
        .px(2.)
        .py(2.)
        .border(1., p.spec.border_strong)
        .radius(p.round(6.))
        .role("group")
        .label("Precision")
        .children(DTYPES.into_iter().enumerate().map(|(i, d)| {
            let on = i == selected;
            let mut b = action(d, d)
                .active(on && p.theme != DirectionTheme::RetroClassicMac)
                .build(p)
                .checked(on);
            if on && p.theme == DirectionTheme::RetroClassicMac {
                b = b.fill(p.text());
                for child in &mut b.children {
                    if child.text.is_some() {
                        *child = std::mem::replace(child, el()).color(p.spec.bg_panel);
                    }
                }
            }
            b
        }))
}
fn view(s: &Loom, cx: &mut Cx<Loom>) -> El {
    let p = s.ws.paint(cx);
    let m = s.model();
    let [w, h] = cx.layout_size("plane").unwrap_or([918., 628.]);
    let mut memory = action("memory", "Memory")
        .shortcut_caps(&["Space"])
        .tone(ButtonTone::Primary)
        .build(p);
    if p.theme == DirectionTheme::GameBoyDmg {
        // A reverse-video LCD key reads more sharply than a translucent wash.
        if let Some(chord) = memory
            .children
            .iter_mut()
            .find(|c| c.key_ref() == Some("shortcut"))
        {
            *chord = row()
                .key("shortcut")
                .px(4.)
                .h(18.)
                .center()
                .fill(p.spec.bg_window)
                .child(text("Space").font(p.meta()).color(p.text()).nowrap())
                .a11y_hidden();
        }
    }
    let header = row()
        .w_full()
        .h(56.)
        .px(18.)
        .center_y()
        .gap(8.)
        .child(el().size(6., 23.).fill(p.accent()))
        .child(text("Loom").font(p.headline()).color(p.text()))
        .child(el().w(12.))
        .child(
            TabBar::new(
                "models",
                PRESETS.map(|(id, label)| TabItem::new(id, label)).into(),
                PRESETS[s.cfg.preset].0,
            )
            .on_pick(|s: &mut Loom, id| {
                if let Some(i) = PRESETS.iter().position(|x| x.0 == id) {
                    let before = s.snapshot();
                    s.preset(i);
                    let after = s.snapshot();
                    if before != after {
                        s.history
                            .commit("Load preset", Change { before, after }, None, 0.)
                    }
                }
            })
            .build(p),
        )
        .child(space())
        .child(
            action("theme", s.ws.theme.label())
                .icon(&icons::CHEVRON_UP_DOWN)
                .build(p),
        )
        .child(action("dark", if p.dark() { "Light" } else { "Dark" }).build(p))
        .child(
            action("commands", "Commands")
                .shortcut_caps(&[
                    if cfg!(target_os = "macos") {
                        "⌘"
                    } else {
                        "Ctrl"
                    },
                    "K",
                ])
                .build(p),
        )
        .child(memory);
    let mut params = row()
        .w_full()
        .h(52.)
        .center_y()
        .px(18.)
        .gap(10.)
        .fill(p.spec.bg_panel);
    for (i, (id, label)) in FIELDS.into_iter().enumerate() {
        if i != 0 {
            params = params.child(el().size(1., 20.).fill(p.spec.border_strong));
        }
        params = params.child(
            row()
                .center_y()
                .gap(6.)
                .child(
                    text(label)
                        .font(p.meta())
                        .color(ink::quiet(p, p.spec.bg_panel)),
                )
                .child(
                    s.fields[i]
                        .build(p, id, label, move |s: &mut Loom| &mut s.fields[i])
                        .w(match i {
                            1 | 2 if p.theme == DirectionTheme::RawText => 84.,
                            1 | 2 => 76.,
                            _ => 68.,
                        }),
                ),
        );
    }
    params = params
        .child(space())
        .child(precision(p, m.cfg.dtype))
        .child(
            el().size(1., 22.)
                .fill(if p.theme == DirectionTheme::BraunFunctionalism {
                    color::mix_srgb(p.spec.border_strong, p.text(), 0.3)
                } else {
                    p.spec.border_strong
                }),
        )
        .child(
            toggle(p, "flash", "FlashAttn", s.cfg.flash)
                .build(p)
                .checked(s.cfg.flash),
        )
        .child(
            toggle(p, "checkpoint", "Act. ckpt", s.cfg.checkpoint)
                .build(p)
                .checked(s.cfg.checkpoint),
        );
    let history_button = |id, label: &str, enabled: bool| {
        if !enabled && p.theme == DirectionTheme::EvangelionNerv {
            Button::new(label)
                .key(id)
                .size(ButtonSize::Small)
                .build(p)
                .disabled(true)
                .layer_opacity(0.46)
        } else {
            action(id, label).disabled(!enabled).build(p)
        }
    };
    let footer = row()
        .h(42.)
        .px(12.)
        .center_y()
        .gap(6.)
        .w_full()
        .child(action("out-zoom", "−").label("Zoom out").build(p))
        .child(
            text(format!("{:.0}%", 100. * s.zoom))
                .font(p.mono())
                .color(p.text()),
        )
        .child(action("in", "+").label("Zoom in").build(p))
        .child(action("fit", "Fit").shortcut_caps(&["0"]).build(p))
        .child(space())
        .child(history_button("undo", "Undo", s.history.can_undo()))
        .child(history_button("redo", "Redo", s.history.can_redo()))
        .child(action("reset", "Reset…").build(p))
        .child(
            action("toggle-inspector", "Inspector")
                .icon(&icons::LAYOUT_RIGHT)
                .build(p)
                .checked(s.panel),
        );
    let mut main = row().w_full().grow(1.).min_h(0.).child(
        col()
            .grow(1.)
            .min_w(0.)
            .h_full()
            .child(
                el().key("plane")
                    .grow(1.)
                    .w_full()
                    .min_h(0.)
                    .clip_soft(0.)
                    .child(canvas::draw(s, p, &m, [w, h])),
            )
            .child(p.divider())
            .child(footer),
    );
    if s.panel {
        main = main.child(inspector::rail(s, p, &m))
    }
    let body = col()
        .w_full()
        .h_full()
        .fill(p.spec.bg_window)
        .child(header)
        .child(p.divider().key("header-rule"))
        .child(params)
        .child(p.divider())
        .child(main);
    AppFrame::new("Loom", s, lens!(Loom=>ws), body)
        .no_sidebar()
        .header_idiomatic()
        .fill_body(true)
        .focus_return("commands")
        .commands(
            MENU.into_iter()
                .chain(PRESETS)
                .chain([
                    ("memory", "Memory profile"),
                    ("reset", "Reset graph…"),
                    ("toggle-inspector", "Toggle inspector"),
                    ("fit", "Fit graph"),
                    ("undo", "Undo"),
                    ("redo", "Redo"),
                ])
                .map(|(id, t)| PaletteItem::new(id, t, "Graph"))
                .collect(),
            Loom::run,
        )
        .overlays(|p, layers| inspector::overlays(s, p, &m, layers))
        .build(cx)
}
pub fn spec() -> AppSpec<Loom> {
    AppSpec {
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        min_size: Some((1200., 780.)),
        on_key: Some(key),
        poll: Some(|s: &mut Loom, now, tx| {
            let [a, b, c, d] = &mut s.fields;
            let dirty = s.ws.tick(now, tx, &mut [a, b, c, d]) | s.hold.tick(now, tx);
            if !s.fields.iter().any(ScrubNumber::is_busy) && s.cfg.dims != s.config().dims {
                let before = Snapshot {
                    cfg: s.cfg,
                    pos: s.pos,
                };
                s.cfg = s.config();
                s.record(before, "Edit dimensions", tx);
                return true;
            }
            dirty
        }),
        scenes: &[
            ("graph", |_| {}),
            ("bottleneck", |s| {
                s.cfg.dims[1] = 16384;
                s.fields = controls(s.cfg);
                s.cfg.flash = false
            }),
            ("memory-sheet", |s| s.sheet = Sheet::Memory),
            ("reset-guard", |s| s.sheet = Sheet::Reset),
            ("moe-preset", |s| s.preset(1)),
        ],
        ..AppSpec::new("Loom", (1280., 800.), Loom::default, view)
    }
}
pub fn app() -> rune::App<Loom> {
    rune::App::new(spec()).prewarm_shaders(rune_ui::reactive_field::shaders())
}
