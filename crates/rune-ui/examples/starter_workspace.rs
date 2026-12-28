//! Field recordings. Select a take, then preview its session notes.
#![forbid(unsafe_code)]

use rune::{App, AppSpec, Cx, El, TextEdit, Tx, col, text};
use rune_ui::{AppFrame, Button, Cell, Codec, DataTable, DirectionTheme, FileBackend, NavItem, QuickLook,
    SidebarSection, Slot, SortDir, TableState, TextField, Tickable, WorkspaceState, fonts, icons, lens};
use std::io;

const SIZE: (f32, f32) = (1080., 720.);
type Take = (&'static str, &'static str, &'static str);
const TAKES: [Take; 3] = [
    ("Breakwater", "Coast", "Waves through the sea wall, just before high tide."),
    ("Night ferry", "Coast", "A diesel engine under the gulls. Keep the last minute."),
    ("Switchback", "Forest", "Pine needles in the wind. No road noise after dusk."),
];
struct Archive {
    ws: WorkspaceState,
    disk: FileBackend,
    theme: Slot<(DirectionTheme, bool)>,
    coast: bool,
    search: TextEdit,
    table: TableState,
    preview: Option<Take>,
}
impl Archive {
    fn save(&mut self, _: &mut Tx) {
        self.theme.debounce = 0.; // Flush on close, never during an interaction.
        self.theme.set((self.ws.theme, self.ws.is_dark()), 0.);
        if let Some(job) = self.theme.take_save(0.) {
            for receipt in self.disk.batch(vec![job]) {
                if let Err(e) = self.theme.acknowledge(receipt, 0.) { eprintln!("Saving theme: {e}"); }
            }
        }
    }
    fn visible(&self) -> Vec<Take> {
        let query = self.search.text.trim().to_lowercase();
        let mut takes: Vec<_> = TAKES.into_iter().filter(|(name, site, _)|
            (!self.coast || *site == "Coast") && name.to_lowercase().contains(&query)).collect();
        if let Some((column, order)) = self.table.sort() {
            takes.sort_by_key(|t| if column == "site" { t.1 } else { t.0 });
            if order == SortDir::Descending { takes.reverse(); }
        }
        takes
    }
}
fn view(s: &Archive, cx: &mut Cx<Archive>) -> El {
    let p = s.ws.paint(cx);
    let nav = SidebarSection::new("library", "Recordings")
        .item(NavItem::new("all", &icons::INBOX, "All takes").selected(!s.coast)
            .on_press(|s: &mut Archive| s.coast = false))
        .item(NavItem::new("coast", &icons::STAR, "Coast").selected(s.coast)
            .on_press(|s: &mut Archive| s.coast = true))
        .item(NavItem::new("commands", &icons::SEARCH, "Commands").utility(true)
            .on_press(|s: &mut Archive| s.ws.palette.open()));
    let takes = std::rc::Rc::new(s.visible());
    let current = takes.iter().find(|t| Some(t.0) == s.table.cursor()).or(takes.first()).copied();
    let ids = takes.clone();
    let count = takes.len();
    let table = DataTable::from_lens(lens!(Archive => table), move |_| count, move |_, i| ids[i].0.into())
        .column(p, "name", "Take", 320., false).column(p, "site", "Location", 180., false)
        .empty(text("No matching takes").color(p.text()))
        .build(p, s, move |_, i, key| Cell::text(if key == "site" { takes[i].1 } else { takes[i].0 }),
            |_, _, _, _| {}); // visible() reads TableState's sort directly.
    let body = col().w_full().gap(16.).px(24.).py(24.)
        .child(TextField::new("search", &s.search, |s: &mut Archive| &mut s.search)
            .label("Search takes").icon(&icons::SEARCH).build(p))
        .child(table.h(240.))
        .child(Button::new(current.map_or("Preview".into(), |t| format!("Preview {}", t.0)))
            .key("preview").disabled(current.is_none())
            .on_press(move |s: &mut Archive| s.preview = current).build(p));
    AppFrame::new("Field notes", s, lens!(Archive => ws), body)
        .primary_action("theme", &icons::PALETTE, p.theme.label(), &[], |s, tx| {
            s.ws.palette.open();
            s.ws.run_builtin("direction", tx);
        })
        .nav_sections([nav]).focus_return("commands").overlays(|p, layers| {
            if let Some((title, site, notes)) = s.preview {
                let media = text(notes).font(p.headline()).color(p.text()).wrap();
                QuickLook::new("take", media, title, |s: &mut Archive| s.preview = None)
                    .meta(site).focus_return("preview").mount(p, layers);
            }
        }).build(cx)
}
fn app(disk: FileBackend) -> io::Result<App<Archive>> {
    let prefs = disk.read()?;
    let saved = prefs.get("theme").map(String::as_str);
    let codec = Codec {
        encode: |&(theme, dark): &(DirectionTheme, bool)| format!("{}:{dark}", theme.id()),
        decode: |raw| {
            let (id, dark) = raw.split_once(':')?;
            Some((DirectionTheme::from_id(id)?, dark.parse().ok()?))
        },
        normalize: Some,
    };
    let theme = Slot::load("theme", (DirectionTheme::Studio, false), codec, saved, None)
        .ok_or(io::ErrorKind::InvalidData)?;
    let &(direction, dark) = theme.get();
    let ws = WorkspaceState::new(direction, dark);
    let mut spec = AppSpec::without_init("Field notes", SIZE, view);
    (spec.fonts, spec.families) = (fonts::FONTS, fonts::FAMILIES);
    spec.poll = Some(|s, t, tx| s.ws.tick(t, tx, &mut []) | s.ws.layers.tick(t, tx));
    spec.on_key = Some(|s, e, tx| s.preview.is_none() &&
        s.ws.handle_key::<Archive>(e, tx.text_focused(), tx, || "commands".into(), |_, _| {}));
    Ok(spec.with_state(Archive { ws, disk, theme, coast: false, search: TextEdit::new(""),
        table: TableState::new().key("takes"), preview: None }).on_close(Archive::save).on_quit(Archive::save))
}
fn main() -> io::Result<()> {
    app(FileBackend::xdg("field-notes")?)?.run();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{A11yAuditOptions, Env, Key, KeyEvent};

    #[test]
    fn filter_preview_and_return() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("field-notes-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let disk = FileBackend::new(dir.join("prefs"));
        for (theme, dark) in [(DirectionTheme::Studio, false), (DirectionTheme::Editorial, true)] {
            let mut rt = app(disk.clone())?.headless_runtime(SIZE, Env::new(dark, 1.));
            rt.state.ws.dark = Some(dark);
            rt.frame(0.);
            rt.click("theme");
            rt.frame(0.02);
            rt.settle_all();
            rt.frame(0.02);
            rt.key(KeyEvent { key: Key::Text(theme.label().into()), mods: Default::default() });
            rt.frame(0.02);
            rt.click(&format!("palette-row-theme:{}", theme.id()));
            rt.frame(0.02);
            assert_eq!(rt.state.ws.theme, theme);
            assert!(!rt.state.ws.palette.is_open());
            rt.click("search-input");
            rt.frame(0.02);
            rt.key(KeyEvent { key: Key::Text("FERRY".into()), mods: Default::default() });
            rt.frame(0.02);
            assert_eq!(rt.state.visible(), [TAKES[1]]);
            for open in [false, true] {
                if open { rt.click("preview"); }
                rt.frame(0.02);
                rt.settle_all();
                rt.frame(0.02);
                assert_eq!(rt.state.preview, open.then_some(TAKES[1]));
                let issues = rt.a11y_audit_with(&A11yAuditOptions::all());
                assert!(issues.is_empty(), "{issues:?}");
            }
            rt.key(KeyEvent { key: Key::Escape, mods: Default::default() });
            rt.frame(0.02);
            rt.settle_all();
            rt.frame(1.);
            assert!(rt.state.preview.is_none());
            assert_eq!(rt.presented_focus_key(), Some("preview"));
            assert!(rt.next_wake().is_none());
            rt.state.save(&mut Tx::default());
            let restored = app(disk.clone())?.headless_runtime(SIZE, Env::new(false, 1.));
            assert_eq!((restored.state.ws.theme, restored.state.ws.is_dark()), (theme, dark));
        }
        std::fs::remove_dir_all(dir)
    }
}
