//! The command palette: every place, every direction, and every action, by name.

use rune::Tx;
use rune_ui::{Density, DirectionTheme, PaletteItem, PaletteStep, icons};

use crate::data::Mailbox;
use crate::state::{App, Dialog, PRIMARY, View};

use rune_ui::behaviors::{Command, CommandRegistry, Context, Stroke};

pub fn navigation() -> CommandRegistry<&'static str> {
    let mut registry = CommandRegistry::default();
    for (id, label, suffix) in [
        ("go:inbox", "Inbox", "I"), ("go:drafts", "Drafts", "D"),
        ("go:sent", "Sent", "S"), ("go:runs", "Runs", "R"),
    ] {
        let entry = Command::new(id, label, [Stroke::plain("G"), Stroke::plain(suffix)]);
        assert!(registry.register(entry).is_ok(), "conflicting navigation shortcut: {id}");
    }
    registry
}

pub fn items(s: &App) -> Vec<PaletteItem> {
    let dark = s.is_dark();
    let mut out: Vec<_> = s.chord.available(Context::default()).map(|cmd| {
        let icon = match cmd.id {
            "go:inbox" => &icons::INBOX,
            "go:drafts" => &icons::FILE,
            "go:sent" => &icons::SEND,
            _ => &icons::CHART,
        };
        let caps = cmd.keycaps().into_iter().flatten().collect::<Vec<_>>();
        PaletteItem::new(cmd.id, cmd.label, "Go to").icon(icon).keys(&caps)
    }).collect();
    out.extend([
        PaletteItem::new("go:archive", "Archive", "Go to").icon(&icons::ARCHIVE),
        PaletteItem::new("go:settings", "Settings", "Go to").icon(&icons::SETTINGS).keys(&[","]),
        PaletteItem::new("direction", "Change direction", "Appearance")
            .subtitle(s.theme.label())
            .icon(&icons::PALETTE)
            .aliases(&["theme", "style", "look"])
            .submenu(),
        PaletteItem::new("appearance", if dark { "Switch to light" } else { "Switch to dark" }, "Appearance")
            .icon(if dark { &icons::SUN } else { &icons::MOON })
            .keys(&["T"])
            .aliases(&["dark", "light", "night"]),
        PaletteItem::new("density", "Change density", "Appearance").subtitle(s.density.label()).icon(&icons::SLIDERS).submenu(),
        PaletteItem::new("compose", "New message", "Mail").icon(&icons::PENCIL).keys(&["C"]),
        PaletteItem::new("reader", if s.reader.open { "Hide the reader" } else { "Show the reader" }, "Mail")
            .icon(&icons::LAYOUT_RIGHT)
            .keys(&["V"]),
        PaletteItem::new("sidebar", "Hide or show the sidebar", "Window").icon(&icons::LAYOUT_LEFT).keys(&[PRIMARY, "B"]),
        PaletteItem::new("shortcuts", "Show every key", "Window").icon(&icons::KEYBOARD).keys(&["?"]),
    ]);
    if s.open_thread().is_some() {
        out.push(PaletteItem::new("archive", "Archive this thread", "Mail").icon(&icons::ARCHIVE).keys(&["E"]));
    }
    out
}

pub fn theme_step(current: DirectionTheme) -> PaletteStep {
    let items = DirectionTheme::VANGUARD
        .iter()
        .copied()
        .map(|t| {
            let item = PaletteItem::new(format!("theme:{}", t.id()), t.label(), t.category().label()).subtitle(t.summary());
            if t == current { item.keys(&["✓"]) } else { item }
        })
        .collect();
    PaletteStep::new("directions", "Direction", items)
}

pub fn density_step(current: Density) -> PaletteStep {
    let items = Density::ALL
        .into_iter()
        .map(|d| {
            let item = PaletteItem::new(format!("density:{}", d.index()), d.label(), "Density");
            if d == current { item.keys(&["✓"]) } else { item }
        })
        .collect();
    PaletteStep::new("density", "Density", items)
}

pub fn run(s: &mut App, id: &str, tx: &mut Tx) {
    if let Some(theme) = id.strip_prefix("theme:").and_then(DirectionTheme::from_id) {
        s.set_theme(theme);
        return;
    }
    if let Some(index) = id.strip_prefix("density:").and_then(|v| v.parse().ok()) {
        tx.instant();
        s.density = Density::from_index(index);
        return;
    }
    if let Some(view) = id.strip_prefix("go:").and_then(View::from_key) {
        s.go(view);
        return;
    }
    match id {
        "direction" => s.palette.push_step(theme_step(s.theme)),
        "density" => s.palette.push_step(density_step(s.density)),
        "appearance" => {
            let next = !s.is_dark();
            s.set_dark(Some(next), tx);
        }
        "compose" => s.start_compose(tx),
        "reader" => s.reader.toggle(),
        "sidebar" => s.sidebar.toggle(),
        "shortcuts" => s.open_dialog(Dialog::Shortcuts),
        "archive" => {
            if s.mailbox().is_none() {
                s.go(View::Mail(Mailbox::Inbox));
            }
            s.archive(tx);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune_ui::behaviors::Dispatch;

    #[test]
    fn every_navigation_hint_runs_its_palette_destination() {
        let mut app = App::default();
        let mut tx = Tx::default();
        let mut count = 0;
        for item in items(&app).iter().filter(|item| item.group == "Go to" && item.keys.len() == 2) {
            for cap in &item.keys {
                let ev = rune::KeyEvent { key: rune::Key::Text(cap.to_lowercase()), mods: rune::Mods::NONE };
                assert!(crate::on_key(&mut app, &ev, &mut tx));
            }
            assert_eq!(Some(app.view), item.id.strip_prefix("go:").and_then(View::from_key));
            count += 1;
        }
        assert_eq!(count, 4);
        assert_eq!(app.chord.press_named("g", rune::Mods::NONE, Context { typing: true, ..Default::default() }, false, 1.), Dispatch::Pass);
    }
}
