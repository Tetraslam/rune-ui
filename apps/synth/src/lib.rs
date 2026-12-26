//! Sixteen, a visual instrument. All timing comes from Rune's monotonic clock.
#![forbid(unsafe_code)]
mod panel;
mod signal;
use rune::{AppSpec, Cx, El, Key, KeyEvent, Tx, WakeKey};
use rune_ui::{
    audio_controls::{KnobState, StepMatrix},
    confirm_button::{HoldButton, HoldState},
    prefs::History,
    *,
};
const TRACKS: [&str; 4] = ["KICK", "SNARE", "BASS", "CHORD"];
const WAVES: [&str; 4] = ["SAW", "SQR", "TRI", "SINE"];
const BANKS: [&str; 4] = ["A", "B", "C", "D"];
const DEFAULTS: [f32; 6] = [1800., 42., 24., 0., 0., 28.];
const CLOCK: WakeKey = WakeKey::new(0x53594e54);
#[derive(Clone, Copy, PartialEq)]
enum Sheet {
    None,
    Patch,
    Guard,
    Keys,
}
#[derive(Clone)]
enum Edit {
    Dial(usize, f32, f32),
    Clear(usize, StepMatrix),
}
pub struct Synth {
    pub ws: WorkspaceState,
    pub knobs: [KnobState; 6],
    pub bank: usize,
    pub patterns: [StepMatrix; 4],
    pub wave: usize,
    bpm: ScrubNumber,
    swing: ScrubNumber,
    mute: [bool; 4],
    solo: [bool; 4],
    history: History<Edit>,
    sheet: Sheet,
    hold: HoldState,
    next: Option<f64>,
    step: usize,
}
impl Default for Synth {
    fn default() -> Self {
        let patterns = [
            [0x1111, 0x1010, 0x4b4d, 0x4044],
            [0x4541, 0x9090, 0xada2, 0x1110],
            [0x1149, 0x1210, 0x7655, 0x0809],
            [0x9505, 0x5010, 0xb2b1, 0x4224],
        ]
        .map(|masks: [u16; 4]| {
            let mut grid = StepMatrix::new(TRACKS, 16);
            for (i, mask) in masks.iter().enumerate() {
                for j in 0..16 {
                    if mask & (1 << j) != 0 {
                        grid.set(
                            i,
                            j,
                            if j % 8 == 0 || (i == 1 && j == 12) {
                                2
                            } else {
                                1
                            },
                        );
                    }
                }
            }
            grid
        });
        let control = |v, min, max, u| {
            ScrubNumber::new(v, min, max, 1.)
                .unwrap_or_else(|| unreachable!())
                .decimals(0)
                .unit(u)
        };
        Self {
            ws: WorkspaceState::from_env(DirectionTheme::BraunFunctionalism, false),
            knobs: std::array::from_fn(|i| match i {
                0 => KnobState::new(DEFAULTS[i], 80., 14000., 10.),
                3 | 4 => KnobState::new(0., -100., 100., 1.),
                _ => KnobState::new(DEFAULTS[i], 0., 100., 1.),
            }),
            patterns,
            bank: 0,
            wave: 0,
            bpm: control(124., 60., 180., " BPM"),
            swing: control(14., 0., 75., "%"),
            mute: [false; 4],
            solo: [false; 4],
            history: History::default(),
            sheet: Sheet::None,
            hold: HoldState::default(),
            next: None,
            step: 0,
        }
    }
}
impl Synth {
    pub fn grid(&self) -> &StepMatrix {
        &self.patterns[self.bank]
    }
    fn audible(&self, i: usize) -> bool {
        !self.mute[i] && (!self.solo.contains(&true) || self.solo[i])
    }
    fn interval(&self) -> f64 {
        let skew = self.swing.value() / 100.;
        15. / self.bpm.value()
            * (if self.step.is_multiple_of(2) {
                1. + skew
            } else {
                1. - skew
            })
    }
    fn play(&mut self, tx: &mut Tx) {
        if self.next.take().is_some() {
            tx.cancel_wake(CLOCK);
            self.patterns[self.bank].playhead = None;
        } else {
            let due = tx.clock() + self.interval();
            self.next = Some(due);
            self.patterns[self.bank].playhead = Some(self.step);
            tx.wake_at_key(CLOCK, due);
        }
    }
    fn select(&mut self, i: usize) {
        self.patterns[self.bank].playhead = None;
        self.bank = i;
        self.patterns[i].playhead = self.next.map(|_| self.step);
    }
    fn replay(&mut self, redo: bool) {
        if self.knobs.iter().any(KnobState::is_dragging) {
            return;
        }
        let entry = if redo {
            self.history.redo()
        } else {
            self.history.undo()
        };
        if let Some(e) = entry {
            match e.ops[0].clone() {
                Edit::Dial(i, a, b) => self.knobs[i].set(if redo { b } else { a }),
                Edit::Clear(i, grid) => {
                    self.patterns[i] = if redo {
                        StepMatrix::new(TRACKS, 16)
                    } else {
                        grid
                    };
                    self.select(i);
                }
            }
        }
    }
    fn dismiss(&mut self, tx: &mut Tx) {
        self.hold.abort(tx);
        self.sheet = Sheet::None;
    }
    fn run(&mut self, id: &str, tx: &mut Tx) {
        match id {
            "play" => self.play(tx),
            "patch" => self.sheet = Sheet::Patch,
            "clear" => self.sheet = Sheet::Guard,
            "keys" => self.sheet = Sheet::Keys,
            "undo" => self.replay(false),
            "redo" => self.replay(true),
            _ => {
                self.ws.run_builtin(id, tx);
            }
        }
    }
}
fn tick(s: &mut Synth, now: f64, tx: &mut Tx) -> bool {
    let [a, b, c, d, e, f] = &mut s.knobs;
    let dirty =
        s.ws.tick(now, tx, &mut [a, b, c, d, e, f, &mut s.bpm, &mut s.swing])
            | s.hold.tick(now, tx);
    let Some(mut due) = s.next else { return dirty };
    if now < due {
        return dirty;
    }
    // Drop whole bars after suspension, preserving swing parity and phase.
    let bar = 240. / s.bpm.value();
    due += ((now - due) / bar).floor() * bar;
    while due <= now {
        s.step = (s.step + 1) % 16;
        due += s.interval();
    }
    s.patterns[s.bank].playhead = Some(s.step);
    s.next = Some(due);
    tx.wake_at_key(CLOCK, due);
    true
}
fn key(s: &mut Synth, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.sheet != Sheet::None {
        return false;
    }
    if s.ws
        .handle_key::<Synth>(e, tx.text_focused(), tx, || "commands".into(), |_, _| {})
    {
        return true;
    }
    if tx.text_focused() || s.ws.palette.is_open() || e.mods.alt {
        return false;
    }
    if e.key == Key::Command('z')
        || ((e.mods.cmd || e.mods.ctrl)
            && matches!(&e.key,Key::Text(t) if t.eq_ignore_ascii_case("z")))
    {
        s.replay(e.mods.shift);
        return true;
    }
    if e.mods.cmd || e.mods.ctrl {
        return false;
    }
    let Key::Text(t) = &e.key else { return false };
    match t.as_str() {
        " " if !e.mods.shift => s.play(tx),
        "p" => s.sheet = Sheet::Patch,
        "?" => s.sheet = Sheet::Keys,
        _ => return false,
    }
    true
}
fn view(s: &Synth, cx: &mut Cx<Synth>) -> El {
    cx.keyboard_focus_only();
    let p = s.ws.paint(cx);
    let body = panel::studio(s, p, cx.window_size());
    let mut layers = vec![];
    match s.sheet {
        Sheet::Patch => QuickLook::new(
            "routing",
            panel::routing(s, p),
            "Signal path",
            |s: &mut Synth| s.sheet = Sheet::None,
        )
        .meta("Mono source · stereo return")
        .focus_return("patch")
        .mount(p, &mut layers),
        Sheet::Guard | Sheet::Keys => {
            let card = if s.sheet == Sheet::Guard {
                let hold = HoldButton::new(
                    "confirm",
                    "Hold to clear pattern",
                    s.hold,
                    |s: &mut Synth| &mut s.hold,
                )
                .hold_duration(0.55)
                .on_confirm(|s, tx| {
                    if s.sheet != Sheet::Guard {
                        return;
                    }
                    let i = s.bank;
                    s.history.commit(
                        "Clear pattern",
                        Edit::Clear(i, s.grid().clone()),
                        None,
                        tx.clock(),
                    );
                    s.patterns[i] = StepMatrix::new(TRACKS, 16);
                    s.select(i);
                    s.dismiss(tx);
                    s.ws.toasts
                        .push(Toast::success(format!("Pattern {} cleared", BANKS[i])), tx);
                })
                .build(p);
                ModalPanel::alert(
                    "guard",
                    format!("Clear pattern {}?", BANKS[s.bank]),
                    ModalWidth::Medium,
                )
                .description(
                    "Remove all four tracks of steps and accents. Other patterns stay intact.",
                )
                .button(
                    Button::new("Cancel")
                        .key("cancel")
                        .on_press_tx(Synth::dismiss)
                        .build(p),
                )
                .button(hold)
                .build(p)
            } else {
                ShortcutSheet::new("shortcuts", "Keyboard shortcuts")
                    .section(
                        "Studio",
                        &[
                            (&["Space"], "Play / pause or toggle focused step"),
                            (&["Shift", "Space"], "Accent focused step"),
                            (&["P"], "Patch sheet"),
                            (&["Shift"], "Fine drag"),
                            (&["Esc"], "Cancel drag or close sheet"),
                            (&["Ctrl", "Z"], "Undo knob or clear"),
                            (&["Ctrl", "Shift", "Z"], "Redo"),
                        ],
                    )
                    .section(
                        "Workspace",
                        &[
                            (&["Ctrl", "K"], "Commands"),
                            (&["[", "]"], "Previous / next theme"),
                            (&["T"], "Light / dark"),
                        ],
                    )
                    .close_button_tx(Synth::dismiss)
                    .build(p)
            };
            ModalSheet::new("modal", card)
                .bounds(ScrimBounds::Window)
                .on_close_tx(Synth::dismiss)
                .mount(p, &mut layers);
        }
        Sheet::None if s.ws.palette.is_open() => {
            let mut items = vec![];
            for (id, label) in [
                ("play", "Play / pause"),
                ("patch", "Patch sheet"),
                ("keys", "Keyboard shortcuts"),
                ("clear", "Clear pattern…"),
            ] {
                items.push(PaletteItem::new(id, label, "Studio"));
            }
            items.extend(s.ws.appearance_items());
            CommandPalette::new(
                &s.ws.palette,
                items,
                |s: &mut Synth| &mut s.ws.palette,
                Synth::run,
            )
            .focus_return("commands")
            .mount(p, &mut layers);
        }
        _ => {}
    }
    ToastOverlay::new(&s.ws.toasts, |s: &mut Synth| &mut s.ws.toasts).mount(p, cx, &mut layers);
    rune_kit::root(body, layers)
}
pub fn spec() -> AppSpec<Synth> {
    AppSpec {
        min_size: Some((1160., 760.)),
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        poll: Some(tick),
        on_key: Some(key),
        scenes: &[
            ("studio", |_| {}),
            ("playing", |s| {
                // The accented downbeat stays above the softer second beat
                // in both channels of the two-beat peak hold.
                s.step = 4;
                s.knobs[4].set(-22.);
                let grid = &mut s.patterns[s.bank];
                grid.set(3, 0, 2);
                grid.set(2, s.step, 1);
                grid.set(3, s.step, 1);
                grid.playhead = Some(s.step);
                s.next = Some(s.interval());
            }),
            ("filter-sweep", |s| {
                s.knobs[0].set(5600.);
                s.knobs[1].set(86.);
            }),
            ("patch-sheet", |s| s.sheet = Sheet::Patch),
            ("panic-guard", |s| s.sheet = Sheet::Guard),
            ("palette", |s| s.ws.palette.open()),
        ],
        ..AppSpec::new("Sixteen", (1280., 800.), Synth::default, view)
    }
}
pub fn app() -> rune::App<Synth> {
    rune::App::new(spec()).prewarm_shaders(rune_ui::reactive_field::shaders())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playing_scene_advances_and_pauses() {
        let mut r = app().headless_runtime((1280., 800.), rune::Env::new(false, 1.25));
        let (_, seed) = spec()
            .scenes
            .iter()
            .find(|(id, _)| *id == "playing")
            .unwrap_or_else(|| panic!("missing playing scene"));
        seed(&mut r.state);
        r.frame(0.);
        assert_eq!(r.state.grid().playhead, Some(4));
        r.frame(0.15);
        assert_eq!(r.state.grid().playhead, Some(5));
        assert!(r.next_wake().is_some());
        r.click("play");
        r.frame(0.);
        assert_eq!(r.state.grid().playhead, None);
        assert!(r.next_wake().is_none());
    }
}
