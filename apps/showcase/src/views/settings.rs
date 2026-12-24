//! Settings: the controls a direction has to carry, each one changing something real.

use rune::{El, Tx};
use rune_ui::{
    Button, ButtonSize, ButtonTone, Density, FactRow, Paint, Picker, PickerOption, PickerStyle, RecorderLayout, Reserved,
    SecretRow, Segmented, SettingsRow, SettingsSection, ShellStyle, ShortcutRecorder, icons, page,
};

use crate::commands;
use crate::state::{APPEARANCES, App, Dialog, MARK_READ, MARK_READ_IDS};

pub fn view(s: &App, p: Paint, layer: &mut Vec<El>) -> El {
    page(p, "settings", [appearance(s, p), reading(s, p, layer), notifications(s, p), keys(s, p), account(s, p)])
}

/// One column width for every three-way choice on the page, so they stand on shared axes.
const SEGMENT_W: f32 = 92.0;

fn appearance(s: &App, p: Paint) -> El {
    let appearance = match s.dark {
        Some(false) => 0,
        Some(true) => 1,
        None => 2,
    };
    SettingsSection::new("appearance", "Appearance")
        .row(
            SettingsRow::new("direction", s.theme.label())
                .icon(&icons::PALETTE)
                .description(s.theme.summary())
                .control(
                    Button::new("Change")
                        .key("change-direction")
                        .size(ButtonSize::Small)
                        .on_press(|s: &mut App, tx: &mut Tx| {
                            s.palette.open();
                            s.palette.push_step(commands::theme_step(s.theme));
                            tx.instant();
                        })
                        .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("appearance-mode", "Appearance")
                .control(
                    Segmented::new("appearance-seg", &APPEARANCES, Some(appearance))
                        .fit()
                        .columns(SEGMENT_W)
                        .on_pick(|s: &mut App, i, tx| s.set_dark([Some(false), Some(true), None][i.min(2)], tx))
                        .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("density", "Density")
                .description("Rows stand 34, 38 or 42 points tall.")
                .control(
                    Segmented::new("density-seg", &Density::ALL.map(Density::label), Some(s.density.index()))
                        .fit()
                        .columns(SEGMENT_W)
                        .on_pick(|s: &mut App, i, tx| {
                            tx.instant();
                            s.density = Density::from_index(i);
                        })
                        .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("frame", "Window frame")
                .description("How the sidebar meets the page.")
                .control(
                    Segmented::new("frame-seg", &ShellStyle::ALL.map(ShellStyle::label), Some(s.shell.index()))
                        .fit()
                        .columns(SEGMENT_W)
                        .on_pick(|s: &mut App, i, _| s.shell = ShellStyle::from_index(i))
                        .build(p),
                )
                .build(p),
        )
        .build(p)
}

fn reading(s: &App, p: Paint, layer: &mut Vec<El>) -> El {
    let g = &s.settings;
    let options: Vec<PickerOption> = MARK_READ.iter().zip(MARK_READ_IDS).map(|(&label, id)| PickerOption::new(id, label)).collect();
    let mark_read = Picker::new("mark-read", &options, Some(MARK_READ_IDS[g.mark_read]), &g.mark_read_picker, |s: &mut App| {
        &mut s.settings.mark_read_picker
    })
    .style(PickerStyle::Inline)
    .on_choose(|s: &mut App, id: &str, _| {
        if let Some(i) = MARK_READ_IDS.iter().position(|&k| k == id) {
            s.settings.mark_read = i;
        }
    })
    .build(p, layer);
    SettingsSection::new("reading", "Reading")
        .row(
            SettingsRow::new("snippets", "Show how each message begins")
                .description("After the subject, when the list has the room.")
                .switch(g.snippets, |s: &mut App, on| s.settings.snippets = on)
                .build(p),
        )
        .row(SettingsRow::new("group-by-day", "Group mail by day").switch(g.group_by_day, |s: &mut App, on| s.settings.group_by_day = on).build(p))
        .row(SettingsRow::new("mark-read-row", "Mark a thread read").control(mark_read).build(p))
        .build(p)
}

fn notifications(s: &App, p: Paint) -> El {
    let g = &s.settings;
    SettingsSection::new("notifications", "Notifications")
        .row(
            SettingsRow::new("notify-mail", "Mail from people")
                .description("Notices never notify.")
                .switch(g.notify_mail, |s: &mut App, on| s.settings.notify_mail = on)
                .build(p),
        )
        .row(
            SettingsRow::new("notify-runs", "A run finishes or fails")
                .switch(g.notify_runs, |s: &mut App, on| s.settings.notify_runs = on)
                .build(p),
        )
        .row(
            SettingsRow::new("quiet-hours", "Quiet hours")
                .description("Nothing between 22:00 and 07:00.")
                .switch(g.quiet_hours, |s: &mut App, on| s.settings.quiet_hours = on)
                .build(p),
        )
        .build(p)
}

fn keys(s: &App, p: Paint) -> El {
    let g = &s.settings;
    let reserved = || Reserved::new().with_spec("mod+b", "Hide the sidebar").with_spec("mod+q", "Quit");
    SettingsSection::new("keys", "Keys")
        .accessory(
            Button::new("All shortcuts")
                .key("all-shortcuts")
                .size(ButtonSize::Small)
                .tone(ButtonTone::Ghost)
                .on_press(|s: &mut App| s.dialog = Some(Dialog::Shortcuts))
                .build(p),
        )
        .row(
            SettingsRow::new("palette-key", "Commands")
                .description_or_problem(&g.palette_key, "Every command, from anywhere.")
                .control(
                    ShortcutRecorder::new("rec-palette", &g.palette_key, |s: &mut App| &mut s.settings.palette_key)
                        .reserved(reserved())
                        .layout(RecorderLayout::Inline)
                        .reset_to_spec("mod+k")
                        .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("compose-key", "New message")
                .description_or_problem(&g.compose_key, "From any other app.")
                .control(
                    ShortcutRecorder::new("rec-compose", &g.compose_key, |s: &mut App| &mut s.settings.compose_key)
                        .reserved(reserved())
                        .layout(RecorderLayout::Inline)
                        .reset_to_spec("mod+n")
                        .build(p),
                )
                .build(p),
        )
        .build(p)
}

fn account(s: &App, p: Paint) -> El {
    SettingsSection::new("account", "Account")
        .row(FactRow::new("signed-in", "Signed in as", "robin@tidewater.example").build(p))
        .row(
            SecretRow::new("token", "Scheduler token", "tw_live_8f2c41d09b7e63a5", s.token_shown)
                .group(4)
                .on_toggle(|s: &mut App, shown| s.token_shown = shown)
                .copy(&s.settings.copy_token, |s: &mut App| &mut s.settings.copy_token)
                .build(p),
        )
        .row(
            SettingsRow::new("sign-out", "Sign out")
                .description("Drafts stay on this machine.")
                .control(
                    Button::new("Sign out")
                        .key("sign-out-button")
                        .size(ButtonSize::Small)
                        .on_press(|s: &mut App| s.dialog = Some(Dialog::SignOut))
                        .build(p),
                )
                .build(p),
        )
        .build(p)
}
