use super::*;
use data_table::{Cell, ColumnOptions, TableState};
const JOBS: [[&str; 3]; 12] = [
    ["Snapshots / Metal", "Pending", "—"],
    ["Snapshots / Vulkan", "Passed", "1m 48s"],
    ["WGSL validation / naga", "Passed", "12s"],
    ["Test / x86_64-linux", "Passed", "2m 04s"],
    ["Test / aarch64-darwin", "Passed", "2m 13s"],
    ["Test / x86_64-windows", "Passed", "3m 02s"],
    ["Clippy / all targets", "Passed", "42s"],
    ["Rustfmt", "Passed", "6s"],
    ["Contrast / 2×", "Passed", "1m 02s"],
    ["Headless / reduced motion", "Passed", "49s"],
    ["MSRV", "Passed", "31s"],
    ["Bench / RX 7900 XT", "Passed", "2m 12s"],
];
const BENCH: [[&str; 4]; 3] = [
    ["CPU build / frame", "2.31 ms", "0.43 ms", "−81.4%"],
    ["GPU pass / frame", "0.52 ms", "0.68 ms", "+30.8%"],
    ["Draw calls", "412", "19", "−95.4%"],
];
pub(super) struct Tables([TableState; 2]);
impl Default for Tables {
    fn default() -> Self {
        Self([
            DataTable::<Meridian>::state("jobs"),
            DataTable::<Meridian>::state("bench"),
        ])
    }
}
fn table<const N: usize>(
    s: &Meridian,
    p: Paint,
    w: f32,
    i: usize,
    rows: &'static [[&'static str; N]],
    names: [&str; N],
) -> El {
    let mut t = DataTable::new(
        move |s: &Meridian| &s.checks.0[i],
        move |s| &mut s.checks.0[i],
        move |_| rows.len(),
        move |_, j| rows[j][0].into(),
    );
    for (j, n) in names.iter().enumerate() {
        let width = if j == 0 {
            w - 116. * (N - 1) as f32
        } else {
            116.
        };
        t = t.column_with(
            p,
            &j.to_string(),
            n,
            width,
            ColumnOptions {
                sortable: false,
                resizable: false,
                numeric: j > 0,
            },
        );
    }
    t.build(
        p,
        s,
        move |_, r, c| {
            let v = rows[r][c.parse::<usize>().unwrap_or_default()];
            match v {
                "Pending" => Cell::text("•  Pending").color(p.spec.status.warning.ink),
                "Passed" => Cell::text(v).color(p.success()),
                delta if delta.ends_with('%') => Cell::text(v).color(if delta.starts_with('−') {
                    p.success()
                } else {
                    p.spec.status.warning.ink
                }),
                _ => Cell::text(v),
            }
        },
        |_, _, _, _| {},
    )
}
pub(super) fn view(s: &Meridian, p: Paint, w: f32, cx: &Cx<Meridian>) -> El {
    let (stride, header) = match p.density {
        Density::Compact => (26., 30.),
        Density::Standard => (34., 36.),
        Density::Roomy => (42., 44.),
    };
    let header = header
        + if p.spec.bg_well.is_some() {
            2. * surface::WELL_INSET + 4.
        } else {
            0.
        };
    let trim = cx
        .layout_with("jobs-slot", move |r| (r[3] - header).max(0.) % stride)
        .unwrap_or_default();
    col()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .padding(18.)
        .gap(10.)
        .child(text("Checks  ·  7b3e8ad").font(p.strong()).color(p.text()))
        .child(
            SegmentedTrack::new("results")
                .label("11 passed, 1 pending")
                .height(5.)
                .segment("Passed", 11., p.success())
                .segment("Pending", 1., p.spec.status.warning.signal)
                .build(p),
        )
        .child(
            col()
                .key("jobs-slot")
                .w_full()
                .grow(1.)
                .min_h(0.)
                .pb(trim)
                .child(
                    table(s, p, w - 76., 0, &JOBS, ["Job", "Result", "Duration"])
                        .grow(1.)
                        .min_h(0.),
                ),
        )
        .child(p.section_label("RX 7900 XT   /   2560 × 1600   /   median of 500 frames"))
        .child(
            table(
                s,
                p,
                w - 76.,
                1,
                &BENCH,
                ["Benchmark", "main", "7b3e8ad", "Delta"],
            )
            .h(168.),
        )
}
