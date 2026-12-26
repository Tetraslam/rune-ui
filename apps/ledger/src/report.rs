use super::*;
use model::MONTHS;
pub fn panel(s: &Ledger, p: Paint, width: f32, report: bool, height: f32) -> El {
    let sheet = s.sheet();
    let money = |v| Format::Currency.show(v);
    let v = |i: usize| sheet.values[i].number().filter(|x| x.abs() < 1e30);
    let series = (1..=8).map(|r| v(r * 6 + 5)).collect::<Option<Vec<_>>>();
    let mut panel = col()
        .w(width)
        .px(24.)
        .py(22.)
        .gap(12.)
        .fill(p.spec.bg_panel);
    panel = if report {
        panel.h(580.)
    } else {
        panel.h_full()
    };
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
    let chart = LineChart::new(
        if report { "report-plot" } else { "plot-months" },
        width - 48.,
        if report {
            156.
        } else {
            (height - 644.).clamp(96., 240.)
        },
    )
    .series(Series::new(
        guide,
        vec![(budget / 1000.) as f32; 8],
        p.muted(),
    ))
    .series(
        Series::new(
            if revenue { "Sales" } else { "Spend" },
            series.iter().map(|n| (n / 1000.) as f32).collect(),
            p.accent(),
        )
        .lead(),
    )
    .range(lo as f32, hi as f32)
    .y_ticks(&ticks)
    .x_labels(if width >= 390. {
        &MONTHS
    } else {
        &["Jan", "", "Mar", "", "May", "", "", "Aug"]
    })
    .description(format!("{title}, peak {}", money(peak)))
    .inspect(s.sample, |s: &mut Ledger, i| s.sample = i)
    .build(p);
    let sample = s.sample.unwrap_or(7).min(7);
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
    for (c, color) in [(3, p.accent()), (4, p.muted())] {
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
    let mut facts = if report { row() } else { col() }.w_full().gap(12.);
    for (k, n) in [
        ("Total", total),
        ("Peak", peak),
        ("Variance", total - budget * 8.),
    ] {
        let fact = FactRow::new(k, k, money(n))
            .tabular(true)
            .build(p)
            .px(0.)
            .py(0.)
            .min_h(40.);
        facts = facts.child(if report { fact.w(0.).grow(1.) } else { fact });
    }
    panel = panel.child(facts);
    if report {
        let delta = total - budget * 8.;
        let relation = if delta.abs() < 0.005 {
            "on plan".to_owned()
        } else {
            format!(
                "{} {} plan",
                money(delta.abs()),
                if delta < 0. { "below" } else { "above" }
            )
        };
        let over = series.iter().filter(|&&n| n > budget).count();
        let message = format!(
            "{} of 8 months exceeded the monthly {}. The period closed {relation}.",
            over,
            guide.to_lowercase(),
        );
        panel = panel.child(text(message).font(p.row_title()).color(p.text()).wrap());
    }
    panel
}
