//! Settings: the controls a direction has to carry, each one changing something real.

use rune::{El, Tx};
use rune_ui::{SettingEntry, SpecimenPalette};
use rune_ui::{
    Button, ButtonSize, ButtonTone, Density, DirectionTheme, FactRow, Paint, Picker, PickerOption, PickerStyle, RecorderLayout, Reserved,
    SecretRow, Segmented, SettingsRow, SettingsSection, ShellStyle, ShortcutRecorder, icons, page,
};

use crate::state::{APPEARANCES, App, Dialog, MARK_READ, MARK_READ_IDS};

pub fn view(s: &App, p: Paint, layer: &mut Vec<El>) -> El {
    page(p, "settings", [appearance(s, p), reading(s, p, layer), notifications(s, p), keys(s, p), account(s, p)])
}

/// One column width for every three-way choice on the page, so they stand on shared axes.
const SEGMENT_W: f32 = 92.0;

fn appearance(s: &App, p: Paint) -> El {
    let mut segment = p;
    segment.m.row_h_compact = segment.m.row_h_compact.max(24.0 + 2.0 * rune_ui::segmented::INSET);
    let specimen = s.theme == DirectionTheme::Specimen;
    let appearance = mode(s);
    let mut section = SettingsSection::new("appearance", "Appearance")
        .row(
            SettingsRow::new("direction", s.theme.label())
                .icon(&icons::PALETTE)
                .description(s.theme.summary())
                .control(
                    Button::new("Change")
                        .key("change-direction")
                        .size(ButtonSize::Small)
                        .on_press_tx(App::directions)
                        .build(p),
                )
                .build(p),
        );
    if specimen {
        section = section.row(
            SettingsRow::new("specimen-palette", "Palette")
                .description(s.specimen_palette.for_dark(p.dark()).label())
                .control(
                    Button::new("Change")
                        .key("change-palette")
                        .label("Change palette")
                        .size(ButtonSize::Small)
                        .on_press_tx(App::palettes)
                        .build(p),
                )
                .build(p),
        );
    }
    section
        .row(
            SettingsRow::new("appearance-mode", "Appearance")
                .control(
                    Segmented::new("appearance-seg", &APPEARANCES, Some(appearance))
                        .fit()
                        .columns(SEGMENT_W)
                        .on_pick(pick_mode)
                        .build(segment),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("density", "Density")
                .control(
                    Segmented::new("density-seg", &Density::ALL.map(Density::label), Some(s.density.index()))
                        .fit()
                        .columns(SEGMENT_W)
                        .on_pick(|s: &mut App, i, tx| {
                            tx.instant();
                            s.density = Density::from_index(i);
                        })
                        .build(segment),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("frame", "Window frame")
                .control(
                    Segmented::new("frame-seg", &ShellStyle::ALL.map(ShellStyle::label), Some(s.shell.index()))
                        .fit()
                        .columns(SEGMENT_W)
                        .on_pick(|s: &mut App, i, _| s.shell = ShellStyle::from_index(i))
                        .build(segment),
                )
                .build(p),
        )
        .build(p)
}

// Keep the direction's track and thumb at their natural size. Only the focusable
// control gets the extra space; the surrounding row remains inert.
fn switch_row(row: SettingsRow, p: Paint) -> El {
    let mut row = row.build(p);
    for control in &mut row.children {
        if control.key_ref() == Some("switch") {
            *control = std::mem::replace(control, rune::el()).min_w(24.0).min_h(24.0).center();
        }
    }
    row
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
            switch_row(SettingsRow::new("snippets", "Show how each message begins")
                .switch(g.snippets, |s: &mut App, on| s.settings.snippets = on), p),
        )
        .row(switch_row(SettingsRow::new("group-by-day", "Group mail by day").switch(g.group_by_day, |s: &mut App, on| s.settings.group_by_day = on), p))
        .row(SettingsRow::new("mark-read-row", "Mark a thread read").control(mark_read).build(p))
        .build(p)
}

fn notifications(s: &App, p: Paint) -> El {
    let g = &s.settings;
    SettingsSection::new("notifications", "Notifications")
        .row(
            switch_row(SettingsRow::new("notify-mail", "Mail from people")
                .description("Notices never notify.")
                .switch(g.notify_mail, |s: &mut App, on| s.settings.notify_mail = on), p),
        )
        .row(
            switch_row(SettingsRow::new("notify-runs", "A run finishes or fails")
                .switch(g.notify_runs, |s: &mut App, on| s.settings.notify_runs = on), p),
        )
        .row(
            switch_row(SettingsRow::new("quiet-hours", "Quiet hours")
                .description("Nothing between 22:00 and 07:00.")
                .switch(g.quiet_hours, |s: &mut App, on| s.settings.quiet_hours = on), p),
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
                .on_press(|s: &mut App| s.open_dialog(Dialog::Shortcuts))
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
                        .on_press(|s: &mut App| s.open_dialog(Dialog::SignOut))
                        .build(p),
                )
                .build(p),
        )
        .build(p)
}

fn mode(s: &App) -> usize {
    s.dark.map_or(2, usize::from)
}

fn pick_mode(s: &mut App, i: usize, tx: &mut Tx) {
    match i {
        0 => { s.run_builtin("mode:light", tx); }
        1 => { s.run_builtin("mode:dark", tx); }
        _ => {
            s.dark = None;
            tx.color_motion(rune::Spring::new(0.15, 0.0));
        }
    }
}

pub fn search(s: &App, p: Paint, layer: &mut Vec<El>) -> El {
    let g = &s.settings;
    let mut keys = g.nav.keys(|s: &mut App| &mut s.settings.nav);
    let entry = |section: &str, row: &str, title: &str| SettingEntry::new("settings", section, row, title).keywords(&[row]);
    keys.row(entry("Appearance", "direction", "Direction").description(s.theme.label()));
    if s.theme == DirectionTheme::Specimen {
        keys.row(entry("Appearance", "specimen-palette", "Specimen palette"));
    }
    keys.control(entry("Appearance", "appearance-mode", "Appearance"), format!("appearance-seg-{}", mode(s)));
    keys.control(entry("Appearance", "density", "Density"), format!("density-seg-{}", s.density.index()));
    keys.control(entry("Appearance", "frame", "Window frame").keywords(&["shell"]), format!("frame-seg-{}", s.shell.index()));
    keys.row(entry("Reading", "snippets", "Show how each message begins"));
    keys.row(entry("Reading", "group-by-day", "Group mail by day"));
    keys.row(entry("Reading", "mark-read-row", "Mark a thread read"));
    keys.row(entry("Notifications", "notify-mail", "Mail from people"));
    keys.row(entry("Notifications", "notify-runs", "A run finishes or fails"));
    keys.row(entry("Notifications", "quiet-hours", "Quiet hours"));
    keys.row(entry("Keys", "all-shortcuts", "All shortcuts"));
    keys.control(entry("Keys", "palette-key", "Commands"), "rec-palette");
    keys.control(entry("Keys", "compose-key", "New message"), "rec-compose");
    keys.control(entry("Account", "token", "Scheduler token"), "reveal");
    keys.row(entry("Account", "sign-out", "Sign out"));
    let enabled = s.dialog.is_none() && !s.palette.is_open() && !g.mark_read_picker.is_open()
        && !g.palette_key.is_recording() && !g.compose_key.is_recording();
    keys.build(p, layer, enabled, step)
}

fn step(s: &mut App, row: &str, by: isize, tx: &mut Tx) -> bool {
    let next = |i: usize, len: usize| (i as isize + by).rem_euclid(len as isize) as usize;
    match row {
        "direction" => s.step_theme(by),
        "specimen-palette" => {
            let palette = s.specimen_palette.for_dark(s.is_dark());
            s.set_specimen_palette(SpecimenPalette::ALL[next(palette.index(), SpecimenPalette::ALL.len())]);
        }
        "appearance-mode" => {
            let i = next(mode(s), APPEARANCES.len());
            pick_mode(s, i, tx);
            tx.focus(format!("appearance-seg-{i}"), true);
        }
        "density" => {
            let i = next(s.density.index(), Density::ALL.len());
            s.density = Density::from_index(i);
            tx.instant();
            tx.focus(format!("density-seg-{i}"), true);
        }
        "frame" => {
            let i = next(s.shell.index(), ShellStyle::ALL.len());
            s.shell = ShellStyle::from_index(i);
            tx.focus(format!("frame-seg-{i}"), true);
        }
        "mark-read-row" => s.settings.mark_read = next(s.settings.mark_read, MARK_READ.len()),
        _ => return false,
    }
    true
}
