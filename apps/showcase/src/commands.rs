//! ⌘K Command Palette items with live drill-down for all 43 design-direction themes,
//! density, shell style, appearance, panes, and workspace actions.

use rune::Tx;
use rune_ui::{Density, DirectionTheme, PaletteItem, PaletteStep, ShellStyle, Toast, icons};

use crate::state::{ModalKind, PRIMARY, Pane, Studio};

pub fn items(s: &Studio, dark: bool) -> Vec<PaletteItem> {
    let mut out = Vec::new();
    for pane in Pane::ALL {
        let digit = pane.digit().to_string();
        out.push(
            PaletteItem::new(format!("pane-{}", pane.key()), pane.title(), "Panes")
                .icon(pane.icon())
                .keys(&[PRIMARY, &digit]),
        );
    }
    out.push(
        PaletteItem::new("switch-theme", "Switch direction theme…", "Appearance")
            .subtitle(format!("Current: {} ({} directions)", s.theme.label(), DirectionTheme::ALL.len()))
            .icon(&icons::PALETTE)
            .aliases(&["theme", "direction", "style", "color", "win95", "nerv", "braun", "swiss", "aero"])
            .submenu(),
    );
    out.push(
        PaletteItem::new(
            "toggle-dark",
            if dark { "Switch to Light mode" } else { "Switch to Dark mode" },
            "Appearance",
        )
        .icon(if dark { &icons::SUN } else { &icons::MOON })
        .aliases(&["light", "dark", "appearance"]),
    );
    out.push(
        PaletteItem::new("switch-density", "Switch density…", "Appearance")
            .subtitle(format!("Current: {}", s.density.label()))
            .icon(&icons::SLIDERS)
            .submenu(),
    );
    out.push(
        PaletteItem::new("switch-shell", "Switch shell…", "Appearance")
            .subtitle(format!("Current: {}", s.shell.label()))
            .icon(&icons::LAYOUT_LEFT)
            .submenu(),
    );
    out.push(
        PaletteItem::new("toggle-sidebar", "Toggle sidebar", "Window")
            .icon(&icons::LAYOUT_LEFT)
            .keys(&[PRIMARY, "B"]),
    );
    out.push(
        PaletteItem::new("toggle-split", "Toggle detail pane", "Workspace")
            .icon(&icons::LAYOUT_RIGHT)
            .keys(&["V"]),
    );
    out.push(PaletteItem::new("modal-confirm", "Open confirmation modal", "Modals").icon(&icons::LAYERS));
    out.push(PaletteItem::new("modal-form", "Open form modal", "Modals").icon(&icons::LAYERS));
    out.push(
        PaletteItem::new("export", "Export settings", "Actions")
            .icon(&icons::DOWNLOAD)
            .keys(&["⇧", PRIMARY, "E"]),
    );
    out
}

pub fn theme_step(current: DirectionTheme) -> PaletteStep {
    let items = DirectionTheme::ALL
        .into_iter()
        .map(|t| {
            let mut item = PaletteItem::new(format!("theme:{}", t.id()), t.label(), t.category().label())
                .subtitle(t.summary())
                .icon(&icons::PALETTE);
            if t == current {
                item = item.keys(&["✓"]);
            }
            item
        })
        .collect();
    PaletteStep::new("themes", "Direction theme", items)
}

pub fn density_step(current: Density) -> PaletteStep {
    let items = Density::ALL
        .into_iter()
        .map(|d| {
            let mut item =
                PaletteItem::new(format!("density:{}", d.index()), d.label(), "Density").icon(&icons::SLIDERS);
            if d == current {
                item = item.keys(&["✓"]);
            }
            item
        })
        .collect();
    PaletteStep::new("density", "Density", items)
}

pub fn shell_step(current: ShellStyle) -> PaletteStep {
    let items = ShellStyle::ALL
        .into_iter()
        .map(|sh| {
            let mut item =
                PaletteItem::new(format!("shell:{}", sh.index()), sh.label(), "Shell").icon(&icons::LAYOUT_LEFT);
            if sh == current {
                item = item.keys(&["✓"]);
            }
            item
        })
        .collect();
    PaletteStep::new("shell", "Shell frame", items)
}

pub fn run(s: &mut Studio, id: &str, tx: &mut Tx) {
    if let Some(key) = id.strip_prefix("pane-")
        && let Some(pane) = Pane::from_key(key)
    {
        s.go(pane);
        return;
    }
    if let Some(theme_id) = id.strip_prefix("theme:")
        && let Some(theme) = DirectionTheme::from_id(theme_id)
    {
        s.set_theme(theme);
        s.toast(Toast::new(format!("Theme: {}", theme.label())).description(theme.summary()), tx);
        return;
    }
    if let Some(idx) = id.strip_prefix("density:").and_then(|v| v.parse().ok()) {
        tx.instant();
        s.set_density(Density::from_index(idx));
        return;
    }
    if let Some(idx) = id.strip_prefix("shell:").and_then(|v| v.parse().ok()) {
        s.shell = ShellStyle::from_index(idx);
        return;
    }
    match id {
        "switch-theme" => s.palette.push_step(theme_step(s.theme)),
        "switch-density" => s.palette.push_step(density_step(s.density)),
        "switch-shell" => s.palette.push_step(shell_step(s.shell)),
        "toggle-dark" => {
            let next = !s.dark.unwrap_or(false);
            s.set_dark(next, tx);
        }
        "toggle-sidebar" => s.sidebar.toggle(),
        "toggle-split" => s.workspace.split.toggle(),
        "modal-confirm" => s.open_modal(ModalKind::Confirm),
        "modal-form" => s.open_modal(ModalKind::Form),
        "export" => crate::actions::run(s, crate::actions::EXPORT, tx),
        _ => {}
    }
}
