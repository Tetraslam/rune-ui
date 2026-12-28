//! The specimen app holds together: every view draws in every direction, the palette reaches
//! every direction, and the mail and runs behave as their views claim.

use rune::{Env, Runtime, Tx};
use rune_ui::{Density, DirectionTheme, ShellStyle};

use crate::data::{self, Mailbox, Outcome, RUNS};
use crate::state::{App, Dialog, RunFilter, Split, View, WINDOW};
use crate::{commands, frame};

const VIEWS: [View; 3] = [View::Mail(Mailbox::Inbox), View::Runs, View::Settings];

fn runtime(theme: DirectionTheme, dark: bool, view: View) -> Runtime<App> {
    let mut rt = Runtime::new(App::default(), frame::view, WINDOW, Env::new(dark, 2.0));
    rt.state.set_theme(theme);
    rt.state.dark = Some(dark);
    rt.state.specimen_palette = rt.state.specimen_palette.for_dark(dark);
    rt.state.view = view;
    rt
}

#[test]
fn every_direction_draws_light_and_dark_and_carries_every_view() {
    // Mail in both appearances, then the other two views in one appearance each: every
    // direction meets every view and both appearances.
    for theme in DirectionTheme::ALL {
        for (dark, view) in [(false, VIEWS[0]), (true, VIEWS[0]), (true, VIEWS[1]), (false, VIEWS[2])] {
            let mut rt = runtime(theme, dark, view);
            rt.frame(0.0);
            assert!(!rt.elements().is_empty(), "{theme:?} dark={dark} {view:?}");
        }
    }
}

#[test]
fn every_overlay_draws() {
    for theme in DirectionTheme::ALL {
        for dialog in [Dialog::Compose, Dialog::Shortcuts, Dialog::SignOut, Dialog::StopRun(0)] {
            let mut rt = runtime(theme, false, View::Runs);
            rt.state.dialog = Some(dialog);
            rt.frame(0.0);
            assert!(!rt.elements().is_empty(), "{theme:?} {dialog:?}");
        }
        let mut rt = runtime(theme, true, View::Mail(Mailbox::Inbox));
        rt.state.directions(&mut Tx::default());
        rt.state.reply_open = true;
        rt.frame(0.0);
        assert!(!rt.elements().is_empty(), "{theme:?} palette");
    }
}

#[test]
fn every_shell_and_density_draws() {
    for shell in ShellStyle::ALL {
        for density in Density::ALL {
            let mut rt = runtime(DirectionTheme::Studio, true, View::Mail(Mailbox::Inbox));
            rt.state.shell = shell;
            rt.state.density = density;
            rt.frame(0.0);
            assert!(!rt.elements().is_empty());
        }
    }
}

#[test]
fn the_palette_reaches_every_direction_and_stepping_wraps() {
    let mut s = App::default();
    let mut tx = Tx::default();
    for theme in DirectionTheme::ALL {
        commands::run(&mut s, &format!("theme:{}", theme.id()), &mut tx);
        assert_eq!(s.theme, theme);
        assert_eq!(s.shell, theme.recommended_shell());
    }
    let &last = DirectionTheme::ALL.last().expect("six directions");
    s.set_theme(last);
    s.step_theme(1);
    assert_eq!(s.theme, DirectionTheme::ALL[0]);
    s.step_theme(-1);
    assert_eq!(s.theme, last);
}

#[test]
fn every_specimen_palette_draws_in_its_own_appearance() {
    use rune_ui::SpecimenPalette;
    for palette in SpecimenPalette::ALL {
        let mut rt = runtime(DirectionTheme::Specimen, palette.dark(), View::Settings);
        rt.state.set_specimen_palette(palette);
        rt.frame(0.0);
        assert!(rt.presented("change-palette").is_some(), "{palette:?}");
        assert_eq!(rt.state.is_dark(), palette.dark());
        // Picking the other appearance has to change the palette, not just a flag it ignores.
        rt.click(if palette.dark() { "appearance-seg-0" } else { "appearance-seg-1" });
        rt.frame(0.1);
        assert_ne!(rt.state.is_dark(), palette.dark(), "{palette:?}");
    }
}

#[test]
fn splits_partition_the_inbox_and_search_narrows_it() {
    let mut s = App::default();
    let count = |s: &App| s.visible().len();
    s.split = Split::Everything;
    let all = count(&s);
    s.split = Split::People;
    let people = count(&s);
    s.split = Split::Notices;
    let notices = count(&s);
    assert_eq!(people + notices, all);
    assert!(notices >= 3 && people > notices);

    s.split = Split::Everything;
    s.search.edit = rune::TextEdit::new("bathymetry");
    assert_eq!(count(&s), 1);
    s.search.edit = rune::TextEdit::new("harbour master");
    assert_eq!(count(&s), 0);
}

#[test]
fn archiving_moves_a_thread_and_undo_brings_it_back() {
    let mut s = App::default();
    let mut tx = Tx::default();
    let before = s.count_in(Mailbox::Inbox);
    let unread = s.unread_in(Mailbox::Inbox);
    s.archive(&mut tx);
    assert_eq!(s.count_in(Mailbox::Inbox), before - 1);
    assert_eq!(s.unread_in(Mailbox::Inbox), unread - 1, "the first thread was unread");
    s.toast_action("undo-archive", &mut tx);
    assert_eq!(s.count_in(Mailbox::Inbox), before);

    s.toggle_read();
    let open = s.open_thread().map(|t| t.unread);
    s.toggle_read();
    assert_ne!(s.open_thread().map(|t| t.unread), open);
}

#[test]
fn a_new_message_needs_someone_to_go_to() {
    let mut s = App::default();
    let mut tx = Tx::default();
    s.start_compose(&mut tx);
    s.send_compose(&mut tx);
    assert_eq!(s.dialog, Some(Dialog::Compose), "it stays open until it has a recipient");
    assert!(s.compose.to_error.is_some());
    s.compose.to = rune::TextEdit::new("Elif Demir");
    s.send_compose(&mut tx);
    assert_eq!(s.dialog, None);
}

#[test]
fn run_filters_agree_with_the_figures() {
    let holds = |f: RunFilter| RUNS.iter().filter(|r| f.holds(r)).count();
    assert_eq!(holds(RunFilter::All), RUNS.len());
    assert!(RUNS.iter().filter(|r| RunFilter::Better.holds(r)).all(|r| r.rmse.is_some_and(|v| v < data::BASELINE_RMSE)));
    assert!(holds(RunFilter::Better) + holds(RunFilter::Worse) < RUNS.len(), "some runs match the baseline");
    assert_eq!(RUNS.iter().filter(|r| r.id == data::BASELINE).count(), 1);
}

#[test]
fn curves_fall_stop_short_while_running_and_climb_when_diverged() {
    for run in &RUNS {
        let curve = run.curve(48);
        assert!(curve.len() >= 2 && curve.len() <= 48, "{}", run.id);
        assert!(curve.iter().all(|v| v.is_finite()), "{}", run.id);
        match run.outcome {
            Outcome::Finished => {
                assert_eq!(curve.len(), 48);
                assert!(curve[47] < curve[0], "{} should improve", run.id);
            }
            Outcome::Running { .. } => assert!(curve.len() < 48, "{} is not done", run.id),
            Outcome::Diverged { .. } => assert!(curve[curve.len() - 1] > curve[curve.len() - 4], "{} should climb", run.id),
        }
    }
}

#[test]
fn the_gap_to_the_baseline_has_the_sign_of_the_final_figure() {
    for run in RUNS.iter().filter(|r| r.outcome == Outcome::Finished) {
        let gap = data::against_baseline(run, 48);
        let last = gap[gap.len() - 1];
        match run.delta() {
            Some(d) if d > 0.25 => assert!(last > 0.0, "{} ends above the baseline", run.id),
            Some(d) if d < -0.25 => assert!(last < 0.0, "{} ends below the baseline", run.id),
            _ => assert!(last.abs() < 0.4, "{} ends near the baseline", run.id),
        }
        assert!(gap.iter().all(|v| (data::GAP_RANGE.0..=data::GAP_RANGE.1).contains(v)));
    }
}

#[test]
fn figures_are_written_the_way_people_read_them() {
    assert_eq!(data::thousands(30_000), "30,000");
    assert_eq!(data::thousands(412), "412");
    assert_eq!(data::signed(Some(1.4)), "+1.4");
    assert_eq!(data::signed(Some(-0.5)), "\u{2212}0.5");
    assert_eq!(data::signed(Some(0.0)), "0.0");
    assert_eq!(data::signed(None), "\u{2013}");
    let groups = data::station_groups(&RUNS[1]).expect("a finished run has groups");
    let weighted = (groups[0].3 * 29.0 + groups[1].3 * 12.0) / 41.0;
    assert!((weighted - groups[2].3).abs() < 0.05, "the groups average to the total");
}

/// Geometry: every gutter in the window is one number, and rules meet squarely.
mod geometry {
    use super::*;
    use rune_ui::split_pane::{GUTTER, HIT_W, Seam};
    use rune_ui::{Paint, ShellStyle};

    fn settled(theme: DirectionTheme, shell: ShellStyle, view: View) -> Runtime<App> {
        let mut rt = runtime(theme, false, view);
        rt.state.shell = shell;
        rt.frame(1.0 / 60.0);
        rt.settle_all();
        rt.frame(3.0);
        rt
    }

    fn rects(rt: &Runtime<App>, key: &str) -> Vec<[f32; 4]> {
        rt.elements().into_iter().filter(|e| e.key.as_deref() == Some(key) && !e.exiting).map(|e| e.rect).collect()
    }

    fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
        *rects(rt, key).first().unwrap_or_else(|| panic!("no element keyed {key}"))
    }

    fn right(r: [f32; 4]) -> f32 {
        r[0] + r[2]
    }

    fn bottom(r: [f32; 4]) -> f32 {
        r[1] + r[3]
    }

    fn same(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn the_seam_takes_only_its_own_width_and_the_hit_area_lies_over_it() {
        for theme in DirectionTheme::ALL {
            for shell in ShellStyle::ALL {
                // Mail in every shell; the runs table in the shell the direction is drawn for.
                let views: &[View] =
                    if shell == theme.recommended_shell() { &[View::Mail(Mailbox::Inbox), View::Runs] } else { &[View::Mail(Mailbox::Inbox)] };
                for &view in views {
                    let rt = settled(theme, shell, view);
                    let p = Paint::themed(theme, false, rt.state.density, 2.0);
                    let seam = Seam::of(p);
                    let case = format!("{} {shell:?} {view:?}", theme.id());
                    let (primary, detail) = (rect(&rt, "split-primary"), rect(&rt, "split-detail"));
                    assert!(same(right(primary) + seam.width(), detail[0]), "{case}: panes meet at the seam, {primary:?} {detail:?}");
                    assert!(same(primary[1], detail[1]) && same(primary[3], detail[3]), "{case}: panes share top and height");
                    let hit = rect(&rt, "split-divider");
                    let centre = right(primary) + seam.width() / 2.0;
                    assert!(same(hit[0] + HIT_W / 2.0, centre), "{case}: hit area centred on the seam, {hit:?} vs {centre}");
                    assert!(same(hit[2], HIT_W) && same(hit[3], primary[3]), "{case}: hit area runs the seam's height");
                    if let Seam::Rule(w) = seam {
                        let rule = rect(&rt, "split-rule");
                        assert!(same(rule[0], right(primary)) && same(rule[2], w), "{case}: the rule fills the seam");
                        assert!(same(rule[1], primary[1]) && same(rule[3], primary[3]), "{case}: the rule runs top to bottom");
                    }
                }
            }
        }
    }

    #[test]
    fn a_narrow_window_squeezes_the_reader_before_the_list() {
        use rune_ui::split_pane::PRIMARY_MIN;
        for theme in DirectionTheme::ALL {
            let mut rt = Runtime::new(App::default(), frame::view, (940.0, 560.0), Env::new(false, 2.0));
            rt.state.set_theme(theme);
            rt.frame(1.0 / 60.0);
            rt.settle_all();
            rt.frame(3.0);
            let p = Paint::themed(theme, false, rt.state.density, 2.0);
            let seam = Seam::of(p);
            let (primary, detail) = (rect(&rt, "split-primary"), rect(&rt, "split-detail"));
            assert!(primary[2] >= PRIMARY_MIN - 0.01, "{}: the list keeps {PRIMARY_MIN}, has {}", theme.id(), primary[2]);
            assert!(detail[2] < rt.state.reader.width, "{}: the reader gave way", theme.id());
            let hit = rect(&rt, "split-divider");
            assert!(same(hit[0] + HIT_W / 2.0, right(primary) + seam.width() / 2.0), "{}: the hit area stays on the seam", theme.id());
        }
    }

    #[test]
    fn the_toolbar_rule_meets_the_seam_squarely() {
        for theme in DirectionTheme::ALL {
            let rt = settled(theme, theme.recommended_shell(), View::Mail(Mailbox::Inbox));
            let primary = rect(&rt, "split-primary");
            let under_toolbar = rects(&rt, "divider").into_iter().find(|r| r[0] >= primary[0] - 0.01 && right(*r) <= right(primary) + 0.01);
            let rule = under_toolbar.unwrap_or_else(|| panic!("{}: no rule under the toolbar", theme.id()));
            assert!(same(rule[0], primary[0]), "{}: the toolbar rule starts at the pane's edge", theme.id());
            assert!(same(right(rule), right(primary)), "{}: the toolbar rule runs to the seam, {rule:?} {primary:?}", theme.id());
        }
    }

    #[test]
    fn a_floating_panel_stands_one_gutter_in_on_every_side() {
        for theme in DirectionTheme::ALL {
            let rt = settled(theme, ShellStyle::FloatingPanel, View::Mail(Mailbox::Inbox));
            let (panel, sidebar) = (rect(&rt, "panel"), rect(&rt, "sidebar"));
            let gaps = [panel[0] - right(sidebar), WINDOW.0 - right(panel), panel[1], WINDOW.1 - bottom(panel)];
            assert!(gaps.iter().all(|g| same(*g, GUTTER)), "{}: panel gutters {gaps:?}", theme.id());
        }
    }
}

/// States: the pointer, the press and the keyboard, read off the runtime mid-flight.
mod interaction {
    use super::*;
    use rune::runtime::ElementInfo;
    use rune_ui::{MotionProfile, Paint, interact};

    fn settled(theme: DirectionTheme, view: View) -> Runtime<App> {
        let mut rt = runtime(theme, false, view);
        rt.frame(1.0 / 60.0);
        rt.settle_all();
        rt.frame(1.0);
        rt
    }

    fn info(rt: &Runtime<App>, key: &str) -> ElementInfo {
        rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key) && !e.exiting).unwrap_or_else(|| panic!("no element keyed {key}"))
    }

    /// The hover shapes drawn under the row keyed `row`.
    fn hover_shapes(rt: &Runtime<App>, row: &str) -> Vec<ElementInfo> {
        rt.elements()
            .into_iter()
            .filter(|e| e.path.contains(row) && e.key.as_deref().is_some_and(|k| if rt.state.theme == DirectionTheme::Dither { k == "curtain" } else { k.starts_with("hover-") }))
            .collect()
    }

    fn centre(r: [f32; 4]) -> (f32, f32) {
        (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
    }

    /// The second row of the inbox: not the selected one.
    const ROW: &str = "row-rack";

    #[test]
    fn a_hovered_row_echoes_the_selection_and_still_takes_the_press() {
        for theme in DirectionTheme::ALL {
            let mut rt = settled(theme, View::Mail(Mailbox::Inbox));
            let p = Paint::themed(theme, false, rt.state.density, 2.0);
            let id = theme.id();
            let rest = hover_shapes(&rt, ROW);
            assert!(!rest.is_empty(), "{id}: an unselected row carries its hover shapes");
            assert!(rest.iter().all(|e| e.opacity < 0.01), "{id}: at rest they are not seen");

            let (x, y) = centre(info(&rt, ROW).rect);
            rt.pointer_move(x, y);
            rt.frame(1.3);
            rt.frame(1.6);
            let lit = hover_shapes(&rt, ROW);
            assert!(lit.iter().all(|e| e.opacity > 0.1), "{id}: under the pointer they show, {:?}", lit.iter().map(|e| e.opacity).collect::<Vec<_>>());
            // The selected row is not dressed for hover at all.
            assert!(hover_shapes(&rt, "row-skill").is_empty(), "{id}: the selected row has no hover");

            // The runtime reports where a state is headed; the decay itself is held by
            // `interact::hover_curves` and looked at in the captured frames (scripts/render.sh).
            let (_, leave) = interact::hover_curves(p);
            assert_eq!(leave == rune::Anim::INSTANT, p.spec.motion == MotionProfile::Instant, "{id}: only a direction that cuts drops a hover at once");
            rt.pointer_move(4.0, 790.0);
            rt.frame(1.6 + 1.0 / 60.0);
            rt.frame(3.0);
            assert!(hover_shapes(&rt, ROW).iter().all(|e| e.opacity < 0.01), "{id}: and gone once it has decayed");
            // The shapes lie under the row's copy and never take its press.
            rt.click(ROW);
            rt.frame(3.1);
            assert_eq!(rt.state.list.selected, 1, "{id}: a press on a hovered row still selects it");
        }
    }

    #[test]
    fn a_pressed_button_gives_the_way_its_material_gives() {
        use rune_ui::SurfaceStyle;
        for theme in DirectionTheme::ALL {
            let mut rt = settled(theme, View::Settings);
            let p = Paint::themed(theme, false, rt.state.density, 2.0);
            let (x, y) = centre(info(&rt, "change-direction").rect);
            rt.pointer_move(x, y);
            rt.frame(1.1);
            rt.pointer_down(x, y);
            rt.frame(1.1 + 1.0 / 60.0);
            rt.frame(1.6);
            let held = info(&rt, "change-direction");
            let squeezes = !matches!(p.spec.surface_style, SurfaceStyle::HardOffset)
                && p.spec.motion != MotionProfile::Instant;
            if squeezes {
                assert!(held.scale < 0.985, "{}: a studio control squeezes under the press, scale {}", theme.id(), held.scale);
            } else {
                assert!((held.scale - 1.0).abs() < 0.001, "{}: a hard control does not squeeze, scale {}", theme.id(), held.scale);
            }
            rt.pointer_up(x, y);
            rt.frame(3.0);
            assert!((info(&rt, "change-direction").scale - 1.0).abs() < 0.001, "{}: it comes back whole", theme.id());
        }
    }

    #[test]
    fn underlay_stretches_and_reverses_without_moving_the_labels() {
        for hz in [60, 120, 144] {
            let mut rt = settled(DirectionTheme::Studio, View::Mail(Mailbox::Inbox));
            let dt = 1.0 / f64::from(hz);
            let labels = ["tab-people", "tab-notices", "tab-everything"];
            let anchors = labels.map(|key| info(&rt, key).rect);
            let old = info(&rt, "tab-underlay").rect;
            rt.click("tab-everything");
            for _ in 0..hz / 20 {
                rt.frame(dt);
                assert_eq!(labels.map(|key| info(&rt, key).rect), anchors);
            }
            let mid = info(&rt, "tab-underlay");
            assert!(mid.rect[0] > old[0] && mid.rect[0] < mid.target[0], "{old:?} -> {:?}", mid.rect);
            assert!(mid.rect[2] > old[2].max(mid.target[2]), "no stretch: {:?}", mid.rect);
            rt.state.split = Split::People;
            rt.invalidate();
            rt.frame(0.);
            let turn = info(&rt, "tab-underlay").rect;
            assert!((turn[0] - mid.rect[0]).abs() < 1., "{turn:?} vs {:?}", mid.rect);
            rt.frame(1.);
            assert_eq!(info(&rt, "tab-underlay").rect, old);
            let from = info(&rt, "mail-cursor").rect;
            rt.click("row-rack");
            for _ in 0..hz / 20 {
                rt.frame(dt);
            }
            let row = info(&rt, "mail-cursor");
            assert!(
                row.rect[1] > from[1] && row.rect[1] < row.target[1] && row.rect[3] > from[3],
                "{from:?} -> {:?} -> {:?}",
                row.rect,
                row.target
            );
        }
    }

    #[test]
    fn reply_keeps_its_bottom_rail_and_reader_gap_on_both_legs() {
        let mut rt = settled(DirectionTheme::Studio, View::Mail(Mailbox::Inbox));
        let bottom = |r: [f32; 4]| r[1] + r[3];
        let slot = info(&rt, "reply-slot").rect;
        let gap = slot[1] - bottom(info(&rt, "reader-scroll").rect);
        for open in [true, false] {
            rt.state.reply_open = open;
            rt.invalidate();
            let mut last = info(&rt, "reply-slot").rect;
            for _ in 0..72 {
                rt.frame(1. / 120.);
                let now = info(&rt, "reply-slot").rect;
                let reader = info(&rt, "reader-scroll").rect;
                assert!((bottom(now) - bottom(slot)).abs() <= 1., "{slot:?} -> {now:?}");
                assert!((now[1] - bottom(reader) - gap).abs() <= 1., "gap {gap}, {now:?} vs {reader:?}");
                assert!((now[3] - last[3]).abs() < 14., "jump {last:?} -> {now:?}");
                last = now;
            }
            assert_eq!(last[3] > 100., open);
        }
    }

    #[test]
    fn toast_ink_is_opaque_in_both_directions() {
        let mut rt = settled(DirectionTheme::Studio, View::Mail(Mailbox::Inbox));
        let mut tx = Tx::default();
        let id = rt.state.toasts.push(rune_ui::Toast::new("Archived").persistent(), &mut tx);
        let key = rune_ui::toast::toast_key(id);
        for exit in [false, true] {
            if exit {
                rt.state.toasts.dismiss(Some(id), &mut tx);
            }
            rt.invalidate();
            let mut traveling = false;
            for _ in 0..72 {
                rt.frame(1. / 120.);
                if let Some(card) = rt.elements().into_iter().find(|e| e.key.as_ref() == Some(&key) && e.rect[1] < WINDOW.1) {
                    assert!(card.opacity > 0.999 && card.fill.a > 0.999, "exit {exit}: {:?} at {}", card.rect, card.opacity);
                    traveling |= card.rect[1] > WINDOW.1 - 30.;
                }
            }
            assert!(traveling, "no travel on exit={exit}");
        }
    }

    #[test]
    fn tab_underlays_stay_in_place_in_the_paint_order_and_respect_cuts() {
        for theme in DirectionTheme::ALL {
            let mut rt = settled(theme, View::Mail(Mailbox::Inbox));
            let p = Paint::themed(theme, false, rt.state.density, 2.0);
            rt.state.split = Split::Notices;
            rt.invalidate();
            rt.frame(1. / 120.);
            for e in rt.elements().into_iter().filter(|e| e.path.contains("splits")) {
                assert!(!e.flying, "{}: overpaint by {}", theme.id(), e.path);
                if e.key.as_deref() == Some("tab-underlay") && !rune_ui::ornament::glides(p) {
                    assert_eq!(e.rect, e.target, "{}: cut", theme.id());
                }
            }
            rt.frame(4.0);
            assert!(!rt.elements().into_iter().any(|e| e.flying), "{}: nothing is still in flight", theme.id());
        }
    }

    #[test]
    fn tab_moves_a_visible_ring_through_the_window() {
        use rune::{Key, KeyEvent, Mods};
        for theme in DirectionTheme::ALL {
            let mut rt = settled(theme, View::Settings);
            let mut seen = Vec::new();
            for step in 0..6 {
                rt.key(KeyEvent { key: Key::Tab, mods: Mods::default() });
                rt.frame(1.1 + step as f64 * 0.1);
                let focused: Vec<String> = rt.elements().into_iter().filter(|e| e.focused && e.focus_visible).filter_map(|e| e.key).collect();
                assert!(!focused.is_empty(), "{}: Tab {step} lands on something with a visible ring", theme.id());
                seen.push(focused.join("/"));
            }
            seen.dedup();
            assert!(seen.len() >= 5, "{}: each Tab moves on, {seen:?}", theme.id());
        }
    }

    #[test]
    fn a_dialog_arrives_over_time_and_leaves_nothing_behind() {
        for theme in DirectionTheme::ALL {
            let mut rt = settled(theme, View::Runs);
            let p = Paint::themed(theme, false, rt.state.density, 2.0);
            rt.update(|s, _| s.dialog = Some(Dialog::StopRun(0)));
            rt.frame(1.0 + 1.0 / 60.0);
            rt.frame(1.0 + 3.0 / 60.0);
            let arriving = info(&rt, "stop-run-dialog");
            if p.spec.motion == MotionProfile::Instant {
                assert!(arriving.layer_opacity > 0.99, "{}: a direction that cuts shows the sheet at once", theme.id());
            }
            rt.frame(3.0);
            assert!(info(&rt, "stop-run-dialog").layer_opacity > 0.99, "{}: it lands whole", theme.id());
            rt.update(|s, _| s.dialog = None);
            rt.frame(3.0 + 1.0 / 60.0);
            rt.frame(6.0);
            assert!(rt.elements().into_iter().all(|e| e.key.as_deref() != Some("stop-run-dialog")), "{}: and leaves", theme.id());
        }
    }
}

fn live() -> Runtime<App> {
    let mut rt = crate::app().headless_runtime(WINDOW, Env::new(false, 2.0));
    rt.frame(0.);
    rt
}

fn press(rt: &mut Runtime<App>, key: rune::Key) {
    rt.key(rune::KeyEvent { key, mods: rune::Mods::NONE });
    rt.frame(1. / 120.);
}

#[test]
fn tabs_move_focus_and_selection_together() {
    let mut rt = live();
    rt.update(|_, tx| tx.focus("tab-people", true));
    rt.frame(0.);
    for (key, split) in [(rune::Key::Right, Split::Notices), (rune::Key::Right, Split::Everything), (rune::Key::Left, Split::Notices)] {
        press(&mut rt, key);
        assert_eq!(rt.state.split, split);
        assert_eq!(rt.presented_focus_key(), Some(format!("tab-{}", split.key()).as_str()));
    }
}

#[test]
fn closing_overlays_returns_focus_to_live_controls() {
    for (dialog, view, expected) in [
        (Dialog::Compose, VIEWS[0], "compose"),
        (Dialog::Shortcuts, VIEWS[0], "direction-switcher"),
        (Dialog::Shortcuts, View::Settings, "all-shortcuts"),
        (Dialog::SignOut, View::Settings, "sign-out-button"),
        (Dialog::StopRun(0), View::Runs, "stop-run"),
    ] {
        let mut rt = live();
        rt.update(|s, _| { s.go(view); s.select_run(0); });
        rt.frame(1.);
        rt.update(|s, _| s.open_dialog(dialog));
        rt.frame(0.01);
        press(&mut rt, rune::Key::Escape);
        rt.frame(1.);
        assert_eq!(rt.presented_focus_key(), Some(expected), "{dialog:?}");
        assert!(rt.state.dialog.is_none());
    }
    let mut rt = live();
    press(&mut rt, rune::Key::Command('k'));
    press(&mut rt, rune::Key::Escape);
    rt.frame(1.);
    assert_eq!(rt.presented_focus_key(), Some("direction-switcher"));
    rt.click("compose");
    rt.frame(0.01);
    rt.frame(1.);
    rt.click("dialog-cancel");
    rt.frame(0.01);
    rt.frame(1.);
    assert_eq!(rt.presented_focus_key(), Some("compose"));
}

#[test]
fn search_keeps_only_visible_picks() {
    let mut rt = live();
    rt.update(|s, _| { s.list.toggle_pick(0, "skill"); s.list.toggle_pick(1, "rack"); });
    rt.frame(0.01);
    press(&mut rt, rune::Key::Text("/".into()));
    rt.paste("bathymetry");
    rt.frame(0.01);
    assert_eq!(rt.state.list.picked, ["skill".into()].into());
    assert_eq!(rt.state.list.anchor, None);
    rt.paste("zzzz");
    rt.frame(0.01);
    assert!(rt.state.list.picked.is_empty());
}

#[test]
fn close_uses_a_live_fallback_when_the_trigger_disappears() {
    let mut rt = live();
    rt.update(|s, _| { s.go(View::Runs); s.select_run(0); });
    rt.frame(1.);
    rt.click("stop-run");
    rt.frame(0.01);
    rt.frame(1.);
    rt.click("confirm-stop");
    rt.frame(0.01);
    rt.frame(1.);
    assert_eq!(rt.presented_focus_key(), Some("copy-run"));

    let mut rt = crate::app().headless_runtime((640., 620.), Env::new(false, 2.0));
    rt.frame(0.);
    press(&mut rt, rune::Key::Text("c".into()));
    press(&mut rt, rune::Key::Escape);
    rt.frame(1.);
    assert_eq!(rt.presented_focus_key(), Some("search"));
}

#[test]
fn filtered_table_and_report_share_run_identity() {
    let mut rt = live();
    rt.update(|s, _| s.go(View::Runs));
    rt.frame(1.);
    rt.click("tab-better");
    rt.frame(0.1);
    assert_eq!(rt.state.run_filter, RunFilter::Better);
    let visible = rt.state.visible_runs();
    assert_eq!(rt.state.run, visible[0]);
    assert_eq!(rt.state.run_table.cursor(), Some(RUNS[visible[0]].id));
    rt.click(RUNS[visible[1]].id);
    rt.frame(0.1);
    assert_eq!(rt.state.run, visible[1]);
    assert_eq!(rt.state.run_table.cursor(), Some(RUNS[visible[1]].id));
    press(&mut rt, rune::Key::Down);
    assert_eq!(rt.state.run, visible[2]);
    assert_eq!(rt.state.run_table.cursor(), Some(RUNS[visible[2]].id));
}

#[test]
fn palette_focus_lands_on_the_editor_and_typing_filters() {
    let mut rt = live();
    press(&mut rt, rune::Key::Command('k'));
    assert_eq!(rt.presented_focus_key(), Some("palette-search"));
    rt.paste("archive");
    rt.frame(0.01);
    assert_eq!(rt.state.palette.query().text, "archive");
    let search = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("palette-search")).unwrap();
    assert!(search.rect[3] >= 24.);
}

#[test]
fn workspace_shortcuts_preserve_view_commands_and_modal_ownership() {
    let mut rt = live();
    press(&mut rt, rune::Key::Command('a'));
    assert_eq!(rt.state.list.picked.len(), rt.state.visible().len());
    press(&mut rt, rune::Key::Text("?".into()));
    let theme = rt.state.theme;
    rt.key(rune::KeyEvent {
        key: rune::Key::Command(']'),
        mods: rune::Mods { alt: true, ..rune::Mods::NONE },
    });
    rt.frame(0.01);
    assert_ne!(theme, rt.state.theme);
    assert!(rt.state.layers.hit("dialog").is_some());
    press(&mut rt, rune::Key::Escape);
    assert!(rt.state.layers.hit("dialog").is_none());
    assert!(rt.state.dialog.is_none());
}

#[test]
fn keyboard_tab_cycles_inbox_without_visiting_chrome() {
    use rune::{Key, KeyEvent, Mods};
    let mut rt = live();
    for (shift, split) in [(false, Split::Notices), (false, Split::Everything), (false, Split::People), (true, Split::Everything)] {
        rt.key(KeyEvent { key: Key::Tab, mods: Mods { shift, ..Mods::NONE } });
        rt.frame(0.01);
        assert_eq!(rt.state.split, split);
        assert_eq!(rt.presented_focus_key(), Some(format!("tab-{}", split.key()).as_str()));
    }
    press(&mut rt, Key::Text("c".into()));
    press(&mut rt, Key::Tab);
    assert_eq!(rt.state.split, Split::Everything);
    assert_eq!(rt.presented_focus_key(), Some("compose-subject-input"));
}

#[test]
fn keyboard_mail_escape_returns_to_thread_and_keeps_reply() {
    use rune::Key;
    let mut rt = live();
    for trigger in ["r", "/"] {
        press(&mut rt, Key::Text(trigger.into()));
        press(&mut rt, Key::Text("j".into()));
        if trigger == "r" { assert_eq!(rt.state.composer.body.text, "j"); }
        else { assert_eq!(rt.state.search.query(), "j"); }
        press(&mut rt, Key::Escape);
        assert!(!rt.state.is_typing());
        assert!(!rt.state.composer.body.focused && !rt.state.search.edit.focused);
        let row = format!("row-{}", rt.state.open_thread().unwrap().id);
        assert_eq!(rt.presented_focus_key(), Some(row.as_str()));
        let before = rt.state.list.selected;
        press(&mut rt, Key::Text("j".into()));
        assert_eq!(rt.state.list.selected, before + 1);
        assert_eq!(rt.state.composer.body.text, "j");
    }
}

#[test]
fn keyboard_settings_walk_search_and_toggle() {
    use rune::Key;
    let mut rt = live();
    rt.update(|s, _| { s.set_theme(DirectionTheme::Studio); s.dark = Some(false); s.go(View::Settings); });
    rt.frame(1.);
    let ch = |t: &str| Key::Text(t.into());
    press(&mut rt, Key::Down);
    assert_eq!(rt.presented_focus_key(), Some("change-direction"));
    press(&mut rt, ch("j"));
    assert_eq!(rt.presented_focus_key(), Some("appearance-seg-0"));
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.dark, Some(true));
    press(&mut rt, Key::Down);
    let density = rt.state.density;
    press(&mut rt, ch("l"));
    assert_ne!(rt.state.density, density);
    press(&mut rt, Key::Down);
    let shell = rt.state.shell;
    press(&mut rt, Key::Left);
    assert_ne!(rt.state.shell, shell);
    press(&mut rt, Key::Down);
    assert_eq!(rt.presented_focus_key(), Some("switch"));
    press(&mut rt, ch(" "));
    assert!(!rt.state.settings.snippets);
    press(&mut rt, ch("/"));
    rt.paste("quiet");
    rt.frame(0.01);
    assert_eq!(rt.state.settings.nav.search.query().text, "quiet");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.presented_focus_key(), Some("switch"));
    press(&mut rt, Key::Enter);
    assert!(rt.state.settings.quiet_hours);
    press(&mut rt, ch("/"));
    press(&mut rt, ch("k"));
    assert_eq!(rt.state.settings.nav.search.query().text, "k");
    press(&mut rt, Key::Escape);
    assert!(!rt.state.settings.nav.search.is_active());
    press(&mut rt, ch("k"));
    press(&mut rt, ch(" "));
    assert!(!rt.state.settings.notify_runs);
}

#[test]
fn keyboard_settings_picker_recorders_and_account() {
    use rune::Key;
    for theme in DirectionTheme::ALL {
        let mut rt = live();
        rt.update(|s, _| { s.set_theme(theme); s.go(View::Settings); });
        rt.frame(1.);
        let jump = |rt: &mut Runtime<App>, query: &str| {
            press(rt, Key::Text("/".into()));
            rt.paste(query);
            rt.frame(0.01);
            press(rt, Key::Enter);
        };
        if theme == DirectionTheme::Specimen {
            press(&mut rt, Key::Down);
            press(&mut rt, Key::Down);
            assert_eq!(rt.presented_focus_key(), Some("change-palette"));
            let old = rt.state.specimen_palette;
            press(&mut rt, Key::Right);
            assert_ne!(rt.state.specimen_palette, old);
        }
        jump(&mut rt, "mark a thread read");
        assert_eq!(rt.presented_focus_key(), Some("mark-read-trigger"), "{theme:?}");
        press(&mut rt, Key::Enter);
        assert!(rt.state.settings.mark_read_picker.is_open());
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.settings.mark_read, 1);
        jump(&mut rt, "all shortcuts");
        assert_eq!(rt.presented_focus_key(), Some("all-shortcuts"));
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.dialog, Some(Dialog::Shortcuts), "{theme:?}");
        press(&mut rt, Key::Escape);
        rt.frame(1.);
        press(&mut rt, Key::Down);
        assert_eq!(rt.presented_focus_key(), Some("rec-palette"));
        press(&mut rt, Key::Enter);
        assert!(rt.state.settings.palette_key.is_recording());
        rt.physical_input(rune::PhysicalInput::Key {
            key: rune::PhysicalKeyCode::Escape, mods: rune::Mods::NONE, pressed: true,
            repeat: false, text: None, consumed_mods: rune::Mods::NONE,
        });
        rt.frame(0.01);
        assert!(!rt.state.settings.palette_key.is_recording());
        press(&mut rt, Key::Down);
        assert_eq!(rt.presented_focus_key(), Some("rec-compose"));
        press(&mut rt, Key::Down);
        assert_eq!(rt.presented_focus_key(), Some("reveal"));
        press(&mut rt, Key::Text(" ".into()));
        assert!(rt.state.token_shown);
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.dialog, Some(Dialog::SignOut));
    }
}

#[test]
fn hover_cursors_distinguish_search_text_and_controls() {
    use rune::Cursor;
    let mut rt = live();
    let hover = |rt: &mut Runtime<App>, key, expected| {
        rt.settle_all();
        rt.frame(0.01);
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_move(x, y);
        assert_eq!(rt.cursor(), expected, "{key}");
    };
    hover(&mut rt, "nav-settings", Cursor::Pointer);
    press(&mut rt, rune::Key::Text("/".into()));
    rt.paste("j");
    rt.frame(0.01);
    hover(&mut rt, "search-input", Cursor::Text);
    hover(&mut rt, "search-clear", Cursor::Pointer);
    press(&mut rt, rune::Key::Escape);
    press(&mut rt, rune::Key::Text(",".into()));
    hover(&mut rt, "switch", Cursor::Pointer);
}
