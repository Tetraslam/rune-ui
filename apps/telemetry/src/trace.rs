use super::*;
use rune::{Color, ScrollSpec};
use rune_ui::{
    CopyButtonState, FactRow, SplitPane, SplitState, TreeView,
    color::{mix_srgb, srgb, wcag},
    prefs::{Breakpoint, BreakpointMemory},
    tree::{Node, TreeModel},
};
use std::collections::HashMap;
const SERVICES: [&str; 6] = [
    "edge-gateway",
    "auth-proxy",
    "ingest",
    "journal",
    "shard-router",
    "indexer",
];
struct Span {
    service: usize,
    start: usize,
    len: usize,
    critical: bool,
    children: usize,
}
pub(super) struct Trace {
    id: String,
    samples: HashMap<String, logs::Event>,
    duration: usize,
    path: Vec<(usize, usize)>,
    copy: CopyButtonState,
    tree: TreeModel<Node>,
    spans: HashMap<String, Span>,
    panes: BreakpointMemory<SplitState>,
    cursor: Option<f32>,
}
impl Default for Trace {
    fn default() -> Self {
        let mut tree = TreeModel::new().key("spans");
        let mut spans = HashMap::new();
        // Only direct, blocking children own wall time. Charge gaps to the gateway.
        let mut path = Vec::new();
        let mut offset = 0;
        let mut add = |parent: &str, name: String, service, start, len, critical| {
            if parent == "0" && critical {
                if start > offset {
                    path.push((0, start - offset));
                }
                path.push((service, len));
                offset = start + len;
            }
            let id = spans.len().to_string();
            tree.insert((!parent.is_empty()).then_some(parent), &id, Node::new(name));
            spans.insert(
                id,
                Span {
                    service,
                    start,
                    len,
                    critical,
                    children: 0,
                },
            );
        };
        for (parent, name, svc, start, len, critical) in [
            ("", "POST /v1/batches", 0, 0, 240, true),
            ("0", "Verify token", 1, 4, 30, true),
            ("1", "Lookup policy", 1, 7, 12, false),
            ("1", "Check quota", 1, 19, 14, true),
            ("0", "Decode batch", 2, 34, 29, true),
            ("4", "Inflate zstd", 2, 35, 11, false),
            ("4", "Verify checksum", 2, 47, 14, true),
            ("0", "Route writes", 4, 63, 34, true),
            ("7", "Read shard map", 4, 65, 17, false),
            ("7", "Acquire leases", 4, 82, 14, true),
            ("0", "Append journal", 3, 97, 114, true),
            ("10", "Reserve sequence", 3, 99, 15, false),
            ("10", "Replicate WAL", 3, 114, 83, true),
            ("12", "iad-03a / fsync", 3, 118, 37, false),
            ("12", "iad-03b / fsync", 3, 120, 73, true),
            ("12", "iad-03c / fsync", 3, 124, 49, false),
            ("10", "Commit offset", 3, 197, 13, true),
            ("0", "Index batch", 5, 101, 96, false),
            ("17", "Build postings", 5, 103, 36, false),
            ("17", "Flush segments", 5, 141, 47, false),
            ("0", "Publish receipt", 2, 211, 22, true),
            ("0", "Send response", 0, 233, 7, true),
        ] {
            add(parent, name.into(), svc, start, len, critical);
        }
        for i in 0..512 {
            add(
                "19",
                format!("Segment {i:03}"),
                5,
                141 + i % 32,
                3 + i % 12,
                false,
            );
        }
        // Parallel children consume wall time only once. Merge intervals in start order.
        let mut end = HashMap::new();
        let mut ids: Vec<_> = spans.keys().cloned().collect();
        ids.sort_by_key(|id| spans[id].start);
        for id in ids {
            let child = &spans[&id];
            if let Some(parent) = tree.parent(&id) {
                let last = end.entry(parent).or_insert(0);
                let until = child.start + child.len;
                let covered = until.saturating_sub(child.start.max(*last));
                *last = until.max(*last);
                if let Some(span) = spans.get_mut(parent) {
                    span.children += covered;
                }
            }
        }
        tree.expand_all();
        tree.set_expanded("19", false);
        tree.select("12");
        Self {
            id: "e94cb251ad6f".into(),
            samples: HashMap::new(),
            duration: spans["0"].len,
            path,
            copy: Default::default(),
            tree,
            spans,
            panes: BreakpointMemory(
                [230., 290., 330., 390.].map(|w| SplitState::new(w, 220., 450.)),
            ),
            cursor: None,
        }
    }
}
impl Trace {
    pub fn write_path(&mut self) {
        if !self.samples.is_empty() {
            *self = Self {
                panes: self.panes.clone(),
                ..Self::default()
            };
        }
    }
    pub fn open_events(&mut self, selected: usize, rows: Vec<(usize, logs::Event)>) {
        let Some(origin) = rows.iter().map(|(i, e)| logs::arrival(*i) - e.ms).min() else {
            return;
        };
        self.tree = TreeModel::new().key("samples");
        self.spans.clear();
        self.samples.clear();
        self.cursor = None;
        self.copy = Default::default();
        self.duration = 0;
        for (i, e) in rows {
            let id = i.to_string();
            let start = logs::arrival(i) - e.ms - origin;
            self.duration = self.duration.max(start + e.ms);
            self.tree.insert(
                None,
                &id,
                Node::new(e.message.split(" · ").next().unwrap_or(&e.message)),
            );
            let service = SERVICES
                .iter()
                .position(|s| *s == e.service)
                .unwrap_or(if e.service == "replicator" { 6 } else { 7 });
            self.spans.insert(
                id.clone(),
                Span {
                    service,
                    start,
                    len: e.ms,
                    children: 0,
                    critical: false,
                },
            );
            self.id.clone_from(&e.trace);
            self.samples.insert(id, e);
        }
        self.tree.select(&selected.to_string());
    }
}
fn ink(p: Paint, idx: usize) -> Color {
    let palette = if p.dark() {
        [
            0x77bfff, 0xd8a1ff, 0xf5c55c, 0x58dfac, 0xff9077, 0x75deed, 0xff94bf, 0xc1d570,
        ]
    } else {
        [
            0x155494, 0x8247ab, 0x965600, 0x00714c, 0xb34527, 0x037288, 0x9a245e, 0x596500,
        ]
    };
    // Specimen grounds run from black through mid-tone to white. Pull a series toward the ink
    // until its bar stands off whichever one it lands on.
    let mut ink = srgb(palette[idx]);
    for _ in 0..6 {
        if wcag(ink, p.spec.bg_panel) >= 3. {
            break;
        }
        ink = mix_srgb(ink, p.text(), 0.2);
    }
    ink
}
fn inspector(t: &Trace, p: Paint) -> El {
    let id = t.tree.cursor().unwrap_or("0");
    let span = &t.spans[id];
    let mut panel = col()
        .w_full()
        .h_full()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(row().h(32.).px(20.).center_y().child(tag(p, "Span")))
        .child(rule(p));
    if let Some(node) = t.tree.get(id) {
        let duration = ink(p, span.service);
        let duration = if wcag(duration, p.spec.bg_panel) >= 4.5 {
            duration
        } else {
            p.text()
        };
        panel = panel.child(
            col()
                .w_full()
                .px(20.)
                .py(16.)
                .gap(6.)
                .child(
                    text(node.name.clone())
                        .font(p.title())
                        .color(p.text())
                        .wrap(),
                )
                .child(
                    text(format!(
                        "{} ms · {:.1}% of trace",
                        span.len,
                        100. * span.len as f32 / t.duration as f32
                    ))
                    .font(p.strong())
                    .key("span-duration")
                    .color(duration),
                ),
        );
    }
    let event = t.samples.get(id);
    for (key, value) in [
        (
            "service.name",
            event
                .map_or_else(|| SERVICES[span.service], |e| e.service)
                .into(),
        ),
        (
            "span.id",
            format!("7f2b10a3{:08x}", id.parse::<usize>().unwrap_or_default()),
        ),
        ("start.offset", format!("+{} ms", span.start)),
        ("end.offset", format!("+{} ms", span.start + span.len)),
        (
            "deployment.zone",
            event.map_or_else(|| "iad-03".into(), |e| e.node.clone()),
        ),
        ("critical.path", span.critical.to_string()),
    ]
    .into_iter()
    // A span that succeeded has no status worth a row.
    .chain(
        event
            .is_some_and(|e| e.level == 5)
            .then(|| ("status.code", "ERROR".to_owned())),
    ) {
        let mut fact = FactRow::new(key, key, &value).monospace(true);
        if key == "span.id" {
            fact = fact.copy(&t.copy, |s: &mut App| &mut s.trace.copy, value);
        }
        panel = panel
            .child(rule(p))
            .child(fact.build(p).px(20.).py(5.).min_h(48.));
    }
    panel = panel
        .child(rule(p))
        .child(row().h(38.).px(20.).center_y().child(tag(p, "Timing")));
    for (label, ms) in [
        ("Self time", span.len - span.children),
        ("Children", span.children),
    ] {
        panel = panel.child(
            row()
                .px(20.)
                .w_full()
                .h(26.)
                .center_y()
                .child(tag(p, label))
                .child(space())
                .child(
                    text(format!(
                        "{ms} ms · {:.0}%",
                        100. * ms as f32 / span.len as f32
                    ))
                    .font(p.mono())
                    .color(p.text()),
                ),
        );
    }
    panel.children((event.is_none() && id == "12").then(|| {
        row().px(20.).h(36.).center_y().child(
            text("Quorum met · 3/3 fsyncs acknowledged")
                .font(p.meta())
                .color(p.muted()),
        )
    }))
}
fn grid(p: Paint, w: f32, h: f32, cursor: Option<f32>) -> El {
    let mut lane = el().w(w).h(h);
    for i in 0..=6 {
        lane = lane.child(
            el().absolute((w * i as f32 / 6.).round(), 0.)
                .w(1.)
                .h(h)
                .fill(p.spec.border),
        );
    }
    if let Some(x) = cursor {
        lane = lane.child(
            el().key("crosshair")
                .absolute(x * w, 0.)
                .w(1.)
                .h(h)
                .fill(p.accent()),
        );
    }
    lane
}
pub(super) fn body(s: &App, p: Paint, w: f32, cx: &Cx<App>) -> El {
    let measured = cx.layout_size("split-primary");
    let t = &s.trace;
    let bp = Breakpoint::of(w);
    let pane = t.panes.get(bp);
    let width = measured.map_or(w - pane.width - 1., |m| m[0]);
    let names = (width * 0.31).clamp(200., 310.);
    // The trailing column uses 62 pt, 4 pt of row gap and a 12 pt inset.
    let plot = (width - names - 78.).max(84.);
    let extent = t.duration.div_ceil(6) * 6;
    let stride = match p.density {
        rune_ui::Density::Compact => 25.,
        rune_ui::Density::Standard => 31.,
        rune_ui::Density::Roomy => 39.,
    };
    let trim = row_trim(cx, "span-slot", stride, 0.);
    let tree = TreeView::new(|s: &App| &s.trace.tree, |s| &mut s.trace.tree)
        .configure(|tree| {
            tree.row(|node, r| {
                let item = rune_kit::TreeItem::new(&node.name);
                if r.id == "19" && r.expanded == Some(false) {
                    item.badge("+512")
                } else {
                    item
                }
            })
            .row_el(move |s, node, r, base| {
                let span = &s.trace.spans[r.id];
                let x = plot * span.start as f32 / extent as f32;
                let len = (plot * span.len as f32 / extent as f32).max(2.);
                let ink = ink(p, span.service);
                let thick: f32 = if span.critical { 11. } else { 6. };
                let bar = el()
                    .absolute(x.round(), ((25. - thick) / 2.).round())
                    .w(len.round())
                    .h(thick)
                    .fill(ink);
                let track = grid(p, plot, 25., s.trace.cursor)
                    .key(format!("track-{}", r.id))
                    .child(bar)
                    .on_pointer_move_local(|s: &mut App, ev, tx| {
                        s.trace.cursor = Some((ev.x / ev.w).clamp(0., 1.));
                        tx.instant();
                    })
                    .on_hover_change(|s: &mut App, over, _| {
                        if !over {
                            s.trace.cursor = None;
                        }
                    });
                let badge = if r.id == "19" && r.expanded == Some(false) {
                    " +512"
                } else {
                    ""
                };
                base.label(format!("{}{badge} {} ms", node.name, span.len))
                    .pr(12.)
                    .child(track)
                    .child(
                        row().w(62.).justify_end().child(
                            text(format!("{} ms", span.len))
                                .font(p.tabular(p.meta()))
                                .color(if r.selected {
                                    rune_ui::tree::selection(p).1
                                } else {
                                    p.text()
                                }),
                        ),
                    )
            })
        })
        .build(p, s)
        .grow(1.)
        .min_h(0.);
    let mut ruler = el().key("ruler").w(plot).h(24.);
    for i in 0..=6 {
        if plot > 300. || i % 2 == 0 {
            let label = (extent * i / 6).to_string();
            let size = fonts::measure_cached(p.label(), &label);
            let x = ((plot * i as f32 / 6.).round() - size / 2.).clamp(0., plot - size);
            ruler = ruler.child(tag(p, label).absolute(x, 4.));
        }
    }
    let header = row()
        .w_full()
        .h(32.)
        .center_y()
        .child(row().w(names).pl(20.).child(tag(p, "Operation")))
        .child(ruler)
        .child(space())
        .child(tag(p, "ms").mr(12.));
    let left = col().w_full().h_full().child(header).child(rule(p)).child(
        col()
            .key("span-slot")
            .grow(1.)
            .min_h(0.)
            .pb(trim)
            .child(tree),
    );
    let split = SplitPane::new("trace", left, inspector(t, p), pane, move |s: &mut App| {
        &mut s.trace.panes.0[bp as usize]
    })
    .build(p);
    let sampled = !t.samples.is_empty();
    let operation = if sampled {
        "Sampled events"
    } else {
        "POST /v1/batches"
    };
    let details = ["Show details", "Hide details"][usize::from(pane.open)];
    let top = row()
        .w_full()
        .h(44.)
        .px(20.)
        .gap(18.)
        .center_y()
        .child(text(operation).font(p.title()).color(p.text()))
        .child(
            text(format!("{} spans · {} ms", t.tree.len(), t.duration))
                .font(p.tabular(p.meta()))
                .color(p.muted())
                .nowrap(),
        )
        .children((w > 1000.).then(|| text(t.id.clone()).font(p.mono()).color(p.muted()).nowrap()))
        .child(space())
        .children(t.cursor.map(|x| {
            text(format!("+{:.2} ms", x * extent as f32))
                .font(p.tabular(p.meta()))
                .color(p.text())
                .nowrap()
        }))
        .child(
            Button::new(details)
                .key("toggle-inspector")
                .on_press(move |s: &mut App| s.trace.panes.0[bp as usize].toggle())
                .build(p),
        );
    // With room, the key also says how much of the critical path each service owns.
    let path = !sampled && w > 1080.;
    let mut legend = row()
        .key("legend")
        .w_full()
        .px(20.)
        .gap(12.)
        .h(46.)
        .center_y()
        .children(path.then(|| tag(p, "Critical path")));
    for (i, service) in SERVICES
        .into_iter()
        .chain(["replicator", "compactor"])
        .enumerate()
    {
        if !t.samples.is_empty() && !t.samples.values().any(|e| e.service == service)
            || t.samples.is_empty() && i >= 6
        {
            continue;
        }
        legend = legend
            .child(el().size(8., 8.).fill(ink(p, i)))
            .child(text(service).font(p.meta()).color(p.text()).nowrap());
        let ms: usize = t
            .path
            .iter()
            .filter(|(owner, _)| *owner == i)
            .map(|(_, ms)| ms)
            .sum();
        if path && ms > 0 {
            legend = legend.child(
                text(format!("{ms} ms"))
                    .font(p.tabular(p.meta()))
                    .color(p.muted())
                    .nowrap(),
            );
        }
    }
    col()
        .w_full()
        .h_full()
        .child(top)
        .child(rule(p))
        .child(col().w_full().grow(1.).min_h(0.).child(split))
        .child(rule(p))
        .child(legend)
}

#[test]
fn critical_path_charges_each_millisecond_once() {
    let trace = Trace::default();
    let mut ms = [0; SERVICES.len()];
    for (service, duration) in trace.path {
        ms[service] += duration;
    }
    assert_eq!(ms, [11, 30, 51, 114, 34, 0]);
    assert_eq!(ms.iter().sum::<usize>(), trace.duration);
}
