//! A 10 ms signal preview. Drag gain vertically, scrub frequency horizontally.
#![forbid(unsafe_code)]

use rune::{App, AppSpec, Cx, El, col, row, text};
use rune_ui::{Button, Density, DirectionTheme, History, HoldButton, HoldState, KnobState,
    LevelMeter, LineChart, Paint, RotaryKnob, ScrubNumber, Series, TickGroup, Tickable, fonts, lens};

const SIZE: (f32, f32) = (720., 500.);
struct Scope {
    gain: KnobState,
    frequency: ScrubNumber,
    phase: ScrubNumber,
    edits: History<(f32, f32)>,
    clear: HoldState,
}
fn view(s: &Scope, cx: &mut Cx<Scope>) -> El {
    let p = Paint::from_cx_themed(cx, DirectionTheme::BraunFunctionalism, None, Density::Standard);
    let db = s.gain.value();
    let amplitude = 10_f32.powf(db / 20.);
    let step = std::f32::consts::TAU * s.frequency.value() as f32 / 24_000.;
    let offset = (s.phase.value() as f32).to_radians();
    let samples = (0..=240).map(|i| amplitude * (i as f32 * step + offset).sin()).collect();
    let plot = LineChart::new("wave", 640., 180.).range(-1., 1.)
        .series(Series::new("Output", samples, p.accent()).lead())
        .description(format!("{:.1} Hz sine at {db:.1} dB, {:.1}°", s.frequency.value(), s.phase.value())).build(p);
    let gain = RotaryKnob::new("gain", "Gain", lens!(Scope => gain)).unit(" dB").decimals(1)
        .on_commit(|s, before, after| s.edits.commit("Gain", (before, after), None, 0.))
        .build(s, p);
    let hz = s.frequency.build(p, "frequency", "Frequency", |s: &mut Scope| &mut s.frequency);
    let phase = s.phase.build(p, "phase", "Phase", |s: &mut Scope| &mut s.phase);
    let tuning = col().gap(8.).w(116.).child(hz).child(phase);
    let meter = LevelMeter::new("level", db).label("Peak").horizontal(true).build(p);
    let undo = Button::new("Undo gain").key("undo").disabled(!s.edits.can_undo())
        .on_press(|s: &mut Scope| {
            if let Some(entry) = s.edits.undo() { s.gain.set(entry.ops[0].0); }
        }).build(p);
    let redo = Button::new("Redo gain").key("redo").disabled(!s.edits.can_redo())
        .on_press(|s: &mut Scope| {
            if let Some(entry) = s.edits.redo() { s.gain.set(entry.ops[0].1); }
        }).build(p);
    let clear = HoldButton::new("clear", "Hold to clear history", s.clear, |s: &mut Scope| &mut s.clear)
        .on_confirm(|s, _| s.edits.clear()).build(p);
    col().w_full().h_full().fill(p.spec.bg_panel).px(32.).py(32.).gap(18.)
        .child(text("Signal preview  /  10 ms").font(p.headline()).color(p.text()))
        .child(plot)
        .child(row().center_y().gap(24.).child(gain).child(tuning).child(meter.grow(1.)))
        .child(row().center_y().gap(12.).child(undo).child(redo).child(clear))
}
fn app() -> std::io::Result<App<Scope>> {
    let frequency = ScrubNumber::new(440., 20., 2000., 1.)
        .ok_or(std::io::ErrorKind::InvalidInput)?.unit(" Hz").decimals(1);
    let phase = ScrubNumber::new(0., -180., 180., 1.)
        .ok_or(std::io::ErrorKind::InvalidInput)?.unit("°").decimals(1);
    let mut spec = AppSpec::without_init("Signal preview", SIZE, view);
    spec.min_size = Some(SIZE);
    (spec.fonts, spec.families) = (fonts::FONTS, fonts::FAMILIES);
    spec.poll = Some(|s, now, tx| {
        TickGroup([&mut s.frequency, &mut s.phase]).tick(now, tx) | s.clear.tick(now, tx)
    });
    Ok(spec.with_state(Scope {
        gain: KnobState::new(-12., -60., 0., 0.1), frequency, phase,
        edits: History::default(), clear: HoldState::default(),
    }).on_focus(|s, active, tx| { if !active { s.clear.abort(tx); } }))
}
fn main() -> std::io::Result<()> {
    app()?.run();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{A11yAuditOptions, Env, Runtime};

    fn center(rt: &Runtime<Scope>, key: &str) -> (f32, f32) {
        let Some(([x, y, w, h], _)) = rt.presented(key) else { panic!("missing {key}") };
        (x + w / 2., y + h / 2.)
    }
    #[test]
    fn gain_gesture_and_guarded_clear() -> std::io::Result<()> {
        for dark in [false, true] {
            let mut rt = app()?.headless_runtime(SIZE, Env::new(dark, 1.));
            rt.frame(0.);
            rt.settle_all();
            rt.frame(0.01);
            let issues = rt.a11y_audit_with(&A11yAuditOptions::all());
            assert!(issues.is_empty(), "{issues:?}");
            assert!(rt.next_wake().is_none());
            let (x, y) = center(&rt, "frequency");
            rt.pointer_down(x, y);
            rt.pointer_move(x + 32., y);
            rt.pointer_up(x + 32., y);
            rt.frame(0.02);
            assert!(rt.state.frequency.value() > 440.);
            let (x, y) = center(&rt, "gain");
            rt.pointer_down(x, y);
            for dy in [8., 20., 30.] {
                rt.pointer_move(x, y - dy);
                rt.frame(0.01);
                assert!(rt.state.edits.is_empty());
            }
            rt.pointer_up(x, y - 30.);
            rt.frame(0.01);
            let changed = rt.state.gain.value();
            assert!(changed > -12.);
            assert_eq!(rt.state.edits.len(), 1);
            for (action, value) in [("undo", -12.), ("redo", changed)] {
                rt.click(action);
                rt.frame(0.02);
                assert_eq!(rt.state.gain.value(), value);
            }
            let (x, y) = center(&rt, "clear");
            for duration in [0.1, 0.6] {
                rt.pointer_down(x, y);
                rt.frame(0.);
                rt.frame(duration);
                rt.frame(0.05);
                rt.pointer_up(x, y);
                rt.frame(0.01);
                rt.frame(1.);
                assert_eq!(rt.state.edits.is_empty(), duration > 0.55);
                assert!(rt.next_wake().is_none());
            }
        }
        Ok(())
    }
}
