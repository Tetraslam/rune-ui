//! Keyed, virtual tree. Insert a branch before its children, or load it in `on_toggle`.
//! Rune owns expansion, arrow navigation, typeahead and accessible treeitem semantics.
use crate::{Density, Paint, icons};
use crate::theme::{NavMark, Selection};
use rune::{Color, El};
use std::rc::Rc;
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
/// Returns the `(fill, ink)` colors used for the selected row of a [`TreeView`] in the active
/// direction, so custom trailing row icons or badges can match the exact selection contrast.
pub fn selection(p: Paint) -> (rune::Color, rune::Color) {
    use crate::color::{mix_srgb, srgb, wcag};
    let s = p.spec;
    // NERV reserves the outlined idiom for lists. The native tree and its
    // synchronized waterfall columns share the console's inverted cursor.
    if p.theme == crate::DirectionTheme::EvangelionNerv {
        return (s.primary_fill, s.primary_ink);
    }
    let paper = s.bg_sidebar;
    let mut fill = mix_srgb(paper, s.select_fill, s.select_fill.a);
    match s.idiom.selection {
        Selection::Gloss => return (crate::surface::sapphire(p), Color::WHITE),
        Selection::Invert if p.theme == crate::DirectionTheme::RetroWin95 && wcag(Color::WHITE, fill) >= 4.5 => {
            return (fill, Color::WHITE);
        }
        Selection::Rules => return (paper, if wcag(p.accent(), paper) >= 4.5 { p.accent() } else { p.text() }),
        Selection::Invert | Selection::Slab => (),
        _ => {
            if p.theme == crate::DirectionTheme::WarmPaper {
                fill = mix_srgb(paper, srgb(if p.dark() { 0xd3ac74 } else { 0xb27936 }), 0.24);
            } else if wcag(fill, paper) < 1.25 {
                fill = mix_srgb(paper, s.accent, 0.12);
            }
            for i in 1..=8 {
                if wcag(fill, paper) >= 1.25 { break; }
                fill = mix_srgb(fill, p.text(), i as f32 * 0.025);
            }
        }
    }
    let ink = [s.select_ink, p.text(), p.accent_on(), Color::BLACK].into_iter()
        .find(|&c| wcag(c, fill) >= 4.5).unwrap_or(Color::WHITE);
    (fill, ink)
}

// The pinned kit exposes the native icon, badge and depth guides as keyed row children.
// Retain the disclosure hit target and the row's own accessible name in every idiom.
fn decorate(mut row: El, p: Paint, state: &TreeRow, ink: Color) -> El {
    let selected = state.selected;
    let idiom = p.spec.idiom;
    row.children.retain(|child| match child.key_ref() {
        Some("icon") => idiom.nav != NavMark::Text,
        Some(key) if key.starts_with("guide") => !selected,
        _ => true,
    });
    for child in &mut row.children {
        match child.key_ref() {
            Some("chevron") if p.theme == crate::DirectionTheme::RetroWin95 && state.expanded.is_some() => {
                let line = if selected { ink } else { p.text() };
                let glyph = rune::el().key("glyph").size(9., 9.).border(1., line).inert()
                    .child(rune::el().absolute(2., 4.).size(5., 1.).fill(line))
                    .child(rune::el().absolute(4., 2.).size(1., 5.).fill(line).opacity(f32::from(state.expanded == Some(false))));
                child.children.clear();
                child.children.push(glyph);
            }
            Some("icon") if idiom.nav == NavMark::Dash => {
                *child = rune::text("-").key("icon").font(p.row_title()).color(if selected { ink } else { p.muted() }).a11y_hidden();
            }
            Some("icon" | "badge") if selected => *child = std::mem::replace(child, rune::el()).color(ink),
            Some("label") if selected && idiom.selection == Selection::Rules => {
                *child = std::mem::replace(child, rune::el()).font(p.strong());
            }
            _ => ()
        }
    }
    if !selected { return row; }
    let bar = |w| rune::el().key("bookmark").absolute(0., 0.).w(w).h_full().fill(p.spec.accent).inert().a11y_hidden();
    match idiom.selection {
        Selection::Rules => row.radius(0.).border_sides([p.hair, 0., p.hair, 0.], p.spec.border_strong),
        Selection::Bar => row.radius(0.).child(bar(3.)),
        Selection::Gloss => crate::surface::aqua_gel(row, p, p.m.radii.md),
        _ if p.theme == crate::DirectionTheme::WarmPaper => row.radius(p.m.radii.md).child(bar(2.)),
        _ => row,
    }
}

type ModelRef<S, T> = Rc<dyn Fn(&S) -> &TreeModel<T>>;
pub struct TreeView<S, T = Node>(Tree<S, T>, ModelRef<S, T>);
impl<S: 'static> TreeView<S> {
    pub fn new(
        get: impl Fn(&S) -> &TreeModel<Node> + 'static,
        edit: impl Fn(&mut S) -> &mut TreeModel<Node> + 'static,
    ) -> Self {
        let get = Rc::new(get);
        let model = get.clone();
        Self(Tree::new(move |s| model(s), edit, |n| &n.name).row(|n, r| {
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
        }), get)
    }
}
impl<S: 'static, T: 'static> TreeView<S, T> {
    pub fn from_model(
        lens: crate::Lens<S, TreeModel<T>>,
        label: impl Fn(&T) -> &str + 'static,
    ) -> Self {
        Self(Tree::new(lens.get, lens.get_mut, label), Rc::new(lens.get))
    }
    /// Native items accept arbitrary icons and trailing controls, including themed Badge elements.
    pub fn row(mut self, f: impl Fn(&T, &TreeRow) -> TreeItem + 'static) -> Self {
        self.0 = self.0.row(f);
        self
    }
    pub fn configure(self, f: impl FnOnce(Tree<S, T>) -> Tree<S, T>) -> Self {
        Self(f(self.0), self.1)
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
        let height = style.row_height;
        let mut tree = self.0.style(style).build(s, p.k).h_full();
        // The pinned kit has one replace-only row_el slot. Compose outside it,
        // preserving native keys, versions, handlers and lazy materialization.
        if let Some(rows) = row_source(&mut tree)
            && let Some(source) = rows.cold.rare_get().and_then(|r| r.virtual_rows.clone())
        {
            let keys = self.1.clone();
            let model = self.1;
            *rows = std::mem::replace(rows, rune::el()).virtual_rows_erased(
                source.count, height,
                move |state, i| keys(state.downcast::<S>()).visible_id(i).unwrap_or_default().into(),
                move |state, i| {
                    let row = source.build_row_unrecorded(state.into_inner(), i);
                    match model(state.downcast::<S>()).row(i) {
                        Some((_, r)) => decorate(row, p, &r, ink),
                        None => row,
                    }
                },
            );
        }
        crate::surface::well(tree, p)
    }
}

fn row_source(el: &mut El) -> Option<&mut El> {
    if el.key_ref() == Some("rows") { return Some(el); }
    el.children.iter_mut().find_map(row_source)
}
#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Key, KeyEvent, Tx};

    #[test]
    fn custom_native_rows_keep_classic_disclosures() {
        let mut model = TreeModel::new();
        assert!(model.insert_branch(None, "src", Node::new("src")));
        assert!(model.insert(Some("src"), "lib", Node::new("lib.rs")));
        model.select("src");
        let mut rt = rune::Runtime::new(model, |s, _| {
            let p = Paint::themed(crate::DirectionTheme::RetroWin95, false, Density::Standard, 1.);
            TreeView::new(|s: &TreeModel<Node>| s, |s| s)
                .configure(|tree| tree.row_el(|_, _, _, base| base.child(rune::text("+12").key("stat"))))
                .build(p, s)
        }, (320., 160.), rune::Env::new(false, 1.));
        rt.frame(0.);
        assert!(rt.presented("stat").is_some());
        assert_eq!(rt.presented("glyph").unwrap().0[2], 9.);
    }

    #[test]
    fn classic_well_gives_virtual_rows_the_bounded_column() {
        for dark in [false, true] {
            let p = Paint::themed(crate::DirectionTheme::RetroWin95, dark, Density::Compact, 1.25);
            let mut model = TreeModel::new();
            for name in ["first", "second", "third"] {
                assert!(model.insert(None, name, Node::new(name)));
            }
            model.select("second");
            let mut rt = rune::Runtime::new((model, p), |s, _| {
                let tree = TreeView::new(|m: &(TreeModel<Node>, Paint)| &m.0, |m| &mut m.0).build(s.1, s);
                rune::col().h(180.).child(tree)
            }, (300., 180.), rune::Env::new(dark, 1.25));
            rt.frame(0.);
            assert!(rt.presented("viewport").is_some_and(|v| v.0[3] >= 150.));
            assert_eq!(rt.elements().iter().filter(|e| e.role == "treeitem").count(), 3);
        }
    }

    #[test]
    fn selection_contrast() {
        for t in crate::DirectionTheme::ALL {
            for dark in [true, false] {
                let p = Paint::themed(t, dark, Density::Roomy, 1.);
                let (fill, ink) = selection(p);
                if p.spec.idiom.selection == Selection::Bar {
                    assert!(crate::color::wcag(fill, p.spec.bg_sidebar) >= 1.25, "{t:?}");
                }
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
