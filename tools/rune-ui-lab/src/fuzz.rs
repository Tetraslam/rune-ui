use crate::{Result, tape::*};
use rune::{Key, KeyEvent, Mods, Runtime};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    Reply,
    Palette,
    Esc,
    Compose,
    Outside,
    DragOut,
    Blur,
    Pick,
    Filter,
    Next,
    Prev,
    Hover,
    Tab,
    Wait,
}
use Event::*;
const EVENTS: &[Event] = &[
    Reply, Palette, Esc, Compose, Outside, DragOut, Blur, Pick, Filter, Next, Prev, Hover, Tab,
    Wait,
];
// Always cover short, high-risk transitions before the random walk.
const PREFIX: &[Event] = &[
    Reply, Palette, Esc, Esc, Wait, Compose, Esc, Compose, Outside, DragOut, Blur, Pick, Filter,
    Esc, Esc, Esc, Next, Prev, Next, Filter, Hover,
];
fn generate(mut seed: u64, n: usize) -> Vec<Event> {
    (0..n)
        .map(|i| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            PREFIX
                .get(i)
                .copied()
                .unwrap_or(EVENTS[(seed >> 32) as usize % EVENTS.len()])
        })
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layers {
    reply: bool,
    palette: bool,
    dialog: bool,
}
impl Layers {
    fn read(rt: &Rt) -> Self {
        let s = &rt.state;
        Self {
            reply: s.reply_open,
            palette: s.palette.is_open(),
            dialog: s.dialog.is_some(),
        }
    }
    fn pop(mut self) -> Self {
        if self.dialog {
            self.dialog = false
        } else if self.palette {
            self.palette = false
        } else {
            self.reply = false
        }
        self
    }
    fn overlay(self) -> bool {
        self.palette || self.dialog
    }
}
fn failure(before: Layers, e: Event, after: Layers) -> Option<&'static str> {
    match e {
        Esc if before.pop() != after => Some("escape priority"),
        DragOut | Blur if !before.overlay() && after.dialog => {
            Some("cancelled press activated compose")
        }
        Outside if before.overlay() && after != before.pop() => Some("outside dismissal"),
        Palette if !before.dialog && before.palette == after.palette => Some("palette toggle"),
        _ if after.dialog && after.palette => Some("overlapping modal and palette"),
        _ => None,
    }
}
struct Fault {
    index: usize,
    rule: &'static str,
    detail: String,
}
fn replay(a: Appearance, trace: &[Event]) -> Vec<Fault> {
    let mut faults = Vec::new();
    let mut rt = a.runtime();
    rt.frame(0.);
    for (index, &e) in trace.iter().enumerate() {
        let before = Layers::read(&rt);
        let was_editing = rt.presented_focus_key() == Some("reply-body");
        let input = match e {
            Reply => dispatch(&mut rt, Action::Char("r")),
            Compose => dispatch(&mut rt, Action::Tap("compose")),
            Palette => {
                key(&mut rt, Key::Command('k'));
                Ok(())
            }
            Esc => dispatch(&mut rt, Action::Escape),
            Outside => {
                rt.pointer_move(4., 4.);
                rt.pointer_down(4., 4.);
                rt.pointer_up(4., 4.);
                Ok(())
            }
            DragOut | Blur => dispatch(&mut rt, Action::Down("compose")).map(|()| {
                if e == Blur {
                    rt.window_focus(false);
                    rt.frame(1. / 120.);
                    rt.window_focus(true);
                    if let Some((x, y)) = rt.find("compose") {
                        rt.pointer_up(x, y)
                    }
                } else {
                    rt.pointer_move(4., 4.);
                    rt.pointer_up(4., 4.)
                }
            }),
            Pick => {
                rt.key(KeyEvent {
                    key: Key::Down,
                    mods: Mods {
                        shift: true,
                        ..Mods::NONE
                    },
                });
                Ok(())
            }
            // Tab + arrows can navigate to Runs or another mailbox. The
            // split filters only exist in Inbox; re-enter it via real input.
            Filter if rt.state.mailbox().is_none_or(|m| m.key() != "inbox") => {
                dispatch(&mut rt, Action::Tap("nav-inbox"))
            }
            Hover if rt.state.mailbox().is_none() => dispatch(&mut rt, Action::Move("nav-inbox")),
            // The bulk toolbar replaces tabs. Search still filters the selected set.
            Filter if !rt.state.list.picked.is_empty() => {
                if !rt.state.search.open {
                    key(&mut rt, Key::Text("/".into()));
                    rt.frame(1. / 120.);
                }
                rt.paste("zzzz");
                Ok(())
            }
            Filter => {
                let target = if rt.state.split.key() == "people" {
                    "tab-notices"
                } else {
                    "tab-people"
                };
                dispatch(&mut rt, Action::Tap(target))
            }
            Next | Prev | Tab => {
                key(
                    &mut rt,
                    match e {
                        Next => Key::Down,
                        Prev => Key::Up,
                        _ => Key::Tab,
                    },
                );
                Ok(())
            }
            Hover => dispatch(&mut rt, Action::Move("mail-toolbar")),
            Wait => Ok(()),
        };
        for _ in 0..if e == Wait { 240 } else { 1 } {
            rt.frame(1. / 120.);
        }
        for (rule, detail) in audit(&mut rt, e == Wait) {
            faults.push(Fault {
                index,
                rule,
                detail,
            })
        }
        let after = Layers::read(&rt);
        let s = &rt.state;
        let visible = s.visible();
        let stale = s.list.selected > visible.len().saturating_sub(1)
            || s.list
                .picked
                .iter()
                .any(|id| !visible.iter().any(|&i| s.threads[i].id == id));
        let mut pressed = false;
        if matches!(e, Blur | DragOut) {
            rt.visit_layout(|node| pressed |= node.pressed)
        }
        let rule = if pressed {
            Some("stale pointer capture")
        } else if input.is_err() {
            Some("missing target")
        } else if stale && e == Filter {
            Some("stale selection")
        } else if e == Esc
            && !before.overlay()
            && before == after
            && was_editing
            && rt.presented_focus_key() != Some("reply-body")
        {
            // The editor can consume the first Escape to release text focus.
            None
        } else {
            failure(before, e, after)
        };
        if let Some(rule) = rule {
            faults.push(Fault {
                index,
                rule,
                detail: format!(
                    "{before:?} → {after:?} focus={:?} input={input:?} visible={} picked={:?}",
                    rt.presented_focus_key(),
                    visible.len(),
                    s.list.picked
                ),
            });
        }
        if e == Esc && before.dialog && !after.dialog {
            for _ in 0..48 {
                rt.frame(1. / 120.);
            }
            if rt.presented_focus_key() != Some("compose") {
                faults.push(Fault {
                    index,
                    rule: "compose focus return",
                    detail: format!("got {:?}", rt.presented_focus_key()),
                });
            }
        }
    }
    faults
}
fn minimize<T: Copy>(mut trace: Vec<T>, fails: impl Fn(&[T]) -> bool) -> Vec<T> {
    let mut size = trace.len() / 2;
    while size > 0 {
        let mut i = 0;
        while i + size <= trace.len() {
            let mut candidate = trace.clone();
            candidate.drain(i..i + size);
            if fails(&candidate) {
                trace = candidate;
                if size == 1 {
                    i = 0;
                }
            } else {
                i += size
            }
        }
        size /= 2
    }
    trace
}
fn diagnose(a: Appearance, trace: &[Event]) -> Result {
    let faults = replay(a, trace);
    let mut rules = std::collections::HashSet::new();
    for f in &faults {
        let signature = |fault: &Fault| {
            if fault.rule == "a11y" {
                fault.detail.clone()
            } else {
                fault.rule.to_string()
            }
        };
        if !rules.insert(signature(f)) {
            continue;
        }
        let small = minimize(trace[..=f.index].to_vec(), |t| {
            replay(a, t).iter().any(|x| signature(x) == signature(f))
        });
        let tape = small
            .iter()
            .map(|e| format!("{e:?}"))
            .collect::<Vec<_>>()
            .join(",");
        eprintln!(
            "event {} {:?}: {} {}\nrepro: cargo run -p rune-ui-lab -- fuzz --trace {tape}",
            f.index, trace[f.index], f.rule, f.detail
        );
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} violations ({} distinct) in {} events",
            faults.len(),
            rules.len(),
            trace.len()
        ))
    }
}
fn trace(a: Appearance, raw: &str) -> Result {
    let events = raw
        .split(',')
        .map(|name| {
            EVENTS
                .iter()
                .copied()
                .find(|e| format!("{e:?}") == name)
                .ok_or_else(|| format!("unknown event {name}"))
        })
        .collect::<Result<Vec<_>>>()?;
    diagnose(a, &events)
}
fn audit<S: 'static>(rt: &mut Runtime<S>, wait: bool) -> Vec<(&'static str, String)> {
    let mut faults = rt
        .a11y_audit_with(&rune::A11yAuditOptions::all())
        .into_iter()
        .map(|x| ("a11y", format!("{:?} {:?} {}", x.key, x.rule, x.detail)))
        .collect::<Vec<_>>();
    // presented_focus_key alone silently omits exiting targets. A focus path
    // may also belong to a live, unkeyed control.
    if let Some(path) = rt.core().focused_key()
        && rt.presented_focus_key().is_none()
        && !rt.elements().iter().any(|e| e.focused && !e.exiting)
    {
        faults.push(("dead focus", path));
    }
    if wait {
        let commits = rt.stats.commits;
        for tick in 0..=12 {
            if tick != 0 {
                rt.frame(1. / 120.);
            }
            if let Some(e) = crate::gate::idle(rt) {
                faults.push(("idle", e));
                break;
            }
            if commits != rt.stats.commits {
                faults.push((
                    "idle commit",
                    format!("+{} at tick {tick}", rt.stats.commits - commits),
                ));
                break;
            }
        }
    }
    faults
}
// Timings are part of the input: shrinking must not draw fresh jitter or
// accidentally turn an early release into a completed hold.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Input {
    MoveBack,
    MoveAhead,
    Urgent,
    Low,
    Summary,
    Archive,
    ConfirmArchive,
    Llama,
    Moe,
    Vit,
    Flash,
    Checkpoint,
    Device,
    Memory,
    ConfirmReset,
    Fp8,
    Fp32,
    Fleet,
    Training,
    Econ,
    Assumption,
    EditCell,
    Formula,
    Cycle,
    SaveCell,
    Range,
    Currency,
    Report,
    Reset,
    Pad,
    Accent,
    Paint,
    Sweep,
    DropDial,
    BankA,
    BankB,
    Play,
    Pause,
    Patch,
    Guard,
    FileNext,
    FilePrev,
    Split,
    Unified,
    HunkNext,
    HunkPrev,
    Draft,
    Write,
    Post,
    Resolve,
    Labels,
    Tag,
    Add,
    Remove,
    Merge,
    EarlyRelease,
    AbortRewind,
    Select,
    Sketch,
    Fillet,
    Chamfer,
    Array,
    Measure,
    Iso,
    Top,
    Front,
    RightView,
    Scrub,
    Undo,
    Redo,
    Blueprint,
    Left,
    Right,
    Visibility,
    Lock,
    Commands,
    Search,
    Escape,
    Cancel,
    Leave,
    Tab,
    Wait,
    Tape(usize),
}
#[derive(Clone, Copy, Debug)]
struct Step(Input, usize);

struct Walk(u64);
impl Walk {
    fn draw(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as usize % n
    }
    fn pick(&mut self, choices: &[Input]) -> Input {
        choices[self.draw(choices.len())]
    }
    fn episode(&mut self, id: &str, c: Case) -> Vec<Step> {
        use Input::*;
        let mut steps = Vec::new();
        if id == "deck" {
            for _ in 0..10 {
                let event = self.pick(&[
                    MoveBack, MoveAhead, Urgent, Low, Undo, Redo, Summary, Archive,
                ]);
                let delay = if matches!(event, Summary | Archive) {
                    42 + self.draw(18)
                } else {
                    3 + self.draw(24)
                };
                steps.push(Step(event, delay));
                match event {
                    Summary => steps.push(Step(Escape, 48 + self.draw(12))),
                    Archive => {
                        if self.draw(2) == 0 {
                            steps.push(Step(EarlyRelease, 24 + self.draw(18)));
                        }
                        let close = self.pick(&[Escape, ConfirmArchive]);
                        steps.push(Step(close, 48 + self.draw(12)));
                        if close == ConfirmArchive {
                            steps.push(Step(Undo, 16 + self.draw(20)));
                            break;
                        }
                    }
                    _ => {}
                }
            }
        } else if id == "loom" {
            let mut preset = 0;
            for _ in 0..10 {
                let event = match self.draw(10) {
                    0 | 1 => {
                        preset = (preset + 1 + self.draw(2)) % 3;
                        [Llama, Moe, Vit][preset]
                    }
                    2 => Memory,
                    3 => Reset,
                    // Tab and Space belong to the focused button after closing Reset.
                    _ => self.pick(&[Left, Right, Flash, Checkpoint, Device, Fp8, Fp32]),
                };
                let modal = matches!(event, Memory | Reset);
                steps.push(Step(event, if modal { 40 } else { 4 } + self.draw(22)));
                if event == Reset && self.draw(2) == 0 {
                    steps.push(Step(ConfirmReset, 48 + self.draw(20)));
                } else if modal {
                    if event == Reset && self.draw(2) == 0 {
                        steps.push(Step(EarlyRelease, 24 + self.draw(20)));
                    }
                    steps.push(Step(Escape, 48 + self.draw(20)));
                }
            }
        } else if id == "ledger" {
            let mut tab = 0;
            let mut on_assumption = false;
            for _ in 0..6 {
                // Choose a complete transaction so the next gesture starts on the grid.
                match self.draw(5) {
                    0 => {
                        on_assumption = false;
                        tab = (tab + 1 + self.draw(2)) % 3;
                        steps.push(Step([Fleet, Training, Econ][tab], 12 + self.draw(20)));
                    }
                    1 => {
                        on_assumption = false;
                        steps.push(Step(Range, 4 + self.draw(12)));
                        steps.push(Step(Currency, 8 + self.draw(20)));
                    }
                    2 => {
                        steps.push(Step(Report, 18 + self.draw(32)));
                        steps.push(Step(Escape, 50 + self.draw(20)));
                    }
                    3 => {
                        steps.push(Step(Reset, 40 + self.draw(20)));
                        if self.draw(2) == 0 {
                            steps.push(Step(EarlyRelease, 22 + self.draw(12)));
                        }
                        steps.push(Step(Escape, 50 + self.draw(20)));
                    }
                    _ => {
                        // A second quick tap is a double-click, which already starts editing.
                        if !on_assumption {
                            steps.push(Step(Assumption, 4 + self.draw(16)));
                            on_assumption = true;
                        }
                        steps.push(Step(EditCell, 2 + self.draw(10)));
                        steps.push(Step(self.pick(&[Formula, Cycle]), 1 + self.draw(12)));
                        steps.push(Step(
                            self.pick(&[SaveCell, SaveCell, Escape]),
                            8 + self.draw(16),
                        ));
                    }
                }
            }
        } else if id == "synth" {
            // Complete every gesture and stop the transport before the idle probe.
            for _ in 0..4 {
                let event = self.pick(&[
                    Pad, Paint, Sweep, BankA, BankB, Play, Patch, Guard, Commands,
                ]);
                let delay = 16 + self.draw(24);
                steps.push(Step(event, delay));
                match event {
                    Pad if self.draw(2) == 0 => steps.push(Step(Accent, 1 + self.draw(12))),
                    Sweep => steps.push(Step(self.pick(&[Cancel, DropDial]), 4 + self.draw(16))),
                    Play => {
                        steps.push(Step(self.pick(&[BankA, BankB, Pad]), 18 + self.draw(32)));
                        steps.push(Step(Pause, 1 + self.draw(12)));
                    }
                    Guard | Patch | Commands => {
                        if event == Guard && self.draw(2) == 0 {
                            steps.push(Step(EarlyRelease, 20 + self.draw(12)));
                        }
                        steps.push(Step(Escape, 36 + self.draw(12)));
                    }
                    _ => {}
                }
            }
        } else if !matches!(id, "meridian" | "atelier") {
            for i in 0..c.tape.len() {
                steps.push(Step(Tape(i), 1 + self.draw(20)));
                let interrupt = match self.draw(7) {
                    0 => Cancel,
                    1 => Tab,
                    2 => Leave,
                    3 => Escape,
                    _ => continue,
                };
                steps.push(Step(interrupt, 1));
            }
        } else {
            let mut event = if id == "meridian" {
                self.pick(&[
                    FileNext, FilePrev, Split, HunkNext, Draft, Labels, Merge, Commands,
                ])
            } else {
                self.pick(&[
                    Select, Sketch, Fillet, Chamfer, Array, Measure, Iso, Top, Front, RightView,
                    Blueprint, Visibility, Lock, Commands,
                ])
            };
            for _ in 0..12 {
                let delay = match event {
                    EarlyRelease => 1 + self.draw(12),
                    Fillet | Scrub | Undo | Merge | Post | Add => 16 + self.draw(24),
                    _ => 1 + self.draw(18),
                };
                steps.push(Step(event, delay));
                event = match event {
                    FileNext | FilePrev | Unified | Split | HunkNext | HunkPrev => self.pick(&[
                        FilePrev, FileNext, Split, Unified, HunkNext, HunkPrev, Commands, Merge,
                        Wait,
                    ]),
                    Draft => self.pick(&[Write, Write, Escape]),
                    Write => self.pick(&[Escape, Post, Post]),
                    Post => Resolve,
                    Labels => Tag,
                    Tag => Add,
                    Add => Remove,
                    Merge => self.pick(&[Escape, EarlyRelease]),
                    // During the 140ms unwind Escape belongs to the button,
                    // then the next Escape belongs to the sheet.
                    EarlyRelease => AbortRewind,
                    AbortRewind => Escape,
                    Commands => self.pick(&[Search, Escape]),
                    Search => Escape,
                    Fillet => self.pick(&[Scrub, Scrub, Escape, Blueprint]),
                    Scrub => self.pick(&[Undo, Escape]),
                    Undo => self.pick(&[Redo, Escape]),
                    Redo => Escape,
                    Blueprint | Left | Right => self.pick(&[Left, Right, Right, Escape]),
                    Visibility | Lock | Select | Sketch | Chamfer | Array | Measure | Iso | Top
                    | Front | RightView => self.pick(&[
                        Select, Sketch, Fillet, Chamfer, Array, Measure, Iso, Top, Front,
                        RightView, Blueprint, Visibility, Lock, Commands, Escape,
                    ]),
                    _ => Wait,
                };
                if event == Wait {
                    break;
                }
            }
        }
        steps.push(Step(Wait, 240));
        steps
    }
}
fn send<S: Demo>(rt: &mut Runtime<S>, c: Case, input: Input) -> Result {
    use Action::{Char, Tap};
    use Input::*;
    let action = match input {
        MoveBack => Char("["),
        MoveAhead => Char("]"),
        Urgent => Tap("priority-0"),
        Low => Tap("priority-3"),
        Summary => Tap("summary"),
        Archive => Tap("archive"),
        Llama => Tap("tab-llama"),
        Moe => Tap("tab-moe"),
        Vit => Tap("tab-vit"),
        Flash => Tap("flash"),
        Checkpoint => Tap("checkpoint"),
        Device => Tap("device"),
        Fp8 => Tap("FP8"),
        Fp32 => Tap("FP32"),
        Memory => Tap("memory"),
        ConfirmReset | ConfirmArchive => {
            dispatch(rt, Action::Down("confirm"))?;
            for _ in 0..72 {
                rt.frame(1. / 120.);
            }
            // Confirmation can remove the target before the physical release.
            Action::DragBy(0., 0., true)
        }
        Fleet => Tap("tab-fleet"),
        Training => Tap("tab-training"),
        Econ => Tap("tab-econ"),
        Assumption => Tap("B12"),
        EditCell | SaveCell => Action::Enter,
        Formula => Char("=B2+22"),
        Cycle => Char("=B12"),
        Range => {
            dispatch(rt, Action::Down("B2"))?;
            Action::Up("B3")
        }
        Currency => Tap("currency"),
        Report => Tap("report"),
        Reset => Tap("reset"),
        Pad => Tap("seq-1"),
        Accent => {
            rt.key(KeyEvent {
                key: Key::Text(" ".into()),
                mods: Mods {
                    shift: true,
                    ..Default::default()
                },
            });
            return Ok(());
        }
        Paint => {
            dispatch(rt, Action::Down("seq-5"))?;
            Action::Up("seq-7")
        }
        Sweep => {
            dispatch(rt, Action::Down("pan"))?;
            Action::DragBy(0., 43., false)
        }
        DropDial => Action::DragBy(0., 0., true),
        BankA => Tap("pattern-0"),
        BankB => Tap("pattern-1"),
        Play | Pause => Tap("play"),
        Patch => Char("p"),
        Guard => Tap("clear"),
        FileNext => Char("j"),
        FilePrev => Char("k"),
        Split => Char("s"),
        Unified => Char("u"),
        HunkNext => Char("n"),
        HunkPrev => Char("p"),
        Draft => Char("c"),
        Write => Char("Check origin"),
        Post | Add => Action::Enter,
        Resolve => Tap("resolve-0"),
        Labels => Tap("labels"),
        Tag => Char("qa"),
        Remove => Tap("remove-qa"),
        Merge => Tap("merge"),
        EarlyRelease | Scrub => {
            let hold = input == EarlyRelease;
            dispatch(
                rt,
                Action::Down(if hold { "confirm" } else { "cmd-radius-value" }),
            )?;
            for _ in 0..8 {
                rt.frame(1. / 120.);
            }
            if hold {
                Action::Up("confirm")
            } else {
                Action::DragBy(24., 0., true)
            }
        }
        Select => Char("v"),
        Sketch => Char("s"),
        Fillet => Char("f"),
        Chamfer => Char("c"),
        Array => Char("a"),
        Measure => Char("m"),
        Iso => Char("1"),
        Top => Char("2"),
        Front => Char("3"),
        RightView => Char("4"),
        Undo => Tap("undo"),
        Redo => Tap("redo"),
        Blueprint => Char(" "),
        Left => Action::Left,
        Right => Action::Right,
        Visibility => Tap("vis-base-flange"),
        Lock => Tap("lock-boss-collar"),
        Commands => {
            key(rt, Key::Command('k'));
            return Ok(());
        }
        Search => Char("fil"),
        Escape | AbortRewind => Action::Escape,
        Leave => Action::Leave,
        Tab => {
            key(rt, Key::Tab);
            return Ok(());
        }
        Cancel => {
            rt.cancel_pointer();
            return Ok(());
        }
        Wait => return Ok(()),
        Tape(i) => c.tape.get(i).ok_or("invalid tape index")?.1,
    };
    dispatch(rt, action)
}

#[derive(Debug)]
struct Cad {
    tool: atelier::Tool,
    projection: atelier::geometry::Projection,
    radius: f64,
    gallery: Option<usize>,
    palette: bool,
    visible: bool,
    locked: bool,
}
impl Cad {
    fn read<S: Demo>(state: &S) -> Option<Self> {
        let s = (state as &dyn std::any::Any).downcast_ref::<atelier::Atelier>()?;
        Some(Self {
            tool: s.tool,
            projection: s.camera.proj,
            radius: s.params().fillet,
            gallery: s.blueprint_open.then_some(s.blueprint_sheet),
            palette: s.ws.palette.is_open(),
            visible: s.visible("base-flange"),
            locked: s.locked("boss-collar"),
        })
    }
    fn valid(&self, input: Input, next: &Self, card: bool) -> bool {
        use Input::*;
        use atelier::{Tool, geometry::Projection};
        match input {
            Select => next.tool == Tool::Select,
            Sketch => next.tool == Tool::Sketch,
            Fillet => next.tool == Tool::Fillet && card,
            Chamfer => next.tool == Tool::Chamfer && card,
            Array => next.tool == Tool::Array,
            Measure => next.tool == Tool::Measure,
            Iso => next.projection == Projection::Iso,
            Top => next.projection == Projection::Top,
            Front => next.projection == Projection::Front,
            RightView => next.projection == Projection::Right,
            Scrub | Redo => next.radius == 7.5,
            Undo => next.radius == 4.5,
            Escape if self.palette => !next.palette && self.tool == next.tool,
            Escape if self.gallery.is_some() => next.gallery.is_none() && self.tool == next.tool,
            Escape => next.radius == 4.5 && !card,
            Blueprint => next.gallery == Some(0),
            Left => next.gallery == self.gallery.map(|i| i.saturating_sub(1)),
            Right => next.gallery == self.gallery.map(|i| (i + 1).min(2)),
            Visibility => self.visible != next.visible,
            Lock => self.locked != next.locked,
            _ => true,
        }
    }
}

#[derive(Debug, PartialEq)]
struct Studio {
    bank: usize,
    pads: [[u8; 64]; 4],
    playing: [bool; 4],
    pan: f32,
    dragging: bool,
}
impl Studio {
    fn read<S: Demo>(state: &S) -> Option<Self> {
        let s = (state as &dyn std::any::Any).downcast_ref::<synth::Synth>()?;
        Some(Self {
            bank: s.bank,
            pads: s
                .patterns
                .each_ref()
                .map(|p| std::array::from_fn(|i| p.velocity(i / 16, i % 16).unwrap_or(u8::MAX))),
            playing: s.patterns.each_ref().map(|p| p.playhead.is_some()),
            pan: s.knobs[4].value(),
            dragging: s.knobs[4].is_dragging(),
        })
    }
    fn advance(&mut self, input: Input, origin: &mut f32) {
        use Input::*;
        let pads = &mut self.pads[self.bank];
        match input {
            Pad => pads[1] = u8::from(pads[1] == 0),
            Accent => pads[1] = if pads[1] == 2 { 1 } else { 2 },
            Paint => {
                let velocity = u8::from(pads[5] == 0);
                pads[5..8].fill(velocity);
            }
            Play | Pause => self.playing[self.bank] = input == Play,
            BankA | BankB => {
                let bank = usize::from(input == BankB);
                self.playing.swap(self.bank, bank);
                self.bank = bank;
            }
            Sweep => {
                *origin = self.pan;
                self.pan = (self.pan - 50.).max(-100.);
                self.dragging = true;
            }
            Cancel if self.dragging => {
                self.pan = *origin;
                self.dragging = false;
            }
            DropDial => self.dragging = false,
            _ => {}
        }
    }
}
struct Workbook {
    sheets: [ledger::model::Sheet; 3],
    tab: usize,
    active: usize,
    draft: Option<String>,
    overlay: Option<&'static str>,
}
impl Workbook {
    fn new() -> Self {
        Self {
            sheets: std::array::from_fn(ledger::model::Sheet::new),
            tab: 0,
            active: 23,
            draft: None,
            overlay: None,
        }
    }
    fn advance(&mut self, input: Input) {
        use Input::*;
        match input {
            Fleet | Training | Econ => {
                self.tab = match input {
                    Fleet => 0,
                    Training => 1,
                    _ => 2,
                };
                self.active = 23;
            }
            Assumption => self.active = 67,
            EditCell => self.draft = Some(self.sheets[self.tab].raw[self.active].clone()),
            Formula => self.draft = Some("=B2+22".into()),
            Cycle => self.draft = Some("=B12".into()),
            SaveCell => {
                if let Some(raw) = self.draft.take() {
                    let sheet = &mut self.sheets[self.tab];
                    sheet.raw[self.active] = raw;
                    sheet.refresh();
                }
            }
            Range => self.active = 13,
            Currency => {
                for i in [7, 13] {
                    self.sheets[self.tab].formats[i] = ledger::formula::Format::Currency;
                }
            }
            Report => self.overlay = Some("summary-panel"),
            Reset => self.overlay = Some("confirm"),
            Escape => {
                self.overlay = None;
                self.draft = None;
            }
            _ => {}
        }
    }
    fn matches<S: Demo>(&self, rt: &Runtime<S>, live: impl Fn(&str) -> bool) -> bool {
        let Some(s) = (&rt.state as &dyn std::any::Any).downcast_ref::<ledger::Ledger>() else {
            return false;
        };
        s.tab == self.tab
            && s.active == self.active
            && s.sheet() == &self.sheets[self.tab]
            && live("editor") == self.draft.is_some()
            && (self.draft.is_none() || rt.presented_focus_key() == Some("editor"))
            && ["summary-panel", "confirm"]
                .into_iter()
                .all(|k| live(k) == (self.overlay == Some(k)))
    }
}

#[derive(Debug, PartialEq)]
struct Graph {
    cfg: loom::graph::Config,
    node: usize,
    sheet: Option<Input>,
}
impl Graph {
    fn read<S: Demo>(rt: &Runtime<S>, live: impl Fn(&str) -> bool) -> Option<Self> {
        let s = (&rt.state as &dyn std::any::Any).downcast_ref::<loom::Loom>()?;
        let sheet = match (live("memory-panel"), live("confirm")) {
            (true, true) => return None,
            (true, false) => Some(Input::Memory),
            (false, true) => Some(Input::Reset),
            _ => None,
        };
        Some(Self {
            cfg: s.model().cfg,
            node: s.selected,
            sheet,
        })
    }
    fn advance(&mut self, input: Input) {
        use Input::*;
        use loom::graph::{Config, N};
        match input {
            Left => self.node = (self.node + N - 1) % N,
            Right => self.node = (self.node + 1) % N,
            Flash => self.cfg.flash ^= true,
            Checkpoint => self.cfg.checkpoint ^= true,
            Device => self.cfg.h200 ^= true,
            Fp8 => self.cfg.dtype = 2,
            Fp32 => self.cfg.dtype = 0,
            Llama | Moe | Vit | ConfirmReset => {
                let preset = match input {
                    Moe => 1,
                    Vit => 2,
                    ConfirmReset => self.cfg.preset,
                    _ => 0,
                };
                self.cfg = Config::preset(preset);
                self.node = if preset == 1 { 6 } else { 3 };
                self.sheet = None;
            }
            Memory | Reset => self.sheet = Some(input),
            Escape => self.sheet = None,
            _ => {}
        }
    }
}

// A walk edits RUN-418. The only operation that can replace the selection
// is archiving Done, which ends the walk with a restoration check.
struct Board {
    history: Vec<Vec<deck::model::Issue>>,
    cursor: usize,
    overlay: Option<Input>,
}
impl Board {
    fn new() -> Self {
        Self {
            history: vec![deck::Deck::default().issues().to_vec()],
            cursor: 0,
            overlay: None,
        }
    }
    fn advance(&mut self, input: Input) {
        use Input::*;
        let mut next = self.history[self.cursor].clone();
        match input {
            Summary | Archive => self.overlay = Some(input),
            Escape => self.overlay = None,
            Undo => self.cursor = self.cursor.saturating_sub(1),
            Redo => self.cursor = (self.cursor + 1).min(self.history.len() - 1),
            ConfirmArchive if self.overlay == Some(Archive) => {
                self.overlay = None;
                next.retain(|i| i.lane != 3);
            }
            MoveBack | MoveAhead | Urgent | Low => {
                let Some(at) = next.iter().position(|i| i.id == 418) else {
                    return;
                };
                match input {
                    Urgent => next[at].priority = 0,
                    Low => next[at].priority = 3,
                    _ => {
                        let lane = next[at].lane;
                        let to = if input == MoveBack {
                            lane.saturating_sub(1)
                        } else {
                            (lane + 1).min(3)
                        };
                        if lane != to {
                            let mut issue = next.remove(at);
                            issue.lane = to;
                            next.push(issue);
                        }
                    }
                }
            }
            _ => return,
        }
        if !matches!(input, Undo | Redo) && next != self.history[self.cursor] {
            self.cursor += 1;
            self.history.truncate(self.cursor);
            self.history.push(next);
        }
    }
    fn matches<S: Demo>(&self, rt: &Runtime<S>, live: impl Fn(&str) -> bool) -> bool {
        let Some(s) = (&rt.state as &dyn std::any::Any).downcast_ref::<deck::Deck>() else {
            return false;
        };
        let issues = &self.history[self.cursor];
        let selected = issues
            .iter()
            .find(|i| i.id == 418)
            .or_else(|| issues.iter().min_by_key(|i| i.lane));
        s.issues() == issues
            && s.selected() == selected
            && s.visible().eq(issues)
            && live("cycle-panel") == (self.overlay == Some(Input::Summary))
            && live("confirm") == (self.overlay == Some(Input::Archive))
    }
}

fn episode<S: Demo>(a: Appearance, c: Case, steps: &[Step]) -> Vec<Fault> {
    use Input::*;
    let mut faults = Vec::new();
    let mut rt = a.mount::<S>(c, false);
    rt.frame(0.);
    let mut interrupted = false;
    let mut board =
        (S::ID == "deck" && !steps.iter().any(|s| matches!(s.0, Tape(_)))).then(Board::new);
    let mut graph =
        (S::ID == "loom" && !steps.iter().any(|s| matches!(s.0, Tape(_)))).then(|| Graph {
            cfg: loom::graph::Config::preset(0),
            node: 3,
            sheet: None,
        });
    let mut workbook =
        (S::ID == "ledger" && !steps.iter().any(|s| matches!(s.0, Tape(_)))).then(Workbook::new);
    let mut studio = (!steps.iter().any(|s| matches!(s.0, Tape(_))))
        .then(|| Studio::read(&rt.state))
        .flatten();
    let mut origin = 0.;
    for (index, &Step(input, ticks)) in steps.iter().enumerate() {
        let before = Cad::read(&rt.state);
        let heading = |r: &Runtime<S>| {
            r.elements()
                .into_iter()
                .filter(|e| !e.exiting)
                .find_map(|e| {
                    let text = e.text?;
                    match input {
                        FileNext | FilePrev if e.key.as_deref()?.starts_with("path-") => Some(text),
                        HunkNext | HunkPrev if text.starts_with("Hunk ") => Some(text),
                        _ => None,
                    }
                })
        };
        let old_heading = matches!(input, FileNext | FilePrev | HunkNext | HunkPrev)
            .then(|| heading(&rt))
            .flatten();
        if let Err(detail) = send(&mut rt, c, input) {
            // A prior interruption can remove the remainder of a recorded tape.
            if !interrupted || !matches!(input, Tape(_)) {
                faults.push(Fault {
                    index,
                    rule: "missing target",
                    detail,
                });
            }
        }
        interrupted |= matches!(input, Cancel | Tab | Leave | Escape);
        for tick in 0..ticks {
            rt.frame(1. / 120.);
            if tick == 0 && ticks > 1 && input != Wait {
                // Check the dismissal frame before an exiting overlay disappears.
                for (rule, detail) in audit(&mut rt, false) {
                    faults.push(Fault {
                        index,
                        rule,
                        detail,
                    });
                }
            }
        }
        for (rule, detail) in audit(&mut rt, input == Wait) {
            faults.push(Fault {
                index,
                rule,
                detail,
            });
        }
        let live = |k: &str| {
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some(k))
        };
        if let Some(model) = &mut board {
            model.advance(input);
            if !model.matches(&rt, live) {
                faults.push(Fault {
                    index,
                    rule: "deck transition",
                    detail: format!("{input:?}: issue history, selection or overlay diverged"),
                });
                break;
            }
        }
        if let Some(model) = &mut graph {
            model.advance(input);
            let actual = Graph::read(&rt, live);
            if actual.as_ref() != Some(model) {
                faults.push(Fault {
                    index,
                    rule: "loom transition",
                    detail: format!("{input:?}: expected {model:?}, got {actual:?}"),
                });
                break;
            }
        }
        if let Some(model) = &mut workbook {
            model.advance(input);
            if !model.matches(&rt, live) {
                faults.push(Fault {
                    index,
                    rule: "ledger transition",
                    detail: format!("{input:?}: sheet, selection, editor or overlay diverged"),
                });
                break;
            }
        }
        let ok = match input {
            Patch => live("routing-panel"),
            Guard => live("confirm"),
            Escape if S::ID == "synth" && studio.is_some() => {
                !live("routing-panel") && !live("confirm") && !live("palette-search")
            }
            Commands => live("palette-search"),
            Search => rt.presented_focus_key() == Some("palette-search"),
            FileNext | FilePrev => heading(&rt).is_some_and(|h| Some(h) != old_heading),
            HunkNext | HunkPrev => {
                heading(&rt).is_some_and(|h| h.ends_with(" / 1") || Some(h) != old_heading)
            }
            Escape if S::ID == "meridian" => {
                !live("palette-search") && !live("confirm") && !live("reply-0")
            }
            Draft => rt.presented_focus_key() == Some("reply-0"),
            Post => live("message-0-0"),
            Resolve => rt
                .elements()
                .iter()
                .any(|e| !e.exiting && e.label.as_deref() == Some("Reopen thread")),
            Add => live("remove-qa"),
            Remove => !live("remove-qa"),
            Merge | EarlyRelease | AbortRewind => live("confirm") && !live("merged"),
            Split => live("split"),
            Unified => live("unified"),
            _ => true,
        };
        if !ok {
            faults.push(Fault {
                index,
                rule: "transition",
                detail: format!("{input:?}"),
            });
        }
        if let Some(model) = &mut studio {
            model.advance(input, &mut origin);
            if Studio::read(&rt.state).as_ref() != Some(model) {
                faults.push(Fault {
                    index,
                    rule: "synth transition",
                    detail: format!("{input:?}: bank, pattern, playhead or pan diverged"),
                });
                break;
            }
        }
        if let Some(before) = before
            && let Some(after) = Cad::read(&rt.state)
            && !before.valid(input, &after, live("command-card"))
        {
            faults.push(Fault {
                index,
                rule: "atelier transition",
                detail: format!("{input:?}: {before:?} -> {after:?}"),
            });
        }
    }
    faults
}

fn parse(c: Case, raw: &str) -> Result<Vec<Step>> {
    use Input::*;
    const NAMES: &[Input] = &[
        MoveBack,
        MoveAhead,
        Urgent,
        Low,
        Summary,
        Archive,
        ConfirmArchive,
        Llama,
        Moe,
        Vit,
        Flash,
        Checkpoint,
        Device,
        Memory,
        ConfirmReset,
        Fp8,
        Fp32,
        Fleet,
        Training,
        Econ,
        Assumption,
        EditCell,
        Formula,
        Cycle,
        SaveCell,
        Range,
        Currency,
        Report,
        Reset,
        Pad,
        Accent,
        Paint,
        Sweep,
        DropDial,
        BankA,
        BankB,
        Play,
        Pause,
        Patch,
        Guard,
        FileNext,
        FilePrev,
        Split,
        Unified,
        HunkNext,
        HunkPrev,
        Draft,
        Write,
        Post,
        Resolve,
        Labels,
        Tag,
        Add,
        Remove,
        Merge,
        EarlyRelease,
        AbortRewind,
        Select,
        Sketch,
        Fillet,
        Chamfer,
        Array,
        Measure,
        Iso,
        Top,
        Front,
        RightView,
        Scrub,
        Undo,
        Redo,
        Blueprint,
        Left,
        Right,
        Visibility,
        Lock,
        Commands,
        Search,
        Escape,
        Cancel,
        Leave,
        Tab,
        Wait,
    ];
    raw.split(',')
        .map(|part| {
            let (name, ticks) = part.split_once('@').ok_or("expected Input@ticks")?;
            let input = NAMES
                .iter()
                .copied()
                .chain((0..c.tape.len()).map(Tape))
                .find(|e| format!("{e:?}") == name)
                .ok_or_else(|| format!("unknown event {name}"))?;
            let ticks = ticks
                .parse::<usize>()
                .ok()
                .filter(|n| (1..=240).contains(n))
                .ok_or("invalid timing")?;
            Ok(Step(input, ticks))
        })
        .collect()
}
pub fn check<S: Demo>(o: &crate::Options, cases: &[Case]) -> Result {
    println!("seed={} steps={}", o.seed, o.steps);
    if S::ID == "showcase" && o.name.is_none() {
        return match &o.trace {
            Some(t) => trace(o.a, t),
            None => diagnose(o.a, &generate(o.seed, o.steps)),
        };
    }
    let mut rng = Walk(o.seed);
    let mut seen = BTreeSet::new();
    let mut count = 0;
    let mut total = 0;
    while count < o.steps {
        let domain = matches!(
            S::ID,
            "meridian" | "atelier" | "synth" | "ledger" | "loom" | "deck"
        ) && o.name.is_none();
        let c = if domain {
            cases[0]
        } else {
            cases[rng.draw(cases.len())]
        };
        let steps = if let Some(raw) = &o.trace {
            parse(c, raw)?
        } else {
            let mut v = rng.episode(if domain { S::ID } else { "tape" }, c);
            v.truncate(o.steps - count);
            v
        };
        let faults = episode::<S>(o.a, c, &steps);
        total += faults.len();
        for f in faults {
            let sig = |x: &Fault| {
                (
                    x.rule,
                    if x.rule == "idle" {
                        String::new()
                    } else {
                        x.detail.clone()
                    },
                )
            };
            if !seen.insert((c.name, sig(&f))) {
                continue;
            }
            let small = minimize(steps[..=f.index].to_vec(), |t| {
                let replay = episode::<S>(o.a, c, t);
                replay.iter().any(|x| {
                    sig(x) == sig(&f)
                        && !replay.iter().any(|other| {
                            other.index <= x.index
                                && other.rule == "missing target"
                                && f.rule != "missing target"
                        })
                })
            });
            let raw = small
                .iter()
                .map(|Step(i, t)| format!("{i:?}@{t}"))
                .collect::<Vec<_>>()
                .join(",");
            eprintln!(
                "event {} {} {}\nrepro: cargo run --release -p rune-ui-lab -- fuzz --app {} {} --trace '{raw}'",
                count + f.index,
                f.rule,
                f.detail,
                S::ID,
                c.name
            );
        }
        count += steps.len();
        if o.trace.is_some() {
            break;
        }
    }
    if total == 0 {
        Ok(())
    } else {
        Err(format!(
            "{total} violations ({} distinct) in {count} events",
            seen.len()
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn domain_traces() {
        fn exercise<S: Demo>(raw: &str) {
            let c = S::CASES[0];
            let steps = parse(c, raw).unwrap();
            let a = Appearance {
                dark: true,
                ..Default::default()
            };
            if let Some(f) = episode::<S>(a, c, &steps).first() {
                panic!("{raw} @{} {} {}", f.index, f.rule, f.detail);
            }
        }
        exercise::<deck::Deck>(
            "MoveBack@8,Low@12,Undo@10,Redo@10,Summary@50,Escape@50,Archive@48,EarlyRelease@32,Escape@48,Wait@240",
        );
        exercise::<deck::Deck>(
            "MoveAhead@8,MoveAhead@8,Archive@48,ConfirmArchive@50,Undo@32,Wait@240",
        );
        exercise::<loom::Loom>(
            "Moe@12,Right@8,Flash@6,Memory@50,Escape@54,Reset@44,EarlyRelease@30,ConfirmReset@54,Wait@240",
        );
        exercise::<loom::Loom>("Vit@14,Right@8,Checkpoint@6,Reset@42,ConfirmReset@49,Wait@240");
        exercise::<ledger::Ledger>(
            "Assumption@8,EditCell@4,Cycle@6,SaveCell@8,Training@16,Range@6,Currency@12,Fleet@16,Report@48,Escape@60,Wait@240",
        );
        exercise::<ledger::Ledger>(
            "Assumption@8,EditCell@4,Formula@6,Escape@8,Reset@48,EarlyRelease@30,Escape@60,Wait@240",
        );
        exercise::<ledger::Ledger>(
            "Assumption@6,EditCell@4,Formula@5,SaveCell@8,EditCell@3,Cycle@7,Escape@5,Wait@240",
        );
        exercise::<synth::Synth>("Pad@6,Accent@8,Paint@4,Play@24,BankB@22,Pause@4,Wait@240");
        exercise::<synth::Synth>(
            "Sweep@8,Cancel@4,Patch@36,Escape@36,Guard@24,EarlyRelease@24,Escape@36,Wait@240",
        );
        exercise::<meridian::Meridian>("Merge@33,EarlyRelease@8,AbortRewind@4,Escape@18,Wait@240");
        exercise::<meridian::Meridian>("Draft@6,Write@8,Post@22,Resolve@6,Wait@240");
        exercise::<atelier::Atelier>("Chamfer@12,Commands@16,Escape@17,Escape@2,Wait@240");
        exercise::<atelier::Atelier>("Fillet@24,Scrub@18,Undo@22,Redo@6,Escape@5,Wait@240");
    }
    #[test]
    fn double_escape() {
        let empty = Layers {
            reply: false,
            palette: false,
            dialog: false,
        };
        let stack = Layers {
            reply: true,
            palette: true,
            ..empty
        };
        assert_eq!(failure(stack, Esc, empty), Some("escape priority"));
        assert_eq!(failure(stack, Esc, stack.pop()), None);
        let shrunk = minimize(vec![Wait, Reply, Wait, Palette, Tab, Esc, Wait], |events| {
            let mut stack = empty;
            for &e in events {
                match e {
                    Reply => stack.reply = true,
                    Palette => stack.palette = true,
                    Esc => return failure(stack, Esc, empty).is_some(),
                    _ => (),
                }
            }
            false
        });
        assert_eq!(shrunk, [Reply, Palette, Esc]);
    }
}
