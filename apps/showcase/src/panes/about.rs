//! Generic About pane with theme-reactive app mark, version copy, update check, and links.

use rune::{El, Tx};
use rune_ui::{AboutLink, AboutPane, Paint, SettingsDisclosure, SettingsRow, Toast, icons, page};

use crate::state::Studio;

pub fn view(s: &Studio, p: Paint) -> El {
    let about = AboutPane::new("Rune UI Studio", &s.about.version)
        .tagline("43 design-direction themes & reusable desktop primitives on Rune")
        .build_id("local-dev")
        .channel(s.general.channel)
        .copy_version(
            p,
            &s.copy_version,
            |st: &mut Studio| &mut st.copy_version,
            |st: &mut Studio, tx: &mut Tx| st.toast(Toast::new("Copied version"), tx),
        )
        .update(s.about.update.clone())
        .on_update(|st: &mut Studio, tx: &mut Tx| st.update_action(tx))
        .update_row(
            SettingsDisclosure::new("whats-new", "What's new in 0.1.0", s.about.release_notes_open)
                .on_toggle(|st: &mut Studio| st.about.release_notes_open = !st.about.release_notes_open)
            .row(
                SettingsRow::new("note-1", "43 direction themes (Light & Dark)")
                    .description("Complete coverage of tetrastack/directions with distinct surface physics and bundled typography.")
                    .build(p),
            )
            .row(
                SettingsRow::new("note-2", "Desktop workspace primitives")
                    .description("SplitPane, ListRow/ListState, TabBar, SearchBar, Composer, Badge, StatusBar, KeyHintBar, ChordBar.")
                    .build(p),
            )
            .build(p),
        )
        .link(AboutLink::new("docs", &icons::BOOK, "Documentation", "README.md & component recipes"))
        .link(AboutLink::new("themes", &icons::PALETTE, "Direction Sources", "~/Programming/tetrastack/directions"))
        .on_link(|st: &mut Studio, id, tx| {
            st.toast(Toast::new(format!("Opened {id}")), tx);
        })
        .copyright("Local personal UI kit · MIT")
        .build(p);

    page(p, "about", [about])
}
