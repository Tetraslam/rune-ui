//! What opens over the window: the new-message sheet and the questions the app asks before it
//! does something that cannot be undone.

use rune::{El, Tx, col, row, text};
use rune_ui::{
    Button, ButtonTone, ModalPanel, ModalSheet, ModalWidth, Paint, TextField, Toast, Tone, icons, surface,
};

use crate::data::{RUNS, thousands};
use crate::state::{App, Dialog, PRIMARY};

pub fn mount(s: &App, p: Paint, layer: &mut Vec<El>) {
    let Some(dialog) = s.dialog else { return };
    let (panel, focus_return) = match dialog {
        Dialog::StopRun(index) => (stop_run(p, index), "stop-run"),
        Dialog::SignOut => (sign_out(p), "sign-out-button"),
        Dialog::Shortcuts => (shortcuts(s, p), "all-shortcuts"),
        Dialog::Compose => (compose(s, p), "compose"),
    };
    ModalSheet::new("dialog", panel)
        // A sheet takes the whole window: nothing beside it stays lit while you write in it.
        .bounds(rune_ui::modal::ScrimBounds::Window)
        .on_close(|s: &mut App| s.dialog = None)
        .shell(s.shell)
        .sidebar(&s.sidebar)
        .focus_return(focus_return)
        .mount(p, layer);
}

fn cancel(p: Paint, label: &str) -> El {
    Button::new(label).key("dialog-cancel").on_press(|s: &mut App| s.dialog = None).build(p)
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
                    s.dialog = None;
                    s.stopped.push(index);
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
                    s.dialog = None;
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

/// A key or chord, and what it does.
type Binding = (&'static [&'static str], &'static str);

/// Every key the app answers to, in the order you would learn them.
pub const SHORTCUTS: [(&str, &[Binding]); 2] = [
    (
        "Anywhere",
        &[
            (&[PRIMARY, "K"], "Commands"),
            (&["["], "Previous direction"),
            (&["]"], "Next direction"),
            (&[PRIMARY, "Alt", "]"], "Next, with anything open"),
            (&["T"], "Light or dark"),
            (&[PRIMARY, "B"], "Hide the sidebar"),
            (&[","], "Settings"),
        ],
    ),
    (
        "Mail",
        &[
            (&["J"], "Next thread"),
            (&["K"], "Previous thread"),
            (&["R"], "Reply"),
            (&["C"], "New message"),
            (&["E"], "Archive"),
            (&["U"], "Read or unread"),
            (&["/"], "Search"),
            (&["V"], "Show or hide the reader"),
        ],
    ),
];

fn shortcuts(s: &App, p: Paint) -> El {
    let destinations: Vec<_> = s.chord.available(Default::default())
        .map(|cmd| (cmd.keycaps().into_iter().flatten().collect::<Vec<_>>(), cmd.label)).collect();
    let nav: Vec<_> = destinations.iter().map(|(caps, label)| (caps.as_slice(), *label)).collect();
    let mut body = row().key("shortcut-columns").w_full().px(p.m.row_px).gap(28.0).items_start();
    for (i, (title, keys)) in SHORTCUTS.iter().chain([&("Go to", nav.as_slice())]).enumerate() {
        let mut column = col().key(format!("group-{i}")).grow(1.0).min_w(0.0).gap(2.0).child(
            row().w_full().pb(6.0).child(rune_ui::ornament::section_label(p, "section-label", title, 3).grow(1.0).shrink().min_w(0.0)),
        );
        for (j, (caps, what)) in keys.iter().enumerate() {
            column = column.child(
                row()
                    .key(format!("key-{j}"))
                    .w_full()
                    .h(26.0)
                    .gap(8.0)
                    .center_y()
                    .child(text(*what).font(p.row_title()).color(p.text()).truncate().grow(1.0).shrink().min_w(0.0))
                    .child(surface::mini_caps(p, "caps", caps, 18.0)),
            );
        }
        body = body.child(column);
    }
    ModalPanel::new("shortcuts-dialog", "Keys", ModalWidth::Wide)
        .close_button(|s: &mut App| s.dialog = None)
        .body(body)
        .build(p)
}
