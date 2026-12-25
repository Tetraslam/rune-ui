//! Keyed, virtual tree. Insert a branch before its children, or load it in `on_toggle`.
//! Rune owns expansion, arrow navigation, typeahead and accessible treeitem semantics.
use crate::{Density, Paint, icons};
use rune::El;
pub use rune_kit::TreeItem;
use rune_kit::{Tree, TreeStyle};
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
pub(crate) fn selection(p: Paint) -> (rune::Color, rune::Color) {
    use crate::color::wcag;
    let panel = p.spec.bg_panel;
    let mut fill = crate::color::mix_srgb(panel, p.spec.select_fill, p.spec.select_fill.a);
    if wcag(fill, panel) < 1.15 {
        fill = p.accent_fill();
    }
    let ink = [
        p.spec.select_ink,
        p.accent_on(),
        p.text(),
        rune::Color::BLACK,
    ]
    .into_iter()
    .find(|&c| wcag(c, fill) >= 4.5)
    .unwrap_or(rune::Color::WHITE);
    (fill, ink)
}
pub struct TreeView<S, T = Node>(Tree<S, T>);
impl<S: 'static> TreeView<S> {
    pub fn new(
        get: impl Fn(&S) -> &TreeModel<Node> + 'static,
        edit: impl Fn(&mut S) -> &mut TreeModel<Node> + 'static,
    ) -> Self {
        Self(Tree::new(get, edit, |n| &n.name).row(|n, r| {
            let item = TreeItem::new(&n.name).icon(if r.expanded.is_some() {
                &icons::FOLDER
            } else {
                &icons::FILE
            });
            if let Some(b) = &n.badge {
                item.badge(b)
            } else {
                item
            }
        }))
    }
}
impl<S: 'static, T: 'static> TreeView<S, T> {
    pub fn from_model(
        lens: crate::Lens<S, TreeModel<T>>,
        label: impl Fn(&T) -> &str + 'static,
    ) -> Self {
        Self(Tree::new(lens.get, lens.get_mut, label))
    }
    /// Native items accept arbitrary icons and trailing controls, including themed Badge elements.
    pub fn row(mut self, f: impl Fn(&T, &TreeRow) -> TreeItem + 'static) -> Self {
        self.0 = self.0.row(f);
        self
    }
    pub fn configure(self, f: impl FnOnce(Tree<S, T>) -> Tree<S, T>) -> Self {
        Self(f(self.0))
    }
    /// Bound the virtual viewport with `.h(height)` or `.grow(1.).min_h(0.)`
    /// in a bounded column. Add synchronized columns through `configure`
    /// and the native `row_el`, so navigation and expansion share one scroll.
    pub fn build(self, p: Paint, s: &S) -> El {
        let (fill, ink) = selection(p);
        let mut style = TreeStyle::from_kit(p.k)
            .label(p.row_title(), p.text(), ink)
            .chevron_colors(p.muted(), ink);
        style.guides = true;
        style.guide = p.spec.border;
        style.indent = 16.;
        style.selected = fill;
        style.row_height = match p.density {
            Density::Compact => 25.,
            Density::Standard => 31.,
            Density::Roomy => 39.,
        };
        let mut tree = self.0.style(style).build(s, p.k).h_full();
        // The native tree has no scroll_fade setter. Limit decoration to its own viewport.
        fn fade(node: &mut El, p: Paint) -> bool {
            if node.key_ref() == Some("viewport") {
                *node =
                    std::mem::replace(node, rune::el()).scroll_fade(crate::surface::edge_fade(p));
                return true;
            }
            node.children.iter_mut().any(|c| fade(c, p))
        }
        fade(&mut tree, p);
        crate::surface::well(tree, p)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Key, KeyEvent, Tx};
    #[test]
    fn selection_contrast() {
        for t in crate::DirectionTheme::ALL {
            for dark in [true, false] {
                let p = Paint::themed(t, dark, Density::Roomy, 1.);
                let (fill, ink) = selection(p);
                assert!(crate::color::wcag(ink, fill) >= 4.5, "{t:?}");
            }
        }
    }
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
