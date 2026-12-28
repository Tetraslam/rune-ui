//! Keyboard navigation helpers: two-key chord state machine (`g` → `i`/`s`/`a`), floating chord
//! bar overlay, and typing-safe list navigation dispatcher (`j`/`k`/`↑`/`↓`/`g`/`G`/`Enter`/`Esc`).

use rune::{El, Key, KeyEvent, row, text};

use crate::surface::{self, SurfaceLevel};
use crate::theme::Paint;

/// Cycle a host's visible view tabs. Mount only outside dialogs and forms.
/// Returns `None` for modified or editor-owned Tab, and for an absent current tab.
pub fn cycle_tab<T: Copy + Eq>(ev: &KeyEvent, typing: bool, tabs: &[T], current: T) -> Option<T> {
    if typing || ev.key != Key::Tab || ev.mods.cmd || ev.mods.ctrl || ev.mods.alt {
        return None;
    }
    let at = tabs.iter().position(|&tab| tab == current)?;
    let delta = if ev.mods.shift { tabs.len() - 1 } else { 1 };
    Some(tabs[(at + delta) % tabs.len()])
}

/// State machine for a two-key prefix chord (e.g. pressing `g` arms Go-To navigation).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChordState {
    pub active: bool,
    pub prefix: &'static str,
    expires: Option<u64>,
}

impl ChordState {
    pub const fn new(prefix: &'static str) -> Self {
        Self { active: false, prefix, expires: None }
    }

    pub fn arm(&mut self) {
        self.active = true;
        self.expires = None;
    }

    pub fn arm_at(&mut self, now: f64) {
        self.active = true;
        self.expires = Some((now + 0.8).to_bits());
    }

    pub fn cancel(&mut self) -> bool {
        let was = self.active;
        self.active = false;
        self.expires = None;
        was
    }

    /// If armed, disarms and returns the second key character (if it is a plain text key).
    pub fn consume(&mut self, ev: &KeyEvent) -> Option<char> {
        if !self.active {
            return None;
        }
        self.active = false;
        self.expires = None;
        if ev.mods.cmd || ev.mods.alt || ev.mods.ctrl {
            return None;
        }
        match &ev.key {
            Key::Text(t) => t.chars().next().filter(|_| t.chars().count() == 1),
            _ => None,
        }
    }
}

impl crate::Tickable for ChordState {
    fn deadline(&self) -> Option<f64> { self.expires.map(f64::from_bits) }
    fn advance(&mut self, now: f64) -> bool {
        if self.active && self.expires.is_none() { self.arm_at(now); }
        self.deadline().is_some_and(|at| now >= at) && self.cancel()
    }
}

/// One destination shown in a [`ChordBar`].
#[derive(Clone, Debug)]
pub struct ChordHint {
    pub key: String,
    pub label: String,
}

impl ChordHint {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self { key: key.into(), label: label.into() }
    }
}

/// Floating bottom bar shown while a two-key [`ChordState`] is armed.
pub struct ChordBar {
    prefix: String,
    hints: Vec<ChordHint>,
}

impl ChordBar {
    pub fn new(prefix: impl Into<String>, hints: Vec<ChordHint>) -> Self {
        Self { prefix: prefix.into(), hints }
    }

    pub fn mount(self, p: Paint, layer: &mut Vec<El>) {
        let content = row()
            .key("chord-bar")
            .h(36.0)
            .px(12.0)
            .gap(12.0)
            .center_y()
            .child(text(format!("{} →", self.prefix)).font(p.strong()).color(p.accent()).nowrap())
            .children(self.hints.into_iter().enumerate().map(|(i, h)| {
                row()
                    .key(format!("chord-{i}"))
                    .gap(5.0)
                    .center_y()
                    .child(surface::mini_caps(p, &format!("cc-{i}"), &[h.key.as_str()], 18.0))
                    .child(text(h.label).font(p.description()).color(p.muted()).nowrap())
            }));
        let panel = surface::apply(content, p, SurfaceLevel::Overlay, p.m.radii.lg);
        layer.push(
            row()
                .key("chord-layer")
                .inert()
                .transition(crate::motion::modal_panel(p))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pb(24.0)
                .items_end()
                .justify_center()
                .child(panel),
        );
    }
}

/// High-level list navigation intent produced by [`dispatch_list_key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKeyAction {
    Move(isize),
    Extend(isize),
    JumpStart,
    JumpEnd,
    Open,
    SelectAll,
    ClearSelection,
}

/// Maps standard desktop list keys (`j`/`k`, `↑`/`↓`, `Shift+J`/`Shift+K`, `Home`/`End`, `G`,
/// `Enter`, `Cmd/Ctrl+A`, `Esc`) into a [`ListKeyAction`]. Returns `None` while `typing` is true.
pub fn dispatch_list_key(ev: &KeyEvent, typing: bool) -> Option<ListKeyAction> {
    if typing {
        return None;
    }
    if ev.is_command('a') && !ev.mods.shift && !ev.mods.alt {
        return Some(ListKeyAction::SelectAll);
    }
    if ev.mods.cmd || ev.mods.alt || ev.mods.ctrl {
        return None;
    }
    match &ev.key {
        Key::Down => Some(if ev.mods.shift { ListKeyAction::Extend(1) } else { ListKeyAction::Move(1) }),
        Key::Up => Some(if ev.mods.shift { ListKeyAction::Extend(-1) } else { ListKeyAction::Move(-1) }),
        Key::Home => Some(ListKeyAction::JumpStart),
        Key::End => Some(ListKeyAction::JumpEnd),
        Key::Enter => Some(ListKeyAction::Open),
        Key::Escape => Some(ListKeyAction::ClearSelection),
        Key::Text(t) => match t.as_str() {
            "j" => Some(ListKeyAction::Move(1)),
            "k" => Some(ListKeyAction::Move(-1)),
            "J" => Some(ListKeyAction::Extend(1)),
            "K" => Some(ListKeyAction::Extend(-1)),
            "G" => Some(ListKeyAction::JumpEnd),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Mods;

    fn ev(key: Key) -> KeyEvent {
        KeyEvent { key, mods: Mods::default() }
    }

    #[test]
    fn chord_timeout() {
        use crate::Tickable;
        let mut c = ChordState::new("g");
        c.arm_at(1.0);
        assert!(!c.advance(1.79));
        assert!(c.advance(1.8));
        assert_eq!(c.deadline(), None);
        assert_eq!(c.consume(&ev(Key::Text("i".into()))), None);
    }

    #[test]
    fn chord_arms_and_consumes_one_char() {
        let mut c = ChordState::new("g");
        c.arm();
        assert_eq!(c.consume(&ev(Key::Text("i".into()))), Some('i'));
        assert!(!c.active);
    }

    #[test]
    fn list_key_respects_typing_guard() {
        assert_eq!(dispatch_list_key(&ev(Key::Text("j".into())), true), None);
        assert_eq!(dispatch_list_key(&ev(Key::Text("j".into())), false), Some(ListKeyAction::Move(1)));
        assert_eq!(dispatch_list_key(&ev(Key::Text("g".into())), false), None);
        assert_eq!(dispatch_list_key(&ev(Key::Enter), false), Some(ListKeyAction::Open));
    }
}
