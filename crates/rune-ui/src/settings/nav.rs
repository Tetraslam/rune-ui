//! The shell's navigation: items in the sidebar (or pills in the compact top bar) and the quiet
//! labels over their groups.

use rune::{Current, El, Icon, Spring, Transition, Tx, TxHandler, col, el, icon, row, text};

use super::shell_style::ShellStyle;
use crate::ornament;
use crate::theme::{Paint, Selection};

/// The gap between the compact top bar's tabs.
pub(crate) const TAB_GAP: f32 = 2.0;

/// A group of destinations. Compact windows keep the tabs and omit the heading.
pub struct SidebarSection {
    key: String,
    title: String,
    items: Vec<NavItem>,
}

impl SidebarSection {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self { key: key.into(), title: title.into(), items: Vec::new() }
    }

    pub fn item(mut self, item: NavItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn build(self, p: Paint, style: ShellStyle) -> impl Iterator<Item = El> {
        let heading = (!self.items.is_empty() && !self.title.is_empty() && !p.layout.compact_nav)
            .then(|| nav_group(p, self.key, &self.title));
        heading.into_iter().chain(self.items.into_iter().map(move |item| item.shell(style).build(p)))
    }
}

/// One navigation item in the shell's sidebar (or a compact pill in the `< 800` pt top bar).
///
/// Selection lands at once. Hover follows the direction’s release curve. In the
/// sidebar its hit area takes half the gap to each neighbour, so the pointer is always over one.
pub struct NavItem {
    key: String,
    title: String,
    icon: &'static Icon,
    selected: bool,
    trailing: Option<El>,
    count: Option<usize>,
    shortcut: Vec<String>,
    press: Option<TxHandler>,
    shell: ShellStyle,
    utility: bool,
}

impl NavItem {
    pub fn new(key: impl Into<String>, icon: &'static Icon, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon,
            selected: false,
            trailing: None,
            count: None,
            shortcut: Vec::new(),
            press: None,
            shell: ShellStyle::default(),
            utility: false,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Dresses the item for the shell it sits in: pass the style given to
    /// [`SettingsShell::style`](super::SettingsShell::style). [`ShellStyle::FloatingPanel`] by
    /// default.
    pub fn shell(mut self, style: ShellStyle) -> Self {
        self.shell = style;
        self
    }

    /// Marks the item as a tool, not a place (a command palette, settings): it keeps its icon
    /// where the direction gives places a mark of their own, such as a route bullet.
    pub fn utility(mut self, utility: bool) -> Self {
        self.utility = utility;
        self
    }

    /// A tabular figure, including zero, spoken as part of the destination.
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }

    pub fn shortcut(mut self, keys: &[&str]) -> Self {
        self.shortcut = keys.iter().map(|k| k.to_string()).collect();
        self
    }

    /// Custom content at the item's end.
    pub fn trailing(mut self, trailing: El) -> Self {
        self.trailing = Some(trailing);
        self
    }

    /// [`Self::trailing`] when there is something to show.
    pub fn trailing_opt(mut self, trailing: Option<El>) -> Self {
        self.trailing = trailing;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.press = Some(TxHandler::new(f));
        self
    }

    pub fn build(self, p: Paint) -> El {
        let c = &p.k.c;
        let on = self.selected;
        let compact = p.layout.compact_nav;
        let look = self.shell.nav(p);
        // A solid selection knocks the item's copy and glyph out of it.
        let knocked = on && ornament::selection_is_solid(p);
        let (on_ink, secondary) = ornament::selected_inks(p);
        let glyph = match (knocked, look.accent_icons, on) {
            (true, _, _) => on_ink,
            (false, true, _) => c.icon_accent,
            (false, false, true) => c.icon_base,
            (false, false, false) => c.icon_muted,
        };
        let title = text(self.title.clone())
            .key("title")
            .font(if on && look.strong_selected { p.strong() } else { p.row_title() })
            .color(if knocked { on_ink } else if on { c.text_base } else { c.text_muted })
            .a11y_hidden();
        let title = if compact { title } else { title.grow(1.0).truncate() };
        let mut pill = row()
            .key("pill")
            .h(look.height)
            .px(if compact { 9.0 } else { p.m.sidebar_px })
            .gap(if compact { 6.0 } else { 8.0 })
            .center_y();
        if p.spec.idiom.selection == Selection::Cursor && !compact {
            pill = pill.pl(p.m.sidebar_px + 9.0);
        }
        // The selection goes on first, so its shapes lie under the item's content.
        pill = match (on, p.spec.idiom.selection) {
            (false, _) => crate::interact::hover_echo(pill, p, look.radius),
            // A wash is tinted over whatever ground the sidebar actually stands on.
            (true, Selection::Wash) => p.corner(pill, look.radius).fill(look.selected_fill),
            (true, _) => ornament::selected(pill, p, look.radius),
        };
        let pill = if knocked { p.corner(pill, look.radius).fill(p.spec.select_fill) } else { pill };
        let mut pill = pill
            .children(match if compact { crate::theme::NavMark::Icon } else { p.spec.idiom.nav } {
                crate::theme::NavMark::Icon => Some(icon(self.icon, look.icon).key("icon").color(glyph).a11y_hidden()),
                crate::theme::NavMark::Text => None,
                crate::theme::NavMark::Bullet if self.utility => Some(icon(self.icon, look.icon).key("icon").color(glyph).a11y_hidden()),
                crate::theme::NavMark::Bullet => Some(ornament::route_bullet(p, &self.title, look.icon + 2.0)),
                crate::theme::NavMark::Dash => Some(text("-").key("dash").font(p.row_title()).color(glyph).a11y_hidden()),
            })
            .child(title)
            .children(self.trailing);
        let mut label = self.title;
        if let Some(n) = self.count {
            label.push_str(&format!(" {n}"));
            let ink = if knocked { secondary } else if on { p.text() } else { p.faint() };
            pill = pill.child(text(n.to_string()).key("count").font(p.tabular(p.meta())).color(ink).nowrap().a11y_hidden());
        }
        if !self.shortcut.is_empty() {
            label.push_str(", ");
            label.push_str(&self.shortcut.join(" "));
            pill = pill.child(crate::surface::mini_caps(p, "shortcut", &self.shortcut, 17.0));
        }
        if !compact {
            pill = pill.w_full();
        }
        // Half the gap above and below belongs to this item; the pill inside it paints.
        let half = if compact { 0.0 } else { p.m.nav_gap / 2.0 };
        let (enter, exit) = crate::interact::hover_curves(p);
        let mut item = col()
            .key(self.key)
            .role("button")
            .label(label)
            .h(look.height + 2.0 * half)
            .py(half)
            .hover_group()
            .transition(Transition::none())
            .hover_motion(enter, exit)
            .group_motion(enter, exit)
            // Colours land at once; the item still rides its sidebar's flight.
            .motion(Spring::NONE)
            .child(pill);
        if !compact {
            item = item.w_full();
        }
        if on {
            item = item.current(Current::Page);
        }
        if let Some(press) = self.press {
            item = item.on_press(press);
        }
        // A click selects the page without leaving a ring behind; Tab still lands here.
        item.focusable(true)
            .keyboard_focus_only()
            .focus_selected(on)
            .focus_ring(crate::interact::ring(p).0, crate::interact::ring_offset(p, -(half + 2.0)), crate::interact::ring(p).2)
    }
}

/// A quiet label over a group of navigation items in the sidebar; nothing in the compact top
/// bar (`< 800` pt).
pub fn nav_group(p: Paint, key: impl Into<String>, label: &str) -> El {
    if p.layout.compact_nav {
        // Tabs read as one strip; the groups' labels only sort the sidebar's list. It gives back
        // the strip's gap after it, so it takes no room at all.
        return el().key(key.into()).w(0.0).h(0.0).mr(-TAB_GAP).a11y_hidden();
    }
    // The same form the direction gives every section label, a size quieter.
    row()
        .key(key.into())
        .w_full()
        .px(p.m.sidebar_px)
        .pt(12.0)
        .pb(5.0)
        .child(ornament::section_label(p, "group-label", label, 3).grow(1.0).shrink().min_w(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{App, AppSpec, Cx, Env};
    #[test]
    fn compact_tabs_keep_their_spoken_suffixes() {
        for width in [600., 960.] {
            let size = (width, 200.);
            let spec = AppSpec::new(
                "nav",
                size,
                || (),
                |_: &(), cx: &mut Cx<()>| {
                    let p = Paint::from_cx(cx, Some(false), crate::Density::Standard);
                    col().key("window").w_full().children(
                        SidebarSection::new("group", "Mail")
                            .item(
                                NavItem::new("inbox", &crate::icons::INBOX, "Inbox")
                                    .count(0)
                                    .selected(true),
                            )
                            .item(
                                NavItem::new("find", &crate::icons::SEARCH, "Find")
                                    .shortcut(&["Ctrl", "K"]),
                            )
                            .build(p, ShellStyle::default()),
                    )
                },
            );
            let mut rt = App::new(spec).headless_runtime(size, Env::new(false, 1.));
            rt.frame(0.);
            rt.settle_all();
            rt.frame(0.02);
            for label in ["Inbox 0", "Find, Ctrl K"] {
                assert!(
                    rt.elements()
                        .iter()
                        .any(|e| e.role == "button" && e.label.as_deref() == Some(label))
                );
            }
            assert_eq!(rt.find("group").is_some(), width >= 800.);
        }
    }
}
