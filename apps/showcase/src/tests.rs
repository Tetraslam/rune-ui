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
    rt.state.view = view;
    rt
}

#[test]
fn every_direction_draws_light_and_dark_and_carries_every_view() {
    // Mail in both appearances, then the other two views in one appearance each: every
    // direction meets every view, and every appearance, without drawing all 258 frames.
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
    for theme in [DirectionTheme::BraunFunctionalism, DirectionTheme::RetroWin95, DirectionTheme::Neobrutalism, DirectionTheme::GameBoyDmg] {
        for dialog in [Dialog::Compose, Dialog::Shortcuts, Dialog::SignOut, Dialog::StopRun(0)] {
            let mut rt = runtime(theme, false, View::Runs);
            rt.state.dialog = Some(dialog);
            rt.frame(0.0);
            assert!(!rt.elements().is_empty(), "{theme:?} {dialog:?}");
        }
        let mut rt = runtime(theme, true, View::Mail(Mailbox::Inbox));
        rt.state.palette.open();
        rt.state.palette.push_step(commands::theme_step(theme));
        rt.state.reply_open = true;
        rt.frame(0.0);
        assert!(!rt.elements().is_empty(), "{theme:?} palette");
    }
}

#[test]
fn every_shell_and_density_draws() {
    for shell in ShellStyle::ALL {
        for density in Density::ALL {
            let mut rt = runtime(DirectionTheme::WarmPaper, true, View::Mail(Mailbox::Inbox));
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
    let last = s.theme;
    s.step_theme(1);
    assert_eq!(s.theme, DirectionTheme::ALL[0]);
    s.step_theme(-1);
    assert_eq!(s.theme, last);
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
