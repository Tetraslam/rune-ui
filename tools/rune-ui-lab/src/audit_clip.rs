use crate::audit_layout::{ancestors, visible};
use rune::ElementInfo;
fn partial(exposed: f32, height: f32, lh: f32) -> bool {
    let phase = exposed % lh;
    exposed > 0. && height > exposed + 1. && phase > 2. && phase < lh - 3.
}
fn sliver(shown: f32, height: f32) -> bool {
    shown > 0.5 && shown < 0.35 * height
}
// Only the scrollport's own softened, reachable bottom is a continuation.
// An ancestor crop, hard edge or tiny orphan remains actionable.
fn continuation<S: 'static>(rt: &rune::Runtime<S>, vp: &ElementInfo, exposed: f32) -> bool {
    if exposed < 10. || !vp.clips || vp.visible[1] + vp.visible[3] < vp.rect[1] + vp.rect[3] - 1. {
        return false;
    }
    let core = rt.core();
    core.tree
        .find_present_slot(|n| n.path.as_str() == vp.path)
        .is_some_and(|slot| {
            core.tree.node(slot).scroll_edges.fade > 0. && core.scroll_overflow(slot) > 1.
        })
}
pub fn check<S: 'static>(rt: &rune::Runtime<S>, nodes: &[ElementInfo], out: &mut Vec<String>) {
    for (i, e) in nodes.iter().enumerate().filter(|(_, e)| visible(e)) {
        let row = matches!(e.role, "listitem" | "treeitem" | "row");
        if !row && e.text.as_ref().is_none_or(String::is_empty) {
            continue;
        }
        let Some(vp) = ancestors(nodes, i)
            .map(|j| &nodes[j])
            .find(|p| p.scroll_axes[1])
        else {
            continue;
        };
        // Includes unkeyed viewports: the difference in cumulative offsets
        // between a descendant and its nearest vertical scroller is its scroll.
        if e.scrolled[1] != vp.scrolled[1] {
            continue;
        }
        if row && sliver(e.visible[3], e.rect[3]) {
            out.push(format!(
                "[GHOST_ROW_SLIVER] {}: {:.1}/{:.1}pt < 35%",
                e.path, e.visible[3], e.rect[3]
            ));
        }
        if e.text.as_ref().is_some_and(|s| !s.is_empty()) {
            let lh = e.text_style.as_ref().map_or(20., |style| style.line_height);
            let exposed = vp.visible[1] + vp.visible[3] - e.rect[1];
            if partial(exposed, e.rect[3], lh) && !continuation(rt, vp, exposed) {
                out.push(format!(
                    "[MIDLINE_PROSE_CLIP] {}: {exposed:.1}/{:.1}pt line={lh:.1}pt",
                    e.path, e.rect[3]
                ));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_audit_at_scroll_origin() {
        let mut rt = rune::Runtime::new(
            (),
            |_, _| {
                rune::col()
                    .scroll(rune::ScrollSpec::default())
                    .child(rune::el().h(45.))
                    .child(
                        rune::col()
                            .role("listitem")
                            .h(32.)
                            .child(rune::text("clipped")),
                    )
            },
            (200., 50.),
            rune::Env::new(false, 1.),
        );
        rt.frame(0.);
        let mut nodes = rt.elements();
        let mut out = vec![];
        check(&rt, &nodes, &mut out);
        for id in ["GHOST_ROW_SLIVER", "MIDLINE_PROSE_CLIP"] {
            assert!(out.iter().any(|s| s.contains(id)), "{out:?}");
        }
        for e in &mut nodes {
            if !e.scroll_axes[1] {
                e.scrolled[1] = 10.;
            }
        }
        out.clear();
        check(&rt, &nodes, &mut out);
        assert!(out.is_empty());
    }
    #[test]
    fn only_real_faded_overflow_can_continue() {
        for (fade, exposed, clipped) in [(20., 11., false), (0., 11., true), (20., 5., true)] {
            let mut rt = rune::Runtime::new(
                (fade, exposed),
                |&(fade, exposed), _| {
                    rune::col()
                        .scroll(rune::ScrollSpec::default())
                        .scroll_fade(rune::ScrollFade::strength(fade))
                        .child(rune::el().h(50. - exposed))
                        .child(rune::text("clipped"))
                        .child(rune::el().h(100.))
                },
                (200., 50.),
                rune::Env::new(false, 1.),
            );
            rt.frame(0.);
            let mut out = vec![];
            check(&rt, &rt.elements(), &mut out);
            assert_eq!(
                !out.is_empty(),
                clipped,
                "fade={fade} exposed={exposed}: {out:?}"
            );
        }
    }
    #[test]
    fn clipped_prose_and_ghost() {
        assert!(partial(49., 80., 20.));
        for y in [40., 42., 57., 80.] {
            assert!(!partial(y, 80., 20.));
        }
        assert!(sliver(5., 32.));
        assert!(!sliver(0.5, 32.));
        assert!(sliver(6.9, 20.));
        assert!(!sliver(7., 20.));
    }
}
