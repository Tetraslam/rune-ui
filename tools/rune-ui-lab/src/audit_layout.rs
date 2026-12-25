use rune::ElementInfo;

pub fn active(e: &ElementInfo) -> bool {
    !e.exiting && e.opacity > 0.01
}
pub fn visible(e: &ElementInfo) -> bool {
    active(e) && e.visible[2] > 0. && e.visible[3] > 0.
}
pub fn ancestors(nodes: &[ElementInfo], i: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::successors(nodes[i].parent, |&j| nodes[j].parent)
}
// Unwrapped fixtures have no layer boundary. Never treat arbitrary siblings as layers.
fn layer(path: &str) -> Option<&str> {
    path.strip_prefix("kit-root/")?.split('/').next()
}
fn tab_indicator(nodes: &[ElementInfo], control: usize, rule: usize) -> bool {
    let tab = &nodes[control];
    let line = &nodes[rule];
    tab.role == "tab"
        && line.key.as_deref() == Some("tab-underlay")
        && tab.parent == line.parent
        && tab.parent.is_some_and(|p| nodes[p].role == "tablist")
}
fn collision([x, y, w, h]: [f32; 4], [rx, ry, rw, rh]: [f32; 4]) -> Option<f32> {
    let overlap = (x + w).min(rx + rw) - x.max(rx);
    let gap = (ry - y - h).max(y - ry - rh);
    (overlap >= 12. && gap < 3.).then_some(gap)
}
pub fn check(nodes: &[ElementInfo], out: &mut Vec<String>) {
    let mut has_children = vec![false; nodes.len()];
    let mut rows = vec![false; nodes.len()];
    let mut rules = vec![];
    for (i, e) in nodes.iter().enumerate() {
        if let Some(parent) = e.parent {
            has_children[parent] = true;
        }
        if !visible(e) {
            continue;
        }
        if e.role == "treeitem"
            && e.visible[3] >= 16.
            && e.rect[3] >= 18.
            && let Some(parent) = ancestors(nodes, i).find(|&j| nodes[j].role == "tree")
        {
            rows[parent] = true;
        }
        if e.rect[3] <= 2. && e.rect[2] >= 80. {
            rules.push((i, e));
        }
    }
    for (i, e) in nodes.iter().enumerate().filter(|(_, e)| active(e)) {
        let container = matches!(e.role, "tree" | "listbox" | "grid" | "table")
            || has_children[i] && matches!(e.key.as_deref(), Some("well" | "viewport"));
        if container && [e.rect, e.visible].iter().any(|r| r[2] < 48. || r[3] < 24.) {
            out.push(format!(
                "[COLLAPSED_CONTAINER] {}: rect={:?} visible={:?} need 48x24pt",
                e.path, e.rect, e.visible
            ));
        }
        if e.role == "tree" && !rows[i] {
            out.push(format!(
                "[TREE_ZERO_ROWS] {}: no 18pt row with 16pt visible",
                e.path
            ));
        }
        if visible(e)
            && e.rect[3] >= 22.
            && matches!(
                e.role,
                "button" | "textbox" | "spinbutton" | "combobox" | "tab"
            )
        {
            for &(j, r) in &rules {
                if let Some(gap) = collision(e.visible, r.visible)
                    && layer(&e.path) == layer(&r.path)
                    && !tab_indicator(nodes, i, j)
                    && !ancestors(nodes, i).any(|a| a == j)
                    && !ancestors(nodes, j).any(|a| a == i)
                {
                    out.push(format!(
                        "[DIVIDER_COLLISION] {} vs {}: gap={gap:.2}pt < 3pt",
                        e.path, r.path
                    ));
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_ignore_own_tab_indicator_and_other_layers() {
        let mut rt = rune::Runtime::new(
            (),
            |_, _| {
                rune::col().key("kit-root").child(
                    rune::col()
                        .key("window")
                        .role("tablist")
                        .child(rune::el().role("tab").size(100., 24.))
                        .child(rune::el().key("tab-underlay").size(100., 1.)),
                )
            },
            (200., 200.),
            rune::Env::new(false, 1.),
        );
        rt.frame(0.);
        let mut nodes = rt.elements();
        let mut out = vec![];
        check(&nodes, &mut out);
        assert!(out.is_empty(), "{out:?}");
        let i = nodes
            .iter()
            .position(|n| n.key.as_deref() == Some("tab-underlay"))
            .unwrap();
        nodes[i].key = Some("rule".into());
        nodes[i].path = "kit-root/dialog-layer/rule".into();
        check(&nodes, &mut out);
        assert!(out.is_empty(), "{out:?}");
        nodes[i].path = "kit-root/window/rule".into();
        check(&nodes, &mut out);
        assert_eq!(out.len(), 1);
    }
    #[test]
    fn slit_and_rule() {
        let mut rt = rune::Runtime::new(
            (),
            |_, _| {
                rune::col()
                    .child(
                        rune::el()
                            .role("tree")
                            .size(100., 4.)
                            .child(rune::el().role("treeitem").size(100., 4.)),
                    )
                    .child(rune::el().role("button").size(100., 24.))
                    .child(rune::el().size(100., 1.))
            },
            (200., 200.),
            rune::Env::new(false, 1.),
        );
        rt.frame(0.);
        let mut out = vec![];
        check(&rt.elements(), &mut out);
        for id in ["COLLAPSED_CONTAINER", "TREE_ZERO_ROWS", "DIVIDER_COLLISION"] {
            assert!(out.iter().any(|s| s.contains(id)), "{out:?}");
        }
        assert_eq!(
            collision([0., 0., 100., 22.], [88., 24., 80., 1.]),
            Some(2.)
        );
        assert_eq!(collision([0., 0., 100., 22.], [88., 25., 80., 1.]), None);
    }
}
