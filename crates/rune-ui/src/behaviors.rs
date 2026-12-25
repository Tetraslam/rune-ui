//! Shared input controllers. Indices are ephemeral; persist item identities instead.
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
/// Typed characters within this many seconds of each other build one type-ahead query.
pub const TYPEAHEAD_RESET: f64 = 0.8;
/// How far a resting pointer must travel, in window points, before it takes the highlight back
/// from the keyboard: more than a hand's tremor, less than any deliberate move.
pub const POINTER_SLOP: f32 = 1.5;

/// Whether the pointer over a list's rows may move its highlight. Rows the keyboard or a scroll
/// slides under a resting pointer report it at the same window point, so only a pointer that
/// really travels takes the highlight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum PointerState {
    /// Not seen over the rows since the list opened.
    #[default]
    Unseen,
    /// Resting at this window point since the keyboard or a scroll last moved the rows: it must
    /// travel [`POINTER_SLOP`] to steer again.
    Parked([f32; 2]),
    /// Steering the highlight; last seen at this window point.
    Tracking([f32; 2]),
}

impl PointerState {
    /// The keyboard or a scroll moved the rows: a pointer resting over them keeps still.
    pub fn park(&mut self) {
        if let Self::Tracking(at) = *self {
            *self = Self::Parked(at);
        }
    }

    /// The pointer is over the rows at window point `at`. Returns whether it really moved: a
    /// parked pointer must travel [`POINTER_SLOP`], a tracking one must not be where it was.
    pub fn moved(&mut self, at: [f32; 2]) -> bool {
        if !(at[0].is_finite() && at[1].is_finite()) {
            return false;
        }
        let moved = match *self {
            Self::Unseen => false,
            Self::Parked(from) => (at[0] - from[0]).hypot(at[1] - from[1]) >= POINTER_SLOP,
            Self::Tracking(from) => from != at,
        };
        *self = match (*self, moved) {
            (Self::Unseen, _) => Self::Parked(at),
            (_, true) => Self::Tracking(at),
            (unchanged, false) => unchanged,
        };
        moved
    }
}

/// Park after keyboard navigation or scrolling. Only real travel in window
/// coordinates can return control to the pointer.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct PointerGate(PointerState);
// Internally stored samples are finite.
impl Eq for PointerGate {}
impl PointerGate {
    pub fn park(&mut self) {
        self.0.park()
    }
    pub fn moved(&mut self, at: [f32; 2]) -> bool {
        self.0.moved(at)
    }
    pub fn tracking(&self) -> bool {
        matches!(self.0, PointerState::Tracking(_))
    }
}
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Typeahead {
    query: String,
    last: f64,
}
impl Eq for Typeahead {}
impl Typeahead {
    pub fn clear(&mut self) {
        self.query.clear()
    }
    pub fn typing(&self, now: f64) -> bool {
        !self.query.is_empty() && (0.0..=TYPEAHEAD_RESET).contains(&(now - self.last))
    }
    /// Return None from `label` to skip separators and disabled rows.
    pub fn find<'a>(
        &mut self,
        ch: char,
        now: f64,
        current: usize,
        len: usize,
        label: impl Fn(usize) -> Option<&'a str>,
    ) -> Option<usize> {
        if ch.is_control() || len == 0 || !now.is_finite() {
            return None;
        }
        if !self.typing(now) {
            self.clear()
        }
        self.last = now;
        let cycling = self.query.is_empty() || self.query.chars().eq(ch.to_lowercase());
        if self.query.is_empty() || !cycling {
            self.query.extend(ch.to_lowercase());
        }
        let n = self.query.chars().count();
        let start = if current >= len {
            0
        } else {
            (current + usize::from(cycling)) % len
        };
        (start..len).chain(0..start).find(|&i| {
            label(i).is_some_and(|s| s.chars().flat_map(char::to_lowercase).take(n).eq(self.query.chars()))
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}
#[derive(Default, Clone, Copy, Debug)]
pub struct RovingFocus {
    pub current: Option<usize>,
    pub wrap: bool,
    pub rtl: bool,
    pub page: usize,
}
impl RovingFocus {
    pub fn navigate(&mut self, key: Nav, len: usize, enabled: impl Fn(usize) -> bool) -> Option<usize> {
        self.move_in(key, len, 0, enabled)
    }
    fn move_in(&mut self, key: Nav, len: usize, cols: usize, enabled: impl Fn(usize) -> bool) -> Option<usize> {
        use Nav::*;
        let old = self.current.filter(|&i| i < len);
        let backwards = matches!(key, Left | Up | PageUp | End) ^ (self.rtl && matches!(key, Left | Right));
        let stride = if matches!(key, Up | Down | PageUp | PageDown) {
            cols.max(1)
        } else {
            1
        };
        let page = matches!(key, PageUp | PageDown);
        let edge = matches!(key, Home | End) || old.is_none();
        let at = old.unwrap_or(0);
        let mut i = if edge {
            if backwards { len.saturating_sub(1) } else { 0 }
        } else {
            at
        };
        if page && !edge {
            let delta = self.page.max(1).saturating_mul(stride);
            i = if backwards {
                at.saturating_sub(delta).max(at % stride)
            } else {
                at.saturating_add(delta).min(len - 1)
            }
        }
        // At a page boundary, search adjacent cells before giving up on a
        // disabled destination. Home/End always scan the whole projection.
        let stride = if edge || page { 1 } else { stride };
        for step in 0..len {
            if step > 0 || !(edge || page) {
                let next = if backwards {
                    i.checked_sub(stride)
                } else {
                    i.checked_add(stride).filter(|&j| j < len)
                };
                i = match next {
                    Some(j) => j,
                    None if self.wrap && !edge && !page => {
                        if backwards {
                            i + (len - 1 - i) / stride * stride
                        } else {
                            i % stride
                        }
                    }
                    None if !backwards && stride > 1 && i / stride < (len - 1) / stride => len - 1,
                    None => break,
                };
            }
            if enabled(i) {
                self.current = Some(i);
                return self.current;
            }
        }
        self.current = old.filter(|&i| enabled(i));
        self.current
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct GridFocus2D(pub RovingFocus);
impl GridFocus2D {
    pub fn navigate(
        &mut self,
        key: Nav,
        len: usize,
        columns: usize,
        enabled: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        self.0.move_in(key, len, columns.max(1), enabled)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RangeMode {
    Union,
    Replace,
}
#[derive(Clone, Debug)]
/// Store stable identities. `rows` is the current display order of selectable
/// items only; call `reconcile` on projection changes, not on every frame.
pub struct Selection<Id> {
    pub cursor: Option<Id>,
    pub anchor: Option<Id>,
    pub picked: HashSet<Id>,
    base: Option<HashSet<Id>>,
}
impl<I> Default for Selection<I> {
    fn default() -> Self {
        Self {
            cursor: None,
            anchor: None,
            picked: HashSet::new(),
            base: None,
        }
    }
}
impl<I: Clone + Eq + Hash> Selection<I> {
    /// Ctrl+A / Cmd+A acts only on this projection and never in an editor.
    pub fn select_all_key(&mut self, rows: &[I], event: &rune::KeyEvent, context: Context) -> bool {
        if context.typing || context.composing || event.mods.alt || event.mods.shift {
            return false;
        }
        if event.is_command('a')
            || (event.mods.ctrl && matches!(&event.key,rune::Key::Text(t) if t.eq_ignore_ascii_case("a")))
        {
            self.select_all(rows);
            true
        } else {
            false
        }
    }
    pub fn select_all(&mut self, rows: &[I]) {
        self.picked = rows.iter().cloned().collect();
        self.base = None;
    }
    /// `toggle` is the platform primary modifier (Cmd or Ctrl).
    pub fn click(&mut self, rows: &[I], id: &I, shift: bool, toggle: bool, mode: RangeMode) {
        let Some(i) = rows.iter().position(|v| v == id) else {
            return;
        };
        if shift {
            let a = self
                .anchor
                .as_ref()
                .or(self.cursor.as_ref())
                .and_then(|x| rows.iter().position(|v| v == x))
                .unwrap_or(i);
            self.anchor = Some(rows[a].clone());
            let base = self.base.get_or_insert_with(|| self.picked.clone());
            if mode == RangeMode::Union || toggle {
                self.picked.clone_from(base)
            } else {
                self.picked.clear()
            }
            self.picked.extend(rows[a.min(i)..=a.max(i)].iter().cloned());
        } else {
            self.base = None;
            self.anchor = Some(id.clone());
            if !toggle {
                self.picked.clear()
            }
            if !self.picked.insert(id.clone()) {
                self.picked.remove(id);
            }
        }
        self.cursor = Some(id.clone());
    }
    /// Search old neighbours, preferring the successor on ties, even across a sort.
    pub fn reconcile(&mut self, old: &[I], new: &[I]) {
        let live: HashSet<_> = new.iter().collect();
        self.picked.retain(|id| live.contains(id));
        self.base = None;
        for slot in [&mut self.cursor, &mut self.anchor] {
            if let Some(id) = slot.as_ref()
                && !live.contains(id)
            {
                *slot = old
                    .iter()
                    .position(|v| v == id)
                    .and_then(|i| {
                        old.iter()
                            .enumerate()
                            .filter(|(_, v)| live.contains(*v))
                            .min_by_key(|(j, _)| (i.abs_diff(*j), *j < i))
                            .map(|(_, v)| v)
                    })
                    .or(new.first())
                    .cloned()
            }
        }
    }
}

/// Logical primary modifier, independent of the platform's physical key.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct Stroke {
    pub key: &'static str,
    pub primary: bool,
    pub shift: bool,
    pub alt: bool,
}
impl Stroke {
    pub const fn plain(key: &'static str) -> Self {
        Self {
            key,
            primary: false,
            shift: false,
            alt: false,
        }
    }
    pub fn caps(self, mac: bool) -> Vec<&'static str> {
        let mut v = vec![];
        if self.primary {
            v.push(if mac { "⌘" } else { "Ctrl" })
        }
        if self.alt {
            v.push(if mac { "⌥" } else { "Alt" })
        }
        if self.shift {
            v.push(if mac { "⇧" } else { "Shift" })
        }
        v.push(self.key);
        v
    }
}
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Context {
    pub scope: u64,
    pub typing: bool,
    pub composing: bool,
}
#[derive(Clone, Debug)]
pub struct Command<I> {
    pub id: I,
    pub label: &'static str,
    pub scope: Option<u64>,
    pub typing: bool,
    pub repeat: bool,
    pub keys: Vec<Stroke>,
}
impl<I> Command<I> {
    pub fn new(id: I, label: &'static str, keys: impl Into<Vec<Stroke>>) -> Self {
        Self {
            id,
            label,
            keys: keys.into(),
            scope: None,
            typing: false,
            repeat: false,
        }
    }
    pub fn keycaps(&self) -> Vec<Vec<&'static str>> {
        self.keys.iter().map(|s| s.caps(cfg!(target_os = "macos"))).collect()
    }
    fn available(&self, c: Context) -> bool {
        !c.composing && (!c.typing || self.typing) && self.scope.is_none_or(|s| s == c.scope)
    }
}
#[derive(Default)]
struct Node {
    children: HashMap<Stroke, Node>,
    commands: Vec<usize>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Dispatch<I> {
    Pass,
    Consumed,
    Pending,
    Run(I),
}
#[derive(Debug, PartialEq, Eq)]
pub enum Conflict<I> {
    Duplicate(I),
    Ambiguous(I),
    Empty,
}
/// Register once per window. Cancel on pointer down, deactivation or focus transfer.
pub struct CommandRegistry<I> {
    commands: Vec<Command<I>>,
    root: Node,
    prefix: Vec<Stroke>,
    pending: Option<(Context, f64)>,
}
impl<I> Default for CommandRegistry<I> {
    fn default() -> Self {
        Self {
            commands: vec![],
            root: Node::default(),
            prefix: vec![],
            pending: None,
        }
    }
}
impl<I> CommandRegistry<I> {
    pub fn prefix(&self) -> &[Stroke] {
        &self.prefix
    }
    pub fn cancel(&mut self) -> bool {
        self.prefix.clear();
        self.pending.take().is_some()
    }
    pub fn available(&self, c: Context) -> impl Iterator<Item = &Command<I>> {
        self.commands.iter().filter(move |cmd| cmd.available(c))
    }
    pub fn hints(&self, c: Context) -> impl Iterator<Item = &Command<I>> {
        self.available(c).filter(|cmd| cmd.keys.starts_with(&self.prefix))
    }
}
impl<I: Eq + Clone> CommandRegistry<I> {
    pub fn register(&mut self, mut cmd: Command<I>) -> Result<(), Conflict<I>> {
        if cmd.keys.is_empty() || cmd.keys.iter().any(|k| k.key.is_empty()) {
            return Err(Conflict::Empty);
        }
        for key in &mut cmd.keys {
            // Reject ambiguous case aliases; Shift must be specified explicitly.
            if let Some(existing) = self
                .commands
                .iter()
                .flat_map(|c| &c.keys)
                .find(|s| s.key.eq_ignore_ascii_case(key.key))
            {
                key.key = existing.key;
            }
        }
        for other in &self.commands {
            if cmd.id == other.id {
                return Err(Conflict::Duplicate(other.id.clone()));
            }
            if (cmd.scope.is_none() || other.scope.is_none() || cmd.scope == other.scope)
                && (cmd.keys.starts_with(&other.keys) || other.keys.starts_with(&cmd.keys))
            {
                return Err(Conflict::Ambiguous(other.id.clone()));
            }
        }
        let mut node = &mut self.root;
        for &key in &cmd.keys {
            node = node.children.entry(key).or_default();
            node.commands.push(self.commands.len())
        }
        self.commands.push(cmd);
        Ok(())
    }
    /// Routes a borrowed key name (e.g. native text input) without interning or
    /// leaking it. Key faces use upper case; shift is a separate modifier.
    pub fn press_named(
        &mut self,
        name: &str,
        mods: rune::Mods,
        c: Context,
        repeat: bool,
        now: f64,
    ) -> Dispatch<I> {
        use crate::Tickable as _;
        self.advance(now);
        if self.pending.is_some_and(|(old, _)| old != c) {
            self.cancel();
        }
        let node = self.prefix.iter().try_fold(&self.root, |n, k| n.children.get(k));
        let key = node
            .and_then(|n| {
                n.children.keys().find(|s| {
                    s.key.eq_ignore_ascii_case(name)
                        && s.primary == (mods.cmd || (!cfg!(target_os = "macos") && mods.ctrl))
                        && s.shift == mods.shift
                        && s.alt == mods.alt
                        && (!mods.logo || mods.cmd)
                        && (!cfg!(target_os = "macos") || !mods.ctrl)
                })
            })
            .copied();
        // Empty is reserved for an unmatched suffix. Do not replay it globally.
        self.press(key.unwrap_or(Stroke::plain("")), c, repeat, now)
    }
    pub fn press(&mut self, key: Stroke, c: Context, repeat: bool, now: f64) -> Dispatch<I> {
        use crate::Tickable as _;
        self.advance(now);
        if self.pending.is_some_and(|(old, _)| old != c) {
            self.cancel();
        }
        if c.composing || !now.is_finite() {
            self.cancel();
            return Dispatch::Pass;
        }
        if self.pending.is_some() {
            if key == Stroke::plain("Escape") {
                self.cancel();
                return Dispatch::Consumed;
            }
            if repeat {
                return Dispatch::Consumed;
            }
        }
        self.prefix.push(key);
        let node = self.prefix.iter().try_fold(&self.root, |n, k| n.children.get(k));
        let cmd = node.and_then(|n| {
            n.commands
                .iter()
                .map(|&i| &self.commands[i])
                .find(|cmd| cmd.available(c))
        });
        let Some(cmd) = cmd else {
            return if self.cancel() {
                Dispatch::Consumed
            } else {
                Dispatch::Pass
            };
        };
        if self.prefix.len() == cmd.keys.len() {
            let result = if repeat && !cmd.repeat {
                Dispatch::Consumed
            } else {
                Dispatch::Run(cmd.id.clone())
            };
            self.cancel();
            result
        } else if repeat {
            self.cancel();
            Dispatch::Consumed
        } else {
            self.pending = Some((c, now + 0.8));
            Dispatch::Pending
        }
    }
}
impl<I> crate::Tickable for CommandRegistry<I> {
    fn advance(&mut self, now: f64) -> bool {
        self.deadline().is_some_and(|t| now >= t) && self.cancel()
    }
    fn deadline(&self) -> Option<f64> {
        self.pending.map(|(_, t)| t)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tickable;
    #[test]
    fn tremor_and_unicode() {
        let mut g = PointerGate::default();
        for x in [f32::NAN, 0., 1., -1.] {
            assert!(!g.moved([x, 0.]))
        }
        assert!(g.moved([2., 0.]));
        g.park();
        assert!(!g.moved([3., 0.]));
        let mut t = Typeahead::default();
        let label = |i| [Some("Äda"), None, Some("Änne")][i];
        assert_eq!(t.find('ä', 0., 0, 3, label), Some(2));
        assert_eq!(t.find('Ä', 0.1, 2, 3, label), Some(0));
        assert_eq!(t.find('n', 0.2, 0, 3, label), Some(2));
        assert!(!t.typing(1.1))
    }
    #[test]
    fn roving() {
        use Nav::*;
        let mut g = GridFocus2D(RovingFocus {
            wrap: true,
            rtl: true,
            page: 2,
            ..Default::default()
        });
        for (k, want) in [
            (Home, 0),
            (Left, 2),
            (Down, 5),
            (Up, 2),
            (End, 7),
            (PageUp, 0),
            (PageDown, 6),
        ] {
            assert_eq!(g.navigate(k, 8, 3, |i| i != 1), Some(want))
        }
        assert_eq!(g.navigate(Up, 8, 3, |_| false), None);
        assert_eq!(g.navigate(End, 0, 0, |_| true), None)
    }
    #[test]
    fn reverse_range_and_filter() {
        let mut s = Selection::default();
        let rows = [1, 2, 3, 4, 5];
        for (id, shift, toggle) in [(1, false, false), (3, false, true), (5, true, false), (4, true, false)] {
            s.click(&rows, &id, shift, toggle, RangeMode::Union)
        }
        assert_eq!(s.picked, HashSet::from([1, 3, 4]));
        s.click(&rows, &2, true, false, RangeMode::Replace);
        assert_eq!(s.picked, HashSet::from([2, 3]));
        s.reconcile(&rows, &[5, 4, 1]);
        assert_eq!((s.cursor, s.anchor), (Some(1), Some(4)));
        s.select_all(&rows);
        assert_eq!(s.picked.len(), 5);
        s.reconcile(&rows, &[]);
        assert!(s.anchor.is_none() && s.cursor.is_none() && s.picked.is_empty())
    }
    #[test]
    fn chord_routes() {
        let mut r = CommandRegistry::default();
        let g = Stroke::plain("G");
        let mut c = Context::default();
        let mut cmd = Command::new(1, "Go", [g, g]);
        cmd.scope = Some(0);
        assert!(r.register(cmd).is_ok());
        assert_eq!(r.register(Command::new(2, "Other", [g])), Err(Conflict::Ambiguous(1)));
        assert_eq!(r.press(g, c, false, 0.), Dispatch::Pending);
        assert_eq!(r.hints(c).count(), 1);
        assert_eq!(r.press(g, c, true, 0.1), Dispatch::Consumed);
        assert_eq!(r.press(g, c, false, 0.2), Dispatch::Run(1));
        r.press(g, c, false, 1.);
        assert!(r.advance(1.8));
        assert_eq!(r.deadline(), None);
        r.press(g, c, false, 2.);
        assert_eq!(r.press(Stroke::plain("X"), c, false, 2.1), Dispatch::Consumed);
        c.typing = true;
        assert_eq!(r.press(g, c, false, 3.), Dispatch::Pass);
        c.typing = false;
        c.scope = 1;
        assert_eq!(r.press(g, c, false, 4.), Dispatch::Pass);
        assert_eq!(Stroke { primary: true, ..g }.caps(true), ["⌘", "G"])
    }

    #[test]
    fn large_projection_and_typing_guard() {
        let rows: Vec<_> = (0..2501).collect();
        let mut s = Selection::default();
        let event = rune::KeyEvent {
            key: rune::Key::Text("a".into()),
            mods: rune::Mods::CTRL,
        };
        assert!(!s.select_all_key(
            &rows,
            &event,
            Context {
                typing: true,
                ..Default::default()
            }
        ));
        assert!(s.select_all_key(&rows, &event, Context::default()));
        s.cursor = Some(2500);
        s.anchor = Some(1500);
        let new: Vec<_> = rows.iter().copied().filter(|i| i % 2 != 0).rev().collect();
        s.reconcile(&rows, &new);
        assert_eq!(s.cursor, Some(2499));
        assert_eq!(s.anchor, Some(1501));
        assert_eq!(s.picked.len(), 1250);
    }
    #[test]
    fn shared_hints_and_conflicts() {
        let mut r = CommandRegistry::default();
        let c = Context::default();
        let mods = rune::Mods::NONE;
        for (id, k) in [(1, "A"), (2, "B")] {
            r.register(Command::new(id, "Open", [Stroke::plain("G"), Stroke::plain(k)]))
                .unwrap();
        }
        assert_eq!(
            r.register(Command::new(3, "Alias", [Stroke::plain("g"), Stroke::plain("b")])),
            Err(Conflict::Ambiguous(2))
        );
        assert_eq!(r.press_named("g", mods, c, false, 0.), Dispatch::Pending);
        assert_eq!(r.hints(c).count(), 2);
        assert_eq!(r.press_named("b", mods, c, false, 0.1), Dispatch::Run(2));
        r.press_named("g", mods, c, false, 0.2);
        assert_eq!(
            r.press_named("a", mods, Context { composing: true, ..c }, false, 0.3),
            Dispatch::Pass
        );
        assert!(r.prefix().is_empty());
        assert_eq!(r.deadline(), None);
    }
}
