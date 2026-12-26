use super::*;
use model::MONTHS;

fn mix_colors(p: Paint) -> [rune::Color; 2] {
    let [primary, muted] = [p.accent(), p.muted()];
    if rune_ui::color::wcag(primary, muted) >= 2.5 {
        return [primary, muted];
    }
    let ramp = p.data_ramp();
    let secondary = ramp
        .into_iter()
        .max_by(|&a, &b| {
            rune_ui::color::wcag(p.accent_fill(), a)
                .total_cmp(&rune_ui::color::wcag(p.accent_fill(), b))
        })
        .unwrap_or(ramp[2]);
    if rune_ui::color::wcag(p.accent_fill(), secondary) >= 2.5 {
        [p.accent_fill(), secondary]
    } else {
        [ramp[2], ramp[3]]
    }
}

#[test]
fn period_mix_has_distinct_lcd_and_claret_segments() {
    for (theme, dark) in [
        (DirectionTheme::GameBoyDmg, false),
        (DirectionTheme::GameBoyDmg, true),
        (DirectionTheme::EditorialGrandeur, true),
    ] {
        let [compute, network] =
            mix_colors(Paint::themed(theme, dark, rune_ui::Density::Standard, 2.));
        assert!(rune_ui::color::wcag(compute, network) >= 2.5);
    }
}

// QuickLook requires fixed-size media and supplies its own ghost close button.
// Use the same modal host with an intrinsic-height document and a workbook footer.
pub fn mount(s: &Ledger, p: Paint, layers: &mut Vec<El>) {
    let close = |s: &mut Ledger, tx: &mut Tx| {
        s.overlay = Overlay::None;
        tx.focus_when_shown(address(s.active), true);
    };
    let footer = row()
        .w_full()
        .center_y()
        .px(24.)
        .py(14.)
        .gap(16.)
        .child(text(TABS[s.tab].1).font(p.strong()).color(p.text()))
        .child(
            text("January – August   /   USD")
                .font(p.meta())
                .color(p.muted()),
        )
        .child(space())
        .child(
            Button::new("Close")
                .key("summary-close")
                .shortcut_caps(&["Esc"])
                .on_press_tx(close)
                .build(p),
        );
    let card = col()
        .key("summary-panel")
        .role("dialog")
        .label(TABS[s.tab].1)
        .w(640.)
        .child(panel(s, p, 640., true, 0.))
        .child(p.divider())
        .child(footer)
        .on_key_preview(move |s: &mut Ledger, e, tx| {
            if matches!(&e.key,Key::Text(t) if t==" ") {
                close(s, tx);
                true
            } else {
                false
            }
        });
    ModalSheet::new("summary", card)
        .bounds(ScrimBounds::Window)
        .focus_return(address(s.active))
        .on_close_tx(close)
        .mount(p, layers);
}
pub fn panel(s: &Ledger, p: Paint, width: f32, report: bool, height: f32) -> El {
    let sheet = s.sheet();
    let money = |v| Format::Currency.show(v);
    let v = |i: usize| sheet.values[i].number().filter(|x| x.abs() < 1e30);
    let series = (1..=8).map(|r| v(r * 6 + 5)).collect::<Option<Vec<_>>>();
    let mut panel = col()
        .fill(p.spec.bg_panel)
        .w(width)
        .px(24.)
        .py(22.)
        .gap(12.);
    if report {
        let radius = p.round(modal::MODAL_RADIUS);
        panel = panel.corners([radius, radius, 0., 0.]);
    } else {
        panel = panel.h_full();
    }
    let revenue = s.tab == 2;
    let title = if revenue {
        "Monthly revenue"
    } else {
        "Monthly spend"
    };
    let guide = if revenue { "Target" } else { "Budget" };
    panel = panel
        .child(p.section_label(if report {
            "Executive summary"
        } else {
            "Live model"
        }))
        .child(
            row()
                .w_full()
                .center_y()
                .child(text(title).font(p.title()).color(p.text()))
                .child(space())
                .child(text("USD × 1,000").font(p.meta()).color(p.muted())),
        );
    let (Some(series), Some(budget)) = (series, v(71)) else {
        return panel.child(
            text("Check F2:F9 and F12 for missing values or formula errors.")
                .font(p.row_title())
                .color(p.text())
                .wrap(),
        );
    };
    let total = series.iter().sum::<f64>();
    let peak = series.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let low = series.iter().copied().fold(budget, f64::min).min(0.);
    let top = peak.max(budget).max(1.);
    let step = 10f64.powf((top - low).log10().floor());
    let hi = (top / step).ceil() * step / 1000.;
    let lo = (low / step).floor() * step / 1000.;
    let ticks = (0..=4)
        .map(|i| (lo + (hi - lo) * i as f64 / 4.) as f32)
        .collect::<Vec<_>>();
    let sample = s.sample.unwrap_or_else(|| match s.active / COLS {
        r @ 1..=8 => r - 1,
        _ => 7,
    });
    // LineChart places step boundaries halfway between adjacent samples.
    let values = series.iter().map(|v| (v / 1000.) as f32).collect();
    let mut chart = LineChart::new(
        if report { "report-plot" } else { "plot-months" },
        width - 48.,
        if report {
            156.
        } else {
            (height - 602.).clamp(96., 240.)
        },
    )
    .series(Series::new(
        guide,
        vec![(budget / 1000.) as f32; series.len()],
        p.muted(),
    ))
    .series(Series::new(if revenue { "Sales" } else { "Spend" }, values, p.accent()).lead())
    .range(lo as f32, hi as f32)
    .y_ticks(&ticks)
    .x_labels(if width >= 390. {
        &MONTHS
    } else {
        &["J", "F", "M", "A", "M", "J", "J", "A"]
    })
    .description(format!("{title}, peak {}", money(peak)))
    .inspect(Some(sample), |s: &mut Ledger, i| s.sample = i)
    .build(p);

    // Inspection normally replaces both end labels with the sampled values.
    // The readout below already shows those. Keep the labels at August truthful.
    for label in chart
        .children
        .iter_mut()
        .flat_map(|el| &mut el.children)
        .filter(|el| el.key.as_deref() == Some("plot"))
        .flat_map(|plot| &mut plot.children)
        .filter(|el| matches!(el.key.as_deref(), Some("name-0" | "name-1")))
    {
        if let Some(spec) = &label.text {
            let value = if spec.color == p.text() {
                series[7]
            } else {
                budget
            };
            label.text = text(format!("{:.1}", value / 1000.))
                .font(p.tabular(p.meta()))
                .color(spec.color)
                .nowrap()
                .text
                .take();
        }
    }
    panel = panel
        .child(chart)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text(format!("{}   {}", MONTHS[sample], money(series[sample])))
                        .font(p.strong())
                        .color(p.text()),
                )
                .child(space())
                .child(
                    text(format!("{guide}   {}", money(budget)))
                        .font(p.meta())
                        .color(p.muted()),
                ),
        )
        .child(p.divider())
        .child(p.section_label("Period mix").key("mix-title"));
    let mut track = SegmentedTrack::new("mix").height(8.).label("Period mix");
    let mut legend = col().gap(8.).w_full();
    for (c, color) in [3, 4].into_iter().zip(mix_colors(p)) {
        let label = sheet.display(c);
        let Some(amount) = v(54 + c) else {
            return panel.child(
                text("Check the category totals in D10 and E10.")
                    .font(p.row_title())
                    .color(p.text())
                    .wrap(),
            );
        };
        // SegmentedTrack exposes its weights in hover text. Match the whole-dollar legend.
        track = track.segment(&label, amount.round() as f32, color);
        legend = legend.child(
            row()
                .w_full()
                .center_y()
                .gap(8.)
                .child(el().size(8., 8.).radius(4.).fill(color))
                .child(text(label).font(p.row_title()).color(p.text()).truncate())
                .child(space())
                .child(
                    text(money(amount))
                        .font(p.tabular(p.row_title()))
                        .color(p.text()),
                ),
        )
    }
    panel = panel
        .child(track.build(p))
        .child(legend)
        .child(p.divider().key("fact-divider"));
    let delta = total - budget * 8.;
    let variance = if delta.abs() < 0.005 {
        p.text()
    } else if (delta > 0.) == revenue {
        p.success()
    } else {
        p.danger()
    };
    let mut signed = money(delta);
    if delta >= 0.005 {
        signed.insert(0, '+');
    }
    if budget != 0. {
        signed.push_str(&format!("  ({:+.1}%)", delta / (budget.abs() * 8.) * 100.));
    }
    let mut facts = if report { row() } else { col() }.w_full().gap(10.);
    for (k, value, ink) in [
        ("Total", money(total), p.text()),
        ("Peak", money(peak), p.text()),
        ("Variance", signed, variance),
    ] {
        let mut fact = if report {
            col().w(0.).grow(1.).gap(4.)
        } else {
            row().w_full().center_y()
        };
        fact = fact.key(k).child(text(k).font(p.meta()).color(p.muted()));
        if !report {
            fact = fact.child(space());
        }
        facts = facts.child(
            fact.child(
                text(value)
                    .font(p.tabular(p.strong()))
                    .color(ink)
                    .truncate(),
            ),
        );
    }
    let over = series.iter().filter(|&&n| n > budget).count();
    panel.child(facts).child(
        text(format!("{over} of 8 months above {}", guide.to_lowercase()))
            .font(p.meta())
            .color(p.muted()),
    )
}
