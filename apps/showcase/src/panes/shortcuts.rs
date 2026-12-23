//! Shortcuts pane: interactive 3D keycap strip, shortcut recorders, fact/secret/OTP rows.

use rune::{El, Tx, row};
use rune_ui::{
    Button, ButtonSize, FactRow, KeySize, OtpRow, Paint, RecorderLayout, Reserved, SecretRow, SettingsRow,
    SettingsSection, ShortcutRecorder, Toast, icons, keycap, page,
};

use crate::state::{STRIP, Studio};

pub fn view(s: &Studio, p: Paint) -> El {
    let strip = SettingsSection::new("strip", "Interactive 3D Keycaps")
        .row(
            row()
                .key("keycap-strip")
                .w_full()
                .px(p.m.row_px)
                .py(14.0)
                .gap(6.0)
                .flex_wrap()
                .center_y()
                .children(STRIP.iter().enumerate().map(|(i, k)| {
                    let down = if k.modifier { s.shortcuts.latched[i] } else { s.shortcuts.held == Some(i) };
                    keycap(p, k.id, k.legend, KeySize::Large, down).on_press(move |st: &mut Studio| {
                        if k.modifier {
                            st.shortcuts.latched[i] = !st.shortcuts.latched[i];
                        } else {
                            st.shortcuts.last_key = Some(i);
                        }
                    })
                })),
        )
        .build(p);

    let reserved = || Reserved::new().with_spec("mod+k", "Command Palette").with_spec("mod+b", "Toggle Sidebar");
    let recorders = SettingsSection::new("recorders", "Global Shortcuts")
        .accessory(
            Button::new("Reset")
                .size(ButtonSize::Small)
                .on_press(|st: &mut Studio, tx: &mut Tx| {
                    st.reset_shortcuts();
                    st.toast(Toast::new("Reset shortcuts").action("undo-shortcuts", "Undo"), tx);
                })
                .build(p),
        )
        .row(
            SettingsRow::new("dictation", "Toggle dictation")
                .icon(&icons::WAVEFORM)
                .control(
                    ShortcutRecorder::new(
                        "rec-dictation",
                        &s.shortcuts.dictation,
                        |st: &mut Studio| &mut st.shortcuts.dictation,
                    )
                    .reserved(reserved())
                    .layout(RecorderLayout::Inline)
                    .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("capture", "Capture frame")
                .icon(&icons::MONITOR)
                .control(
                    ShortcutRecorder::new(
                        "rec-capture",
                        &s.shortcuts.capture,
                        |st: &mut Studio| &mut st.shortcuts.capture,
                    )
                    .reserved(reserved())
                    .layout(RecorderLayout::Inline)
                    .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("vault", "Quick lock")
                .icon(&icons::LOCK)
                .control(
                    ShortcutRecorder::new("rec-vault", &s.shortcuts.vault, |st: &mut Studio| &mut st.shortcuts.vault)
                        .reserved(reserved())
                        .layout(RecorderLayout::Field)
                        .build(p),
                )
                .build(p),
        )
        .build(p);

    let facts = SettingsSection::new("facts", "Structured Fact, Secret & OTP Rows")
        .row(FactRow::new("host", "Endpoint", "https://api.example.internal").monospace(true).build(p))
        .row(SecretRow::new("token", "API Token", "sk-live-94a8f10c3e7b", false).build(p))
        .row(OtpRow::new("totp", "2FA Verification", "772190", 24.0, 30.0).build(p))
        .build(p);

    page(p, "shortcuts", [strip, recorders, facts])
}
