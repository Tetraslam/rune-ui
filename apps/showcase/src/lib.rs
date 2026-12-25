//! The rune-ui specimen: one small working app (a forecasting lab's mail, its training runs,
//! its settings) drawn in any direction, light or dark, at full size.

#![forbid(unsafe_code)]

mod commands;
mod data;
mod frame;
mod overlays;
mod state;
mod views;

use rune::{App as RuneApp, AppSpec, Chrome, Key, KeyEvent, Tx, WindowOptions};
use rune_ui::{ListKeyAction, dispatch_list_key, fonts};

pub use state::App;
use state::{Dialog, View, WINDOW};

/// The smallest window the three views still work in.
const MIN: (f32, f32) = (560.0, 480.0);

fn on_key(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // ModalSheet owns Escape so closing also clears the typed dialog payload.
    if (s.dialog.is_some() || s.palette.is_open()) && ev.key == Key::Escape {
        return false;
    }
    // Rune also delivers primary shortcuts as Command(c) without modifier bits.
    let primary;
    let shortcut = if let Key::Command(c) = ev.key {
        primary = KeyEvent { key: Key::Text(c.to_string()), mods: rune::Mods { cmd: true, ..ev.mods } };
        &primary
    } else { ev };
    let typing = s.is_typing() || s.view == View::Settings && tx.focused().is_some();
    if typing || shortcut.mods.cmd || shortcut.mods.ctrl || shortcut.mods.alt {
        s.commands.cancel();
    }
    let mut command = None;
    let focus = s.palette.is_open().then(|| s.view_focus());
    if s.workspace.handle_key::<App>(shortcut, typing, tx, || focus.unwrap_or_default(), |id, _| command = Some(id)) {
        if let Some(id) = command {
            commands::run(s, id, tx);
        }
        return true;
    }
    if s.palette.is_open() || s.dialog.is_some() {
        return false;
    }
    if s.reply_open && ev.key == Key::Escape {
        s.reply_open = false;
        return true;
    }
    if !typing
        && !ev.mods.cmd
        && !ev.mods.ctrl
        && !ev.mods.alt
        && let Key::Text(t) = &ev.key
    {
        match t.as_str() {
            "," => s.go(View::Settings),
            "?" => s.open_dialog(Dialog::Shortcuts),
            "c" => s.start_compose(tx),
            "/" if s.mailbox().is_some() => s.search.open_and_focus("search-input", tx),
            "v" if s.mailbox().is_some() => s.reader.toggle(),
            "v" if s.view == View::Runs => s.report.toggle(),
            "r" if s.open_thread().is_some() => s.open_reply(tx),
            "e" if s.mailbox().is_some() => s.archive(tx),
            "u" if s.mailbox().is_some() => s.toggle_read(),
            _ => return list_key(s, ev, tx),
        }
        return true;
    }
    list_key(s, ev, tx)
}

/// Moves the cursor in whichever list is showing.
fn list_key(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let Some(action) = dispatch_list_key(ev, s.is_typing()) else {
        return false;
    };
    match s.view {
        View::Mail(_) => {
            let visible = s.visible();
            let ids: Vec<String> = visible
                .iter()
                .map(|&i| s.threads[i].id.to_owned())
                .collect();
            let last = ids.len().saturating_sub(1);
            match action {
                ListKeyAction::Move(d) => s.list.move_by(d, ids.len()),
                ListKeyAction::Extend(d) => {
                    let next = (s.list.selected as isize + d).clamp(0, last as isize) as usize;
                    s.list.select_range_to(next, &ids);
                }
                ListKeyAction::JumpStart => s.list.jump(0, ids.len()),
                ListKeyAction::JumpEnd => s.list.jump(last, ids.len()),
                ListKeyAction::SelectAll => s.list.select_all(&ids),
                ListKeyAction::ClearSelection => s.list.clear_picked(),
                ListKeyAction::Open => s.reader.open = true,
            }
            s.reply_open = false;
            if let Some(id) = ids.get(s.list.selected) {
                tx.scroll_into_view_in("mail-scroll", format!("row-{id}"));
            }
            true
        }
        View::Runs => {
            let visible = s.visible_runs();
            let at = visible.iter().position(|&i| i == s.run).unwrap_or(0);
            let last = visible.len().saturating_sub(1);
            let next = match action {
                ListKeyAction::Move(d) | ListKeyAction::Extend(d) => {
                    (at as isize + d).clamp(0, last as isize) as usize
                }
                ListKeyAction::JumpStart => 0,
                ListKeyAction::JumpEnd => last,
                ListKeyAction::Open => {
                    s.report.open = true;
                    at
                }
                _ => at,
            };
            if let Some(&run) = visible.get(next) {
                s.select_run(run);
                s.run_table.reveal(data::RUNS[run].id, tx);
            }
            true
        }
        View::Settings => false,
    }
}

fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    s.workspace.tick(now, tx, &mut [])
}

pub fn spec() -> AppSpec<App> {
    AppSpec {
        min_size: Some(MIN),
        // Every scene starts from `RUNE_THEME`, `RUNE_DARK` and `RUNE_VIEW`; a scene only adds a state.
        scenes: &[
            ("view", |_| {}),
            ("list", |s| s.reader.open = false),
            ("reply", |s| {
                s.reply_open = true;
                s.composer = rune_ui::ComposerState::new(
                    "Agreed. I can have the channel mask ready by four, so the rebuild can run overnight.",
                );
            }),
            ("picked", |s| {
                let ids: Vec<String> = s
                    .visible()
                    .iter()
                    .map(|&i| s.threads[i].id.to_owned())
                    .collect();
                s.list.handle_click(1, &ids, false, true);
                s.list.handle_click(3, &ids, true, false);
            }),
            ("search-empty", |s| {
                s.search.open = true;
                s.search.edit = rune::TextEdit::new("harbour master");
            }),
            ("palette", |s| s.palette.open()),
            ("directions", |s| s.directions(&mut Tx::default())),
            ("compose", |s| {
                s.open_dialog(Dialog::Compose);
                s.compose.to = rune::TextEdit::new("Elif Demir");
                s.compose.subject = rune::TextEdit::new("Room for the surge talk");
                s.compose.body = rune_ui::ComposerState::new(
                    "Two o'clock works. Room 2 holds twelve, so tell me if you expect more and I'll ask for the seminar room instead.",
                );
            }),
            ("stop-run", |s| {
                s.view = View::Runs;
                s.select_run(0);
                s.open_dialog(Dialog::StopRun(0));
            }),
            ("running", |s| {
                s.view = View::Runs;
                s.select_run(0);
            }),
            ("diverged", |s| {
                s.view = View::Runs;
                s.select_run(2);
            }),
            ("shortcuts", |s| s.open_dialog(Dialog::Shortcuts)),
            ("toast", |s| {
                let mut tx = Tx::default();
                s.toasts.push(
                    rune_ui::Toast::new("Archived")
                        .action("undo-archive", "Undo")
                        .persistent(),
                    &mut tx,
                );
            }),
        ],
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("Rune UI", WINDOW, App::default, frame::view)
    }
}

pub fn app() -> RuneApp<App> {
    app_with_spec(spec())
}

/// Keep the same chrome and backend for instrumented headless views.
pub fn app_with_spec(spec: AppSpec<App>) -> RuneApp<App> {
    native_gpu(
        RuneApp::new(spec)
            .chrome(Chrome {
                full_size_content: true,
                traffic_lights: Some((25.0, 25.0)),
                drag_regions: true,
            })
            .window_options(WindowOptions::default().min_size(MIN).resizable(true)),
    )
}

#[cfg(target_os = "macos")]
fn native_gpu(app: RuneApp<App>) -> RuneApp<App> {
    app.gpu_backend(rune::GpuBackend::Metal)
}

#[cfg(not(target_os = "macos"))]
fn native_gpu(app: RuneApp<App>) -> RuneApp<App> {
    app
}

#[cfg(test)]
mod tests;
