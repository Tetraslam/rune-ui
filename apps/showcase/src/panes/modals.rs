//! Modals pane and live modal overlays (Narrow confirm, Medium form, Wide reference).

use rune::{El, Tx, col, text};
use rune_ui::{
    Button, ButtonTone, ModalPanel, ModalSheet, ModalWidth, Paint, ScrimBounds, Segmented, SettingsRow,
    SettingsSection, TextField, Toast, Tone, icons, page,
};

use crate::state::{ModalKind, Studio};

pub const NAME_REQUIRED: &str = "Workspace name cannot be empty.";

pub fn view(s: &Studio, p: Paint) -> El {
    let scrim_idx = usize::from(s.scrim == ScrimBounds::Window);
    let triggers = SettingsSection::new("modal-triggers", "Modal Sheets")
        .row(
            SettingsRow::new("scrim-mode", "Scrim bounds")
                .description("Cover only the content panel or the entire window.")
                .control(
                    Segmented::new("scrim-seg", &["Content panel", "Full window"], Some(scrim_idx))
                        .fit()
                        .on_pick(|st: &mut Studio, idx, _| {
                            st.scrim = if idx == 0 { ScrimBounds::ContentInset } else { ScrimBounds::Window };
                        })
                        .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("open-confirm-row", "Confirmation dialog")
                .description("Narrow destructive confirmation over the active direction overlay.")
                .control(
                    Button::new("Open confirm")
                        .key(ModalKind::Confirm.trigger_key())
                        .on_press(|st: &mut Studio| st.open_modal(ModalKind::Confirm))
                        .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("open-form-row", "Form dialog")
                .description("Medium form with themed TextField and inline validation error.")
                .control(
                    Button::new("Open form")
                        .key(ModalKind::Form.trigger_key())
                        .on_press(|st: &mut Studio| st.open_modal(ModalKind::Form))
                        .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("open-ref-row", "Reference dialog")
                .description("Wide scrollable reference sheet with close button.")
                .control(
                    Button::new("Open reference")
                        .key(ModalKind::Reference.trigger_key())
                        .on_press(|st: &mut Studio| st.open_modal(ModalKind::Reference))
                        .build(p),
                )
                .build(p),
        )
        .build(p);

    page(p, "modals", [triggers])
}

pub fn mount(s: &Studio, p: Paint, layer: &mut Vec<El>) {
    let Some(kind) = s.modal else {
        return;
    };
    let panel = match kind {
        ModalKind::Confirm => ModalPanel::alert("confirm-modal", "Reset workspace state?", ModalWidth::Narrow)
            .icon(&icons::TRASH, Tone::Danger)
            .description("This clears local drafts and resets split pane widths to defaults.")
            .button(Button::new("Cancel").on_press(|st: &mut Studio| st.modal = None).build(p))
            .button(
                Button::new("Reset")
                    .tone(ButtonTone::Danger)
                    .on_press(|st: &mut Studio, tx: &mut Tx| {
                        st.modal = None;
                        st.toast(Toast::warning("Workspace reset"), tx);
                    })
                    .build(p),
            )
            .build(p),

        ModalKind::Form => ModalPanel::new("form-modal", "Rename workspace", ModalWidth::Medium)
            .description("Changes appear in the sidebar header and window title.")
            .body(
                col()
                    .w_full()
                    .gap(12.0)
                    .child(
                        TextField::new("form-name", &s.form.name, |st: &mut Studio| &mut st.form.name)
                            .label("Name")
                            .placeholder("Workspace name")
                            .error(s.form.name_error)
                            .build(p),
                    )
                    .child(
                        TextField::new("form-note", &s.form.note, |st: &mut Studio| &mut st.form.note)
                            .label("Description")
                            .placeholder("Short note")
                            .build(p),
                    ),
            )
            .button(Button::new("Cancel").on_press(|st: &mut Studio| st.modal = None).build(p))
            .button(
                Button::new("Save")
                    .tone(ButtonTone::Primary)
                    .on_press(|st: &mut Studio, tx: &mut Tx| {
                        if st.form.name.text.trim().is_empty() {
                            st.form.name_error = Some(NAME_REQUIRED);
                        } else {
                            st.form.name_error = None;
                            st.modal = None;
                            st.toast(Toast::success("Saved workspace"), tx);
                        }
                    })
                    .build(p),
            )
            .build(p),

        ModalKind::Reference => ModalPanel::new("ref-modal", "Keyboard Reference", ModalWidth::Wide)
            .close_button(|st: &mut Studio| st.modal = None)
            .body(
                col()
                    .w_full()
                    .gap(8.0)
                    .child(text("⌘K / Ctrl+K — Open Command Palette (jump panes & switch all 43 directions)").font(p.row_title()).color(p.text()))
                    .child(text("⌘B / ⌘\\ — Toggle collapsible sidebar").font(p.row_title()).color(p.text()))
                    .child(text("J / K / ↑ / ↓ — Navigate workspace threads").font(p.row_title()).color(p.text()))
                    .child(text("/ — Focus workspace filter bar").font(p.row_title()).color(p.text()))
                    .child(text("V — Toggle resizable split detail pane").font(p.row_title()).color(p.text()))
                    .child(text("G — Arm two-key go-to chord bar").font(p.row_title()).color(p.text())),
            )
            .button(Button::new("Done").tone(ButtonTone::Primary).on_press(|st: &mut Studio| st.modal = None).build(p))
            .build(p),
    };

    ModalSheet::new("studio-modal", panel)
        .on_close(|st: &mut Studio| st.modal = None)
        .bounds(s.scrim)
        .shell(s.shell)
        .sidebar(&s.sidebar)
        .focus_return(kind.trigger_key())
        .mount(p, layer);
}
