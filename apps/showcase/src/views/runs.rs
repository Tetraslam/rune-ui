//! Training runs: a table of figures beside the report on the one selected.

use rune::{Color, El, ScrollSpec, Tx, col, el, row, text};
use rune_ui::{
    Button, ButtonSize, ButtonTone, CopyButton, LineChart, Paint, Series, SplitPane, TabBar, TabItem, Toast, list,
    ornament, sparkline_about, surface, tabs,
};

use super::mail::TOOLBAR_H;
use crate::data::{self, BASELINE, BASELINE_RMSE, Outcome, RUNS, Run, signed, thousands};
use crate::state::{App, Dialog, RunFilter};

pub fn view(s: &App, p: Paint) -> El {
    SplitPane::new("runs-split", table(s, p), report(s, p), &s.report, |s: &mut App| &mut s.report).build(p)
}

/// Points in every validation curve.
const CURVE_N: usize = 48;
/// What every curve is scaled between, in centimetres.
const CURVE_RANGE: (f32, f32) = (6.0, 32.0);

/// Column widths: run, figure, difference, curve, when.
const COL_RUN: f32 = 132.0;
const COL_FIG: f32 = 50.0;
const COL_DELTA: f32 = 54.0;
/// Air between the figures and the gap line.
const CURVE_GAP: f32 = 20.0;
const COL_CURVE: f32 = 76.0;
const COL_WHEN: f32 = 86.0;

fn outcome_of(s: &App, index: usize) -> Outcome {
    let run = &RUNS[index];
    match run.outcome {
        // A run the reader stopped is finished where it stood.
        Outcome::Running { .. } if s.stopped.contains(&index) => Outcome::Finished,
        other => other,
    }
}

fn toolbar(s: &App, p: Paint) -> El {
    let items = RunFilter::ALL
        .into_iter()
        .map(|f| TabItem::new(f.key(), f.label()).count((0..RUNS.len()).filter(|&i| f.holds(&RUNS[i])).count()))
        .collect();
    let filters = TabBar::new("run-filters", items, s.run_filter.key())
        .on_pick(|s: &mut App, id: &str| {
            s.run_filter = RunFilter::from_key(id);
            if let Some(&first) = s.visible_runs().first() {
                s.run = first;
            }
        })
        .build(p);
    row()
        .key("runs-toolbar")
        .w_full()
        .h(TOOLBAR_H)
        .pl(list::text_rail(p) - tabs::STRIP_PAD - tabs::lead_inset(p))
        .pr(p.m.row_px)
        .gap(12.0)
        .center_y()
        .child(filters.grow(1.0).shrink().min_w(0.0))
}

/// The pane's edge inset and a row's inner padding, matching the kit's list rows.
fn insets(p: Paint) -> (f32, f32) {
    let rail = list::text_rail(p);
    let flush = p.m.radii.md == 0.0
        || matches!(
            p.spec.idiom.selection,
            rune_ui::Selection::Bar | rune_ui::Selection::Rules | rune_ui::Selection::Cursor
        );
    let mx = if flush { 0.0 } else { 6.0 };
    (mx, rail - mx)
}

fn head(s: &App, p: Paint) -> El {
    let (mx, lead) = insets(p);
    let label = |copy: &str| text(p.format_label(copy)).font(p.tabular(p.label())).color(p.label_ink()).truncate();
    let mut head = row()
        .key("runs-head")
        .w_full()
        .h(30.0)
        .pl(mx + lead)
        .pr(mx + p.m.row_px - mx)
        .center_y()
        .child(row().w(COL_RUN).child(label("Run")))
        .child(row().grow(1.0).shrink().min_w(0.0).child(label("What changed")))
        // Each header sits over its own column and is short enough for the widest face.
        // Every figure under its own heading: the error, how far it moved, and its history.
        .child(row().w(COL_FIG).justify_end().child(label("RMSE")))
        .child(row().w(COL_DELTA).justify_end().child(label("\u{394}")))
        .child(row().w(COL_CURVE + CURVE_GAP).justify_end().child(label("vs base")));
    if !s.report.open {
        head = head.child(row().w(COL_WHEN).justify_end().child(label("Started")));
    }
    head
}

fn table(s: &App, p: Paint) -> El {
    let visible = s.visible_runs();
    let mut rows = ornament::SelectionTrack::new(col().key("run-rows").w_full().pt(2.0).pb(10.0).instant_changes());
    for &i in &visible {
        if s.run == i {
            rows = rows.selection(p, "run-cursor", insets(p).0);
        }
        rows = rows.push(run_row(s, p, i));
    }
    col()
        .key("runs-table")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .child(toolbar(s, p))
        .child(p.divider())
        .child(head(s, p))
        .child(surface::well(rows.build().key("runs-scroll").scroll(ScrollSpec::default()).scroll_fade(surface::edge_fade(p)), p).grow(1.0).min_h(0.0))
}

fn run_row(s: &App, p: Paint, index: usize) -> El {
    let run = &RUNS[index];
    let on = s.run == index;
    let outcome = outcome_of(s, index);
    let knocked = on && ornament::selection_is_solid(p);
    let (on_ink, on_muted) = ornament::selected_inks(p);
    let ink = if on { on_ink } else { p.text() };
    let muted = if on { on_muted } else { p.muted() };
    let faint = if on { on_muted } else { p.faint() };
    let prose = if p.theme == rune_ui::DirectionTheme::EvangelionNerv { ink } else { muted };
    let (mx, lead) = insets(p);
    let figure = p.tabular(p.row_title());

    // The one mark in the table: a run that is training right now.
    let live = matches!(outcome, Outcome::Running { .. });
    let mark = if live {
        ornament::marker(p, if knocked { on_ink } else { p.success() }, true).w(18.0)
    } else {
        row().key("marker").w(18.0).h(16.0).a11y_hidden()
    };

    let figures = match outcome {
        Outcome::Running { step } => {
            let progress = step as f32 / run.steps.max(1) as f32;
            let signal = if knocked { on_ink } else { p.success() };
            row().w(COL_FIG + COL_DELTA).justify_end().center_y().gap(6.0)
                .child(el().w(42.0).h(3.0).fill(signal.alpha(0.18)).child(el().w(42.0 * progress).h_full().fill(signal)))
                .child(text(format!("{:.0}%", 100.0 * progress)).font(figure).color(signal).nowrap())
        }
        Outcome::Diverged { .. } => row()
            .w(COL_FIG + COL_DELTA)
            .justify_end()
            .child(text("diverged").font(p.row_title()).color(if knocked { on_ink } else { p.danger() }).nowrap()),
        Outcome::Finished => {
            let delta = run.delta();
            let moved = delta.is_some_and(|d| d.abs() >= 0.05);
            row()
                .w(COL_FIG + COL_DELTA)
                .child(row().w(COL_FIG).justify_end().child(
                    text(run.rmse.map_or_else(|| "–".to_owned(), |r| format!("{r:.1}"))).font(figure).color(ink).nowrap(),
                ))
                .child(row().w(COL_DELTA).justify_end().child(
                    text(signed(delta)).font(figure).color(if moved { muted } else { faint }).nowrap(),
                ))
        }
    };

    let curve_ink = match outcome {
        Outcome::Diverged { .. } if !knocked => p.danger(),
        _ => muted,
    };
    // The gap to the baseline across the schedule: above the rule is worse, below is better,
    // and where the line leaves it is when the change began to matter.
    let curve = sparkline_about(
        p,
        &data::against_baseline(run, CURVE_N),
        CURVE_N,
        data::GAP_RANGE,
        (COL_CURVE, 20.0),
        curve_ink,
        Some(0.0),
    );

    let radius = p.m.radii.md;
    let mut r = row().key(format!("run-{}", run.id)).h(list::row_height(p)).mx(mx).pl(lead - 18.0).pr(p.m.row_px - mx).center_y();
    r = if on {
        r
    } else {
        rune_ui::interact::hover_row(r, p, radius)
    };
    let name_font = if run.id == BASELINE || on { p.strong() } else { p.row_title() };
    r = r
        .role("row")
        .label(run.id)
        .on_press(move |s: &mut App| s.run = index)
        .child(mark)
        .child(row().w(COL_RUN).pr(12.0).child(text(run.id).font(name_font).color(ink).truncate()))
        .child(row().grow(1.0).shrink().min_w(0.0).pr(12.0).child(text(run.change).font(p.row_title()).color(prose).truncate().help(run.change)))
        .child(figures)
        .child(row().w(COL_CURVE + CURVE_GAP).justify_end().child(curve));
    if !s.report.open {
        r = r.child(row().w(COL_WHEN).justify_end().child(text(run.started).font(p.tabular(p.meta())).color(faint).nowrap()));
    }
    r
}

const REPORT_PX: f32 = 30.0;

fn report(s: &App, p: Paint) -> El {
    let index = s.run.min(RUNS.len() - 1);
    let run = &RUNS[index];
    let outcome = outcome_of(s, index);
    // A block pads what it holds, so a chart inside one is that much narrower.
    let inner = s.report.width - 2.0 * REPORT_PX - if surface::blocks(p) { 30.0 } else { 0.0 };

    let mut page = col().key("report-page").w_full().px(REPORT_PX).pt(26.0).pb(30.0);
    page = page.child(report_head(s, p, index, run, outcome));
    page = page.child(figures(p, run, outcome));
    page = page.child(section(p, "validation", "Validation RMSE by step, cm", chart(p, run, inner, s.sample)));
    if let Some(groups) = data::station_groups(run).filter(|_| outcome == Outcome::Finished) {
        page = page.child(section(p, "groups", "By station group", group_table(p, run, &groups)));
    }
    let diff = data::config_diff(run);
    if !diff.is_empty() {
        page = page.child(section(p, "config", &format!("Changed from {BASELINE}"), config(p, diff)));
    }
    col()
        .key("report")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .child(surface::well(
            page.key("report-scroll")
                .scroll(ScrollSpec::default())
                .scroll_fade(surface::edge_fade(p)),
            p,
        ).grow(1.0).min_h(0.0))
}

fn report_head(s: &App, p: Paint, index: usize, run: &Run, outcome: Outcome) -> El {
    let state = match outcome {
        Outcome::Running { step } => format!("Step {} of {}, {} so far", thousands(step), thousands(run.steps), run.wall),
        Outcome::Diverged { step } => format!("Stopped at step {}, after {}", thousands(step), run.wall),
        Outcome::Finished => format!("{} steps in {}", thousands(run.steps), run.wall),
    };
    let action = match outcome {
        Outcome::Running { .. } => Button::new("Stop run")
            .key("stop-run")
            .size(ButtonSize::Small)
            .tone(ButtonTone::Neutral)
            .on_press(move |s: &mut App| s.dialog = Some(Dialog::StopRun(index)))
            .build(p),
        _ => CopyButton::new("copy-run", run.id, &s.copy_run, |s: &mut App| &mut s.copy_run)
            .label("Copy ID")
            .on_copy(|s: &mut App, tx: &mut Tx| s.toast(Toast::new("Copied the run ID"), tx))
            .build(p),
    };
    col()
        .key("report-head")
        .w_full()
        .gap(8.0)
        .child(
            row()
                .key("title-row")
                .w_full()
                .gap(12.0)
                .items_start()
                .child(
                    // An identifier is case-sensitive: it is set as written, whatever the display face does.
                    text(run.id)
                        .key("run-title")
                        .role("heading")
                        .level(1)
                        .font(p.headline())
                        .color(p.text())
                        .wrap()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .selectable(true),
                )
                .child(action),
        )
        .child(if p.theme == rune_ui::DirectionTheme::EvangelionNerv {
            let (at, step) = match outcome {
                Outcome::Running { step } => (0, step),
                Outcome::Finished => (1, run.steps),
                Outcome::Diverged { step } => (2, step),
            };
            let status = rune_ui::SharedEdgeStrip {
                key: "run-status", labels: &["Training", "Finished", "Diverged"], active: Some(at),
            };
            let counter = rune_ui::SevenSeg { value: &step.to_string(), height: 28.0 }.build(p);
            col().key("run-state").gap(10.0).w_full()
                .child(status.readout(p))
                .child(row().w_full().center_y().gap(10.0)
                    .child(text(format!("Started {} · {}", run.started, run.wall)).font(p.description()).color(p.muted()).wrap().grow(1.0).min_w(0.0))
                    .child(text("STEP").font(p.label()).color(p.accent()))
                    .child(counter))
        } else if p.spec.idiom.catalogue {
            ornament::register(p, "run-state", &[("Started", run.started.to_owned()), ("Steps", thousands(run.steps)), ("Duration", run.wall.to_owned()), ("Against", BASELINE.to_owned())])
        } else {
            text(format!("Started {}. {state}.", run.started)).key("run-state").font(p.description()).color(p.muted()).wrap().w_full()
        })
        .child(text(data::note(run)).key("run-note").font(p.reading()).color(p.text()).wrap().w_full().pt(8.0).selectable(true))
}

/// The run in three figures, each over what it is.
fn figures(p: Paint, run: &Run, outcome: Outcome) -> El {
    let supporting = {
        let mut f = p.tabular(p.display());
        f.size = (f.size * 0.64).round();
        f.line_height = (f.line_height * 0.64).round();
        f
    };
    // The first figure is the finding; the others support it and are set smaller.
    let figure = |key: &str, value: String, unit: &str, caption: String, ink: Color| {
        let lead = matches!(key, "f-delta" | "f-progress" | "f-state");
        // In a tile of its own the finding is set as large as the tile allows.
        let finding = {
            let mut f = p.tabular(p.display());
            if surface::blocks(p) {
                f.size = (f.size * 1.9).round();
                f.line_height = (f.line_height * 1.9).round();
            }
            f
        };
        let mut value_row = row().gap(4.0).items_baseline().child(text(value).font(if lead { finding } else { supporting }).color(ink).nowrap());
        if !unit.is_empty() {
            value_row = value_row.child(text(unit.to_owned()).font(p.description()).color(p.muted()).nowrap());
        }
        col().key(key.to_owned()).grow(1.0).min_w(0.0).gap(2.0).justify_end().child(value_row).child(text(caption).font(p.meta()).color(p.faint()).truncate())
    };
    let cells = match outcome {
        Outcome::Running { step } => [
            figure("f-progress", format!("{:.0}%", 100.0 * step as f32 / run.steps as f32), "", "of the schedule".to_owned(), p.text()),
            figure("f-now", format!("{:.1}", run.curve(CURVE_N).last().copied().unwrap_or(0.0)), "cm", "validation now".to_owned(), p.text()),
            figure("f-left", "3 h 15 m".to_owned(), "", "left at this rate".to_owned(), p.text()),
        ],
        Outcome::Diverged { step } => [
            figure("f-state", "NaN".to_owned(), "", "loss at the fault".to_owned(), p.danger()),
            figure("f-step", thousands(step), "", "step it stopped on".to_owned(), p.text()),
            figure("f-last", "8.6".to_owned(), "cm", "last good validation".to_owned(), p.text()),
        ],
        Outcome::Finished => [
            figure("f-delta", signed(run.delta()), if run.delta().is_some() { "cm" } else { "" }, format!("against {BASELINE}"), p.text()),
            figure("f-rmse", run.rmse.map_or_else(|| "–".to_owned(), |r| format!("{r:.1}")), "cm", "72-hour RMSE".to_owned(), p.text()),
            // Where the change is: the station group that moved furthest.
            match data::station_groups(run).and_then(|g| g[..2].iter().copied().max_by(|a, b| (a.3 - a.2).abs().total_cmp(&(b.3 - b.2).abs()))) {
                Some((name, _, base, this)) => figure("f-where", signed(Some(this - base)), "cm", name.to_owned(), p.text()),
                None => figure("f-steps", thousands(run.steps), "", "steps".to_owned(), p.text()),
            },
        ],
    };
    if p.spec.idiom.chart == rune_ui::theme::ChartStyle::Cells {
        return row().key("figures").w_full().mt(18.0).border(1.0, p.spec.border_strong)
            .children(cells.into_iter().enumerate().map(|(i, cell)| {
                cell.w(0.0).px(10.0).py(12.0).fill(p.spec.bg_card)
                    .border_sides([0.0, 0.0, 0.0, if i > 0 { 1.0 } else { 0.0 }], p.spec.border_strong)
            }));
    }
    if surface::blocks(p) {
        // Three blocks of unequal span: the finding takes the room, the two that support it share the rest.
        let [lead, a, b] = cells;
        return row()
            .key("figures")
            .w_full()
            .gap(10.0)
            .mt(16.0)
            .items_stretch()
            .child(surface::block(lead, p, 0).grow(1.7))
            .child(col().grow(1.0).min_w(0.0).gap(10.0).child(surface::block(a, p, 1)).child(surface::block(b, p, 2)));
    }
    row()
        .key("figures")
        .w_full()
        .gap(16.0)
        .mt(22.0)
        .py(16.0)
        .border_sides([p.hair.max(0.5), 0.0, p.hair.max(0.5), 0.0], p.spec.border)
        .children(cells)
}

fn section(p: Paint, key: &str, title: &str, content: El) -> El {
    let body = col()
        .key(key.to_owned())
        .w_full()
        .gap(12.0)
        .child(row().w_full().child(ornament::section_label(p, "section-label", title, 2).grow(1.0).shrink().min_w(0.0)))
        .child(content);
    // Each section is a block of its own where the direction sets blocks.
    if surface::blocks(p) { surface::block(body, p, key.len()).mt(14.0) } else { body.pt(24.0) }
}

fn chart(p: Paint, run: &Run, width: f32, sample: Option<usize>) -> El {
    let base = RUNS.iter().find(|r| r.id == BASELINE);
    let lead_ink = match run.outcome {
        Outcome::Diverged { .. } => p.danger(),
        _ => p.text(),
    };
    let mut chart = LineChart::new("validation-chart", width, 148.0)
        .total(CURVE_N)
        .range(CURVE_RANGE.0, CURVE_RANGE.1)
        .y_ticks(&[10.0, 20.0, 30.0])
        .x_labels(&["0", "10k", "20k", "30k"])
        .description(format!("Validation error for {} against the baseline, falling as training goes on", run.id))
        .series(Series::new(run.id, run.curve(CURVE_N), lead_ink).lead());
    if let Some(base) = base.filter(|b| b.id != run.id) {
        chart = chart.series(Series::new(BASELINE, base.curve(CURVE_N), p.faint()));
    }
    chart.inspect(sample, |s: &mut App, i| s.sample = i).build(p)
}

fn group_table(p: Paint, run: &Run, groups: &[(&'static str, u32, f32, f32); 3]) -> El {
    let figure = p.tabular(p.row_title());
    let cell = |w: f32, el: El| row().w(w).justify_end().child(el);
    let head = |copy: &str| text(p.format_label(copy)).font(p.meta()).color(p.faint()).nowrap();
    let mut t = col().key("group-table").w_full().child(
        row()
            .key("group-head")
            .w_full()
            .h(24.0)
            .center_y()
            .child(row().grow(1.0).min_w(0.0).child(head("Group")))
            .child(cell(60.0, head("Gauges")))
            .child(cell(72.0, head("Base")))
            .child(cell(72.0, head("Run")))
            .child(cell(60.0, head("\u{394}"))),
    );
    for (i, (name, gauges, base, this)) in groups.iter().enumerate() {
        let total = i == groups.len() - 1;
        let delta = this - base;
        let weight = if total { p.strong() } else { p.row_title() };
        t = t.child(
            row()
                .key(format!("group-{i}"))
                .w_full()
                .h(30.0)
                .center_y()
                .border_sides([p.hair.max(0.5), 0.0, 0.0, 0.0], if total { p.spec.border_strong } else { p.spec.border })
                .child(row().grow(1.0).min_w(0.0).child(text(*name).font(weight).color(p.text()).truncate()))
                .child(cell(60.0, text(gauges.to_string()).font(figure).color(p.muted()).nowrap()))
                .child(cell(72.0, text(format!("{base:.1}")).font(figure).color(p.muted()).nowrap()))
                .child(cell(72.0, text(format!("{this:.1}")).font(p.tabular(weight)).color(p.text()).nowrap()))
                .child(cell(
                    60.0,
                    text(signed(Some(delta))).font(figure).color(if delta.abs() >= 0.05 { p.text() } else { p.faint() }).nowrap(),
                )),
        );
    }
    let _ = (run, BASELINE_RMSE);
    t
}

fn config(p: Paint, diff: &[(&'static str, &'static str, &'static str)]) -> El {
    let mono = p.mono();
    let mut block = col().key("config").w_full().gap(6.0);
    for (i, (key, from, to)) in diff.iter().enumerate() {
        block = block.child(
            row()
                .key(format!("cfg-{i}"))
                .w_full()
                .gap(10.0)
                .items_baseline()
                .child(row().w(168.0).shrink().child(text(*key).font(mono).color(p.text()).truncate()))
                .child(text(*from).font(mono).color(p.faint()).nowrap())
                .child(text("\u{2192}").font(mono).color(p.faint()).nowrap())
                .child(text(*to).font(mono).color(p.text()).truncate().grow(1.0).shrink().min_w(0.0)),
        );
    }
    el().key("config-wrap").w_full().child(block)
}
