use super::*;
use rune_ui::{
    ActionBand, DataTable, LineChart, Series, SevenSeg, SharedEdgeStrip, VoteCells,
    data_table::{self, Cell, SortDir, TableState},
    nerv_instruments::Vote,
};
use std::{cell::RefCell, rc::Rc};

// Service, owner, replicas, p99 ms, requests per second, retries per million.
type Service = (&'static str, &'static str, usize, usize, usize, usize);
const SERVICES: [Service; 8] = [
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
    curves: RefCell<Option<Rc<Curves>>>,
}
impl Default for Fleet {
    fn default() -> Self {
        Self {
            table: TableState::new().key("services"),
            order: (0..SERVICES.len()).collect(),
            range: 0,
            sample: None,
            curves: RefCell::default(),
        }
    }
}
fn service(i: usize, incident: Incident) -> Service {
    match (i, incident) {
        (2, Incident::Alarm) => ("journal", "storage", 8, 116, 2140, 412),
        (2, Incident::Halted) => ("journal", "storage", 8, 116, 0, 412),
        _ => SERVICES[i],
    }
}
impl Fleet {
    pub fn sort(&mut self, incident: Incident) {
        let Some((col, dir)) = self.table.sort() else {
            return;
        };
        self.order.sort_by(|a, b| {
            let (x, y) = (service(*a, incident), service(*b, incident));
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
        });
    }
}
fn trend(ix: usize, incident: Incident, second: usize) -> Vec<f32> {
    let tail = service(ix, incident).3 as f32;
    let mut data = Vec::with_capacity(96);
    for i in 0..95 {
        let k = i + second / 10;
        let jitter = (sample(k, ix) % 100) as f32 / 500.;
        let spread = (sample(k / 5, ix + 10) % 100) as f32 / 300.;
        let base = SERVICES[ix].3 as f32 * (0.68 + jitter + spread);
        data.push(if ix == 2 && incident != Incident::Clear && i > 86 {
            tail * (0.86 + jitter)
        } else {
            base
        });
    }
    data.push(tail);
    data
}
fn table(s: &App, p: Paint, w: f32) -> El {
    let curves = s.fleet.curves(s.second, s.incident);
    let unit = (w - 44.) / 100.;
    let mut table = DataTable::new(
        |s: &App| &s.fleet.table,
        |s| &mut s.fleet.table,
        |s| s.fleet.order.len(),
        |s, i| SERVICES[s.fleet.order[i]].0.into(),
    );
    for (k, t, n, right) in [
        ("service", "Service", 17., false),
        ("team", "Owner", 13., false),
        ("pods", "Replicas", 11., true),
        ("rate", "Req / s", 10., true),
        ("tail", "P99 ms", 10., true),
        ("retry", "Retry ppm", 12., true),
        ("trend", "Latency", 27., false),
    ] {
        table = table.column(p, k, t, n * unit, right);
    }
    table.build(
        p,
        s,
        move |s, i, col| {
            let ix = s.fleet.order[i];
            let (name, owner, pods, ms, rps, retries) = service(ix, s.incident);
            let target = SERVICES[ix].2;
            let fault = pods < target;
            let cell = match col {
                "service" => Cell::text(name),
                "team" => Cell::text(owner),
                "pods" => data_table::number(format!("{pods} / {target}")),
                "rate" => data_table::number(grouped(rps)),
                "tail" => data_table::number(ms),
                "retry" => data_table::number(retries),
                _ => data_table::trend_tone(
                    p,
                    name,
                    &curves.services[ix],
                    (0., 0.),
                    unit * 27. - 28.,
                    if fault {
                        rune_ui::Tone::Danger
                    } else {
                        rune_ui::Tone::Neutral
                    },
                ),
            };
            if fault { cell.color(p.danger()) } else { cell }
        },
        |s, col, dir, _| {
            s.fleet.table.set_sort(col, dir);
            s.fleet.sort(s.incident)
        },
    )
}
// Minute-indexed replay: each zoom level ends at the same sample. The
// two channels share traffic pressure but have independent queueing tails.
fn history(n: usize, minute: usize, alarm: bool, rate: bool, window: usize) -> Vec<f32> {
    let load = [
        16., 15., 12., 9., 7., 7., 8., 9., 11., 15., 18., 19., 17., 16., 18., 21., 19., 18., 16.,
        14., 16., 20., 19., 18., 16.,
    ];
    (0..n)
        .map(|i| {
            let age = (n - 1 - i) * window / (n - 1);
            let t = 1440 + minute - age;
            let hour = t / 60 % 24;
            let noise = |channel| (sample(t, channel) % 1000) as f32 / 1000.;
            let pressure = load[hour] + (load[hour + 1] - load[hour]) * (t % 60) as f32 / 60.;
            let burst = if sample(t / 12, 18) % 19 == 1 {
                27. + noise(21) * 32.
            } else {
                0.
            };
            if alarm && age <= 15 {
                let lag = (15 - age) as f32 / 15.;
                return if rate {
                    16. - 13.86 * lag
                } else {
                    42. + 74. * lag
                };
            }
            if rate {
                pressure + noise(19) * 2.4 - 1.2 - burst * 0.04
            } else {
                17. + pressure * 1.25 + noise(20).powi(4) * 26. + burst
            }
        })
        .collect()
}
struct Curves {
    key: (usize, usize, Incident),
    services: [Vec<f32>; SERVICES.len()],
    channels: [(Vec<f32>, Vec<f32>); 2],
}
impl Fleet {
    fn curves(&self, second: usize, incident: Incident) -> Rc<Curves> {
        // Trends advance every ten seconds, histories only on minute boundaries.
        let key = (second / 10, self.range, incident);
        let mut cache = self.curves.borrow_mut();
        if let Some(curves) = cache.as_ref()
            && curves.key == key
        {
            return Rc::clone(curves);
        }
        let n = [241, 145, 61][self.range];
        let window = [1440, 360, 60][self.range];
        let curves = Rc::new(Curves {
            key,
            services: std::array::from_fn(|ix| trend(ix, incident, second)),
            channels: [false, true].map(|rate| {
                let mut values = history(n, second / 60, incident != Incident::Clear, rate, window);
                if incident == Incident::Halted {
                    values[n - 1] = if rate { 0. } else { f32::NAN };
                }
                if self.range == 0 {
                    values[129..131].fill(f32::NAN);
                }
                let threshold = if rate { 5. } else { 100. };
                let guide = (0..n)
                    .map(|i| if i % 5 < 3 { threshold } else { f32::NAN })
                    .collect();
                (values, guide)
            }),
        });
        *cache = Some(Rc::clone(&curves));
        curves
    }
}
fn chart(s: &App, p: Paint, w: f32, h: f32, rate: bool) -> El {
    let f = &s.fleet;
    let curves = f.curves(s.second, s.incident);
    let (values, guide) = &curves.channels[usize::from(rate)];
    let n = values.len();
    let index = f.sample.unwrap_or(n - 1).min(n - 1);
    let ink = if rate { p.success() } else { p.text() };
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
    let unit_label = match (p.theme == DirectionTheme::EvangelionNerv, rate) {
        (true, true) => "\u{2002}k/s",
        (true, false) => "\u{2002}ms",
        (false, true) => "k/s",
        (false, false) => "ms",
    };
    let graph = LineChart::new(key, w - 40., h)
        .series(Series::new(
            if rate { "5 k/s" } else { "100 ms" },
            guide.clone(),
            p.muted().alpha(0.62),
        ))
        .series(Series::new(unit_label, values.clone(), ink).lead())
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
        .py(8.)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text(title).font(p.title()).color(p.text()))
                .child(space())
                .child(text(readout).font(p.tabular(p.title())).color(ink)),
        )
        .child(graph)
}
pub(super) fn body(s: &App, p: Paint, w: f32, h: f32, cx: &Cx<App>) -> El {
    let alarm = s.incident == Incident::Alarm;
    let halted = s.incident == Incident::Halted;
    use Vote::{Approve, Refuse, Unknown};
    let (status, speed, ingest, storage) = match s.incident {
        Incident::Clear => ("Nominal", 1, Approve, Approve),
        Incident::Alarm => ("Degraded", 2, Approve, Refuse),
        Incident::Halted => ("Halted", 3, Unknown, Unknown),
    };
    let uptime = 7 * 3600 + 24 * 60 + 36 + s.second;
    let clock = format!(
        "{:02}:{:02}:{:02}",
        uptime / 3600,
        uptime / 60 % 60,
        uptime % 60
    );
    let clock = if alarm { "01:32".into() } else { clock };
    let cadence = SharedEdgeStrip {
        key: "cadence",
        labels: &["FAST", "NORMAL", "SLOW", "STOP"],
        active: Some(speed),
    }
    .readout(p);
    let votes = VoteCells([
        ("INGEST", ingest),
        ("STORAGE", storage),
        ("QUORUM", Approve),
    ])
    .build(p);
    let display = p.display();
    let natural = fonts::measure_cached(display, status).max(1.);
    let nerv = p.theme == DirectionTheme::EvangelionNerv;
    let squeeze = if nerv { 0.78 } else { 1. };
    let large = rune::TextStyle {
        size: (w * 0.045)
            .min(60.)
            .min((w * 0.32 - 30.) * display.size / natural)
            * squeeze,
        line_height: 68.,
        ..p.display()
    };
    let hero = row()
        .w_full()
        .px(20.)
        .h(if h < 700. || alarm { 92. } else { 112. })
        .center_y()
        .gap(24.)
        .child(
            col()
                .w(fonts::measure_cached(large, status).ceil().max(128.) + 16.)
                .child(tag(p, "CLUSTER STATE"))
                .child(
                    text(status)
                        .font(large)
                        .scale_xy(1., 1. / squeeze)
                        .color(if alarm || halted {
                            p.danger()
                        } else if nerv {
                            p.accent()
                        } else {
                            p.text()
                        })
                        .nowrap(),
                ),
        )
        .child(
            col().grow(1.).min_w(0.).gap(9.).child(cadence).child(
                row()
                    .w_full()
                    .center_y()
                    .gap(14.)
                    .child(el().grow(1.).child(votes))
                    .children((w > 1000.).then(|| {
                        text(if alarm {
                            "ACTION REQUIRED"
                        } else if halted {
                            "WRITES HALTED"
                        } else {
                            "ALL CLEAR"
                        })
                        .font(p.label())
                        .color(if alarm || halted {
                            p.danger()
                        } else {
                            p.success()
                        })
                    })),
            ),
        )
        .child(
            col()
                .gap(8.)
                .child(tag(
                    p,
                    if alarm {
                        "REPLICA LAG · MM:SS"
                    } else {
                        "UPTIME · HH:MM:SS"
                    },
                ))
                .child(
                    SevenSeg {
                        value: &clock,
                        height: (w * 0.044).min(54.),
                    }
                    .alarm(alarm)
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
    let heading = |label| {
        let title = text(label).font(p.label()).color(p.text());
        if nerv {
            row()
                .px(8.)
                .h(24.)
                .center_y()
                .border(1., p.spec.border)
                .child(title)
        } else {
            title
        }
    };
    let toolbar = row()
        .px(20.)
        .w_full()
        .h(40.)
        .gap(16.)
        .center_y()
        .child(heading("WRITE PATH"))
        .child(tag(p, ["24H · 1 GAP (12 MIN)", "6H", "1H"][s.fleet.range]))
        .child(space())
        .child(el().w(216.).child(range));
    let alert_h = cx.layout_size("lag").map_or(156., |size| size[1]);
    // Reserve the full fleet when space permits, then scroll by whole rows.
    let mut fleet = p;
    if fleet.density == rune_ui::Density::Roomy && h < 820. {
        fleet.density = rune_ui::Density::Standard;
    }
    let (stride, header) = match fleet.density {
        rune_ui::Density::Compact => (26., 30.),
        rune_ui::Density::Standard => (34., 36.),
        rune_ui::Density::Roomy => (42., 44.),
    };
    let table_h = header + stride * SERVICES.len() as f32;
    // The manuscript's taller chart titles would cost a whole row after trimming.
    let chrome = if alarm {
        318. + alert_h
    } else if p.theme == DirectionTheme::IlluminatedManuscript {
        346.
    } else {
        338.
    };
    let plot_h = (h - chrome - table_h).clamp(100., 320.);
    let trim = row_trim(cx, p, "fleet-slot", stride, header);
    // Hold-to-confirm and the uptime clock should not tessellate either plot.
    let version = (
        p.theme,
        p.dark(),
        p.density,
        p.reduced_motion,
        w.to_bits(),
        plot_h.to_bits(),
        s.fleet.range,
        s.fleet.sample,
        s.second / 60,
        s.incident as u8,
    );
    let charts = rune::memo("fleet-charts", version, || {
        row()
            .w_full()
            .child(chart(s, p, (w - 1.) / 2., plot_h, false))
            .child(el().w(1.).fill(p.spec.border))
            .child(chart(s, p, (w - 1.) / 2., plot_h, true))
    });
    let request = ActionBand {
        title: "REPLICA LAG",
        cause: "INC-4891 · Journal replica 07 is 92 s behind the leader. The safe limit is 30 s.",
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
        .h(48.)
        .w_full()
        .px(20.)
        .center_y()
        .child(heading("SERVICES"))
        .gap(16.)
        .child(tag(
            p,
            if alarm || halted {
                "8 SERVICES · 1 DEGRADED"
            } else {
                "8 SERVICES · HEALTHY"
            },
        ))
        .child(space())
        .child(action(
            p,
            Button::new("Inspect write trace")
                .key("trace")
                .on_press(|s: &mut App| {
                    s.trace.write_path();
                    s.go("waterfall")
                }),
            "trace-hint",
            &["Ctrl", "2"],
        ));
    col().w_full().h_full().child(top).child(services).child(
        col()
            .key("fleet-slot")
            .grow(1.)
            .min_h(0.)
            .pb(trim)
            .px(20.)
            .child(table(s, fleet, w).grow(1.).min_h(0.)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crosshair_reuses_data_until_the_source_changes() {
        let mut f = Fleet::default();
        let first = f.curves(0, Incident::Clear);
        f.sample = Some(12);
        assert!(Rc::ptr_eq(&first, &f.curves(9, Incident::Clear)));
        assert!(!Rc::ptr_eq(&first, &f.curves(10, Incident::Clear)));
        let halted = f.curves(10, Incident::Halted);
        assert_eq!(halted.channels[1].0.last(), Some(&0.));
        f.range = 2;
        assert_eq!(f.curves(10, Incident::Halted).channels[0].0.len(), 61);
    }

    #[test]
    fn service_trends_and_alarm_readouts_end_on_the_reported_sample() {
        for incident in [Incident::Clear, Incident::Alarm, Incident::Halted] {
            for i in 0..SERVICES.len() {
                let values = trend(i, incident, 87);
                assert_eq!(values.last().copied(), Some(service(i, incident).3 as f32));
                assert!(values.windows(2).any(|pair| pair[0] != pair[1]));
                assert!(values.iter().all(|v| (0.0..=200.).contains(v)));
            }
        }
        let (_, _, pods, p99, rps, retries) = service(2, Incident::Alarm);
        assert_eq!((pods, p99, rps, retries), (8, 116, 2140, 412));
        for (n, window) in [(241, 1440), (145, 360), (61, 60)] {
            assert_eq!(history(n, 0, true, false, window)[n - 1], p99 as f32);
            assert_eq!(
                (history(n, 0, true, true, window)[n - 1] * 1000.).round() as usize,
                rps
            );
        }
    }
}
