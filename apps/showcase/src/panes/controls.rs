//! Component catalog: buttons, confirm buttons, inputs, segmented controls, badges,
//! status pills, callouts, drop zone, step indicator, toasts, and empty states.

use rune::{El, Tx, col, row, text};
use rune_ui::{
    AttachmentChip, Badge, Button, ButtonSize, ButtonTone, Callout, ConfirmButton, CopyButton, DropZone, EmptyState,
    Paint, Segmented, SettingsRow, SettingsSection, StatusPill, StepIndicator, TextField, Toast, Tone, icons, page,
};

use crate::state::{SEGMENTS, Studio};

pub fn view(s: &Studio, p: Paint) -> El {
    let buttons = SettingsSection::new("buttons", "Buttons & Actions")
        .row(
            row()
                .key("btn-row")
                .w_full()
                .px(p.m.row_px)
                .py(12.0)
                .gap(8.0)
                .flex_wrap()
                .center_y()
                .child(
                    Button::new("Primary")
                        .tone(ButtonTone::Primary)
                        .on_press(|st: &mut Studio, tx: &mut Tx| st.toast(Toast::success("Primary action ran"), tx))
                        .build(p),
                )
                .child(Button::new("Neutral").tone(ButtonTone::Neutral).build(p))
                .child(Button::new("Ghost").tone(ButtonTone::Ghost).build(p))
                .child(Button::new("Small").size(ButtonSize::Small).build(p))
                .child(
                    ConfirmButton::new("delete-demo", "Delete", s.controls.delete_confirm, |st: &mut Studio| {
                        &mut st.controls.delete_confirm
                    })
                    .on_confirm(|st: &mut Studio, tx: &mut Tx| {
                        st.toast(Toast::danger("Deleted sample item"), tx);
                    })
                    .build(p),
                )
                .child(
                    CopyButton::new("copy-demo", "rune-ui v0.1.0", &s.copy_demo, |st: &mut Studio| &mut st.copy_demo)
                        .build(p),
                ),
        )
        .row(
            SettingsRow::new("seg-row", "Segmented control")
                .description("Liquid pill glides on pointer clicks and lands immediately on keyboard.")
                .control(
                    Segmented::new("demo-seg", &SEGMENTS, Some(s.controls.segment))
                        .fit()
                        .on_pick(|st: &mut Studio, idx, _| st.controls.segment = idx)
                        .build(p),
                )
                .build(p),
        )
        .row(
            SettingsRow::new("sw-row", "Switch & live toasts")
                .description("Trigger a Sonner toast stack in the active direction theme.")
                .control(
                    Button::new("Show toasts")
                        .size(ButtonSize::Small)
                        .on_press(|st: &mut Studio| st.seed_sample_toasts())
                        .build(p),
                )
                .build(p),
        )
        .build(p);

    let inputs = SettingsSection::new("inputs", "Inputs, Badges & Chips")
        .row(
            col()
                .key("field-wrap")
                .w_full()
                .px(p.m.row_px)
                .py(12.0)
                .gap(10.0)
                .child(
                    TextField::new("demo-field", &s.controls.demo_input, |st: &mut Studio| {
                        &mut st.controls.demo_input
                    })
                    .label("Project title")
                    .placeholder("Enter a title…")
                    .icon(&icons::TAG)
                    .build(p),
                )
                .child(
                    row()
                        .key("pills-and-badges")
                        .gap(6.0)
                        .flex_wrap()
                        .center_y()
                        .child(StatusPill::new("Synced").key("pill-ok").tone(Tone::Success).dot(true).build(p))
                        .child(StatusPill::new("Beta").key("pill-beta").tone(Tone::Accent).dot(true).build(p))
                        .child(StatusPill::new("Attention").key("pill-warn").tone(Tone::Warning).dot(true).build(p))
                        .child(StatusPill::new("Error").key("pill-err").tone(Tone::Danger).dot(true).build(p))
                        .child(Badge::new("Rust").key("badge-rust").tone(Tone::Neutral).build(p))
                        .child(AttachmentChip::new("chip-1", "spec.pdf").size_label("1.2 MB").build(p)),
                ),
        )
        .build(p);

    let callouts = col()
        .key("callouts-sec")
        .w_full()
        .gap(8.0)
        .child(p.section_label("Callouts & Progress").px(p.m.row_px))
        .child(
            Callout::info("c-info", "Direction-native surfaces")
                .description("Every card, rim, shadow, corner, and font adapts automatically to the selected direction.")
                .build(p),
        )
        .child(
            Callout::warning("c-warn", "Beta builds enabled")
                .description("Pre-release builds arrive ahead of stable milestones.")
                .build(p),
        )
        .child(
            col()
                .px(p.m.row_px)
                .pt(6.0)
                .child(StepIndicator::new("steps", 1, 4).label("Verify theme contrast").build(p)),
        )
        .child(
            DropZone::new("drop-demo", "Drop a theme or asset file")
                .subtitle("JSON, SVG, or TTF font file")
                .icon(&icons::FOLDER)
                .tip("Fonts", "Drop any TTF to preview live")
                .build(p),
        );

    let empty = col()
        .key("empty-sec")
        .w_full()
        .gap(6.0)
        .child(
            row()
                .px(p.m.row_px)
                .child(text(p.format_label("Empty State")).font(p.label()).color(p.muted())),
        )
        .child(
            EmptyState::new("demo-empty", &icons::SPARKLES, "Ready for your second Rune app")
                .description("Pick a direction, assemble split panes and lists, and ship.")
                .hint(&["⌘", "K"])
                .build(p),
        );

    page(p, "controls", [buttons, inputs, callouts, empty])
}
