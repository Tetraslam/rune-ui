//! The Settings pane's header `⋯` action menu.

use rune::{Align, El, Side, Tx, icon};
use rune_ui::theme::Corners as _;
use rune_ui::{ActionMenu, MenuEntry, MenuItem, Paint, Toast, icons};

use crate::state::{General, PRIMARY, Studio};

pub const EXPORT: &str = "export";
pub const DIAGNOSTICS: &str = "diagnostics";
pub const RESET: &str = "reset";

pub fn entries() -> Vec<MenuEntry> {
    vec![
        MenuEntry::Item(
            MenuItem::new(EXPORT, "Export settings…").icon(&icons::DOWNLOAD).shortcut(&["⇧", PRIMARY, "E"]),
        ),
        MenuEntry::Item(MenuItem::new(DIAGNOSTICS, "Copy diagnostics").icon(&icons::INFO)),
        MenuEntry::Separator,
        MenuEntry::Item(MenuItem::new(RESET, "Reset to defaults").icon(&icons::REFRESH).danger(true)),
    ]
}

pub fn run(s: &mut Studio, id: &str, tx: &mut Tx) {
    match id {
        EXPORT => s.toast(
            Toast::success("Settings exported").description("Saved to ~/Desktop/rune-ui-settings.json."),
            tx,
        ),
        DIAGNOSTICS => {
            tx.copy(diagnostics(s));
            s.toast(Toast::new("Copied diagnostics").description("Ready to paste."), tx);
        }
        RESET => {
            s.prev_general = Some(s.general.clone());
            s.general = General::default();
            s.toast(
                Toast::warning("Settings reset")
                    .description("Restored factory defaults.")
                    .action("undo-general", "Undo"),
                tx,
            );
        }
        _ => {}
    }
}

pub fn undo_reset(s: &mut Studio, tx: &mut Tx) {
    if let Some(prev) = s.prev_general.take() {
        s.general = prev;
        s.toast(Toast::new("Restored previous settings"), tx);
    }
}

fn diagnostics(s: &Studio) -> String {
    format!(
        "Rune UI Studio {} · theme={} · density={} · shell={} · dark={:?}",
        s.about.version,
        s.theme.id(),
        s.density.label(),
        s.shell.label(),
        s.dark
    )
}

pub fn header_button(s: &Studio, p: Paint, layer: &mut Vec<El>) -> El {
    let items = entries();
    let menu = ActionMenu::new("general-menu", &items, &s.general_menu, |s: &mut Studio| &mut s.general_menu)
        .placement(Side::Bottom, Align::End)
        .on_choose(run);
    let trigger = menu.trigger(
        rune::row()
            .key("general-menu-btn")
            .label("More settings actions")
            .size(28.0, 28.0)
            .center()
            .rounded_for(p, p.m.radii.sm)
            .hover_fill(p.k.c.hover)
            .child(
                // On a filled caption bar or sign band the glyph takes the band's own ink.
                icon(&icons::MORE, 16.0)
                    .color(match p.spec.idiom.header {
                        rune_ui::HeaderStyle::TitleBar | rune_ui::HeaderStyle::Band => p.spec.header_ink,
                        _ => p.muted(),
                    })
                    .a11y_hidden(),
            ),
    );
    menu.mount(p, "general-menu-btn", layer);
    trigger
}
