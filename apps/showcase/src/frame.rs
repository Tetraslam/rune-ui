//! The window: a sidebar that says which direction this is and where you are, beside the open
//! view. Everything that floats over it (palette, dialogs, toasts) mounts here.

use rune::{Cx, El, Tx, col, el, icon, row, text};
use rune_ui::{
    ButtonTone,
    AppShell, CommandPalette, NavItem, Paint, ToastOverlay, icons, nav_group, ornament, surface,
};

use crate::data::Mailbox;
use crate::state::{App, PRIMARY, View};
use crate::{commands, overlays, views};

pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    cx.keyboard_focus_only();
    let p = Paint::from_cx_themed(cx, s.theme, s.dark, s.density);
    let mut layer = Vec::new();
    let body = match s.view {
        View::Mail(_) => views::mail::view(s, p),
        View::Runs => views::runs::view(s, p),
        View::Settings => views::settings::view(s, p, &mut layer),
    };
    let settings = s.view == View::Settings;
    // A caption bar names the window, as an operating system's does.
    let title = if settings { s.view.title().to_owned() } else { format!("{} \u{2013} Tidewater", s.view.title()) };
    let shell = AppShell::new(title, body).fill_body(!settings).style(s.shell).sidebar_toggle(false).sidebar_top(SIDEBAR_TOP);
    // Settings is a page with a title. The working views lead with their own toolbar, and keep
    // a header only where the direction's header is a structure of its own.
    let shell = if settings { shell.header(true) } else { shell.header_idiomatic() };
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

    if let [prefix] = s.chord.prefix() && !s.palette.is_open() && s.dialog.is_none() {
        let hints = s.chord.hints(Default::default())
            .filter_map(|cmd| cmd.keys.get(1).map(|k| rune_ui::ChordHint::new(k.key, cmd.label)))
            .collect();
        rune_ui::ChordBar::new(prefix.key, hints).mount(p, &mut layer);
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
    let appearance = if p.dark() { "Dark" } else { "Light" };
    p.corner(row().key("direction-switcher").w_full().h(44.0).px(p.m.sidebar_px).gap(10.0).center_y(), p.m.radii.md)
        .role("button")
        .label(format!("{} {} · {appearance}, change direction", s.theme.label(), s.theme.category().short()))
        .focusable(true)
        .focus_ring(2.0, 0.0, p.k.c.border_focus)
        .hover(p.k.c.hover)
        .press(p.k.c.pressed)
        .on_press(|s: &mut App, tx: &mut Tx| {
            s.palette.open();
            s.palette.push_step(commands::theme_step(s.theme));
            tx.instant();
        })
        .child(swatch(p, 22.0))
        .child(
            col()
                .key("names")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(text(s.theme.label()).key("direction-name").font(p.strong()).color(p.text()).truncate())
                .child(
                    text(format!("{} · {appearance}", s.theme.category().short()))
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
    use rune_ui::theme::SurfaceStyle;
    let shell = row().key("compose").w_full().h(32.0).px(10.0).gap(8.0).center_y();
    // The window's one leading action. In 1995 it is a raised push button, never a sunk field.
    let field = if p.spec.surface_style == SurfaceStyle::BevelClassic {
        rune_ui::button::dress(shell, p, ButtonTone::Neutral, 0.0, true).press_offset(1.0, 1.0)
    } else if p.spec.idiom.header == rune_ui::theme::HeaderStyle::Striped {
        rune_ui::button::dress(shell, p, ButtonTone::Neutral, p.spec.button_radius.unwrap_or(6.0), true)
    } else if p.spec.surface_style == SurfaceStyle::AquaGloss || p.theme == rune_ui::DirectionTheme::BraunFunctionalism {
        // Among gels an action is a raised, lit button; only fields are recessed.
        rune_ui::button::dress(shell, p, ButtonTone::Neutral, p.m.radii.md, true)
    } else {
        surface::control_field(shell, p, p.m.radii.md, false)
    };
    let field = rune_ui::interact::focus_ring(field.role("button").label("New message").focusable(true), p, 0.0)
        .on_press(|s: &mut App, tx: &mut Tx| s.start_compose(tx))
        .child(icon(&icons::PENCIL, 15.0).color(p.text()).a11y_hidden())
        .child(text("New message").font(p.row_title()).color(p.text()).grow(1.0).truncate())
        .child(surface::mini_caps(p, "compose-key", &["C"], 17.0));
    row().key("compose-slot").w_full().pt(8.0).pb(14.0).child(field)
}

/// A count at the end of a navigation item: a plain figure in the row's own ink.
fn count(p: Paint, n: usize, on: bool) -> Option<El> {
    let knocked = on && ornament::selection_is_solid(p);
    let ink = if knocked { ornament::selected_inks(p).1 } else if on { p.text() } else { p.faint() };
    (n > 0).then(|| text(n.to_string()).key("count").font(p.tabular(p.meta())).color(ink).nowrap())
}

fn nav(s: &App, p: Paint) -> Vec<El> {
    let mailbox = |m: Mailbox, glyph| {
        let on = s.view == View::Mail(m);
        let n = match m {
            Mailbox::Inbox => s.unread_in(m),
            Mailbox::Drafts => s.count_in(m),
            _ => 0,
        };
        NavItem::new(format!("nav-{}", m.key()), glyph, m.title())
            .selected(on)
            .shell(s.shell)
            .on_press(move |s: &mut App| s.go(View::Mail(m)))
            .trailing_opt(count(p, n, on))
            .build(p)
            .label(if n > 0 { format!("{} {n}", m.title()) } else { m.title().to_owned() })
    };
    vec![
        mailbox(Mailbox::Inbox, &icons::INBOX),
        mailbox(Mailbox::Drafts, &icons::FILE),
        mailbox(Mailbox::Sent, &icons::SEND),
        mailbox(Mailbox::Archive, &icons::ARCHIVE),
        nav_group(p, "group-lab", "Lab"),
        NavItem::new("nav-runs", &icons::CHART, "Runs")
            .selected(s.view == View::Runs)
            .shell(s.shell)
            .on_press(|s: &mut App| s.go(View::Runs))
            .build(p),
    ]
}

/// The two things that are not places in the work: every command, and the settings.
fn foot(s: &App, p: Paint) -> El {
    let on = s.view == View::Settings;
    let keys = |key: &str, caps: &[&str]| surface::mini_caps(p, key, caps, 17.0);
    col()
        .key("sidebar-foot")
        .w_full()
        .child(
            NavItem::new("nav-commands", &icons::SEARCH, "Commands")
                .utility(true)
                .shell(s.shell)
                .trailing(keys("commands-keys", &[PRIMARY, "K"]))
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
                .trailing_opt((!on).then(|| keys("settings-keys", &[","])))
                .on_press(|s: &mut App| s.go(View::Settings))
                .build(p),
        )
}
