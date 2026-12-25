//! Keyed, virtual tree. Insert a branch before its children, or load it in `on_toggle`.
//! Rune owns expansion, arrow navigation, typeahead and accessible treeitem semantics.
use crate::{Density, Paint, icons};
use rune::El;
use rune_kit::{Tree, TreeItem, TreeStyle};
pub use rune_kit::{TreeModel, TreeRow};

#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub badge: Option<String>,
}
impl Node {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            badge: None,
        }
    }
    pub fn badge(mut self, value: impl Into<String>) -> Self {
        self.badge = Some(value.into());
        self
    }
}
pub struct TreeView<S>(Tree<S, Node>);
impl<S: 'static> TreeView<S> {
    pub fn new(get: fn(&S) -> &TreeModel<Node>, edit: fn(&mut S) -> &mut TreeModel<Node>) -> Self {
        Self(Tree::new(get, edit, |n| &n.name).row(|n, r| {
            let item = TreeItem::new(&n.name).icon(if r.expanded.is_some() {
                &icons::FOLDER
            } else {
                &icons::FILE
            });
            if let Some(b) = &n.badge { item.badge(b) } else { item }
        }))
    }
    pub fn configure(self, f: impl FnOnce(Tree<S, Node>) -> Tree<S, Node>) -> Self {
        Self(f(self.0))
    }
    /// Bound the virtual viewport with `.h(height)` or `.grow(1.).min_h(0.)`
    /// in a bounded column. Add synchronized columns through `configure`
    /// and the native `row_el`, so navigation and expansion share one scroll.
    pub fn build(self, p: Paint, s: &S) -> El {
        let mut style = TreeStyle::from_kit(p.k)
            .label(p.row_title(), p.text(), p.spec.select_ink)
            .chevron_colors(p.muted(), p.spec.select_ink);
        style.guides = true;
        style.guide = p.spec.border;
        style.indent = 16.;
        style.selected = if p.spec.select_fill == p.spec.bg_panel {
            p.spec.accent.alpha(0.16)
        } else {
            p.spec.select_fill
        };
        style.row_height = if p.density == Density::Compact { 25. } else { 31. };
        self.0.style(style).build(s, p.k).h_full()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Key, KeyEvent, Tx};
    #[test]
    fn parent_child_round_trip() {
        let mut t = TreeModel::new();
        assert!(t.insert_branch(None, "src", Node::new("src")));
        assert!(t.insert(Some("src"), "lib", Node::new("lib.rs").badge("M")));
        t.select("src");
        for (key, cursor, count) in [
            (Key::Right, "src", 2),
            (Key::Right, "lib", 2),
            (Key::Left, "src", 2),
            (Key::Left, "src", 1),
        ] {
            t.handle_key(
                &KeyEvent {
                    key,
                    mods: Default::default(),
                },
                |n| &n.name,
                &mut Tx::default(),
            );
            assert_eq!(t.cursor(), Some(cursor));
            assert_eq!(t.visible_len(), count);
        }
    }
}
