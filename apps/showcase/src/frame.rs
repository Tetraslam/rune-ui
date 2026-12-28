//! The window: a sidebar that says which direction this is and where you are, beside the open
//! view. Everything that floats over it (palette, dialogs, toasts) mounts here.

use rune::{Cx, El, Tx, col, el, icon, row, text};
use rune_ui::{
    Button, ButtonTone,
    AppShell, CommandPalette, NavItem, Paint, ToastOverlay, icons, SidebarSection,
};

use crate::data::Mailbox;
use crate::state::{App, PRIMARY, RunFilter, Split, View};
use crate::{commands, overlays, views};

pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    cx.keyboard_focus_only();
    let p = s.paint(cx);
    let mut layer = Vec::new();
    let body = match s.view {
        View::Mail(_) => views::mail::view(s, p, cx),
        View::Runs => views::runs::view(s, p, cx),
        View::Settings => views::settings::view(s, p, &mut layer),
    };
    let settings = s.view == View::Settings;
    if settings && s.dialog.is_none() && !s.palette.is_open() { cx.press_on_return(); }
    // A caption bar names the window, as an operating system's does.
    let title = if settings { s.view.title().to_owned() } else { format!("{} \u{2013} Tidewater", s.view.title()) };
    let shell = AppShell::new(title, body).fill_body(!settings).style(s.shell).sidebar_toggle(false).sidebar_top(SIDEBAR_TOP);
    // Settings is a page with a title. The working views lead with their own toolbar, and keep
    // a header only where the direction's header is a structure of its own.
    let shell = if settings { shell.header(true).action(views::settings::search(s, p, &mut layer)) } else { shell.header_idiomatic() };
    let line = status(s);
    // A window with nothing to count has no status line at all.
    let shell = if line.is_empty() { shell } else { shell.status(line) };
    let window = shell
        .head(switcher(s, p))
        .head(compose(p))
        .nav(nav(s, p))
        .foot(foot(s, p))
        .sidebar(&s.sidebar, |s: &mut App| &mut s.sidebar)
        .build(p);

    if let [prefix] = s.commands.prefix() && !s.palette.is_open() && s.dialog.is_none() {
        let hints = s.commands.hints(Default::default())
            .filter_map(|cmd| cmd.keys.get(1).map(|k| rune_ui::ChordHint::new(k.key, cmd.label)))
            .collect();
        rune_ui::ChordBar::new(prefix.key, hints).mount(p, &mut layer);
    }
    if !settings && s.dialog.is_none() && !s.palette.is_open() {
        layer.push(el().key("view-keys").absolute(0., 0.).key_layer(view_key));
    }
    overlays::mount(s, p, &mut layer);
    if s.palette.is_open() {
        CommandPalette::new(&s.palette, commands::items(s), |s: &mut App| &mut s.palette, commands::run)
            .placeholder("Go to a view, change direction, or run a command")
            .focus_return(if p.layout.compact_nav || !s.sidebar.open { s.view_focus() } else { "direction-switcher".into() })
            .restore_focus_on_run(true)
            .mount(p, &mut layer);
    }
    ToastOverlay::new(&s.toasts, |s: &mut App| &mut s.toasts)
        .on_action(|s: &mut App, _id, action, tx: &mut Tx| s.toast_action(action, tx))
        .mount(p, cx, &mut layer);
    rune_kit::root(window, layer)
}

fn view_key(s: &mut App, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
    use rune_ui::keyboard::cycle_tab;
    if s.dialog.is_some() || s.palette.is_open() || !s.layers.entries().is_empty() {
        return false;
    }
    if s.mailbox().is_some() && ev.key == rune::Key::Escape && views::mail::exit_editor(s, tx) {
        return true;
    }
    let typing = tx.text_focused() || s.is_typing();
    let key = match s.view {
        View::Mail(Mailbox::Inbox) if s.list.picked.is_empty() => {
            let Some(next) = cycle_tab(ev, typing, &Split::ALL, s.split) else { return false };
            s.split = next;
            s.list = rune_ui::ListState::new();
            next.key()
        }
        View::Runs => {
            let Some(next) = cycle_tab(ev, typing, &RunFilter::ALL, s.run_filter) else { return false };
            s.run_filter = next;
            if let Some(&first) = s.visible_runs().first() { s.select_run(first); }
            next.key()
        }
        _ => return false,
    };
    s.commands.cancel();
    tx.focus(format!("tab-{key}"), true);
    true
}

/// What the open view holds, for windows that have a status line.
fn status(s: &App) -> String {
    match s.view {
        View::Mail(m) => {
            let (n, unread) = (s.visible().len(), s.unread_in(m));
            if unread > 0 { format!("{n} messages, {unread} unread") } else { format!("{n} messages") }
        }
        View::Runs => format!("{} runs, 1 running", s.visible_runs().len()),
        View::Settings => String::new(),
    }
}

/// Where the sidebar's content starts: level with the panel's first line of content.
const SIDEBAR_TOP: f32 = 12.0;

/// The direction this window is drawn in, and the way to change it. It is the one thing about
/// this app that is always true, so it takes the place an account switcher would.
fn switcher(s: &App, p: Paint) -> El {
    let appearance = match (s.theme, p.dark()) {
        (rune_ui::DirectionTheme::Specimen, _) => s.specimen_palette.for_dark(p.dark()).label(),
        (_, true) => "Dark",
        (_, false) => "Light",
    };
    p.corner(row().key("direction-switcher").w_full().h(44.0).px(p.m.sidebar_px).gap(10.0).center_y(), p.m.radii.md)
        .role("button")
        .label(format!("{} · {appearance}, change direction", s.theme.label()))
        .focusable(true)
        .focus_ring(2.0, 0.0, p.k.c.border_focus)
        .hover(p.k.c.hover)
        .press(p.k.c.pressed)
        .on_press(App::directions)
        .child(swatch(p, 22.0))
        .child(
            col()
                .key("names")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(text(s.theme.label()).key("direction-name").font(p.strong()).color(p.text()).truncate())
                .child(
                    text(appearance)
                        .key("direction-meta")
                        .font(p.meta())
                        .color(p.faint())
                        .truncate(),
                ),
        )
        .child(icon(&icons::CHEVRON_UP_DOWN, 14.0).color(p.faint()).a11y_hidden())
}

/// The direction in one tile: its paper, its ink and its accent, in its own corner.
pub fn swatch(p: Paint, size: f32) -> El {
    let s = p.spec;
    let r = if p.m.radii.md == 0.0 { 0.0 } else { size * 0.27 };
    let half = size / 2.0;
    p.corner(el().key("swatch").size(size, size), r)
        .fill(s.bg_card)
        .border(p.hair.max(0.5), s.border_strong)
        .clip_rounded(p.round(r))
        .child(el().key("ink").absolute(0.0, half).w(half).h(half).fill(s.ink).a11y_hidden())
        .child(el().key("accent").absolute(half, half).w(half).h(half).fill(s.accent).a11y_hidden())
        .a11y_hidden()
}

fn compose(p: Paint) -> El {
    let field = Button::new("New message")
        .key("compose")
        .tone(ButtonTone::Neutral)
        .icon(&icons::PENCIL)
        .shortcut_caps(&["C"])
        .on_press(|s: &mut App, tx: &mut Tx| s.start_compose(tx))
        .build(p)
        .w_full();
    row().key("compose-slot").w_full().pt(8.0).pb(14.0).child(field)
}

fn nav(s: &App, p: Paint) -> impl Iterator<Item = El> {
    let mailbox = |m: Mailbox, glyph| {
        let item = NavItem::new(format!("nav-{}", m.key()), glyph, m.title())
            .selected(s.view == View::Mail(m))
            .on_press(move |s: &mut App| s.go(View::Mail(m)));
        let n = match m {
            Mailbox::Inbox => s.unread_in(m),
            Mailbox::Drafts => s.count_in(m),
            _ => 0,
        };
        if n > 0 { item.count(n) } else { item }
    };
    let mail = SidebarSection::new("group-mail", "")
        .item(mailbox(Mailbox::Inbox, &icons::INBOX))
        .item(mailbox(Mailbox::Drafts, &icons::FILE))
        .item(mailbox(Mailbox::Sent, &icons::SEND))
        .item(mailbox(Mailbox::Archive, &icons::ARCHIVE));
    let lab = SidebarSection::new("group-lab", "Lab").item(
        NavItem::new("nav-runs", &icons::CHART, "Runs")
            .selected(s.view == View::Runs)
            .on_press(|s: &mut App| s.go(View::Runs)),
    );
    [mail, lab].into_iter().flat_map(move |section| section.build(p, s.shell))
}

/// The two things that are not places in the work: every command, and the settings.
fn foot(s: &App, p: Paint) -> El {
    let on = s.view == View::Settings;
    col()
        .key("sidebar-foot")
        .w_full()
        .child(
            NavItem::new("nav-commands", &icons::SEARCH, "Commands")
                .utility(true)
                .shell(s.shell)
                .shortcut(&[PRIMARY, "K"])
                .on_press_tx(|s: &mut App, tx: &mut Tx| {
                    s.palette.open();
                    tx.instant();
                })
                .build(p),
        )
        .child(
            NavItem::new("nav-settings", &icons::SETTINGS, "Settings")
                .utility(true)
                .selected(on)
                .shell(s.shell)
                .shortcut(if on { &[] } else { &[","] })
                .on_press(|s: &mut App| s.go(View::Settings))
                .build(p),
        )
}
