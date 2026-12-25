//! Floating surfaces share the runtime's collision solver, focus return and menu aim tracker.
//! Keep one TooltipGroup per toolbar and a HoverPath per citation stack. Pass the frame's
//! monotonic clock when building; callbacks schedule just the next deadline, never a poll.
use crate::Paint;
use rune::{El, PointerPress, Tx};
pub use rune_kit::{MenuEntry as ContextEntry, MenuItem as ContextItem, Placement, Popover};

#[derive(Default, Debug)]
pub struct TooltipGroup {
    target: Option<(String, f64)>,
    warm_until: Option<f64>,
}
impl TooltipGroup {
    pub fn visible(&self, key: &str, now: f64) -> bool {
        self.target.as_ref().is_some_and(|(id, at)| id == key && now >= *at)
    }
    fn change(&mut self, key: &str, inside: bool, now: f64) -> Option<f64> {
        if inside {
            let warm =
                self.warm_until.is_some_and(|t| now <= t) || self.target.as_ref().is_some_and(|(_, at)| now >= *at);
            let at = if warm { now } else { now + 0.45 };
            self.target = Some((key.to_owned(), at));
            return (!warm).then_some(at);
        }
        if self.visible(key, now) {
            self.warm_until = Some(now + 0.32);
        }
        self.dismiss(key);
        None
    }
    fn dismiss(&mut self, key: &str) {
        if self.target.as_ref().is_some_and(|(id, _)| id == key) {
            self.target = None;
        }
    }
}
pub struct Tooltip<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub group: &'a TooltipGroup,
    pub now: f64,
}
impl Tooltip<'_> {
    pub fn build<S: 'static>(
        self,
        p: Paint,
        trigger: El,
        access: fn(&mut S) -> &mut TooltipGroup,
        layer: &mut Vec<El>,
    ) -> El {
        let id = self.key.to_owned();
        let close = id.clone();
        let focus = id.clone();
        let trigger = trigger
            .on_hover_change(move |s: &mut S, over, tx| {
                if let Some(at) = access(s).change(&id, over, tx.clock()) {
                    tx.wake_at(at);
                }
            })
            .on_focus_change(move |s: &mut S, on, tx| {
                if on {
                    access(s).target = Some((focus.clone(), tx.clock()))
                } else {
                    access(s).dismiss(&focus)
                }
            });
        rune_kit::Tooltip::new(self.key)
            .trigger(trigger)
            .text(p.k, self.label)
            .open(self.group.visible(self.key, self.now))
            .on_escape(move |s: &mut S, _| access(s).dismiss(&close))
            .build(p.k, layer)
    }
}

/// Each depth owns a single sibling. Descendant entry cancels pending ancestor dismissal;
/// crossing the gap into a child does not destroy the parent card.
#[derive(Default, Debug)]
pub struct HoverPath(Vec<(String, Option<f64>)>);
impl HoverPath {
    pub fn visible(&self, depth: usize, key: &str, now: f64) -> bool {
        self.0.get(depth).is_some_and(|(id, _)| id == key)
            && self.0[..=depth].iter().all(|(_, until)| until.is_none_or(|t| now < t))
    }
    fn change(&mut self, depth: usize, key: &str, inside: bool, now: f64) -> Option<f64> {
        if let Some(expired) = self.0.iter().position(|(_, until)| until.is_some_and(|t| t <= now)) {
            self.0.truncate(expired);
        }
        if inside && depth <= self.0.len() {
            if !self.visible(depth, key, now) {
                self.0.truncate(depth);
                self.0.push((key.to_owned(), None));
            }
            for (_, until) in &mut self.0[..=depth] {
                *until = None;
            }
            return None;
        }
        if self.visible(depth, key, now) && depth + 1 == self.0.len() {
            let at = now + 0.23;
            for (_, until) in &mut self.0 {
                *until = Some(at);
            }
            return Some(at);
        }
        None
    }
    pub fn close_from(&mut self, depth: usize) {
        self.0.truncate(depth);
        for (_, until) in &mut self.0 {
            *until = None;
        }
    }
}
pub struct HoverCard<'a> {
    pub key: &'a str,
    pub depth: usize,
    pub path: &'a HoverPath,
    pub now: f64,
}
impl HoverCard<'_> {
    /// Construct descendants only while open. Parent first in the layer so descendants
    /// resolve their anchor in the parent and paint above it, even after collision flips.
    pub fn nested<S: 'static>(
        self,
        p: Paint,
        trigger: El,
        access: fn(&mut S) -> &mut HoverPath,
        layer: &mut Vec<El>,
        content: impl FnOnce(&mut Vec<El>) -> El,
    ) -> El {
        let mut children = Vec::new();
        let body = if self.path.visible(self.depth, self.key, self.now) {
            content(&mut children)
        } else {
            rune::el()
        };
        let trigger = self.build(p, trigger, body, access, layer);
        layer.extend(children);
        trigger
    }

    pub fn build<S: 'static>(
        self,
        p: Paint,
        trigger: El,
        content: El,
        access: fn(&mut S) -> &mut HoverPath,
        layer: &mut Vec<El>,
    ) -> El {
        let id = self.key.to_owned();
        let d = self.depth;
        let focus = id.clone();
        rune_kit::HoverCard::new(self.key)
            .trigger(trigger)
            .child(content)
            .surface_fill(p.spec.bg_card)
            .open(self.path.visible(d, self.key, self.now))
            .on_hover_tx(move |s: &mut S, on, tx| {
                if let Some(at) = access(s).change(d, &id, on, tx.clock()) {
                    tx.wake_at(at);
                }
            })
            .on_trigger_focus_tx(move |s: &mut S, on, tx| {
                if let Some(at) = access(s).change(d, &focus, on, tx.clock()) {
                    tx.wake_at(at);
                }
            })
            .on_escape(move |s: &mut S, _| access(s).close_from(d))
            .build(p.k, layer)
    }
}

/// Use `ContextItem::submenu_entries` with stable item keys, including in nested menus.
#[derive(Default)]
pub struct ContextMenu {
    point: Option<PointerPress>,
    state: rune_kit::MenuState,
}
impl ContextMenu {
    /// Let global shortcuts defer to menu navigation while open.
    pub fn is_open(&self) -> bool {
        self.state.is_open()
    }

    pub fn open(&mut self, point: PointerPress) {
        self.point = Some(point);
        self.state.close();
        self.state.open();
    }
    pub fn close(&mut self) {
        self.state.close();
        self.point = None;
    }
    pub fn build<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        trigger: El,
        items: Vec<ContextItem>,
        access: fn(&mut S) -> &mut Self,
        layer: &mut Vec<El>,
    ) -> El {
        let trigger = trigger
            .focusable(true)
            .on_secondary_press(move |s: &mut S, point, _: &mut Tx| access(s).open(point));
        self.menu(p, key, trigger, items, access).build(p.k, layer)
    }
    /// Mount one point menu for many virtualized triggers. Each cell calls
    /// `open` itself so selection and anchoring change in the same event.
    pub fn mount<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        items: Vec<ContextItem>,
        access: fn(&mut S) -> &mut Self,
        layer: &mut Vec<El>,
    ) {
        self.menu(p, key, rune::el(), items, access).build_overlay(p.k, layer);
    }
    fn menu<S: 'static>(
        &self,
        p: Paint,
        key: &str,
        trigger: El,
        items: Vec<ContextItem>,
        access: fn(&mut S) -> &mut Self,
    ) -> rune_kit::Menu {
        let mut menu = rune_kit::context_menu(key, trigger, self.point)
            .open_state(&self.state, move |s: &mut S| &mut access(s).state)
            .surface_fill(p.spec.bg_card)
            .border_color(p.spec.border_strong)
            .on_close(move |s: &mut S| access(s).close());
        for item in items {
            menu = menu.item(item);
        }
        menu
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leaving_parent_after_child_timed_out_closes_the_stack() {
        let mut path = HoverPath::default();
        path.change(0, "a", true, 0.);
        path.change(1, "b", true, 0.1);
        path.change(1, "b", false, 0.2);
        path.change(0, "a", true, 0.3);
        assert!(path.visible(0, "a", 1.));
        assert!(!path.visible(1, "b", 1.));
        assert!(path.change(0, "a", false, 1.).is_some());
        assert!(!path.visible(0, "a", 1.3));
    }
    #[test]
    fn cold_warm_and_stale_exit() {
        let mut t = TooltipGroup::default();
        assert_eq!(t.change("a", true, 0.), Some(0.45));
        assert!(!t.visible("a", 0.44));
        t.change("a", false, 0.46);
        t.change("b", true, 0.5);
        t.change("a", false, 0.51);
        assert!(t.visible("b", 0.51));
        t.change("b", false, 0.6);
        assert!(t.change("c", true, 1.).is_some());
    }
    #[test]
    fn citations_bridge_and_replace() {
        let mut h = HoverPath::default();
        h.change(0, "a", true, 0.);
        h.change(0, "a", false, 0.1);
        h.change(1, "b", true, 0.2);
        assert!(h.visible(0, "a", 1.));
        h.change(1, "c", true, 1.);
        h.change(1, "b", false, 1.1);
        assert!(h.visible(1, "c", 2.));
        h.change(1, "c", false, 2.);
        assert!(!h.visible(0, "a", 2.3));
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Runtime, col, el};
    #[derive(Default)]
    struct Host {
        menu: ContextMenu,
        picked: usize,
    }
    fn view(s: &Host, _: &mut Cx<Host>) -> El {
        let p = Paint::new(true, crate::Density::Standard, 1.);
        let mut layer = Vec::new();
        let item = ContextItem::new("Export")
            .key("export")
            .submenu_entries(vec![ContextEntry::item(
                ContextItem::new("Image")
                    .key("image")
                    .on_select(|s: &mut Host| s.picked += 1),
            )]);
        let area = s.menu.build(
            p,
            "actions",
            el().key("area").size(500., 300.),
            vec![item],
            |s: &mut Host| &mut s.menu,
            &mut layer,
        );
        col().size(500., 300.).child(area).children(layer)
    }
    #[test]
    fn secondary_press_opens_a_keyboard_cascade_near_the_edge() {
        let mut rt = Runtime::new(Host::default(), view, (500., 300.), Env::new(true, 1.));
        rt.frame(0.);
        rt.secondary_down(490., 285.);
        rt.secondary_up(490., 285.);
        rt.frame(0.1);
        rt.settle_all();
        rt.frame(0.2);
        assert!(rt.state.menu.state.is_open());
        for k in [Key::Down, Key::Right] {
            rt.key(KeyEvent {
                key: k,
                mods: Default::default(),
            });
            rt.frame(0.1);
            rt.settle_all();
            rt.frame(0.1);
        }
        assert_eq!(rt.state.menu.state.open_submenu_path(), ["export"]);
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Default::default(),
        });
        rt.frame(0.1);
        assert_eq!(rt.state.picked, 1);
        assert!(!rt.state.menu.state.is_open());
    }
}
