use crate::{Result, tape::*};
use rune::{
    A11yAuditOptions, Runtime,
    motion_gate::{ExclusiveInkSpec, FoldWitness, Run, ViewportWitness, short},
};
use std::collections::HashSet;

pub fn check(cases: &[Case]) -> Result {
    let mut failed = 0;
    for &c in cases {
        match cell(c) {
            Ok(0) => println!("{} clean", c.name),
            result => {
                failed += 1;
                match result {
                    Ok(n) => eprintln!("{}: {n} findings", c.name),
                    Err(e) => eprintln!("{}: {e}", c.name),
                }
                eprintln!("repro: cargo run -p rune-ui-lab -- gate {}", c.name);
            }
        }
    }
    if failed == 0 {
        Ok(())
    } else {
        Err(format!("{failed}/{} cases failed", cases.len()))
    }
}
fn idle<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    let a = rt.animating();
    let l = rt.live_pending();
    let w = rt.next_wake();
    let d = rt.wake_deadline();
    (a || l || w.is_some() || d.is_some())
        .then(|| format!("animating={a} live_pending={l} next_wake={w:?} deadline={d:?}"))
}
fn gutter([x, _, w, _]: [f32; 4], [cx, _, cw, _]: [f32; 4]) -> f32 {
    ((cx - x) - (x + w - cx - cw)) * SCALE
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
fn audit(r: &mut Run<rune_ui_showcase::App>, seen: &mut HashSet<String>) {
    let elements = r.rt.elements();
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
        let delta = gutter(p.target, child.target);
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
fn cell(c: Case) -> Result<usize> {
    let mut r = Run::new(runtime(), 120.);
    println!(
        "{} theme={} dark={} 1280x800 @2x 120Hz",
        c.name,
        r.rt.state.theme.id(),
        r.rt.state.is_dark()
    );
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
    let mut settled_commits = 0;
    for tick in 0..=c.end() + 132 {
        r.dt = if tick == 0 { 0. } else { dt };
        let mut actions = c.actions(tick, 120).peekable();
        if actions.peek().is_some() {
            let mut result = Ok(());
            r.act(&format!("{}:{tick}", c.name), |rt| {
                result = actions.try_for_each(|a| dispatch(rt, a))
            });
            result.map_err(|e| format!("@{tick} {e}"))?;
        } else {
            r.step()
        }
        if let Some(reason) = c.checkpoint(&r.rt, tick) {
            r.assert_invariant(c.roi, false, reason)
        }
        audit(&mut r, &mut seen);
        ink(&mut r, "direction-name");
        if tick == c.end() + 120 {
            settled_commits = r.rt.stats.commits;
            r.quiet()
        }
        if tick > c.end() + 120
            && r.rt.stats.commits != settled_commits
            && seen.insert("commit".into())
        {
            r.assert_invariant(
                "window",
                false,
                format!("idle commits {settled_commits} → {}", r.rt.stats.commits),
            )
        }
        if tick > c.end() + 120
            && let Some(reason) = idle(&r.rt)
            && seen.insert("idle".into())
        {
            r.assert_invariant("window", false, reason)
        }
    }
    let findings = r.finish();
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
    fn single_device_pixel() {
        assert_eq!(gutter([0., 0., 40., 10.], [2., 0., 35.5, 10.]), -1.);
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
