//! The command palette: every place, every direction, and every action, by name.

use rune::Tx;
use rune_ui::{PaletteItem, icons};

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
    let mut out: Vec<_> = s.commands.available(Context::default()).map(|cmd| {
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
    ]);
    // Keep appearance a one-keystroke action alongside the two submenus.
    out.extend(s.appearance_items().into_iter().map(|item| match item.id.as_str() {
        "direction" => item.aliases(&["theme", "style", "look"]),
        "appearance" => PaletteItem::new("appearance", if s.is_dark() { "Switch to light" } else { "Switch to dark" }, "Appearance")
            .icon(if s.is_dark() { &icons::SUN } else { &icons::MOON })
            .keys(&["T"]).aliases(&["dark", "light", "night"]),
        _ => item,
    }));
    out.extend([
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

pub fn run(s: &mut App, id: &str, tx: &mut Tx) {
    if id == "appearance" {
        s.toggle_dark(tx);
        return;
    }
    if s.run_builtin(id, tx) {
        return;
    }
    if let Some(view) = id.strip_prefix("go:").and_then(View::from_key) {
        s.go(view);
        return;
    }
    match id {
        "compose" => s.start_compose(tx),
        "reader" => s.reader.toggle(),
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
        assert_eq!(app.commands.press_named("g", rune::Mods::NONE, Context { typing: true, ..Default::default() }, false, 1.), Dispatch::Pass);
    }
}
