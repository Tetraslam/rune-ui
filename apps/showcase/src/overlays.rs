//! What opens over the window: the new-message sheet and the questions the app asks before it
//! does something that cannot be undone.

use rune::{El, Tx, col};
use rune_ui::{
    Button, ButtonTone, ModalPanel, ModalSheet, ModalWidth, Paint, ShortcutSheet, TextField, Toast, Tone, icons, surface,
};

use crate::data::{RUNS, thousands};
use crate::state::{App, Dialog, PRIMARY};

pub fn mount(s: &App, p: Paint, layer: &mut Vec<El>) {
    let Some(dialog) = s.dialog else { return };
    let panel = match dialog {
        Dialog::StopRun(index) => stop_run(p, index),
        Dialog::SignOut => sign_out(p),
        Dialog::Shortcuts => shortcuts(s, p),
        Dialog::Compose => compose(s, p),
    };
    ModalSheet::new("dialog", panel)
        // A sheet takes the whole window: nothing beside it stays lit while you write in it.
        .bounds(rune_ui::modal::ScrimBounds::Window)
        .on_close_tx(App::close_dialog)
        .shell(s.shell)
        .sidebar(&s.sidebar)
        .mount(p, layer);
}

fn cancel(p: Paint, label: &str) -> El {
    Button::new(label).key("dialog-cancel").on_press_tx(App::close_dialog).build(p)
}

fn stop_run(p: Paint, index: usize) -> El {
    let run = &RUNS[index.min(RUNS.len() - 1)];
    let done = match run.outcome {
        crate::data::Outcome::Running { step } => step,
        _ => run.steps,
    };
    ModalPanel::alert("stop-run-dialog", format!("Stop {}?", run.id), ModalWidth::Narrow)
        .icon(&icons::POWER, Tone::Danger)
        .description(format!(
            "It has done {} of {} steps. The last checkpoint is kept, so it can be resumed, but the nodes go back to the queue.",
            thousands(done),
            thousands(run.steps)
        ))
        .button(cancel(p, "Keep running"))
        .button(
            Button::new("Stop run")
                .key("confirm-stop")
                .tone(ButtonTone::Danger)
                .on_press(move |s: &mut App, tx: &mut Tx| {
                    s.stopped.push(index);
                    s.close_dialog(tx);
                    s.toast(Toast::new(format!("Stopped {}", RUNS[index].id)).description("Checkpoint kept at step 18,000."), tx);
                })
                .build(p),
        )
        .build(p)
}

fn sign_out(p: Paint) -> El {
    ModalPanel::alert("sign-out-dialog", "Sign out of Tidewater?", ModalWidth::Narrow)
        .description("Mail stops arriving on this machine. One draft stays here, unsent.")
        .button(cancel(p, "Cancel"))
        .button(
            Button::new("Sign out")
                .key("confirm-sign-out")
                .tone(ButtonTone::Primary)
                .on_press(|s: &mut App, tx: &mut Tx| {
                    s.close_dialog(tx);
                    s.toast(Toast::new("Signed out"), tx);
                })
                .build(p),
        )
        .build(p)
}

fn compose(s: &App, p: Paint) -> El {
    ModalPanel::new("compose-dialog", "New message", ModalWidth::Medium)
        .body(
            col()
                .key("compose-fields")
                .w_full()
                .px(p.m.row_px)
                .gap(12.0)
                .child(
                    TextField::new("compose-to", &s.compose.to, |s: &mut App| &mut s.compose.to)
                        .label("To")
                        .placeholder("Name or address")
                        .error(s.compose.to_error)
                        .build(p),
                )
                .child(TextField::new("compose-subject", &s.compose.subject, |s: &mut App| &mut s.compose.subject).label("Subject").build(p))
                .child(
                    rune_ui::Composer::new("compose-body", &s.compose.body, |s: &mut App| &mut s.compose.body)
                        .placeholder("Write your message")
                        .submit_label("Send")
                        .min_height(148.0)
                        .footer(false)
                        .on_submit(|s: &mut App, tx: &mut Tx| s.send_compose(tx))
                        .build(p),
                ),
        )
        .footer_lead(surface::mini_caps(p, "send-keys", &[PRIMARY, "\u{21b5}"], 18.0))
        .button(cancel(p, "Discard"))
        .button(
            Button::new("Send")
                .key("send-message")
                .tone(ButtonTone::Primary)
                .on_press(|s: &mut App, tx: &mut Tx| s.send_compose(tx))
                .build(p),
        )
        .build(p)
}

fn shortcuts(s: &App, p: Paint) -> El {
    ShortcutSheet::new("shortcuts-dialog", "Keys")
        .close_button_tx(App::close_dialog)
        .section("Anywhere", &[
            (&[PRIMARY, "K"], "Commands"),
            (&["["], "Previous theme"),
            (&["]"], "Next theme"),
            (&[PRIMARY, "Alt", "]"], "Next (global)"),
            (&["T"], "Light or dark"),
            (&[PRIMARY, "B"], "Toggle sidebar"),
            (&[","], "Settings"),
        ])
        .section("Mail", &[
            (&["J"], "Next thread"),
            (&["K"], "Previous thread"),
            (&["R"], "Reply"),
            (&["C"], "New message"),
            (&["E"], "Archive"),
            (&["U"], "Read or unread"),
            (&["/"], "Search"),
            (&["V"], "Toggle reader"),
        ])
        .from_registry(&s.commands, "Go to")
        .build(p)
}
