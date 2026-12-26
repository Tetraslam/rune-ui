use super::*;
fn pair(p: Paint, name: &str, v: String) -> El {
    row()
        .w_full()
        .center_y()
        .child(
            text(name)
                .font(p.meta())
                .color(ink::quiet(p, p.spec.bg_panel)),
        )
        .child(space())
        .child(
            text(v)
                .font(p.tabular(p.row_title()))
                .color(p.text())
                .nowrap(),
        )
}
fn scaling(p: Paint, m: &Model, step: bool) -> El {
    use rune::{LineCap, Shape};
    const LEFT: f32 = 59.;
    const RIGHT: f32 = 296.;
    const TOP: f32 = 10.;
    const BASE: f32 = 97.;
    let cap = m.cfg.capacity() as f32;
    let metric = |r: &Model| if step { r.ms as f32 } else { r.gb() as f32 };
    let mut cfg = m.cfg;
    // Log2 context spacing; include the exact live scrub value between ticks.
    let mut samples: Vec<_> = (0..=24)
        .map(|k| (512. * 2f32.powf(k as f32 / 4.)).round() as u64)
        .collect();
    let seq = cfg.dims[1];
    if let Err(at) = samples.binary_search(&seq) {
        samples.insert(at, seq);
    }
    let data: Vec<_> = samples
        .into_iter()
        .map(|n| {
            cfg.dims[1] = n;
            (n, metric(&cfg.estimate()))
        })
        .collect();
    let peak = data.iter().map(|v| v.1).fold(0., f32::max);
    let interval = if peak >= 100. { 10. } else { 1. };
    let ceiling = (peak * 1.12 / interval).ceil() * interval;
    let high = if step { ceiling } else { ceiling.max(cap) };
    let x = |n: u64| LEFT + (RIGHT - LEFT) * (n as f32 / 512.).log2() / 6.;
    let y = |v: f32| BASE - (BASE - TOP) * v / high;
    let muted = ink::quiet(p, p.spec.bg_panel);
    let axis = |key: &'static str, label: String, top: f32| {
        row()
            .key(key)
            .absolute(0., top - 8.)
            .w(52.)
            .justify_end()
            .child(text(label).font(p.meta()).color(muted).nowrap())
    };
    let unit = if step { "ms" } else { "GB" };
    let mut chart = el()
        .key("context")
        .size(312., 120.)
        .role("img")
        .label(format!(
            "{seq} tokens: {:.2} {unit}. At 32K: {:.2} {unit}{}",
            metric(m),
            data.last().map_or(0., |v| v.1),
            if step {
                String::new()
            } else {
                format!(". Capacity: {cap:.0} GB")
            }
        ));
    let mut curve =
        Shape::with_capacity(80).rect([LEFT, BASE, RIGHT - LEFT, 1.], muted.alpha(0.55));
    if !step {
        for j in 0..30 {
            curve = curve.rect([LEFT + 8. * j as f32, y(cap), 5., 1.5], p.danger());
        }
        chart = chart.child(axis("axis-cap", format!("{cap:.0} GB"), y(cap)));
    }
    if step || y(cap) - TOP > 20. {
        chart = chart.child(axis(
            "axis-high",
            if high >= 1000. {
                format!("{:.1}K {unit}", high / 1e3)
            } else {
                format!("{high:.0} {unit}")
            },
            TOP,
        ));
    }
    if step || BASE - y(cap) > 15. {
        chart = chart.child(axis("axis-zero", "0".into(), BASE));
    }
    for (n, label) in [(512, "512"), (2048, "2K"), (8192, "8K"), (32768, "32K")] {
        curve = curve.rect([x(n), TOP, 1., BASE - TOP], muted.alpha(0.20));
        chart = chart.child(
            row()
                .key(format!("tick-{n}"))
                .absolute(x(n) - 16., BASE + 5.)
                .w(32.)
                .center()
                .child(text(label).font(p.meta()).color(muted).nowrap()),
        );
    }
    let signal = ink::ramp(p)[0];
    curve = curve.rect([x(seq) - 0.5, TOP, 1., BASE - TOP], p.text().alpha(0.38));
    for points in data.windows(2) {
        let (a, b) = (points[0], points[1]);
        let mut start = [x(a.0), y(a.1)];
        if !step && a.1 < cap && b.1 > cap {
            let crossing = [
                x(a.0) + (x(b.0) - x(a.0)) * (cap - a.1) / (b.1 - a.1),
                y(cap),
            ];
            curve = curve.segment(start, crossing, 2.5, LineCap::Round, signal);
            start = crossing;
        }
        curve = curve.segment(
            start,
            [x(b.0), y(b.1)],
            2.5,
            LineCap::Round,
            if !step && b.1 > cap {
                p.danger()
            } else {
                signal
            },
        );
    }
    chart
        .child(
            rune::canvas(curve.view_box(312., 120.))
                .a11y_hidden()
                .absolute(0., 0.)
                .size(312., 120.)
                .inert(),
        )
        .child(
            el().absolute(x(seq) - 4.5, y(metric(m)) - 4.5)
                .size(9., 9.)
                .radius(p.round(5.))
                .fill(p.spec.bg_panel)
                .border(2.5, p.text())
                .inert(),
        )
}
fn allocation(p: Paint, m: &Model) -> (El, El) {
    let mut track = row()
        .key("capacity")
        .role("group")
        .label("VRAM allocation")
        .w_full()
        .h(10.)
        .gap(1.)
        .clip_rounded(p.round(3.));
    let mut legend = col().gap(5.).w_full();
    let data = ink::ramp(p);
    let total = m.memory.iter().sum::<u64>();
    let available = m.cfg.capacity() * 1_000_000_000;
    let segment = |i: usize, label: &str, n: u64, color: rune::Color| {
        if n == 0 {
            return None;
        }
        let share = n as f64 / total.max(available) as f64;
        let info = format!("{label}: {} ({:.1}%)", bytes(n), share * 100.);
        Some(
            el().key(format!("segment-{i}"))
                .role("img")
                .label(info.clone())
                .help(info)
                .w(0.)
                .grow(share as f32 * 5.)
                .h_full()
                .fill(color)
                .border(0.5, p.text().alpha(0.28)),
        )
    };
    for (i, label) in ["Weights", "Gradients", "AdamW", "Activations"]
        .into_iter()
        .enumerate()
    {
        track = track.children(segment(i, label, m.memory[i], data[i]));
        legend = legend.child(
            row()
                .w_full()
                .gap(8.)
                .center_y()
                .child(
                    el().size(9., 9.)
                        .fill(data[i])
                        .border(0.5, p.text().alpha(0.5)),
                )
                .child(pair(p, label, bytes(m.memory[i])).grow(1.).w(0.)),
        );
    }
    track = track.children(segment(
        4,
        "Free",
        available.saturating_sub(total),
        p.text().alpha(0.08),
    ));
    (track, legend)
}
pub fn rail(s: &Loom, p: Paint, m: &Model) -> El {
    let i = s.selected;
    let n = m.nodes[i];
    let capacity = m.cfg.capacity();
    let total = m.gb();
    let (track, legend) = allocation(p, m);
    let muted = ink::quiet(p, p.spec.bg_panel);
    let links = row()
        .w_full()
        .center_y()
        .child(
            action(
                "upstream",
                if i > 0 { m.nodes[i - 1].title } else { "Input" },
            )
            .disabled(i == 0)
            .build(p),
        )
        .child(space())
        .child(text("→").font(p.meta()).color(p.text()))
        .child(space())
        .child(
            action(
                "downstream",
                if i < N - 1 {
                    m.nodes[i + 1].title
                } else {
                    "Output"
                },
            )
            .disabled(i == N - 1)
            .build(p),
        );
    col()
        .key("inspector")
        .w(352.)
        .h_full()
        .fill(p.spec.bg_panel)
        .border_sides([0., 0., 0., 1.], p.spec.border)
        .px(20.)
        .py(12.)
        .gap(4.)
        .child(
            row()
                .w_full()
                .center_y()
                .child(p.section_label(&format!("Operator  {:02} / 09", i + 1)))
                .child(space())
                .child(ink::marker(p, m, i, 1.))
                .child(el().w(6.))
                .child(
                    text(if m.cfg.bypass[i] {
                        "Bypassed"
                    } else if m.severe(i) {
                        "HBM bottleneck"
                    } else if n.hbm() {
                        "HBM-bound"
                    } else {
                        "Compute-bound"
                    })
                    .font(p.meta())
                    .color(p.text()),
                ),
        )
        .child(if p.theme == DirectionTheme::GameBoyDmg {
            text(n.title).font(p.headline()).color(p.text()).h(30.)
        } else {
            text(n.title).font(p.title()).color(p.text())
        })
        .child(pair(p, "Training FLOPs", flops(n.flops)))
        .child(if i == 8 {
            pair(p, "Parameters updated", params(m.updated_params()))
        } else {
            pair(p, "Parameters", params(n.params))
        })
        .child(pair(p, "Weights", bytes(n.weights)))
        .child(pair(p, "Saved activations", bytes(n.active)))
        .child(pair(
            p,
            "Intensity / ridge",
            format!("{:.1} / {:.1} F/B", n.intensity, n.ridge),
        ))
        .child(links)
        .child(
            row()
                .gap(10.)
                .child(
                    toggle(p, "remat", "Checkpoint", n.ckpt)
                        .disabled(i == 8 || m.cfg.bypass[i])
                        .build(p)
                        .checked(n.ckpt),
                )
                .child(
                    toggle(p, "fuse", "Fuse", m.cfg.fuse[i])
                        .disabled(m.cfg.bypass[i])
                        .build(p)
                        .checked(m.cfg.fuse[i]),
                )
                .children(matches!(i, 1 | 6).then(|| {
                    toggle(p, "bypass", "Bypass", m.cfg.bypass[i])
                        .build(p)
                        .checked(m.cfg.bypass[i])
                })),
        )
        .child(space())
        .child(
            el().key("node-rule")
                .w_full()
                .h(1.)
                .fill(p.spec.border_strong),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .child(p.section_label("Pipeline · one block"))
                .child(space())
                .child(
                    action("device", if m.cfg.h200 { "H200" } else { "H100" })
                        .icon(&icons::CHEVRON_UP_DOWN)
                        .build(p),
                ),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text(format!("{total:.2} / {capacity} GB"))
                        .font(p.headline())
                        .color(p.text()),
                )
                .child(space())
                .child(
                    text(if total > capacity as f64 {
                        "OOM"
                    } else {
                        "Allocated"
                    })
                    .font(p.meta())
                    .color(if total > capacity as f64 {
                        p.danger()
                    } else {
                        muted
                    }),
                ),
        )
        .child(track)
        .child(legend)
        .child(p.divider())
        .child(pair(p, "Step time", format!("{:.2} ms", m.ms)))
        .child(pair(p, "Model FLOP utilization", format!("{:.2}%", m.mfu)))
        .child(space())
        .child(
            Segmented::new(
                "scale-unit",
                &["VRAM · GB", "Step · ms"],
                Some(usize::from(s.step_chart)),
            )
            .label("Scaling vs context")
            .compact(true)
            .width(Some(312.))
            .on_pick(|s: &mut Loom, i, _| s.step_chart = i == 1)
            .build(p),
        )
        .child(scaling(p, m, s.step_chart))
}
fn memory(m: &Model, p: Paint) -> El {
    let mut order = std::array::from_fn::<_, N, _>(|i| i);
    let weight = |i: usize| m.nodes[i].weights + m.nodes[i].active;
    order.sort_by_key(|&i| std::cmp::Reverse(weight(i)));
    let peak = weight(order[0]).max(1) as f32;
    let muted = ink::quiet(p, p.spec.bg_panel);
    let value = |v| if v == 0 { "—".into() } else { bytes(v) };
    let line = |values: [String; 4], header: bool, amount: f32| {
        let mut r = row().w_full().center_y().h(25.);
        for (i, t) in values.into_iter().enumerate() {
            let numeric = matches!(i, 1 | 2);
            let cell = row().w([176., 105., 105., 190.][i]);
            let cell = if numeric { cell.justify_end() } else { cell };
            let c = if header || t == "—" || i == 3 {
                muted
            } else {
                p.text()
            };
            r = r.child(
                cell.child(
                    text(t)
                        .font(if header {
                            p.meta()
                        } else {
                            p.tabular(p.row_title())
                        })
                        .color(c)
                        .nowrap(),
                ),
            );
            if i == 2 {
                r = r.child(el().w(32.));
            }
        }
        if header {
            r = r.child(text("Footprint").font(p.meta()).color(muted));
        } else {
            r = r.child(
                el().size(76., 5.)
                    .fill(p.text().alpha(0.10))
                    .child(el().size(76. * amount, 5.).fill(ink::ramp(p)[0])),
            );
        }
        r
    };
    // QuickLook treats automatic height as full-window media. Account for
    // operator rows, header, three summary rows, both rules and the gaps.
    let mut table = col()
        .size(684., (N + 4) as f32 * 25. + (N + 5) as f32 * 6. + 3.)
        .gap(6.)
        .child(line(
            ["Operator", "Weights", "Saved", "Fusion candidate"].map(String::from),
            true,
            0.,
        ))
        .child(p.divider());
    for i in order {
        let n = m.nodes[i];
        let candidate = if m.cfg.bypass[i] {
            "Bypassed"
        } else if i == 3 && m.cfg.flash {
            "Fused (FlashAttn)"
        } else if m.cfg.fuse[i] {
            "Fused"
        } else {
            [
                "Gather + scale",
                "Cast + reduce",
                "Packed QKV",
                "Softmax + value",
                "Bias + residual",
                "Add + normalize",
                "Gate + multiply",
                "Logits + CE",
                "Multi-tensor update",
            ][i]
        };
        table = table.child(line(
            [
                n.title.into(),
                value(n.weights),
                value(n.active),
                candidate.into(),
            ],
            false,
            weight(i) as f32 / peak,
        ));
    }
    table
        .child(
            el().key("total-rule")
                .w_full()
                .h(2.)
                .fill(p.spec.border_strong),
        )
        .child(
            row()
                .w_full()
                .h(25.)
                .center_y()
                .child(text("Subtotal").font(p.row_title()).color(p.text()))
                .child(space())
                .child(
                    text(format!(
                        "{} weights + {} saved activations",
                        bytes(m.memory[0]),
                        bytes(m.memory[3])
                    ))
                    .font(p.meta())
                    .color(muted),
                )
                .child(space())
                .child(
                    text(bytes(m.memory[0] + m.memory[3]))
                        .font(p.tabular(p.row_title()))
                        .color(p.text()),
                ),
        )
        .child(
            pair(
                p,
                "Gradients + optimizer state",
                bytes(m.memory[1] + m.memory[2]),
            )
            .h(25.),
        )
        .child(
            row()
                .w_full()
                .h(25.)
                .center_y()
                .child(text("Total allocated").font(p.title()).color(p.text()))
                .child(space())
                .child(
                    text(format!("{:.2} / {} GB", m.gb(), m.cfg.capacity()))
                        .font(p.tabular(p.title()))
                        .color(p.text()),
                ),
        )
}
pub fn overlays(s: &Loom, p: Paint, m: &Model, layers: &mut Vec<El>) {
    match s.sheet {
        Sheet::Memory => {
            QuickLook::new("memory", memory(m, p), "Memory profile", |s: &mut Loom| {
                s.sheet = Sheet::None
            })
            .meta(format!(
                "{} · {}",
                bytes(m.memory.iter().sum()),
                DTYPES[m.cfg.dtype]
            ))
            .focus_return(IDS[s.selected])
            .mount(p, layers)
        }
        Sheet::Reset => {
            let mut hold = HoldButton::new("confirm", "Hold to reset", s.hold, |s: &mut Loom| {
                &mut s.hold
            })
            .hold_duration(0.55)
            .on_confirm(|s, tx| {
                if s.sheet == Sheet::Reset {
                    let old = s.snapshot();
                    s.preset(s.cfg.preset);
                    s.record(old, "Reset graph", tx);
                    s.dismiss(tx)
                }
            })
            .build(p)
            .min_w(136.)
            .on_escape(Loom::dismiss);
            if hold.vis.fill.a < 1. {
                let (ink, face) = guard_colors(p);
                hold = hold.fill(face).border(1.5, p.danger());
                for child in &mut hold.children {
                    if child.text.is_some() {
                        *child = std::mem::replace(child, el()).color(ink)
                    }
                }
            }
            let card = ModalPanel::alert("guard", "Reset graph?", ModalWidth::Medium)
                .description(format!(
                    "Restore {} settings and node layout. You can undo this.",
                    PRESETS[m.cfg.preset].1
                ))
                .button(
                    Button::new("Cancel")
                        .key("cancel")
                        .on_press_tx(Loom::dismiss)
                        .build(p),
                )
                .button(hold)
                .build(p)
                .on_key_preview(|s: &mut Loom, e, tx| {
                    if e.key == Key::Escape {
                        s.dismiss(tx);
                        true
                    } else {
                        false
                    }
                });
            if !p.dark() {
                layers.push(
                    el().absolute(0., 0.)
                        .w_full()
                        .h_full()
                        .fill(rune::Color::BLACK.alpha(0.16))
                        .inert(),
                );
            }
            ModalSheet::new("modal", card)
                .bounds(ScrimBounds::Window)
                .on_close_tx(Loom::dismiss)
                .mount(p, layers)
        }
        Sheet::None if s.menu.is_open() => {
            let entries = MENU
                .into_iter()
                .filter(|(id, _)| match *id {
                    "remat" => s.selected != 8 && !m.cfg.bypass[s.selected],
                    "upstream" => s.selected != 0,
                    "fuse" => !m.cfg.bypass[s.selected],
                    _ => true,
                })
                .map(|(id, label)| {
                    ContextEntry::item(
                        ContextItem::new(label)
                            .key(id)
                            .on_select_tx(move |s: &mut Loom, tx| s.run(id, tx)),
                    )
                });
            s.menu.mount(
                p,
                "actions",
                entries.collect(),
                |s: &mut Loom| &mut s.menu,
                layers,
            )
        }
        _ => {}
    }
}

fn guard_colors(p: Paint) -> (rune::Color, rune::Color) {
    let face = color::mix_srgb(p.spec.bg_panel, p.spec.status.danger.signal, 0.14);
    let ink = [
        p.danger(),
        color::mix_srgb(p.danger(), p.text(), 0.4),
        p.text(),
    ]
    .into_iter()
    .find(|&c| color::wcag(c, face) >= 5.)
    .unwrap_or(p.text());
    if color::wcag(ink, face) >= 5. {
        (ink, face)
    } else if p.dark() {
        (rune::Color::WHITE, rune::Color::BLACK)
    } else {
        (rune::Color::BLACK, rune::Color::WHITE)
    }
}
#[test]
fn guard_contrast() {
    for &theme in DirectionTheme::VANGUARD {
        for dark in [false, true] {
            let (ink, face) = guard_colors(Paint::themed(theme, dark, Density::Standard, 2.));
            assert!(color::wcag(ink, face) >= 5.);
        }
    }
}
