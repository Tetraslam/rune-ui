//! Per-window owner tree. Paint `entries` back to front (last is topmost), report the
//! owning layer of hit descendants, and apply the returned effects *after* dispatch.
//! No callback runs during removal and a close never recurses through app code.
//!
//! ```
//! use rune_ui::layers::*;
//! let mut stack = LayerStack::default();
//! let modal = stack.push(None, Layer::alert("discard", ModalScope::Window));
//! let kind = LayerKind::Popover { eat_outside_press: true };
//! let menu = stack.push_capturing(modal, Layer::new("options", kind), Some("more"));
//! assert!(stack.is_within(menu, modal.ok_or("no modal")?));
//! let tx = stack.escape(false, 0.0);
//! assert_eq!(tx.focus.resolve(|key| key == "more"), Some("more"));
//! assert_eq!(stack.entries().len(), 1);
//! # Ok::<(), &str>(())
//! ```
use crate::Tickable;
use std::collections::HashSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LayerId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DismissReason {
    EscapeKey,
    OutsidePress,
    FocusOut,
    WindowBlur,
    OwnerLost,
    ParentClosed,
    ActionChosen,
    CloseButton,
    Imperative,
}
impl DismissReason {
    pub const fn is_dismissal(self) -> bool {
        matches!(
            self,
            Self::EscapeKey | Self::OutsidePress | Self::FocusOut | Self::WindowBlur
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalScope {
    Window,
    ContentInset,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    Modal { scope: ModalScope },
    Popover { eat_outside_press: bool },
    HoverCard { depth: u8 },
    Persistent,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum FocusReturn {
    Captured(Option<String>),
    Key(String),
    FallbackChain(Vec<String>),
    #[default]
    None,
}
impl FocusReturn {
    pub fn resolve(&self, live: impl Fn(&str) -> bool) -> Option<&str> {
        match self {
            Self::Captured(Some(k)) | Self::Key(k) if live(k) => Some(k),
            Self::FallbackChain(keys) => keys.iter().find(|k| live(k)).map(String::as_str),
            _ => None,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Layer {
    pub key: String,
    pub kind: LayerKind,
    pub anchor_keys: Vec<String>,
    pub focus_return: FocusReturn,
    pub close_on_escape: bool,
    pub close_on_outside_press: bool,
    pub close_on_window_blur: bool,
}
impl Layer {
    pub fn new(key: impl Into<String>, kind: LayerKind) -> Self {
        let transient = matches!(kind, LayerKind::Popover { .. } | LayerKind::HoverCard { .. });
        Self {
            key: key.into(),
            kind,
            anchor_keys: vec![],
            focus_return: FocusReturn::None,
            close_on_escape: kind != LayerKind::Persistent,
            close_on_outside_press: kind != LayerKind::Persistent,
            close_on_window_blur: transient,
        }
    }
    pub fn alert(key: impl Into<String>, scope: ModalScope) -> Self {
        Self {
            close_on_outside_press: false,
            ..Self::new(key, LayerKind::Modal { scope })
        }
    }
}
#[derive(Clone, Debug)]
pub struct LayerEntry {
    pub id: LayerId,
    pub parent: Option<LayerId>,
    pub layer: Layer,
    unlock: Option<f64>,
}
#[derive(Debug, Default)]
pub struct Transaction {
    pub consumed: bool,
    pub closed: Vec<(LayerId, DismissReason)>,
    pub focus: FocusReturn,
}
#[derive(Default)]
pub struct LayerStack {
    entries: Vec<LayerEntry>,
    next: u64,
    os_dialog_depth: u32,
    drag_started_inside: Option<LayerId>,
}
impl LayerStack {
    pub fn entries(&self) -> &[LayerEntry] {
        &self.entries
    }
    fn entry(&self, id: LayerId) -> Option<&LayerEntry> {
        self.entries.iter().find(|e| e.id == id)
    }
    fn top(&self) -> Option<&LayerEntry> {
        self.entries
            .iter()
            .rev()
            .find(|e| e.layer.kind != LayerKind::Persistent)
    }
    /// Reject detached owners, duplicate keys, and new transients behind a modal.
    pub fn push(&mut self, parent: Option<LayerId>, layer: Layer) -> Option<LayerId> {
        let persistent = layer.kind == LayerKind::Persistent;
        if self.entries.iter().any(|e| e.layer.key == layer.key)
            || parent.is_some_and(|id| self.entry(id).is_none_or(|e| e.layer.kind == LayerKind::Persistent))
            || (!persistent && !matches!(layer.kind, LayerKind::Modal { .. }) && !self.focus_allowed(parent, true))
        {
            return None;
        }
        self.next = self.next.checked_add(1)?;
        let id = LayerId(self.next);
        let index = if persistent {
            self.entries.len()
        } else {
            self.entries.partition_point(|e| e.layer.kind != LayerKind::Persistent)
        };
        self.entries.insert(
            index,
            LayerEntry {
                id,
                parent,
                layer,
                unlock: None,
            },
        );
        Some(id)
    }
    pub fn is_within(&self, mut target: Option<LayerId>, ancestor: LayerId) -> bool {
        while let Some(e) = target.and_then(|id| self.entry(id)) {
            if e.id == ancestor {
                return true;
            }
            target = e.parent
        }
        false
    }
    pub fn hit(&self, key: &str) -> Option<LayerId> {
        self.entries
            .iter()
            .rev()
            .find(|e| e.layer.key == key || e.layer.anchor_keys.iter().any(|k| k == key))
            .map(|e| e.id)
    }
    pub fn focus_allowed(&self, target: Option<LayerId>, in_content: bool) -> bool {
        if let Some(id) = target {
            let Some(e) = self.entry(id) else { return false };
            if e.layer.kind == LayerKind::Persistent {
                return true;
            }
        }
        self.entries
            .iter()
            .rev()
            .find(|e| matches!(e.layer.kind,LayerKind::Modal{scope} if in_content||scope==ModalScope::Window))
            .is_none_or(|e| self.is_within(target, e.id))
    }
    /// Capture a return target at the instant of opening, never at close time.
    pub fn push_capturing(
        &mut self,
        parent: Option<LayerId>,
        mut layer: Layer,
        focused: Option<&str>,
    ) -> Option<LayerId> {
        layer.focus_return = FocusReturn::Captured(focused.map(str::to_owned));
        self.push(parent, layer)
    }
    pub fn lock_until(&mut self, id: LayerId, deadline: f64) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.id == id) {
            e.unlock = deadline.is_finite().then_some(deadline)
        }
    }
    pub fn close(&mut self, id: LayerId, reason: DismissReason, now: f64) -> Transaction {
        let mut tx = Transaction::default();
        let Some(root) = self.entry(id) else { return tx };
        if self.os_dialog_depth > 0 && matches!(reason, DismissReason::WindowBlur | DismissReason::FocusOut) {
            return tx;
        }
        tx.consumed = true;
        if reason.is_dismissal()
            && self
                .entries
                .iter()
                .any(|e| e.unlock.is_some_and(|t| t > now) && self.is_within(Some(e.id), id))
        {
            return tx;
        }
        if self.is_within(self.top().map(|e| e.id), id)
            && !matches!(reason, DismissReason::WindowBlur | DismissReason::FocusOut)
        {
            tx.focus = root.layer.focus_return.clone()
        }
        let mut removed = HashSet::from([id]);
        self.entries.retain(|e| {
            if e.id == id || e.parent.is_some_and(|p| removed.contains(&p)) {
                removed.insert(e.id);
                tx.closed.push((
                    e.id,
                    if e.id == id {
                        reason
                    } else {
                        DismissReason::ParentClosed
                    },
                ));
                false
            } else {
                true
            }
        });
        tx.closed.reverse();
        if self.drag_started_inside.is_some_and(|i| removed.contains(&i)) {
            self.drag_started_inside = None
        }
        tx
    }
    pub fn escape(&mut self, composing: bool, now: f64) -> Transaction {
        if composing || self.os_dialog_depth > 0 {
            return Transaction::default();
        }
        let Some(e) = self.top() else {
            return Transaction::default();
        };
        if !e.layer.close_on_escape {
            return Transaction {
                consumed: true,
                ..Default::default()
            };
        }
        self.close(e.id, DismissReason::EscapeKey, now)
    }
    /// One decision on down. Never re-target a release into a newly exposed layer.
    pub fn pointer_down(&mut self, target: Option<LayerId>, in_content: bool, now: f64) -> Transaction {
        self.drag_started_inside = target;
        let Some(e) = self.top() else {
            return Transaction::default();
        };
        if target
            .and_then(|i| self.entry(i))
            .is_some_and(|t| t.layer.kind == LayerKind::Persistent)
            || self.is_within(target, e.id)
            || (!in_content
                && matches!(
                    e.layer.kind,
                    LayerKind::Modal {
                        scope: ModalScope::ContentInset
                    }
                ))
        {
            return Transaction::default();
        }
        let eat = matches!(
            e.layer.kind,
            LayerKind::Modal { .. }
                | LayerKind::Popover {
                    eat_outside_press: true
                }
        ) || !self.focus_allowed(target, in_content);
        if !e.layer.close_on_outside_press {
            return Transaction {
                consumed: eat,
                ..Default::default()
            };
        }
        let mut tx = self.close(e.id, DismissReason::OutsidePress, now);
        tx.consumed = eat || tx.closed.is_empty();
        if !tx.consumed {
            tx.focus = FocusReturn::None
        }
        tx
    }
    /// Focus changes within a portalled subtree belong to the same focus scope.
    pub fn focus_changed(&mut self, target: Option<LayerId>, now: f64) -> Transaction {
        let Some(top) = self.top() else {
            return Transaction::default();
        };
        if !matches!(top.layer.kind, LayerKind::Popover { .. } | LayerKind::HoverCard { .. })
            || self.is_within(target, top.id)
            || target
                .and_then(|id| self.entry(id))
                .is_some_and(|e| e.layer.kind == LayerKind::Persistent)
        {
            return Transaction::default();
        }
        self.close(top.id, DismissReason::FocusOut, now)
    }
    pub fn pointer_up(&mut self) -> Option<LayerId> {
        self.drag_started_inside.take()
    }
    pub fn begin_os_dialog(&mut self) {
        self.os_dialog_depth = self.os_dialog_depth.saturating_add(1)
    }
    pub fn end_os_dialog(&mut self) {
        self.os_dialog_depth = self.os_dialog_depth.saturating_sub(1)
    }
    pub fn window_blur(&mut self, now: f64) -> Transaction {
        self.drag_started_inside = None;
        if self.os_dialog_depth != 0 {
            return Transaction::default();
        }
        let mut tx = Transaction::default();
        while let Some(e) = self.top().filter(|e| e.layer.close_on_window_blur) {
            let step = self.close(e.id, DismissReason::WindowBlur, now);
            if step.closed.is_empty() {
                break;
            }
            tx.closed.extend(step.closed)
        }
        tx
    }
    /// Once per committed frame. Supply only mounted owners, not exit snapshots.
    pub fn prune(&mut self, mounted: impl Fn(LayerId) -> bool) -> Transaction {
        let mut tx = Transaction::default();
        while let Some(e) = self.entries.iter().find(|e| !mounted(e.id)) {
            let step = self.close(e.id, DismissReason::OwnerLost, 0.);
            tx.closed.extend(step.closed);
            if step.focus != FocusReturn::None {
                tx.focus = step.focus
            }
        }
        tx
    }
}
impl Tickable for LayerStack {
    fn deadline(&self) -> Option<f64> {
        self.entries.iter().filter_map(|e| e.unlock).min_by(f64::total_cmp)
    }
    fn advance(&mut self, now: f64) -> bool {
        let mut changed = false;
        for e in &mut self.entries {
            if e.unlock.is_some_and(|t| t <= now) {
                e.unlock = None;
                changed = true
            }
        }
        changed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn menu(k: &str) -> Layer {
        Layer::new(
            k,
            LayerKind::Popover {
                eat_outside_press: true,
            },
        )
    }
    #[test]
    fn nested() {
        let mut s = LayerStack::default();
        let toast = s.push(None, Layer::new("toast", LayerKind::Persistent));
        let alert = s.push(None, Layer::alert("confirm", ModalScope::Window));
        assert!(s.pointer_down(None, true, 0.).consumed);
        assert!(!s.pointer_down(toast, true, 0.).consumed);
        assert!(!s.focus_allowed(None, true));
        let mut m = menu("picker");
        m.anchor_keys.push("trigger".into());
        let child = s.push(alert, m);
        assert_eq!(s.hit("trigger"), child);
        assert_eq!(s.entries().last().map(|e| e.id), toast);
        assert!(!s.pointer_down(child, true, 0.).consumed);
        assert_eq!(s.pointer_up(), child);
        assert!(!s.escape(true, 0.).consumed);
        assert_eq!(s.escape(false, 0.).closed, [(child.unwrap(), DismissReason::EscapeKey)]);
        assert_eq!(s.entries().len(), 2)
    }
    #[test]
    fn native_and_zombies() {
        let mut s = LayerStack::default();
        let mut m = menu("root");
        m.focus_return = FocusReturn::FallbackChain(vec!["gone".into(), "next".into()]);
        let root = s.push(None, m);
        let child = s.push(root, menu("child")).unwrap();
        s.begin_os_dialog();
        s.begin_os_dialog();
        s.end_os_dialog();
        assert!(s.window_blur(0.).closed.is_empty());
        s.end_os_dialog();
        s.lock_until(child, 2.);
        assert!(s.window_blur(1.).closed.is_empty());
        assert!(s.advance(2.));
        let tx = s.prune(|id| Some(id) != root);
        assert_eq!(tx.closed[0], (child, DismissReason::ParentClosed));
        assert_eq!(tx.focus.resolve(|k| k == "next"), Some("next"));
        assert!(s.entries().is_empty());
        assert!(s.push(root, menu("bad")).is_none())
    }

    #[test]
    fn child_handoff_and_scope() {
        let mut stack = LayerStack::default();
        let panel = stack.push(None, Layer::alert("panel", ModalScope::ContentInset));
        assert!(stack.focus_allowed(None, false));
        assert!(!stack.focus_allowed(None, true));
        let parent = stack.push(panel, menu("menu"));
        let child = stack.push_capturing(parent, menu("nested"), Some("submenu-trigger"));
        assert!(stack.is_within(child, panel.unwrap()));
        assert!(!stack.focus_changed(child, 0.).consumed);
        let tx = stack.escape(false, 0.);
        assert_eq!(tx.closed, [(child.unwrap(), DismissReason::EscapeKey)]);
        assert_eq!(tx.focus.resolve(|_| true), Some("submenu-trigger"));
        assert!(tx.focus.resolve(|_| false).is_none());
        stack.begin_os_dialog();
        assert!(stack.focus_changed(None, 0.).closed.is_empty());
        stack.end_os_dialog();
        assert_eq!(
            stack.focus_changed(panel, 0.).closed,
            [(parent.unwrap(), DismissReason::FocusOut)]
        );
        assert!(!stack.pointer_down(None, false, 0.).consumed);
    }
    #[test]
    fn lock_expiry_and_click_through() {
        let mut stack = LayerStack::default();
        let id = stack
            .push(
                None,
                Layer::new(
                    "preview",
                    LayerKind::Popover {
                        eat_outside_press: false,
                    },
                ),
            )
            .unwrap();
        stack.lock_until(id, 1.);
        let tx = stack.pointer_down(None, true, 0.9);
        assert!(tx.consumed && tx.closed.is_empty());
        assert_eq!(stack.deadline(), Some(1.));
        let tx = stack.pointer_down(None, true, 1.);
        assert!(!tx.consumed);
        assert_eq!(tx.closed, [(id, DismissReason::OutsidePress)]);
        assert_eq!(stack.deadline(), None);
        assert!(stack.close(id, DismissReason::Imperative, 1.).closed.is_empty());
    }
}
