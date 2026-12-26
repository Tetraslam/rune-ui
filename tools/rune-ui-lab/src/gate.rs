use crate::{Result, tape::*};
use rune::{
    A11yAuditOptions, Runtime,
    motion_gate::{ExclusiveInkSpec, FoldWitness, Run, ViewportWitness, short},
};
use std::collections::HashSet;

pub fn inspect<S: 'static>(
    rt: &Runtime<S>,
    theme: rune_ui::DirectionTheme,
    rest: bool,
) -> Vec<String> {
    let nodes = rt.elements();
    let mut out = vec![];
    crate::audit_layout::check(&nodes, &mut out);
    crate::audit_text::check(&nodes, theme, &mut out);
    if rest {
        crate::audit_clip::check(rt, &nodes, &mut out);
    }
    out
}
pub fn scenes<S: Demo>(a: Appearance, theme: rune_ui::DirectionTheme, out: &mut Vec<String>) {
    for &(name, _) in S::spec().scenes {
        let mut rt = a.scene::<S>(name, false);
        rt.frame(0.);
        rt.settle_all();
        for _ in 0..4 {
            rt.frame(1. / 120.);
        }
        out.extend(
            inspect(&rt, theme, true)
                .into_iter()
                .map(|s| format!("{name}: {s}")),
        );
    }
}
pub fn check<S: Demo>(c: Case, a: Appearance, theme: rune_ui::DirectionTheme) -> Result {
    let mut problems = Vec::new();
    // The mail-specific witnesses need Showcase state. Universal checks run
    // in paired() regardless of application, including settings and overlays.
    if c.scene::<S>() == "view" && c.name != "settings" {
        match cell(c, a) {
            Ok(0) => (),
            Ok(n) => problems.push(format!("{n} structural findings")),
            Err(e) => problems.push(e),
        }
    }
    if let Err(e) = crate::motion_oracle::paired::<S>(c, a, theme) {
        problems.push(e)
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}
pub fn idle<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    let a = rt.animating();
    let l = rt.live_pending();
    let w = rt.next_wake();
    let d = rt.wake_deadline();
    (a || l || w.is_some() || d.is_some())
        .then(|| format!("animating={a} live_pending={l} next_wake={w:?} deadline={d:?}"))
}
fn gutter(scale: f32, [x, _, w, _]: [f32; 4], [cx, _, cw, _]: [f32; 4]) -> f32 {
    ((cx - x) - (x + w - cx - cw)) * scale
}
fn ink<S: 'static>(r: &mut Run<S>, key: &str) {
    let count =
        r.rt.elements()
            .iter()
            .filter(|e| {
                e.key.as_deref() == Some(key)
                    && e.opacity > 0.01
                    && e.text.as_ref().is_some_and(|s| !s.is_empty())
            })
            .count();
    r.assert_invariant(
        key,
        count == 1,
        format!("expected one visible glyph run, saw {count}"),
    );
}
fn audit(scale: f32, r: &mut Run<rune_ui_showcase::App>, seen: &mut HashSet<String>) {
    let elements = r.rt.elements();
    if let Some(thread) = r.rt.state.open_thread() {
        let expected = format!("thread-{}", thread.id);
        let tracks = format!("tracks-{}", r.rt.state.split.key());
        for (parent, key) in [("reader-scroll", expected), ("mail-scroll", tracks)] {
            let mut roots = elements.iter().filter(|e| {
                e.opacity > 0.01
                    && e.path
                        .rsplit_once('/')
                        .is_some_and(|(p, _)| p.ends_with(parent))
            });
            let valid = roots
                .next()
                .is_some_and(|e| !e.exiting && e.key.as_ref() == Some(&key))
                && roots.next().is_none();
            r.assert_invariant(parent, valid, format!("expected only {key}"));
        }
    }
    for e in &elements {
        let valid = |[x, y, w, h]: [f32; 4]| {
            [x, y, w, h].into_iter().all(f32::is_finite) && w >= 0. && h >= 0.
        };
        if !valid(e.rect) || !valid(e.target) {
            r.assert_invariant(
                &e.path,
                false,
                format!("layout {:?} drawn {:?}", e.target, e.rect),
            )
        }
    }
    let get = |k: &str| {
        elements
            .iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(k))
    };
    if let (Some(p), Some(child)) = (get("reader-foot"), get("reply-slot")) {
        let delta = gutter(scale, p.target, child.target);
        if delta.abs() > 0.25 {
            r.assert_invariant(
                &child.path,
                false,
                format!(
                    "gutter delta {delta}px parent {:?} child {:?}",
                    p.target, child.target
                ),
            )
        }
    }
    for issue in r.rt.a11y_audit_with(&A11yAuditOptions::all()) {
        let k = issue.key.as_deref().unwrap_or(&issue.role);
        let detail = format!("a11y {:?}: {}", issue.rule, issue.detail);
        if seen.insert(format!("{k}:{detail}")) {
            let path = elements
                .iter()
                .filter(|e| e.key.as_deref() == Some(k))
                .map(|e| format!("{} {:?}", e.path, e.rect))
                .collect::<Vec<_>>()
                .join(" | ");
            r.assert_invariant(k, false, format!("{detail} paths={path}"))
        }
    }
}
// A tab replaces an entire collection, a thread replaces a document. Record only the
// two exact roots involved in an input-driven exchange, never their siblings or children.
#[derive(Clone, Copy)]
struct Content {
    split: &'static str,
    thread: Option<(&'static str, bool)>,
}
impl Content {
    fn read(rt: &Rt) -> Self {
        Self {
            split: rt.state.split.key(),
            thread: rt.state.open_thread().map(|t| (t.id, t.unread)),
        }
    }
    fn replacements(self, next: Self) -> Vec<(&'static str, String)> {
        let mut expected = Vec::new();
        if self.split != next.split {
            expected.push(("pop-out", format!("mail-scroll/tracks-{}", self.split)));
            expected.push(("pop-in", format!("mail-scroll/tracks-{}", next.split)));
        }
        if let (Some((old, unread)), Some((new, next_unread))) = (self.thread, next.thread)
            && old != new
        {
            expected.push(("pop-out", format!("reader-scroll/thread-{old}")));
            expected.push(("pop-in", format!("reader-scroll/thread-{new}")));
            expected.push(("text-swap", "reply-bar/reply-label".into()));
            if unread != next_unread {
                expected.push(("text-swap", "l-1/hint".into()));
            }
        }
        expected
    }
}
fn cell(c: Case, appearance: Appearance) -> Result<usize> {
    let mut r = Run::new(appearance.runtime(), 120.);
    r.watch_viewport(ViewportWitness::new("mail-scroll"))
        .watch_anchor_group(None, &[("toolbar", "mail-toolbar")])
        .declare_exclusive_ink(ExclusiveInkSpec::new("direction", ["direction-name"]).continuous());
    if c.name == "reply" {
        r.watch_anchor_group(Some("reader-scroll"), &[("reader", "thread-meta")])
            .watch_fold(FoldWitness::new("reader-foot", "reply-slot"));
    }
    let mut seen = HashSet::new();
    // Run initializes the view at t=0; record that same instant as GPU frame zero.
    let dt = r.dt;
    let mut swaps = HashSet::new();
    for tick in 0..=c.end() + 132 {
        r.dt = if tick == 0 { 0. } else { dt };
        let mut actions = c.actions(tick, 120).peekable();
        if actions.peek().is_some() {
            let archiving = matches!(actions.peek(), Some(Action::Char("e")));
            let navigating = matches!(
                actions.peek(),
                Some(Action::Next | Action::Tap("tab-notices" | "tab-people") | Action::Char("e"))
            );
            let before = Content::read(&r.rt);
            let mut result = Ok(());
            r.act(&format!("{}:{tick}", c.name), |rt| {
                result = actions.try_for_each(|a| dispatch(rt, a))
            });
            result.map_err(|e| format!("@{tick} {e}"))?;
            let after = Content::read(&r.rt);
            if navigating {
                for (kind, element) in before.replacements(after) {
                    swaps.insert((tick, kind, element));
                }
                if archiving
                    && r.rt.state.theme.spec(appearance.dark).motion
                        == rune_ui::MotionProfile::Instant
                    && before.split == after.split
                    && let Some((old, _)) = before.thread
                    && after.thread.is_some_and(|(new, _)| new != old)
                {
                    let root = format!("tracks-{}", before.split);
                    swaps.insert((tick, "jump", format!("mail-scroll/{root}")));
                    swaps.insert((tick, "pop-out", format!("{root}/row-{old}")));
                    for e in r.rt.elements() {
                        if let Some(k) = e.key.as_deref()
                            && (k.starts_with("row-") || k.starts_with("day-"))
                        {
                            swaps.insert((tick, "jump", format!("{root}/{k}")));
                        }
                    }
                }
            }
        } else {
            r.step()
        }
        if r.rt.state.dialog.is_some() && matches!(c.name, "button" | "modal") {
            for key in ["compose-to-input", "compose-subject-input"] {
                let target =
                    r.rt.elements()
                        .into_iter()
                        .find(|e| !e.exiting && e.key.as_deref() == Some(key));
                let height = target.map(|e| e.target[3]);
                r.assert_invariant(
                    key,
                    height.is_some_and(|h| h >= 28.),
                    format!("expected input height >= 28pt, got {height:?}"),
                );
            }
        }
        if let Some(reason) = c.checkpoint(&r.rt, tick) {
            r.assert_invariant(c.roi, false, reason)
        }
        audit(appearance.scale, &mut r, &mut seen);
        ink(&mut r, "direction-name");
        if tick == c.end() + 120 {
            r.quiet()
        }
    }
    let mut findings = r.finish();
    findings.retain(|f| !swaps.remove(&(f.frame, f.kind, f.element.clone())));
    for f in &findings {
        let mut evidence = String::new();
        for t in r
            .rec
            .tracks
            .iter()
            .filter(|t| t.path == f.element || short(&t.path) == f.element)
        {
            let at = |frame| {
                t.frames
                    .binary_search_by_key(&frame, |x| x.0)
                    .ok()
                    .map(|i| {
                        let s = &t.frames[i].1;
                        format!("{:?} α{:.3}", s.rect, s.effective_op())
                    })
                    .unwrap_or_else(|| "absent".into())
            };
            evidence.push_str(&format!(
                " {} {} → {}",
                t.path,
                at(f.frame.saturating_sub(1)),
                at(f.frame)
            ));
        }
        eprintln!("{} {f}{evidence}", c.name);
    }
    Ok(findings.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, el, text};
    #[test]
    fn swaps_are_scoped_to_domain_roots() {
        let a = Content {
            split: "people",
            thread: Some(("rack", false)),
        };
        assert!(a.replacements(a).is_empty());
        let b = Content {
            thread: Some(("skill", false)),
            ..a
        };
        assert_eq!(
            a.replacements(b),
            vec![
                ("pop-out", "reader-scroll/thread-rack".into()),
                ("pop-in", "reader-scroll/thread-skill".into()),
                ("text-swap", "reply-bar/reply-label".into()),
            ]
        );
        assert_eq!(
            a.replacements(Content {
                split: "everything",
                ..a
            }),
            vec![
                ("pop-out", "mail-scroll/tracks-people".into()),
                ("pop-in", "mail-scroll/tracks-everything".into()),
            ]
        );
    }
    #[test]
    fn single_device_pixel() {
        assert_eq!(gutter(2., [0., 0., 40., 10.], [2., 0., 35.5, 10.]), -1.);
    }
    #[test]
    fn stale_wake() {
        let mut rt = Runtime::new((), |_, _| el(), (100., 60.), Env::default());
        rt.frame(0.);
        rt.update(|_, tx| tx.wake_at(99.));
        rt.frame(0.01);
        assert!(rt.wake_deadline().is_some() && idle(&rt).is_some())
    }
    #[test]
    fn missing_ink_for_one_frame() {
        let rt = Runtime::new(
            true,
            |show: &bool, _| {
                if *show {
                    text("Reader").key("legend").instant_changes()
                } else {
                    text("").key("legend").instant_changes()
                }
            },
            (100., 60.),
            Env::default(),
        );
        let mut r = Run::new(rt, 120.);
        r.declare_exclusive_ink(ExclusiveInkSpec::new("legend", ["legend"]).continuous());
        r.step_n(4);
        r.act("hide", |rt| rt.update(|s, _| *s = false));
        ink(&mut r, "legend");
        r.act("restore", |rt| rt.update(|s, _| *s = true));
        r.step_n(4);
        let f = r.finish();
        assert!(
            f.iter()
                .any(|i| i.frame == 4 && i.element.contains("legend")),
            "{f:?}"
        );
    }
}
