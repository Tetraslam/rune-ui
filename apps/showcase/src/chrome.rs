//! Main window chrome for Rune UI Studio: responsive AppShell/SettingsShell, live theme badge,
//! grouped navigation, quick-jump ⌘K palette, appearance/density foot switches, and toasts.

use rune::{Cx, El, Tx, col, row, text};
use rune_ui::{
    AppShell, Badge, ChordBar, ChordHint, CommandPalette, Density, NavItem, Paint, Segmented, SettingsSearch,
    ShellStyle, SidebarState, StatusBar, StatusPill, ToastOverlay, Tone, app_mark, nav_group,
};

use crate::state::{PRIMARY, Pane, Studio, searchable_settings};
use crate::{actions, commands, panes};

pub fn view(s: &Studio, cx: &mut Cx<Studio>) -> El {
    cx.keyboard_focus_only();
    let p = Paint::from_cx_themed(cx, s.theme, s.dark, s.density);
    let dark = p.dark();
    let mut layer = Vec::new();
    let body = panes::body(s, p, &mut layer);
    let search_bar = search_and_jump(s, p, &mut layer);

    let mut shell = AppShell::new(s.pane.title(), body).fill_body(s.pane.is_full_bleed());
    // Show the active direction badge in the pane header for quick orientation.
    let mode_tag = if dark { "Dark" } else { "Light" };
    shell = shell.action(
        Badge::new(format!("{} · {mode_tag}", s.theme.label()))
            .key("active-theme-badge")
            .tone(Tone::Accent)
            .build(p),
    );
    if s.pane == Pane::Settings {
        shell = shell.action(actions::header_button(s, p, &mut layer));
    }

    let shell = shell
        .style(s.shell)
        .head(identity(s, p))
        .head(search_bar.mb(6.0))
        .compact_head(search_and_jump_compact(s, p, &mut layer))
        .nav(nav(s, p))
        .foot(switches(s, p, dark))
        .compact_foot(compact_appearance(dark, p))
        .sidebar(&s.sidebar, |s: &mut Studio| &mut s.sidebar);

    let window = shell.build(p);
    panes::modals::mount(s, p, &mut layer);
    if s.workspace.chord.active {
        ChordBar::new(
            "g",
            vec![
                ChordHint::new("w", "Workspace"),
                ChordHint::new("t", "Themes"),
                ChordHint::new("c", "Controls"),
                ChordHint::new("s", "Settings"),
                ChordHint::new("Esc", "Cancel"),
            ],
        )
        .mount(p, &mut layer);
    }
    if s.palette.is_open() {
        CommandPalette::new(
            &s.palette,
            commands::items(s, dark),
            |s: &mut Studio| &mut s.palette,
            commands::run,
        )
        .placeholder("Jump to a pane, switch direction theme, or run a command…")
        .focus_return("quick-jump")
        .mount(p, &mut layer);
    }
    ToastOverlay::new(&s.toasts, |s: &mut Studio| &mut s.toasts)
        .on_action(|s: &mut Studio, _id, action_id, tx: &mut Tx| s.handle_toast_action(action_id, tx))
        .mount(p, cx, &mut layer);

    rune_kit::root(window, layer)
}

fn identity(s: &Studio, p: Paint) -> El {
    row()
        .key("identity")
        .px(p.m.sidebar_px)
        .pb(10.0)
        .gap(10.0)
        .center_y()
        .child(app_mark(p, 24.0))
        .child(
            col()
                .key("names")
                .min_w(0.0)
                .child(text("Rune UI").key("app-name").font(p.strong()).color(p.text()).truncate())
                .child(text(s.theme.label()).key("app-tagline").font(p.meta()).color(p.faint()).truncate()),
        )
}

fn open_palette(s: &mut Studio, tx: &mut Tx) {
    s.palette.open();
    tx.instant();
}

fn search_and_jump(s: &Studio, p: Paint, layer: &mut Vec<El>) -> El {
    if p.layout.compact_nav {
        return rune::el().key("sidebar-search-unused");
    }
    SettingsSearch::new(
        "settings-search",
        &s.search,
        searchable_settings(),
        |s: &mut Studio| &mut s.search,
        |s: &mut Studio, pane_key, _row_key, _tx| {
            if let Some(pane) = Pane::from_key(pane_key) {
                s.go(pane);
            }
        },
    )
    .placeholder("Jump…")
    .quick_jump(&[PRIMARY, "K"], open_palette)
    .build(p, layer)
}

fn search_and_jump_compact(s: &Studio, p: Paint, layer: &mut Vec<El>) -> El {
    if !p.layout.compact_nav {
        return rune::el().key("compact-search-unused");
    }
    SettingsSearch::new(
        "settings-search",
        &s.search,
        searchable_settings(),
        |s: &mut Studio| &mut s.search,
        |s: &mut Studio, pane_key, _row_key, _tx| {
            if let Some(pane) = Pane::from_key(pane_key) {
                s.go(pane);
            }
        },
    )
    .placeholder("Jump…")
    .fluid(140.0, 220.0)
    .quick_jump(&[PRIMARY, "K"], open_palette)
    .build(p, layer)
}

fn nav(s: &Studio, p: Paint) -> Vec<El> {
    let unread = s.workspace.threads.iter().filter(|t| t.unread).count();
    let item = |pane: Pane| {
        let mut item = NavItem::new(format!("nav-{}", pane.key()), pane.icon(), pane.title())
            .selected(s.pane == pane)
            .shell(s.shell)
            .on_press(move |s: &mut Studio| s.go(pane));
        if pane == Pane::Workspace && unread > 0 {
            let count = StatusPill::new(unread.to_string()).key("unread-count").tone(Tone::Accent).tabular(true).compact(true);
            item = item.trailing(count.build(p));
        }
        if pane == Pane::Themes {
            let count = StatusPill::new("43").key("theme-count").tone(Tone::Muted).tabular(true).compact(true);
            item = item.trailing(count.build(p));
        }
        item.build(p)
    };
    vec![
        nav_group(p, "group-app", "Application"),
        item(Pane::Workspace),
        item(Pane::Themes),
        nav_group(p, "group-kit", "Components"),
        item(Pane::Controls),
        item(Pane::Settings),
        item(Pane::Shortcuts),
        item(Pane::Modals),
        item(Pane::About),
    ]
}

pub fn sidebar_room(p: Paint, sidebar: &SidebarState, style: ShellStyle) -> f32 {
    sidebar.room_in(p, style)
}

pub fn density_control(p: Paint, current: Density, width: f32) -> Segmented {
    let labels: Vec<&str> = Density::ALL.iter().map(|d| d.label()).collect();
    let control = Segmented::new("density-switch", &labels, Some(current.index())).label("Density").width(Some(width));
    let tight = !control.labels_fit(p);
    control
        .compact(tight)
        .on_pick(|s: &mut Studio, index, tx: &mut Tx| {
            tx.instant();
            s.set_density(Density::from_index(index));
        })
}

fn appearance_control(key: &str, dark: bool, width: Option<f32>) -> Segmented {
    let control = Segmented::new(key, &["Light", "Dark"], Some(usize::from(dark))).label("Appearance");
    let control = match width {
        Some(w) => control.width(Some(w)),
        None => control.fit(),
    };
    control.on_pick(|s: &mut Studio, index, tx: &mut Tx| s.set_dark(index == 1, tx))
}

fn compact_appearance(dark: bool, p: Paint) -> El {
    appearance_control("compact-appearance", dark, None).build(p)
}

fn switches(s: &Studio, p: Paint, dark: bool) -> El {
    let width = sidebar_room(p, &s.sidebar, s.shell);
    let appearance = appearance_control("appearance-switch", dark, Some(width)).build(p);
    let density = density_control(p, s.density, width).build(p);
    let status = StatusBar::new("studio-status", "Live · 86 themes")
        .tone(Tone::Success)
        .build(p);
    col()
        .key("switches")
        .pt(10.0)
        .gap(6.0)
        .child(status)
        .child(appearance)
        .child(density)
}
