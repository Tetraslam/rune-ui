use super::*;
fn pair(p: Paint, name: &str, v: String) -> El {
    row()
        .w_full()
        .center_y()
        .child(text(name).font(p.meta()).color(p.text()))
        .child(space())
        .child(
            text(v)
                .font(p.tabular(p.row_title()))
                .color(p.text())
                .nowrap(),
        )
}
fn gb(v: u64) -> String {
    if (1..100_000).contains(&v) {
        format!("{v} B")
    } else {
        format!("{:.4} GB", v as f64 / 1e9)
    }
}
pub fn rail(s: &Loom, p: Paint, m: &Model) -> El {
    let i = s.selected;
    let n = m.nodes[i];
    let capacity = m.cfg.capacity();
    let total = m.gb();
    let mut track = SegmentedTrack::new("capacity")
        .height(9.)
        .label("VRAM allocation in GB");
    let mut legend = col().gap(5.).w_full();
    for (j, (label, color)) in [
        ("Weights", p.accent()),
        ("Gradients", p.spec.status.info.signal),
        ("AdamW", p.text()),
        ("Activations", p.spec.status.success.signal),
    ]
    .into_iter()
    .enumerate()
    {
        let v = m.memory[j] as f64 / 1e9;
        track = track.segment(label, v as f32, color);
        legend = legend.child(
            row()
                .w_full()
                .gap(8.)
                .center_y()
                .child(el().size(8., 8.).fill(color))
                .child(pair(p, label, format!("{v:.3} GB")).grow(1.).w(0.)),
        );
    }
    if total < capacity as f64 {
        track = track.segment(
            "Free",
            (capacity as f64 - total) as f32,
            p.text().alpha(0.12),
        )
    }
    let mut vram = vec![];
    let mut step = vec![];
    for k in 0..7 {
        let mut cfg = m.cfg;
        cfg.dims[1] = 512 << k;
        let r = cfg.estimate();
        vram.push(r.gb() as f32);
        step.push(r.ms as f32)
    }
    let hi = vram[6].max(step[6]).ceil();
    let chart = LineChart::new("context", 312., 102.)
        .range(0., hi)
        .y_ticks(&[0., hi])
        .series(Series::new("GB", vram, p.accent()).lead())
        .series(Series::new("ms", step, p.text()))
        .x_labels(&["512", "1K", "2K", "4K", "8K", "16K", "32K"])
        .description("VRAM in GB and step time in ms vs context length")
        .build(p);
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
                .child(
                    text(if m.cfg.bypass[i] {
                        "Bypassed"
                    } else if n.hbm() {
                        "HBM-bound"
                    } else {
                        "Compute-bound"
                    })
                    .font(p.meta())
                    .color(p.text()),
                ),
        )
        .child(text(n.title).font(p.title()).color(p.text()))
        .child(pair(
            p,
            "Training FLOPs",
            format!("{:.5} TF", n.flops as f64 / 1e12),
        ))
        .child(pair(p, "Parameters", n.params.to_string()))
        .child(pair(p, "Weights", gb(n.weights)))
        .child(pair(p, "Saved activations", gb(n.active)))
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
                    action("remat", "Checkpoint")
                        .active(n.ckpt)
                        .disabled(i == 8 || m.cfg.bypass[i])
                        .build(p),
                )
                .child(
                    action("fuse", "Fuse")
                        .active(m.cfg.fuse[i])
                        .disabled(m.cfg.bypass[i])
                        .build(p),
                )
                .children(
                    matches!(i, 1 | 6)
                        .then(|| action("bypass", "Bypass").active(m.cfg.bypass[i]).build(p)),
                ),
        )
        .child(p.divider().key("node-rule"))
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
                        "Over capacity"
                    } else {
                        "Allocated"
                    })
                    .font(p.meta())
                    .color(p.text()),
                ),
        )
        .child(track.build(p))
        .child(legend)
        .child(p.divider())
        .child(pair(p, "Step time", format!("{:.3} ms", m.ms)))
        .child(pair(p, "Model FLOP utilization", format!("{:.2}%", m.mfu)))
        .child(space())
        .child(
            row()
                .gap(7.)
                .center_y()
                .child(el().size(14., 3.).fill(p.accent()))
                .child(text("VRAM · GB").font(p.meta()).color(p.text()))
                .child(el().w(12.))
                .child(el().size(14., 3.).fill(p.text()))
                .child(text("Step · ms").font(p.meta()).color(p.text())),
        )
        .child(chart)
}
fn memory(m: &Model, p: Paint) -> El {
    let mut order = std::array::from_fn::<_, N, _>(|i| i);
    order.sort_by_key(|&i| std::cmp::Reverse(m.nodes[i].weights + m.nodes[i].active));
    let mut table = col().size(684., 388.).gap(8.);
    let line = |values: [String; 4]| {
        row()
            .w_full()
            .center_y()
            .h(26.)
            .children(values.into_iter().enumerate().map(|(i, t)| {
                text(t)
                    .w([190., 136., 146., 210.][i])
                    .font(p.tabular(p.row_title()))
                    .color(p.text())
                    .nowrap()
            }))
    };
    table = table
        .child(line(
            ["Operator", "Weights", "Saved", "Fusion candidate"].map(String::from),
        ))
        .child(p.divider());
    for i in order {
        let n = m.nodes[i];
        table = table.child(line([
            n.title.into(),
            gb(n.weights),
            gb(n.active),
            if m.cfg.bypass[i] {
                "Bypassed"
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
            }
            .into(),
        ]));
    }
    table.child(p.divider().key("total-rule")).child(pair(
        p,
        "Gradients + optimizer state",
        gb(m.memory[1] + m.memory[2]),
    ))
}
pub fn overlays(s: &Loom, p: Paint, m: &Model, layers: &mut Vec<El>) {
    match s.sheet {
        Sheet::Memory => {
            QuickLook::new("memory", memory(m, p), "Memory profile", |s: &mut Loom| {
                s.sheet = Sheet::None
            })
            .meta(format!("{:.3} GB · {}", m.gb(), DTYPES[m.cfg.dtype]))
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
                    s.preset(0);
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
                .description(
                    "Restore the LLaMA block, parameters and node layout. You can undo this.",
                )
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
    let ink = p.text();
    let face = p.spec.bg_panel;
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
