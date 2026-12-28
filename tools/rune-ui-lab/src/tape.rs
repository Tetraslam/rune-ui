use crate::Result;
use rune::{Env, Key, KeyEvent, Runtime};
use rune_ui_showcase::App;
pub type Rt = Runtime<App>;
#[derive(Clone, Copy, Debug)]
pub struct Appearance {
    pub size: (f32, f32),
    pub scale: f32,
    pub dark: bool,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            size: (1280., 800.),
            scale: 2.,
            dark: false,
        }
    }
}
impl Appearance {
    pub fn runtime(self) -> Rt {
        self.mount::<App>(CASES[0], false)
    }
    pub fn mount<S: Demo>(self, c: Case, reduced: bool) -> Runtime<S> {
        self.scene::<S>(c.scene::<S>(), reduced)
    }
    pub fn scene<S: Demo>(self, name: &str, reduced: bool) -> Runtime<S> {
        let env = Env::new(self.dark, self.scale);
        let spec = S::spec();
        let mut rt = S::app(spec).headless_runtime(self.size, env);
        rt.set_system_reduced_motion(reduced);
        if let Some((_, scene)) = S::spec().scenes.iter().find(|(k, _)| *k == name) {
            scene(&mut rt.state)
        }
        rt
    }
}
pub trait Demo: Sized + 'static {
    const ID: &'static str = "fixture";
    const CASES: &'static [Case];
    fn spec() -> rune::AppSpec<Self>;
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune::App::new(spec)
    }
    fn dismiss(_: &mut Runtime<Self>) {}
    fn state(&self) -> String {
        String::new()
    }
    fn verify(_: &Runtime<Self>, _: Case, _: usize) -> Option<&'static str> {
        None
    }
}
impl Demo for App {
    const ID: &'static str = "showcase";
    const CASES: &'static [Case] = &CASES;
    fn spec() -> rune::AppSpec<Self> {
        rune_ui_showcase::spec()
    }
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune_ui_showcase::app_with_spec(spec)
    }
    fn dismiss(rt: &mut Rt) {
        rt.update(|s, tx| s.toasts.dismiss(None, tx))
    }
    fn state(&self) -> String {
        format!(
            "{} {:?} {} {} {} {} {} {}",
            self.list.selected,
            self.list.picked,
            self.split.key(),
            self.run,
            self.settings.snippets,
            self.reply_open,
            self.dialog.is_some(),
            self.palette.is_open()
        )
    }
    fn verify(rt: &Rt, c: Case, t: usize) -> Option<&'static str> {
        c.checkpoint(rt, t)
    }
}
impl Demo for telemetry::App {
    const ID: &'static str = "telemetry";
    const CASES: &'static [Case] = OPS;
    fn spec() -> rune::AppSpec<Self> {
        telemetry::spec()
    }
    fn verify(rt: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        match (c.name, t) {
            ("waterfall-expand", 25) if rt.presented("track-13").is_some() => {
                Some("collapse failed")
            }
            ("waterfall-expand", 62) if rt.presented("track-13").is_none() => Some("expand failed"),
            ("logs-stick-to-bottom", 7 | 160) if rt.scroll_at_bottom("tail-0") != Some(true) => {
                Some("tail not pinned")
            }
            ("logs-stick-to-bottom", 130) if rt.scroll_at_bottom("tail-0") != Some(false) => {
                Some("tail jumped")
            }
            ("halt-guard", 18) if rt.presented("approve").is_none() => Some("early halt"),
            ("halt-guard", 215)
                if rt.presented("lag-action").is_some() || rt.presented("approve").is_some() =>
            {
                Some("halt did not commit")
            }
            _ => None,
        }
    }
}
const ATELIER: &[Case] = &[
    Case {
        name: "viewport-marquee-snap",
        roi: "viewport-canvas",
        tape: &[
            (6, Move("viewport-canvas")),
            (12, HoverOnly("viewport-canvas", 32., -15.)),
            (18, Down("gizmo-fillet")),
            (20, DragBy(2., 0., false)),
            // 17pt past the deadband: 4.5 + 17 * 0.08 = 5.86, captured by the 6mm detent.
            (26, DragBy(18., 0., true)),
        ],
    },
    Case {
        name: "fillet-scrub-undo",
        roi: "command-card",
        tape: &[
            (6, Down("cmd-radius-value")),
            (14, DragBy(24., 0., true)),
            (30, Tap("undo")),
            (46, Tap("redo")),
            (62, Escape),
        ],
    },
    Case {
        name: "blueprint-quicklook",
        roi: "blueprint-look-panel",
        tape: &[
            (6, Char(" ")),
            (38, Right),
            (70, Right),
            (102, Left),
            (134, Escape),
        ],
    },
    Case {
        name: "outliner-toggle-context",
        roi: "outliner",
        tape: &[
            (6, Escape),
            (38, Tap("vis-base-flange")),
            (54, Tap("lock-boss-collar")),
        ],
    },
    Case {
        name: "palette-command",
        roi: "palette-panel",
        tape: &[(6, Enter)],
    },
];
impl Demo for atelier::Atelier {
    const ID: &'static str = "atelier";
    const CASES: &'static [Case] = ATELIER;
    fn spec() -> rune::AppSpec<Self> {
        atelier::spec()
    }
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune::App::new(spec).prewarm_shaders(rune_ui::reactive_field::shaders())
    }
    fn state(&self) -> String {
        format!(
            "{:?} {} {} {} {} {} {}",
            self.tool,
            self.params().fillet,
            self.history.len(),
            self.blueprint_open,
            self.blueprint_sheet,
            self.visible("base-flange"),
            self.locked("boss-collar")
        )
    }
    fn verify(r: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        let s = &r.state;
        let radius = s.params().fillet;
        match (c.name, t) {
            ("viewport-marquee-snap", 12) => {
                let Some(([_, _, w, h], ..)) = r.presented("viewport-canvas") else {
                    return Some("missing viewport canvas");
                };
                let [x, y] = s.cursor_screen.get();
                ((x - (w / 2. + 32.)).abs() > 0.5 || (y - (h / 2. - 15.)).abs() > 0.5)
                    .then_some("pure hover did not move the live crosshair")
            }
            ("viewport-marquee-snap", 26) if (s.hitstop.pulse > 0.) == r.reduced_motion() => {
                Some("snap pulse did not respect motion preference")
            }
            ("viewport-marquee-snap", 22) if radius != 4.5 || !s.history.is_empty() => {
                Some("gizmo moved inside deadband")
            }
            ("viewport-marquee-snap", 36) if radius != 6. || s.history.len() != 1 => {
                Some("expected one 6mm snap edit")
            }
            ("fillet-scrub-undo", 20 | 52) if radius != 7.5 => {
                Some("scrub/redo did not reach 7.5mm")
            }
            ("fillet-scrub-undo", 36) if radius != 4.5 => Some("undo did not restore radius"),
            ("fillet-scrub-undo", 106)
                if radius != 4.5 || r.presented("command-card").is_some() =>
            {
                Some("fillet preview not cancelled")
            }
            ("blueprint-quicklook", 30 | 62 | 94 | 126) => {
                let sheet = match t {
                    30 => 0,
                    94 => 2,
                    _ => 1,
                };
                (!s.blueprint_open
                    || s.blueprint_sheet != sheet
                    || r.presented(&format!("blueprint-sheet-{sheet}")).is_none())
                .then_some("wrong blueprint sheet")
            }
            ("blueprint-quicklook", 178)
                if s.blueprint_open || r.presented_focus_key() != Some("open-blueprint") =>
            {
                Some("blueprint did not return focus")
            }
            ("outliner-toggle-context", 4 | 32) if s.menu.is_open() != (t == 4) => {
                Some("wrong context menu state")
            }
            ("outliner-toggle-context", 44 | 60) if s.visible("base-flange") => {
                Some("flange not hidden")
            }
            ("outliner-toggle-context", 60) if !s.locked("boss-collar") => {
                Some("collar not locked")
            }
            ("palette-command", 36)
                if s.tool != atelier::Tool::Fillet || r.presented("command-card").is_none() =>
            {
                Some("Fillet Edges did not open command card")
            }
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Action {
    HoverOnly(&'static str, f32, f32),
    Enter,
    Move(&'static str),
    Leave,
    Down(&'static str),
    Up(&'static str),
    Tap(&'static str),
    Char(&'static str),
    Escape,
    Next,
    Dismiss,
    Wheel(f32),
    Scroll(&'static str, f32),
    Left,
    Right,
    // Relative to the last pointer sample, independent of a moving handle or pressed bevel.
    DragBy(f32, f32, bool),
}
use Action::*;
#[derive(Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    pub roi: &'static str,
    pub tape: &'static [(usize, Action)],
}
pub const CASES: [Case; 9] = [
    Case {
        name: "hover",
        roi: "row-rack",
        tape: &[(6, Move("row-rack")), (42, Leave)],
    },
    Case {
        name: "button",
        roi: "compose",
        tape: &[
            (6, Move("compose")),
            (15, Down("compose")),
            (32, Up("compose")),
            (78, Escape),
        ],
    },
    Case {
        name: "tab",
        roi: "splits",
        tape: &[(6, Tap("tab-notices")), (54, Tap("tab-people"))],
    },
    Case {
        name: "list",
        roi: "mail-scroll",
        tape: &[
            (6, Next),
            (12, Next),
            (18, Next),
            (24, Next),
            (30, Next),
            (36, Next),
            (42, Next),
            (48, Next),
            (52, Wheel(-10.)),
            (54, Wheel(-22.)),
            (56, Wheel(-36.)),
            (58, Wheel(-23.)),
            (60, Wheel(-10.)),
            (62, Wheel(-3.)),
        ],
    },
    Case {
        name: "reply",
        roi: "reader-foot",
        tape: &[
            (6, Move("row-rack")),
            (18, Char("r")),
            // Leave the focused text editor, then close the reply.
            (72, Escape),
            (80, Escape),
            (84, Leave),
        ],
    },
    Case {
        name: "modal",
        roi: "compose-fields",
        tape: &[(6, Char("c")), (66, Escape)],
    },
    Case {
        name: "toast",
        roi: "toast",
        tape: &[(6, Char("e")), (72, Dismiss)],
    },
    Case {
        name: "runs",
        roi: "runs-scroll",
        tape: &[(6, Next), (24, Next), (45, Char("v"))],
    },
    Case {
        name: "settings",
        roi: "snippets",
        tape: &[(6, Char(",")), (56, Tap("snippets/switch"))],
    },
];
const OPS: &[Case] = &[
    Case {
        name: "rest",
        roi: "journal",
        tape: &[(6, Move("journal")), (42, Leave)],
    },
    Case {
        name: "alarm",
        roi: "lag-action",
        tape: &[(6, Tap("lag-action")), (64, Escape)],
    },
    Case {
        name: "waterfall-expand",
        roi: "track-12",
        tape: &[
            (6, Tap("track-12")),
            (14, Left),
            (46, Tap("track-12")),
            (68, Leave),
        ],
    },
    Case {
        name: "logs-stick-to-bottom",
        roi: "tail-0",
        tape: &[
            (12, Scroll("tail-0", 260.)),
            (140, Tap("jump")),
            (170, Leave),
        ],
    },
    Case {
        name: "halt-guard",
        roi: "approve",
        tape: &[
            (6, Tap("lag-action")),
            (14, Tap("approve")),
            (142, Down("approve")),
            (210, Up("approve")),
        ],
    },
];
impl Case {
    pub fn scene<S: Demo>(self) -> &'static str {
        match self.name {
            "viewport-marquee-snap" | "blueprint-quicklook" => "viewport",
            "fillet-scrub-undo" => "fillet-active",
            "outliner-toggle-context" => "outliner-context",
            "palette-command" => "palette",
            "runs" => "running",
            "rest" => "rest",
            "alarm" | "halt-guard" => "alarm",
            "waterfall-expand" => "waterfall",
            "logs-stick-to-bottom" => "logs",
            _ => "view",
        }
    }
    pub fn end(self) -> usize {
        self.tape[self.tape.len() - 1].0 + 48
    }
    pub fn actions(self, tick: usize, fps: usize) -> impl Iterator<Item = Action> {
        self.tape
            .iter()
            .filter(move |(at, _)| (*at * fps).div_ceil(120) == tick)
            .map(|(_, a)| *a)
    }
}
pub fn key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Default::default(),
    });
}
pub fn center<S: 'static>(rt: &Runtime<S>, k: &str) -> Result<(f32, f32)> {
    if let Some((parent, key)) = k.split_once('/') {
        let node = rt
            .elements()
            .into_iter()
            .find(|e| {
                !e.exiting
                    && e.key.as_deref() == Some(key)
                    && e.path.split('/').any(|s| s == parent)
            })
            .ok_or_else(|| format!("missing target {k}"))?;
        let [x, y, w, h] = node.rect;
        return Ok((x + w / 2., y + h / 2.));
    }
    // A scrolled card's layout center may be outside its viewport.
    rt.core().find_shown(k)
}
pub fn dispatch<S: Demo>(rt: &mut Runtime<S>, a: Action) -> Result {
    match a {
        Move(k) | Down(k) | Up(k) | Tap(k) => {
            let (x, y) = center(rt, k)?;
            rt.pointer_move(x, y);
            if matches!(a, Down(_) | Tap(_)) {
                rt.pointer_down(x, y)
            }
            if matches!(a, Up(_) | Tap(_)) {
                rt.pointer_up(x, y)
            }
        }
        Enter => key(rt, Key::Enter),
        HoverOnly(k, dx, dy) => {
            let (x, y) = center(rt, k)?;
            rt.pointer_move(x + dx, y + dy);
        }
        Leave => rt.pointer_leave(),
        Char(c) => key(rt, Key::Text(c.into())),
        Escape => key(rt, Key::Escape),
        Next => key(rt, Key::Down),
        Wheel(dy) => {
            let (x, y) = center(rt, "mail-scroll")?;
            rt.wheel(x, y, dy)
        }
        Dismiss => S::dismiss(rt),
        Left => key(rt, Key::Left),
        Right => key(rt, Key::Right),
        Scroll(k, d) => {
            let (x, y) = center(rt, k)?;
            rt.pointer_move(x, y);
            rt.wheel(x, y, d)
        }
        DragBy(dx, dy, release) => {
            let (x, y) = rt.pointer().ok_or("relative drag without a pointer")?;
            rt.pointer_move(x + dx, y + dy);
            if release {
                rt.pointer_up(x + dx, y + dy)
            }
        }
    }
    Ok(())
}

// Verify the input actually reached the intended layer, even if layout and ink look fine.
impl Case {
    pub fn checkpoint(self, rt: &Rt, tick: usize) -> Option<&'static str> {
        let s = &rt.state;
        let (ok, msg) = match (self.name, tick) {
            ("settings", 57) => (!s.settings.snippets, "switch did not toggle"),
            ("runs", 26) => (s.run != 0, "run selection did not move"),
            ("reply", 19) => (s.reply_open, "reply did not open"),
            ("reply", 85) => (!s.reply_open, "reply stayed open"),
            ("modal", 7) | ("button", 33) => (s.dialog.is_some(), "compose did not open"),
            ("modal", 67) | ("button", 79) => (s.dialog.is_none(), "compose stayed open"),
            ("toast", 7) => (!s.toasts.is_empty(), "archive produced no toast"),
            ("toast", 105) => (s.toasts.is_empty(), "toast stayed open"),
            ("tab", 7) => (s.split.key() == "notices", "notices tab not selected"),
            ("tab", 55) => (s.split.key() == "people", "people tab not selected"),
            ("list", 49) => (s.list.selected == 8, "list navigation did not reach row 8"),
            ("list", 64) => (
                rt.scroll_offset_f64("mail-scroll")
                    .is_some_and(|(_, y)| y > 0.),
                "list did not scroll",
            ),
            _ => return None,
        };
        (!ok).then_some(msg)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tapes_reach_their_targets() {
        exercise::<atelier::Atelier>();
        exercise::<App>();
        exercise::<telemetry::App>();
    }
    fn exercise<S: Demo>() {
        for &c in S::CASES {
            assert!(S::spec().scenes.iter().any(|(k, _)| *k == c.scene::<S>()));
            let mut rt = Appearance::default().mount::<S>(c, false);
            rt.frame(0.);
            for t in 0..=c.end() + 48 {
                for a in c.actions(t, 120) {
                    dispatch(&mut rt, a).unwrap()
                }
                rt.frame(if t == 0 { 0. } else { 1. / 120. });
                if let Some(reason) = S::verify(&rt, c, t) {
                    panic!("{} @{t}: {reason}", c.name)
                }
            }
        }
    }
}
