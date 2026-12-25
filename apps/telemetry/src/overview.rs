use super::*;
use rune_ui::{
    ActionBand, DataTable, LineChart, Series, SevenSeg, SharedEdgeStrip, VoteCells,
    data_table::{self, Cell, SortDir, TableState},
    nerv_instruments::Vote,
};

// Service, owner, replicas, p99 ms, requests per second, retries per million.
const SERVICES: [(&str, &str, u32, u32, u32, u32); 8] = [
    ("edge-gateway", "network", 12, 84, 18420, 14),
    ("ingest", "pipeline", 24, 68, 16380, 8),
    ("journal", "storage", 9, 42, 8190, 22),
    ("indexer", "search", 6, 31, 4176, 4),
    ("shard-router", "storage", 12, 17, 29732, 12),
    ("auth-proxy", "identity", 6, 9, 2304, 1),
    ("compactor", "storage", 3, 152, 96, 0),
    ("replicator", "pipeline", 9, 57, 7240, 7),
];
pub(super) struct Fleet {
    table: TableState,
    order: Vec<usize>,
    range: usize,
    sample: Option<usize>,
}
impl Default for Fleet {
    fn default() -> Self {
        Self {
            table: TableState::new().key("services"),
            order: (0..SERVICES.len()).collect(),
            range: 0,
            sample: None,
        }
    }
}
fn table(s: &App, p: Paint, w: f32) -> El {
    let unit = (w - 40.) / 100.;
    let mut table = DataTable::new(
        |s: &App| &s.fleet.table,
        |s| &mut s.fleet.table,
        |s| s.fleet.order.len(),
        |s, i| SERVICES[s.fleet.order[i]].0.into(),
    );
    for (k, t, n, right) in [
        ("service", "Service", 19., false),
        ("team", "Owner", 14., false),
        ("pods", "Replicas", 11., true),
        ("rate", "Req / s", 12., true),
        ("tail", "P99 ms", 12., true),
        ("retry", "Retry ppm", 13., true),
        ("trend", "Latency", 18., false),
    ] {
        table = table.column(p, k, t, n * unit, right);
    }
    let alarm = s.incident == Incident::Alarm;
    table.build(
        p,
        s,
        move |s, i, col| {
            let ix = s.fleet.order[i];
            let (name, owner, pods, ms, rps, retries) = SERVICES[ix];
            match col {
                "service" => Cell::text(name),
                "team" => Cell::text(owner),
                "pods" => data_table::number(format!("{pods} / {pods}")),
                "rate" => data_table::number(rps),
                "tail" => data_table::number(ms),
                "retry" => data_table::number(retries),
                _ => {
                    let values = history(40, ix * 17, alarm && ix == 2, false, 1.);
                    data_table::trend(
                        p,
                        name,
                        &values,
                        (26., 126.),
                        (unit * 18. - 22.).clamp(60., 260.),
                    )
                }
            }
        },
        |s, col, dir, _| {
            s.fleet.order.sort_by(|a, b| {
                let (x, y) = (SERVICES[*a], SERVICES[*b]);
                let ord = match col {
                    "service" => x.0.cmp(y.0),
                    "team" => x.1.cmp(y.1),
                    "pods" => x.2.cmp(&y.2),
                    "rate" => x.4.cmp(&y.4),
                    "retry" => x.5.cmp(&y.5),
                    _ => x.3.cmp(&y.3),
                };
                if dir == SortDir::Descending {
                    ord.reverse()
                } else {
                    ord
                }
            })
        },
    )
}
fn history(n: usize, seed: usize, alarm: bool, rate: bool, step: f32) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let t = 240. + seed as f32 - (n - 1 - i) as f32 * step;
            let noise = (t * 19.37).sin() * (t * 2.51).cos() * 13.;
            let plateau = (t / 13.).sin() * 12. + (t / 5.).cos() * 6. + (t / 3.).sin() * 4.;
            let burst = (t / 8.).cos().max(0.).powi(16) * 40.;
            let lag = if alarm {
                (1. - (n - i - 1) as f32 / 18.).max(0.)
            } else {
                0.
            };
            if rate {
                18. + plateau / 5. + noise / 8. - lag * 12.
            } else {
                61. + noise + plateau + burst + lag * 74.
            }
        })
        .collect()
}
fn chart(s: &App, p: Paint, w: f32, h: f32, rate: bool) -> El {
    let f = &s.fleet;
    let n = [241, 145, 61][f.range];
    let mut values = history(
        n,
        s.second / 5,
        s.incident == Incident::Alarm,
        rate,
        [1., 60. / 144., 10. / 60.][f.range],
    );
    if s.incident == Incident::Halted {
        values[n - 1] = if rate { 0. } else { f32::NAN };
    }
    if f.range == 0 {
        values[129..139].fill(f32::NAN);
    }
    let index = f.sample.unwrap_or(n - 1).min(n - 1);
    let ink = if rate { p.success() } else { p.accent() };
    let (key, title, unit, ticks) = if rate {
        ("rate", "Throughput", "k req/s", [0., 6., 12., 18., 24.])
    } else {
        ("delay", "Write latency", "ms", [0., 40., 80., 120., 160.])
    };
    let readout = if values[index].is_finite() {
        format!("{:.1} {unit}", values[index])
    } else {
        "No sample".to_owned()
    };
    let labels = [
        ["−24h", "−18h", "−12h", "−6h", "Now"],
        ["−6h", "−4h30", "−3h", "−90m", "Now"],
        ["−60m", "−45m", "−30m", "−15m", "Now"],
    ];
    let graph = LineChart::new(key, w - 40., h)
        .series(Series::new(if rate { "IN" } else { "P99" }, values, ink).lead())
        .range(0., ticks[4])
        .y_ticks(&ticks)
        .x_labels(&labels[f.range])
        .description(format!("{title}: {readout}"))
        .inspect(f.sample, |s: &mut App, i| s.fleet.sample = i)
        .build(p);
    col()
        .w(w)
        .px(20.)
        .gap(10.)
        .py(12.)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text(p.format_title(title)).font(p.title()).color(p.text()))
                .child(space())
                .child(text(readout).font(p.tabular(p.title())).color(ink)),
        )
        .child(graph)
}
pub(super) fn body(s: &App, p: Paint, w: f32, h: f32, alert_h: f32) -> El {
    let alarm = s.incident == Incident::Alarm;
    let halted = s.incident == Incident::Halted;
    let status = match s.incident {
        Incident::Clear => "Nominal",
        Incident::Alarm => "Degraded",
        Incident::Halted => "Halted",
    };
    let uptime = 7 * 3600 + 24 * 60 + 36 + s.second;
    let clock = format!(
        "{:02}:{:02}:{:02}",
        uptime / 3600,
        uptime / 60 % 60,
        uptime % 60
    );
    let cadence = SharedEdgeStrip {
        key: "cadence",
        labels: &["FAST", "NORMAL", "SLOW", "STOP"],
        active: Some(if halted {
            3
        } else if alarm {
            2
        } else {
            1
        }),
    }
    .readout(p);
    let votes = VoteCells([
        ("INGEST", if halted { Vote::Unknown } else { Vote::Approve }),
        (
            "STORAGE",
            if alarm {
                Vote::Refuse
            } else if halted {
                Vote::Unknown
            } else {
                Vote::Approve
            },
        ),
        ("QUORUM", Vote::Approve),
    ])
    .build(p);
    let status = p.format_title(status);
    let display = p.display();
    let natural = rune::text::measure(&status, &[], display, None).0.max(1.);
    let large = rune::TextStyle {
        size: (w * 0.045)
            .min(60.)
            .min((w * 0.39 - 30.) * display.size / natural),
        line_height: 68.,
        ..p.display()
    };
    let hero = row()
        .w_full()
        .px(20.)
        .h(if h < 700. { 96. } else { 118. })
        .center_y()
        .gap(24.)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .child(tag(p, "CLUSTER STATE"))
                .child(text(status).font(large).color(p.accent()).nowrap()),
        )
        .child(
            col()
                .w((w * 0.34).min(480.))
                .gap(9.)
                .child(cadence)
                .child(votes),
        )
        .child(
            col().gap(8.).child(tag(p, "UPTIME   /   HH:MM:SS")).child(
                SevenSeg {
                    value: &clock,
                    height: (w * 0.044).min(54.),
                }
                .build(p),
            ),
        );
    let range = SharedEdgeStrip {
        key: "range",
        labels: &["ALL", "6H", "1H"],
        active: Some(s.fleet.range),
    }
    .selector(p, |s: &mut App, i| {
        s.fleet.range = i;
        s.fleet.sample = None;
    });
    let toolbar = row()
        .px(20.)
        .w_full()
        .h(46.)
        .gap(20.)
        .center_y()
        .child(tag(p, "WRITE PATH"))
        .child(tag(
            p,
            if s.fleet.range == 0 {
                "24H   /   DOTTED = MISSING SAMPLES"
            } else {
                "ROLLING WINDOW"
            },
        ))
        .child(space())
        .child(el().w(216.).child(range));
    // Keep the last visible row legible even when the incident text wraps.
    let plot_h = (h - if alarm { 494. + alert_h } else { 594. }).clamp(84., 260.);
    let charts = row()
        .w_full()
        .child(chart(s, p, (w - 1.) / 2., plot_h, false))
        .child(el().w(1.).fill(p.spec.border))
        .child(chart(s, p, (w - 1.) / 2., plot_h, true));
    let request = ActionBand {
        title: "REPLICA LAG",
        cause: "INC-4891   /   Journal replica 07 is 92 s behind the leader. The safe limit is 30 s.",
        remedy: "Pause writes before the replay buffer fills. Reads can continue.",
        action: "Review write halt",
    };
    let top = col()
        .w_full()
        .child(hero)
        .child(rule(p))
        .children(alarm.then(|| request.build(p, "lag", App::review)))
        .child(toolbar)
        .child(rule(p))
        .child(charts)
        .child(rule(p));
    let services = row()
        .h(40.)
        .w_full()
        .px(20.)
        .center_y()
        .child(tag(p, "SERVICES   /   08"))
        .child(space())
        .child(action(p, "trace", "Inspect write trace", |s, _| {
            s.go("waterfall")
        }));
    col().w_full().h_full().child(top).child(services).child(
        col()
            .grow(1.)
            .min_h(0.)
            .px(20.)
            .child(table(s, p, w).grow(1.).min_h(0.)),
    )
}
