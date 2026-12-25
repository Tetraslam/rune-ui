use super::*;
use rune::{Shape, canvas, col, el, row, text};
use rune_ui::{audio_controls::RotaryKnob, color::mix_srgb, physics::Detent};
fn space() -> El {
    el().grow(1.)
}
fn rule(p: Paint) -> El {
    el().w_full().h(1.).fill(p.spec.border)
}
fn mono(p: Paint, v: impl Into<String>) -> El {
    text(v.into()).font(p.mono()).color(p.text()).nowrap()
}
fn title(p: Paint, v: &str) -> El {
    text(v).font(p.title()).color(p.text()).nowrap()
}
fn action(id: &'static str, label: &str) -> Button {
    Button::new(label)
        .key(id)
        .size(ButtonSize::Small)
        .on_press_tx(move |s: &mut Synth, tx| s.run(id, tx))
}
fn rail(s: &Synth, p: Paint) -> El {
    row()
        .w_full()
        .h(68.)
        .px(24.)
        .center_y()
        .gap(10.)
        .child(text("SIXTEEN").font(p.display()).color(p.text()).nowrap())
        .child(space())
        .child(
            action("play", if s.next.is_some() { "Pause" } else { "Play" })
                .min_width(76.)
                .tone(ButtonTone::Primary)
                .build(p),
        )
        .child(
            s.bpm
                .build(p, "tempo", "Tempo", |s: &mut Synth| &mut s.bpm)
                .w(105.),
        )
        .child(mono(p, "Swing"))
        .child(
            s.swing
                .build(p, "swing", "Swing", |s: &mut Synth| &mut s.swing)
                .w(78.),
        )
        .child(space())
        .child(mono(p, "Pattern"))
        .child(
            SegmentedToggle::new("pattern", &BANKS, Some(s.bank))
                .label("Pattern")
                .width(Some(168.))
                .on_pick(|s: &mut Synth, i, _| s.select(i))
                .build(p),
        )
        .child(space())
        .child(
            action("undo", "Undo")
                .disabled(!s.history.can_undo())
                .build(p),
        )
        .child(
            action("redo", "Redo")
                .disabled(!s.history.can_redo())
                .build(p),
        )
        .child(action("patch", "Patch").shortcut_caps(&["P"]).build(p))
        .child(
            Button::new("Commands")
                .key("commands")
                .size(ButtonSize::Small)
                .shortcut_caps(&["Ctrl", "K"])
                .on_press(|s: &mut Synth| s.ws.palette.open())
                .build(p),
        )
}
fn dial<const I: usize>(s: &Synth, p: Paint, id: &str, label: &'static str) -> El {
    let bipolar = matches!(I, 3 | 4);
    let mut knob = RotaryKnob::new(
        id,
        label,
        Lens {
            get: |s: &Synth| &s.knobs[I],
            get_mut: |s| &mut s.knobs[I],
        },
    )
    .bipolar(bipolar)
    .default_value(DEFAULTS[I])
    .unit(if I == 0 { " Hz" } else { "%" })
    .decimals(0)
    .on_commit(move |s, a, b| s.history.commit(label, Edit::Dial(I, a, b), None, s.ws.now));
    if bipolar {
        knob = knob.detents([Detent {
            value: 0.,
            capture_pt: 4.,
            label: "Center",
        }]);
    }
    col().grow(1.).center().child(knob.build(s, p))
}
fn bay(s: &Synth, p: Paint, w: f32, h: f32, scope: bool) -> El {
    let width = w - if scope { 100. } else { 48. };
    let height = h - 88.;
    let mut head = row()
        .w_full()
        .center_y()
        .h(42.)
        .child(title(
            p,
            if scope {
                "02   Oscilloscope"
            } else {
                "01   Low-pass filter"
            },
        ))
        .child(space());
    head = if scope {
        head.child(
            SegmentedToggle::new("wave", &WAVES, Some(s.wave))
                .label("Waveform")
                .width(Some(244.))
                .on_pick(|s: &mut Synth, i, _| s.wave = i)
                .build(p),
        )
    } else {
        head.child(mono(p, "LP  /  12 dB per octave"))
    };
    let ticks: &[&str] = if scope {
        &["0", "4.55", "9.09", "13.64", "18.18 ms"]
    } else {
        &["20 Hz", "200", "2k", "20 kHz"]
    };
    let mut marks = el().w_full().h(26.);
    for (i, t) in ticks.iter().enumerate() {
        let x = width * i as f32 / (ticks.len() - 1) as f32;
        let cell = if i == 0 {
            el().absolute(0., 0.)
        } else if i == ticks.len() - 1 {
            row().absolute(width - 90., 0.).w(90.).child(space())
        } else {
            el().absolute(x - 35., 0.).w(70.).center()
        };
        marks = marks.child(cell.h(26.).center_y().child(mono(p, *t)));
    }
    let mut display = row()
        .w_full()
        .center_y()
        .gap(20.)
        .child(signal::screen(s, p, scope, width, height));
    if scope {
        display = display.child(signal::meter(s, p));
    }
    col()
        .size(w, h)
        .px(24.)
        .center_y()
        .gap(5.)
        .child(head)
        .child(display)
        .child(marks)
}
fn tracks(s: &Synth, p: Paint) -> El {
    let mut labels = col().gap(4.);
    let mut usage = col().gap(4.);
    let mut count = 0;
    for (i, name) in TRACKS.iter().enumerate() {
        let mut line = row()
            .w(242.)
            .h(28.)
            .center_y()
            .gap(6.)
            .child(mono(p, *name).w(62.))
            .child(
                text(["Sub", "Noise", "Acid 303", "Pad"][i])
                    .font(p.row_title())
                    .color(p.text()),
            )
            .child(space());
        for solo in [false, true] {
            let tag = if solo { "S" } else { "M" };
            line = line.child(
                Button::new(tag)
                    .key(format!("{tag}-{i}"))
                    .label(format!("{} {name}", if solo { "Solo" } else { "Mute" }))
                    .size(ButtonSize::Small)
                    .min_width(32.)
                    .active(if solo { s.solo[i] } else { s.mute[i] })
                    .on_press(move |s: &mut Synth| {
                        let flags = if solo { &mut s.solo } else { &mut s.mute };
                        flags[i] = !flags[i];
                    })
                    .build(p)
                    .h(28.),
            );
        }
        labels = labels.child(line);
        let notes = (0..16)
            .filter(|&j| s.grid().velocity(i, j) != Some(0))
            .count();
        let voices = if s.audible(i) && notes > 0 {
            [1, 2, 1, 6][i]
        } else {
            0
        };
        count += voices;
        usage = usage.child(
            row()
                .w_full()
                .h(28.)
                .center_y()
                .gap(12.)
                .child(mono(p, format!("{notes:02} hits")).w(72.))
                .child(
                    el().grow(1.).child(
                        SegmentedTrack::new(format!("voice-{i}"))
                            .height(8.)
                            .label(format!("{name} voice allocation"))
                            .segment("Used", voices as f32, p.accent_fill())
                            .segment(
                                "Free",
                                (8 - voices) as f32,
                                mix_srgb(p.spec.bg_panel, p.text(), 0.13),
                            )
                            .build(p),
                    ),
                )
                .child(mono(p, format!("{voices} / 8"))),
        );
    }
    let mut numbers = row().gap(4.).h(32.).center_y();
    for i in 0..16 {
        if i > 0 && i % 4 == 0 {
            numbers = numbers.child(el().w(1.));
        }
        numbers = numbers.child(el().w(28.).center().child(mono(p, format!("{:02}", i + 1))));
    }
    let grid = s.grid().build(
        p,
        "seq",
        Lens {
            get: Synth::grid,
            get_mut: |s| &mut s.patterns[s.bank],
        },
    );
    row()
        .w_full()
        .px(24.)
        .gap(32.)
        .center_y()
        .grow(1.)
        .child(
            col()
                .gap(8.)
                .child(
                    row()
                        .w_full()
                        .h(32.)
                        .center_y()
                        .child(title(p, "03   Sequencer"))
                        .child(space())
                        .child(action("clear", "Clear…").build(p)),
                )
                .child(labels),
        )
        .child(col().gap(8.).child(numbers).child(grid))
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .gap(8.)
                .child(
                    row()
                        .w_full()
                        .h(32.)
                        .center_y()
                        .child(title(p, "DSP voices"))
                        .child(space())
                        .child(mono(p, format!("{count} / 32"))),
                )
                .child(usage),
        )
}
pub fn studio(s: &Synth, p: Paint, (w, h): (f32, f32)) -> El {
    let bh = (h * 0.32).min(380.);
    let half = (w - 1.) / 2.;
    let mut knobs = row().w_full().h(148.).center_y();
    for (i, k) in [
        dial::<0>(s, p, "cutoff", "Cutoff"),
        dial::<1>(s, p, "res", "Resonance"),
        dial::<2>(s, p, "drive", "Drive"),
        dial::<3>(s, p, "env", "Env Mod"),
        dial::<4>(s, p, "pan", "Pan"),
        dial::<5>(s, p, "reverb", "Reverb"),
    ]
    .into_iter()
    .enumerate()
    {
        if i != 0 {
            knobs = knobs.child(el().w(1.).h(100.).fill(p.spec.border));
        }
        knobs = knobs.child(k);
    }
    let footer = row()
        .w_full()
        .h(50.)
        .center_y()
        .px(24.)
        .gap(10.)
        .child(mono(
            p,
            "Space  Play / pause      Shift + Space  Accent      Shift + drag  Fine",
        ))
        .child(space())
        .child(
            Button::new(s.ws.theme.label())
                .key("theme")
                .label("Next theme")
                .size(ButtonSize::Small)
                .on_press(|s: &mut Synth| s.ws.step_theme(1))
                .build(p),
        )
        .child(
            Button::new(if p.dark() { "Light" } else { "Dark" })
                .key("dark")
                .size(ButtonSize::Small)
                .on_press_tx(|s: &mut Synth, tx| s.ws.toggle_dark(tx))
                .build(p),
        )
        .child(
            action("keys", "?")
                .min_width(34.)
                .label("Keyboard shortcuts")
                .build(p),
        );
    col()
        .w_full()
        .h_full()
        .fill(p.spec.bg_panel)
        .child(rail(s, p))
        .child(rule(p))
        .child(
            row()
                .w_full()
                .child(bay(s, p, half, bh, false))
                .child(el().w(1.).h(bh).fill(p.spec.border))
                .child(bay(s, p, half, bh, true)),
        )
        .child(rule(p))
        .child(knobs)
        .child(rule(p))
        .child(tracks(s, p))
        .child(rule(p))
        .child(footer)
}
pub fn routing(s: &Synth, p: Paint) -> El {
    let mut plate = el().size(1000., 330.).fill(p.spec.bg_panel);
    let mut shape = Shape::new();
    for i in 0..=50 {
        for j in 0..=16 {
            shape = shape.rect(
                [i as f32 * 20., j as f32 * 20., 1.5, 1.5],
                p.text().alpha(0.25),
            );
        }
    }
    let [cut, q, d, e, pan, r] = s.knobs.map(|k| k.value());
    for (i, (label, value)) in [
        ("VCO", WAVES[s.wave].to_owned()),
        ("VCF", format!("{cut} Hz")),
        ("DRIVE", format!("{d}%")),
        ("VCA", format!("ENV {e:+}%")),
        ("REVERB", format!("{r}% wet")),
        ("OUT", format!("PAN {pan:+}%")),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 20. + 164. * i as f32;
        if i < 5 {
            let end = x + 164.;
            shape = shape
                .stroke(vec![[x + 140., 160.], [end, 160.]], 2., p.accent_fill())
                .stroke(
                    vec![[end - 7., 155.], [end, 160.], [end - 7., 165.]],
                    2.,
                    p.accent_fill(),
                );
        }
        plate = plate.child(
            col()
                .absolute(x, 110.)
                .size(140., 100.)
                .center()
                .gap(10.)
                .border(1., p.text())
                .fill(p.spec.bg_panel)
                .child(title(p, label))
                .child(mono(p, value)),
        );
    }
    plate
        .child(
            canvas(shape.view_box(1000., 330.))
                .label("VCO to VCF to drive to VCA to reverb to output")
                .size(1000., 330.)
                .absolute(0., 0.)
                .inert(),
        )
        .child(title(p, "SIXTEEN    /    Stereo bus").absolute(20., 32.))
        .child(
            mono(
                p,
                format!(
                    "Pattern {}     /     {} BPM     /     Resonance {q}%",
                    BANKS[s.bank],
                    s.bpm.value()
                ),
            )
            .absolute(20., 270.),
        )
}
