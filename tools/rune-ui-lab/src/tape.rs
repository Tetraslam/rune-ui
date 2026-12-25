use crate::Result;
use rune::{Env, Key, KeyEvent, Runtime};
use rune_ui_showcase::{App, app};
pub type Rt = Runtime<App>;
pub const SCALE: f32 = 2.;
pub const SIZE: (f32, f32) = (1280., 800.);
#[derive(Clone, Copy, Default)]
pub struct Appearance {
    pub theme: Option<rune_ui::DirectionTheme>,
    pub dark: bool,
}
impl Appearance {
    pub fn state(self) -> App {
        let mut state = App::default();
        if let Some(theme) = self.theme {
            state.set_theme(theme);
        }
        if self.dark {
            state.dark = Some(true);
        }
        state
    }
    pub fn runtime(self) -> Rt {
        let state = self.state();
        let env = Env::new(state.is_dark(), SCALE);
        app().init(move || state).headless_runtime(SIZE, env)
    }
}
pub fn runtime() -> Rt {
    Appearance::default().runtime()
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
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
}
use Action::*;
#[derive(Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    pub roi: &'static str,
    pub tape: &'static [(usize, Action)],
}
pub const CASES: [Case; 7] = [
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
];
impl Case {
    pub fn lookup(name: &str) -> Result<Self> {
        CASES
            .into_iter()
            .find(|c| c.name == name.strip_prefix("showcase/").unwrap_or(name))
            .ok_or_else(|| format!("unknown case {name}"))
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
pub fn key(rt: &mut Rt, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Default::default(),
    });
}
pub fn center(rt: &Rt, k: &str) -> Result<(f32, f32)> {
    rt.find(k).ok_or_else(|| format!("missing target {k}"))
}
pub fn dispatch(rt: &mut Rt, a: Action) -> Result {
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
        Leave => rt.pointer_leave(),
        Char(c) => key(rt, Key::Text(c.into())),
        Escape => key(rt, Key::Escape),
        Next => key(rt, Key::Down),
        Wheel(dy) => {
            let (x, y) = center(rt, "mail-scroll")?;
            rt.wheel(x, y, dy)
        }
        Dismiss => rt.update(|s, tx| s.toasts.dismiss(None, tx)),
    }
    Ok(())
}

// Verify the input actually reached the intended layer, even if layout and ink look fine.
impl Case {
    pub fn checkpoint(self, rt: &Rt, tick: usize) -> Option<&'static str> {
        let s = &rt.state;
        let (ok, msg) = match (self.name, tick) {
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
        for c in CASES {
            let mut rt = runtime();
            rt.frame(0.);
            for t in 0..=c.end() {
                for a in c.actions(t, 120) {
                    dispatch(&mut rt, a).unwrap()
                }
                rt.frame(if t == 0 { 0. } else { 1. / 120. });
                if let Some(reason) = c.checkpoint(&rt, t) {
                    panic!("{} @{t}: {reason}", c.name)
                }
            }
        }
    }
}
