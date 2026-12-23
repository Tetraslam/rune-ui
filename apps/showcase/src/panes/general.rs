//! Settings pane: sections, switches, disclosures, pickers, copyable paths, and permissions.

use rune::{El, Tx};
use rune_ui::{
    Button, ButtonSize, Channel, CopyButton, Paint, PermissionChecklist, PermissionRow, Picker, PickerOption,
    PickerStyle, Segmented, SettingsDisclosure, SettingsRow, SettingsSection, Toast, Tone, icons, page,
};

use crate::state::{CONFLICT_POLICIES, LANGUAGE_IDS, LANGUAGES, SYNC_INTERVALS, Studio, permissions};

pub fn language_options() -> Vec<PickerOption> {
    LANGUAGES
        .iter()
        .zip(LANGUAGE_IDS)
        .map(|(&label, id)| PickerOption::new(id, label))
        .collect()
}

pub fn view(s: &Studio, p: Paint, layer: &mut Vec<El>) -> El {
    let g = &s.general;
    let startup = SettingsSection::new("startup", "Startup")
        .row(
            SettingsRow::new("login", "Launch at login")
                .icon(&icons::POWER)
                .description("Start automatically when you sign in.")
                .highlighted(s.search.is_highlighted("login"))
                .switch(g.launch_at_login, |st: &mut Studio, on| st.general.launch_at_login = on)
                .build(p),
        )
        .row(
            SettingsRow::new("menu-bar", "Show in menu bar")
                .icon(&icons::MONITOR)
                .switch(g.menu_bar, |st: &mut Studio, on| st.general.menu_bar = on)
                .build(p),
        )
        .row(
            SettingsRow::new("open-at", "Open at launch")
                .control(
                    Segmented::new("open-at-seg", &["Workspace", "Last pane"], Some(g.open_at))
                        .fit()
                        .on_pick(|st: &mut Studio, idx, _| st.general.open_at = idx)
                        .build(p),
                )
                .build(p),
        )
        .build(p);

    let langs = language_options();
    let sync_picker = Picker::new(
        "language-picker",
        &langs,
        Some(LANGUAGE_IDS[g.language]),
        &g.language_picker,
        |st: &mut Studio| &mut st.general.language_picker,
    )
    .style(PickerStyle::Inline)
    .on_choose(|st: &mut Studio, id: &str, _| {
        if let Some(idx) = LANGUAGE_IDS.iter().position(|&k| k == id) {
            st.general.language = idx;
        }
    })
    .build(p, layer);

    let sync = SettingsSection::new("sync", "Sync & Locale")
        .row(
            SettingsRow::new("sync-toggle", "Workspace sync")
                .icon(&icons::REFRESH)
                .status(if g.sync { "Synced · 12s ago" } else { "Paused" }, if g.sync { Tone::Success } else { Tone::Muted })
                .switch(g.sync, |st: &mut Studio, on| st.general.sync = on)
                .build(p),
        )
        .row(
            SettingsDisclosure::new("sync-advanced", "Advanced sync options", g.sync_advanced_open)
                .on_toggle(|st: &mut Studio| st.general.sync_advanced_open = !st.general.sync_advanced_open)
            .row(
                SettingsRow::new("sync-interval", "Interval")
                    .control(
                        Segmented::new("interval-seg", &SYNC_INTERVALS, Some(g.sync_interval))
                            .fit()
                            .on_pick(|st: &mut Studio, idx, _| st.general.sync_interval = idx)
                            .build(p),
                    )
                    .build(p),
            )
            .row(
                SettingsRow::new("conflict-policy", "Conflicts")
                    .control(
                        Segmented::new("conflict-seg", &CONFLICT_POLICIES, Some(g.conflict_policy))
                            .fit()
                            .on_pick(|st: &mut Studio, idx, _| st.general.conflict_policy = idx)
                            .build(p),
                    )
                    .build(p),
            )
            .build(p),
        )
        .row(
            SettingsRow::new("folder", "Sync folder")
                .icon(&icons::FOLDER)
                .description("~/Library/Application Support/RuneUI")
                .control(
                    CopyButton::new(
                        "copy-path",
                        "~/Library/Application Support/RuneUI",
                        &s.copy_path,
                        |st: &mut Studio| &mut st.copy_path,
                    )
                    .on_copy(|st: &mut Studio, tx: &mut Tx| st.toast(Toast::new("Copied sync path"), tx))
                    .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("channel", "Release channel")
                .control(
                    Segmented::new(
                        "channel-seg",
                        &Channel::ALL.map(|c| c.label()),
                        Some(Channel::ALL.iter().position(|&c| c == g.channel).unwrap_or(0)),
                    )
                    .fit()
                    .on_pick(|st: &mut Studio, idx, _| {
                        if let Some(&ch) = Channel::ALL.get(idx) {
                            st.general.channel = ch;
                        }
                    })
                    .build(p),
                )
                .build(p),
        )
        .row(SettingsRow::new("language", "Language").icon(&icons::GLOBE).control(sync_picker).build(p))
        .build(p);

    let perms = PermissionChecklist::new("permissions", "System Permissions")
        .accessory(
            Button::new("Grant all")
                .size(ButtonSize::Small)
                .on_press(|st: &mut Studio| {
                    st.permissions = [rune_ui::PermissionStatus::Granted; 4];
                })
                .build(p),
        )
        .rows(permissions().into_iter().enumerate().map(|(idx, perm)| {
            PermissionRow::new(perm.key, perm.icon, perm.title, perm.purpose, s.permissions[idx])
                .on_action(move |st: &mut Studio, _| st.advance_permission(idx))
        }))
        .build(p);

    page(p, "settings", [startup, sync, perms])
}
