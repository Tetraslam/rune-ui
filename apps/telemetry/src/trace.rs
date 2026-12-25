use super::*;
use rune::{Color, ScrollSpec};
use rune_ui::{
    FactRow, SplitPane, SplitState, TreeView,
    color::mix_srgb,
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
}
pub(super) struct Trace {
    tree: TreeModel<Node>,
    spans: HashMap<String, Span>,
    panes: BreakpointMemory<SplitState>,
    cursor: Option<f32>,
}
impl Default for Trace {
    fn default() -> Self {
        let mut tree = TreeModel::new().key("spans");
        let mut spans = HashMap::new();
        let mut add = |parent: &str, name: String, service, start, len, critical| {
            let id = spans.len().to_string();
            tree.insert((!parent.is_empty()).then_some(parent), &id, Node::new(name));
            spans.insert(
                id,
                Span {
                    service,
                    start,
                    len,
                    critical,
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
        tree.expand_all();
        tree.set_expanded("19", false);
        tree.select("12");
        Self {
            tree,
            spans,
            panes: BreakpointMemory(
                [230., 290., 330., 390.].map(|w| SplitState::new(w, 220., 450.)),
            ),
            cursor: None,
        }
    }
}
fn ink(p: Paint, idx: usize) -> Color {
    [
        p.accent(),
        mix_srgb(p.muted(), p.text(), 0.68),
        mix_srgb(p.accent(), p.text(), 0.45),
        p.success(),
        mix_srgb(p.warning(), p.success(), 0.37),
        mix_srgb(p.success(), p.text(), 0.55),
    ][idx]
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
        .child(
            row()
                .h(44.)
                .px(16.)
                .center_y()
                .child(tag(p, "SPAN INSPECTOR")),
        )
        .child(rule(p));
    if let Some(node) = t.tree.get(id) {
        panel = panel.child(
            col()
                .w_full()
                .px(16.)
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
                        "{} ms   /   {:.1}% of trace",
                        span.len,
                        span.len as f32 / 2.4
                    ))
                    .font(p.strong())
                    .color(ink(p, span.service)),
                ),
        );
    }
    for (key, value) in [
        ("service.name", SERVICES[span.service].into()),
        (
            "span.id",
            format!("7f2b10a3{:08x}", id.parse::<usize>().unwrap_or_default()),
        ),
        ("start.offset", format!("+{} ms", span.start)),
        ("end.offset", format!("+{} ms", span.start + span.len)),
        ("status.code", "OK".into()),
        ("deployment.zone", "iad-03".into()),
        ("critical.path", span.critical.to_string()),
    ] {
        panel = panel
            .child(rule(p))
            .child(FactRow::new(key, key, value).monospace(true).build(p));
    }
    panel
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
pub(super) fn body(s: &App, p: Paint, w: f32, measured: Option<[f32; 2]>) -> El {
    let t = &s.trace;
    let bp = Breakpoint::of(w);
    let pane = t.panes.get(bp);
    let width = measured.map_or(w - pane.width - 1., |m| m[0]);
    let names = (width * 0.31).clamp(200., 310.);
    // The trailing column uses 62 pt, 4 pt of row gap and a 12 pt inset.
    let plot = (width - names - 78.).max(84.);
    let tree = TreeView::new(|s: &App| &s.trace.tree, |s| &mut s.trace.tree)
        .configure(|tree| {
            tree.row(|node, _| rune_kit::TreeItem::new(&node.name))
                .row_el(move |s, _, r, base| {
                    let span = &s.trace.spans[r.id];
                    let x = plot * span.start as f32 / 240.;
                    let len = (plot * span.len as f32 / 240.).max(2.);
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
                    base.pr(12.).child(track).child(
                        row().w(62.).justify_end().child(
                            text(format!("{} ms", span.len))
                                .font(p.tabular(p.meta()))
                                .color(if r.selected {
                                    p.spec.select_ink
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
            ruler =
                ruler.child(tag(p, format!("{}", 40 * i)).absolute(plot * i as f32 / 6. - 6., 4.));
        }
    }
    let header = row()
        .w_full()
        .h(44.)
        .center_y()
        .child(row().w(names).pl(16.).child(tag(p, "OPERATION")))
        .child(ruler)
        .child(space())
        .child(tag(p, "MS").mr(16.));
    let left = col()
        .w_full()
        .h_full()
        .child(header)
        .child(rule(p))
        .child(tree);
    let split = SplitPane::new("trace", left, inspector(t, p), pane, move |s: &mut App| {
        &mut s.trace.panes.0[bp as usize]
    })
    .build(p);
    let top = row()
        .w_full()
        .h(66.)
        .px(16.)
        .gap(18.)
        .center_y()
        .child(text("POST /v1/batches").font(p.title()).color(p.text()))
        .child(tag(p, format!("{} SPANS   /   240 MS", t.tree.len())))
        .child(space())
        .child(tag(
            p,
            t.cursor.map_or_else(
                || "THICK BAR  /  CRITICAL PATH".into(),
                |x| format!("+{:.2} ms", x * 240.),
            ),
        ))
        .child(action(
            p,
            "toggle-inspector",
            if pane.open {
                "Hide details"
            } else {
                "Show details"
            },
            move |s, _| s.trace.panes.0[bp as usize].toggle(),
        ));
    let mut legend = row().w_full().px(16.).gap(12.).h(46.).center_y();
    for (i, service) in SERVICES.into_iter().enumerate() {
        legend = legend
            .child(el().size(8., 8.).fill(ink(p, i)))
            .child(text(service).font(p.meta()).color(p.text()));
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
