use super::*;
use rune::{Icon, Shape, canvas, col, el, row, text};
use rune_ui::{audio_controls::RotaryKnob, color::mix_srgb, physics::Detent};
fn space() -> El {
    el().grow(1.)
}
fn mono(p: Paint, v: impl Into<String>) -> El {
    text(v.into()).font(p.mono()).color(p.text()).nowrap()
}
fn title(p: Paint, v: &str) -> El {
    text(v).font(p.title()).color(p.text()).nowrap()
}
fn section(p: Paint, number: &str, name: &str) -> El {
    match p.theme {
        DirectionTheme::TransitSignage => row()
            .center_y()
            .gap(6.)
            .child(rune_ui::ornament::route_bullet(p, number, 22.))
            .child(p.section_label(name)),
        DirectionTheme::ReceiptThermal => p.section_label(&format!("0{number} {name}")),
        _ => title(p, &format!("0{number}   {name}")),
    }
}
// Keep the toggle's sliding rule and hit targets, but print the rule in the tab accent.
fn selector(p: Paint, toggle: SegmentedToggle) -> El {
    let toggle = if p.theme == DirectionTheme::RawText {
        toggle.fit()
    } else {
        toggle
    };
    let mut strip = toggle.build(p);
    if p.theme == DirectionTheme::EditorialGrandeur
        && let Some(rule) = strip
            .children
            .iter_mut()
            .flat_map(|pill| &mut pill.children)
            .find(|part| part.key_ref() == Some("underline"))
    {
        *rule = std::mem::replace(rule, el()).fill(p.accent_fill());
    }
    strip
}
fn secondary(p: Paint) -> ButtonTone {
    if p.theme == DirectionTheme::FrutigerAero {
        ButtonTone::Ghost
    } else {
        ButtonTone::Neutral
    }
}
fn action(p: Paint, id: &'static str, label: &str) -> Button {
    Button::new(label)
        .tone(secondary(p))
        .key(id)
        .size(ButtonSize::Small)
        .on_press_tx(move |s: &mut Synth, tx| s.run(id, tx))
}
static PLAY: Icon = Icon {
    name: "play",
    view: 24.,
    body: r#"<path fill="currentColor" d="M6 3L22 12 6 21Z"/>"#,
};
static PAUSE: Icon = Icon {
    name: "pause",
    view: 24.,
    body: r#"<path fill="currentColor" d="M5 4H10V20H5ZM14 4H19V20H14Z"/>"#,
};
fn rail(s: &Synth, p: Paint) -> El {
    let playing = s.next.is_some();
    let mut transport = action(p, "play", if playing { "Pause" } else { "Play" })
        .icon(if playing { &PAUSE } else { &PLAY })
        .min_width(88.)
        .tone(ButtonTone::Primary)
        .build(p);
    if p.theme == DirectionTheme::BraunFunctionalism {
        let light_ink = p.spec.primary_ink.luminance() > 0.4;
        transport = transport.fill(rune_ui::color::srgb(if light_ink {
            0xb33505
        } else {
            0xff773e
        }));
    }
    row()
        .w_full()
        .h(68.)
        .px(24.)
        .center_y()
        .gap(10.)
        .child(text("SIXTEEN").font(p.display()).color(p.text()).nowrap())
        .child(space())
        .child(transport)
        .child(
            s.bpm
                .build(p, "tempo", "Tempo", |s: &mut Synth| &mut s.bpm)
                .w(105.),
        )
        .child(el().w(4.))
        .child(mono(p, "Swing"))
        .child(
            s.swing
                .build(p, "swing", "Swing", |s: &mut Synth| &mut s.swing)
                .w(78.),
        )
        .child(space())
        .child(mono(p, "Pattern"))
        .child(selector(
            p,
            SegmentedToggle::new("pattern", &BANKS, Some(s.bank))
                .label("Pattern")
                .width(Some(168.))
                .on_pick(|s: &mut Synth, i, _| s.select(i)),
        ))
        .child(space())
        .child(
            action(p, "undo", "Undo")
                .disabled(!s.history.can_undo())
                .build(p),
        )
        .child(
            action(p, "redo", "Redo")
                .disabled(!s.history.can_redo())
                .build(p),
        )
        .child(action(p, "patch", "Patch").shortcut_caps(&["P"]).build(p))
        .child(
            Button::new("Commands")
                .tone(secondary(p))
                .key("commands")
                .size(ButtonSize::Small)
                .shortcut_caps(&["Ctrl", "K"])
                .on_press(|s: &mut Synth| s.ws.palette.open())
                .build(p),
        )
}
fn pan_text(v: f32) -> String {
    if v.round() == 0. {
        "C".into()
    } else {
        format!("{:.0}{}", v.abs(), if v < 0. { "L" } else { "R" })
    }
}
fn modulation(v: f32) -> String {
    if v.round() == 0. {
        "0%".into()
    } else {
        format!("{v:+.0}%")
    }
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
    knob = match I {
        0 => knob.log(),
        3 => knob.format_value(modulation),
        4 => knob.format_value(pan_text),
        _ => knob,
    };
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
    let axis = if scope { 26. } else { 48. };
    let meter = if scope { 14. + 30. + 23. } else { 0. };
    let width = w - 48. - axis - meter;
    let height = h - 120.;
    let mut head = row()
        .w_full()
        .center_y()
        .h(42.)
        .child(if scope {
            section(p, "2", "Oscilloscope")
        } else {
            section(p, "1", "Low-pass filter")
        })
        .child(space());
    head = if scope {
        head.child(mono(p, "A2 · 110 Hz"))
            .child(space())
            .child(selector(
                p,
                SegmentedToggle::new("wave", &WAVES, Some(s.wave))
                    .label("Waveform")
                    .width(Some(244.))
                    .on_pick(|s: &mut Synth, i, _| s.wave = i),
            ))
    } else {
        head.child(mono(p, "LP 12 dB/oct"))
    };
    let ticks: &[&str] = if scope {
        &["0", "4.55", "9.09", "13.64", "18.18 ms"]
    } else {
        &["20 Hz", "200 Hz", "2 kHz", "20 kHz"]
    };
    let mut marks = el().w_full().h(26.);
    for (i, t) in ticks.iter().enumerate() {
        let x = axis + width * i as f32 / (ticks.len() - 1) as f32;
        let cell = if i == 0 {
            el().absolute(axis, 0.)
        } else if i == ticks.len() - 1 {
            row().absolute(axis + width - 90., 0.).w(90.).child(space())
        } else {
            el().absolute(x - 35., 0.).w(70.).center()
        };
        marks = marks.child(cell.h(26.).center_y().child(mono(p, *t)));
    }
    let scale = |width, ticks: &[(f32, &str)]| {
        let mut strip = el().size(width, height);
        for &(fraction, label) in ticks {
            strip = strip.child(
                row()
                    .absolute(0., height * fraction - 8.)
                    .size(width - 5., 16.)
                    .center_y()
                    .child(space())
                    .child(text(label).font(p.meta()).color(p.text()).nowrap()),
            );
        }
        strip
    };
    let axis_ticks: &[(f32, &str)] = if scope {
        &[(0.08, "+1"), (0.5, "0"), (0.92, "−1")]
    } else {
        &[
            (3. / 12., "+12"),
            (5. / 12., "0 dB"),
            (7. / 12., "−12"),
            (9. / 12., "−24"),
            (11. / 12., "−36"),
        ]
    };
    let mut display = row()
        .w_full()
        .center_y()
        .child(scale(axis, axis_ticks))
        .child(signal::screen(s, p, scope, width, height));
    if scope {
        display = display
            .child(el().w(14.))
            .child(scale(
                30.,
                &[
                    (0., "0"),
                    (0.1, "−6"),
                    (0.2, "−12"),
                    (0.4, "−24"),
                    (0.8, "−48"),
                ],
            ))
            .child(signal::meter(s, p, height));
        for (i, label) in ["L", "R"].into_iter().enumerate() {
            marks = marks.child(
                el().absolute(w - 48. - 23. + 13. * i as f32, 0.)
                    .size(10., 26.)
                    .center()
                    .child(mono(p, label)),
            );
        }
    }
    col()
        .size(w, h)
        .px(24.)
        .center_y()
        .gap(9.)
        .child(head)
        .child(display)
        .child(marks)
}
fn voice_slots(p: Paint, index: usize, name: &str, voices: usize) -> El {
    let mut slots = row()
        .key(format!("voice-{index}"))
        .grow(1.)
        .gap(2.)
        .center_y()
        .role("img")
        .label(format!("{name}: {voices} of 8 voices allocated"));
    if p.theme == DirectionTheme::RetroWin95 {
        slots = rune_ui::surface::bevel(slots.padding(3.), p, false);
    }
    let free = mix_srgb(p.spec.bg_panel, p.text(), 0.15);
    for i in 0..8 {
        slots = slots.child(
            el().grow(1.)
                .h(8.)
                .radius(p.round(1.))
                .fill(if i < voices {
                    signal::signal_color(p)
                } else {
                    free
                })
                .inert(),
        );
    }
    slots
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
            let active = if solo { s.solo[i] } else { s.mute[i] };
            let mut switch = Button::new(tag)
                .tone(secondary(p))
                .key(format!("{tag}-{i}"))
                .label(format!("{} {name}", if solo { "Solo" } else { "Mute" }))
                .size(ButtonSize::Small)
                .min_width(32.)
                .active(active)
                .on_press(move |s: &mut Synth| {
                    let flags = if solo { &mut s.solo } else { &mut s.mute };
                    flags[i] = !flags[i];
                })
                .build(p)
                .h(28.);
            if active {
                switch = switch.border(
                    2.,
                    if solo {
                        p.spec.status.info.signal
                    } else {
                        p.spec.status.danger.signal
                    },
                );
            }
            line = line.child(switch);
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
                .child(mono(p, format!("{name} · {notes:02}")).w(96.))
                .child(voice_slots(p, i, name, voices))
                .child(mono(p, format!("{voices} / 8"))),
        );
    }
    let mut numbers = row().gap(4.).h(32.).center_y();
    for i in 0..16 {
        if i > 0 && i % 4 == 0 {
            numbers = numbers.child(el().w(6.));
        }
        let mut number = el().size(28., 28.).center();
        if i == s.step {
            number = number
                .border(
                    if s.next.is_some() { 2. } else { 1. },
                    signal::signal_color(p),
                )
                .radius(p.m.radii.sm);
        }
        let label = mono(p, format!("{:02}", i + 1));
        numbers = numbers.child(number.child(if i % 4 == 0 {
            label.font(p.strong())
        } else {
            label.color(p.muted())
        }));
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
                        .child(section(p, "3", "Sequencer"))
                        .child(space())
                        .child(action(p, "clear", "Clear…").build(p)),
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
                        .child(section(p, "4", "DSP voices"))
                        .child(space())
                        .child(mono(p, format!("{count} / 32"))),
                )
                .child(usage),
        )
}
pub fn studio(s: &Synth, p: Paint, (w, h): (f32, f32)) -> El {
    use rune_ui::Divider;
    let styled = matches!(
        p.spec.idiom.divider,
        Divider::Double | Divider::Dashed | Divider::Thick
    );
    let rule = |key: &str| {
        if styled {
            rune_ui::ornament::divider(p, key)
        } else {
            el().w_full().h(1.).fill(p.spec.border)
        }
    };
    let extra = if styled {
        rune_ui::ornament::divider_height(p) - 1.
    } else {
        0.
    };
    let bh = (h * 0.36).min(380.) - 4. * extra;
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
        .child(keycap(p, "transport-key", "Space", KeySize::Small, false))
        .child(mono(p, "Play / pause"))
        .child(keycaps(
            p,
            "accent-key",
            KeySize::Small,
            &["Shift".into(), "Space".into()],
        ))
        .child(mono(p, "Accent"))
        .child(keycap(p, "fine-key", "Shift", KeySize::Small, false))
        .child(mono(p, "Fine drag"))
        .child(space())
        .child(
            Button::new(s.ws.theme.label())
                .tone(secondary(p))
                .key("theme")
                .label("Next theme")
                .size(ButtonSize::Small)
                .on_press(|s: &mut Synth| s.ws.step_theme(1))
                .build(p),
        )
        .child(
            Button::new(if p.dark() { "Light" } else { "Dark" })
                .tone(secondary(p))
                .key("dark")
                .size(ButtonSize::Small)
                .on_press_tx(|s: &mut Synth, tx| s.ws.toggle_dark(tx))
                .build(p),
        )
        .child(
            action(p, "keys", "?")
                .min_width(34.)
                .label("Keyboard shortcuts")
                .build(p),
        );
    col()
        .w_full()
        .h_full()
        .fill(p.spec.bg_panel)
        .children(if p.theme == DirectionTheme::ArtDeco {
            rune_ui::ornament::backdrop(p)
        } else {
            Vec::new()
        })
        .child(rail(s, p))
        .child(rule("rail-rule"))
        .child(
            row()
                .w_full()
                .child(bay(s, p, half, bh, false))
                .child(el().w(1.).h(bh).fill(p.spec.border))
                .child(bay(s, p, half, bh, true)),
        )
        .child(rule("scope-rule"))
        .child(knobs)
        .child(rule("knobs-rule"))
        .child(tracks(s, p))
        .child(rule("tracks-rule"))
        .child(footer)
}
pub fn routing(s: &Synth, p: Paint) -> El {
    let led = signal::signal_color(p);
    let mut grid = Shape::new();
    for i in 1..50 {
        for j in 4..=13 {
            grid = grid.rect(
                [i as f32 * 20., j as f32 * 20., 1.5, 1.5],
                p.text().alpha(0.2),
            );
        }
    }
    let layer = |shape: Shape| {
        canvas(shape.view_box(1000., 330.))
            .size(1000., 330.)
            .absolute(0., 0.)
            .inert()
            .a11y_hidden()
    };
    let mut plate = el()
        .size(1000., 330.)
        .fill(p.spec.bg_panel)
        .border(1., p.spec.border_strong)
        .child(layer(grid))
        .child(title(p, "SIXTEEN · Stereo bus").absolute(20., 24.));
    let mut cables = Shape::new();
    let [cut, res, drive, env, pan, wet] = s.knobs.map(|k| k.value());
    for (i, (label, value)) in [
        ("VCO", WAVES[s.wave].to_owned()),
        ("VCF", format!("{cut:.0} Hz")),
        ("DRIVE", format!("{drive:.0}%")),
        ("VCA", "Gate".into()),
        ("REVERB", format!("{wet:.0}% wet")),
        ("OUT", format!("Pan {}", pan_text(pan))),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 20. + 164. * i as f32;
        let mut module = col()
            .absolute(x, 110.)
            .size(140., 100.)
            .center()
            .gap(6.)
            .fill(p.spec.bg_panel)
            .border(1., p.text())
            .child(title(p, label))
            .child(mono(p, value));
        if i == 1 {
            module = module.child(mono(p, format!("Res {res:.0}%")));
        }
        plate = plate.child(module);
        if i < 5 {
            for &y in if i == 4 {
                &[151., 169.][..]
            } else {
                &[160.][..]
            } {
                let end = x + 161.;
                cables = cables
                    .stroke(vec![[x + 143., y], [end, y]], 1.5, led)
                    .stroke(
                        vec![[end - 5., y - 4.], [end, y], [end - 5., y + 4.]],
                        1.5,
                        led,
                    );
            }
        }
    }
    cables = cables
        .stroke(vec![[90., 84.], [90., 107.]], 1.5, led)
        .stroke(vec![[85., 102.], [90., 107.], [95., 102.]], 1.5, led);
    for i in 0..4 {
        let y = 213. + i as f32 * 7.;
        cables = cables.stroke(vec![[254., y], [254., y + 4.]], 1.5, led);
    }
    cables = cables.stroke(vec![[249., 218.], [254., 213.], [259., 218.]], 1.5, led);
    let tag = |x, y, label: String| {
        el().absolute(x, y)
            .size(140., 26.)
            .fill(p.spec.bg_panel)
            .center()
            .child(mono(p, label))
    };
    plate
        .child(tag(20., 56., "SEQ · 4 tracks".into()))
        .child(tag(184., 241., format!("ENV {}", modulation(env))))
        .child(tag(840., 78., "L / R".into()))
        .child(layer(cables))
        .child(
            mono(
                p,
                format!(
                    "Pattern {} · {:.0} BPM · Swing {:.0}%",
                    BANKS[s.bank],
                    s.bpm.value(),
                    s.swing.value()
                ),
            )
            .absolute(20., 288.),
        )
}
