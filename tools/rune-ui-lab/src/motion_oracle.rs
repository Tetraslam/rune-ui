use crate::{Result, tape::*};
use rune::{Env, Runtime, Spring, Transition, el};
use rune_ui::motion::*;
use std::collections::{BTreeSet, HashMap};

// Fixed dimensions keep layout rounding out of the analytical reference. The
// right and left edges of the last track have different initial velocities.
const CHANNELS: [(&str, Spring); 9] = [
    ("swift", SWIFT.enter),
    ("swift-out", SWIFT.exit),
    ("snap", SNAP.enter),
    ("snap-out", SNAP.exit),
    ("press", POP_PRESS.enter),
    ("release", POP_PRESS.exit),
    ("fold", FOLD),
    ("lead", LEAD),
    ("trail", TRAIL),
];
fn track(
    scale: f32,
    hz: usize,
    drop: bool,
    reverse: Option<usize>,
    reduced: bool,
) -> Result<Vec<[f32; 4]>> {
    let mut rt = Runtime::new(
        false,
        |on: &bool, _| {
            let x = if *on { 120. } else { 0. };
            let mut tree = el().size(200., 220.);
            for (i, (k, spring)) in CHANNELS.iter().copied().enumerate() {
                tree = tree.child(
                    el().key(k)
                        .absolute(x, i as f32 * 20.)
                        .size(40., 16.)
                        .fill(rune::Color::BLACK)
                        .transition(Transition::none())
                        .animated_changes()
                        .motion(spring),
                )
            }
            tree.child(
                el().key("underlay")
                    .absolute(x, 180.)
                    .size(40., 16.)
                    .fill(rune::Color::BLACK)
                    .transition(Transition::none())
                    .animated_changes()
                    .motion(LEAD)
                    .lead(LEAD, TRAIL),
            )
        },
        (200., 220.),
        Env::new(false, scale),
    );
    rt.set_system_reduced_motion(reduced);
    rt.frame(0.);
    rt.settle_all();
    rt.frame(0.016);
    rt.update(|on, tx| {
        *on = true;
        tx.animated()
    });
    rt.frame(0.);
    let mut elapsed = 0.;
    let mut previous = [0.; 9];
    let mut stretched = false;
    let mut turned = None;
    for tick in 0..=hz {
        if reverse == Some(tick) {
            let before = geometry(&rt)?;
            turned = Some(elapsed);
            rt.update(|on, tx| {
                *on = false;
                tx.animated()
            });
            rt.frame(0.);
            // No clock advance: both edges of the elastic underlay and every
            // spring must retain position. Reduced motion places immediately.
            let after = geometry(&rt)?;
            if !reduced && before != after {
                return Err(format!("C0 snap @{tick}: {before:?} -> {after:?}"));
            }
        }
        for (i, (k, spring)) in CHANNELS.iter().copied().enumerate() {
            let [x, y, _, _] = rt.presented(k).ok_or(k)?.0;
            let expected = if reduced {
                if turned.is_some() { 0. } else { 120. }
            } else if let Some(at) = turned {
                let (p, v) = spring.sample(0., 0., 120., at);
                spring.sample(p, v, 0., elapsed - at).0
            } else {
                spring.sample(0., 0., 120., elapsed).0
            };
            let error = (x - expected).abs() * scale;
            if !x.is_finite()
                || error > 0.25
                || (y - i as f32 * 20.).abs() * scale > 0.25
                || (turned.is_none()
                    && spring.bounce == 0.
                    && ((previous[i] - x) * scale > 0.25 || (x - 120.) * scale > 0.25))
            {
                return Err(format!(
                    "{k} {hz}Hz reverse={reverse:?} tick={tick} t={elapsed} x={x} expected={expected} y={y} error={error}px"
                ));
            }
            previous[i] = x;
        }
        let [x, y, w, _] = rt.presented("underlay").ok_or("missing underlay")?.0;
        let (left, right) = if reduced {
            (previous[8], previous[7])
        } else if let Some(at) = turned {
            let reverse_edge = |out: Spring, back: Spring| {
                let (p, v) = out.sample(0., 0., 120., at);
                back.sample(p, v, 0., elapsed - at).0
            };
            (reverse_edge(TRAIL, LEAD), reverse_edge(LEAD, TRAIL))
        } else {
            (previous[8], previous[7])
        };
        if ((x - left)
            .abs()
            .max((x + w - 40. - right).abs())
            .max((y - 180.).abs()))
            * scale
            > 0.25
        {
            return Err(format!(
                "underlay mismatch @{tick} {x} {w} vs {left} {right}"
            ));
        }
        stretched |= w > 41.;
        let dt = if drop && tick == 4 {
            0.033
        } else {
            1. / hz as f64
        };
        rt.frame(dt);
        elapsed += dt as f32;
    }
    if !reduced && !stretched {
        return Err("underlay never stretched".into());
    }
    geometry(&rt)
}
fn geometry(rt: &Runtime<bool>) -> Result<Vec<[f32; 4]>> {
    CHANNELS
        .iter()
        .map(|&(key, _)| key)
        .chain(["underlay"])
        .map(|key| {
            rt.presented(key)
                .map(|p| p.0)
                .ok_or_else(|| format!("missing {key}"))
        })
        .collect()
}
fn press(scale: f32) -> Result {
    let mut rt = Runtime::new(
        (),
        |_, _| {
            el().size(200., 64.).child(
                el().key("cap")
                    .size(160., 48.)
                    .fill(rune::Color::BLACK)
                    .on_press(|_: &mut ()| {})
                    .press_scale(PRESS_SCALE)
                    .press_motion(POP_PRESS.enter, POP_PRESS.exit),
            )
        },
        (200., 64.),
        Env::new(false, scale),
    );
    rt.frame(0.);
    rt.settle_all();
    rt.frame(0.016);
    rt.pointer_move(80., 24.);
    rt.pointer_down(80., 24.);
    rt.frame(0.);
    for tick in 0..=90 {
        if tick == 8 {
            rt.pointer_up(80., 24.);
            rt.frame(0.);
        }
        let actual = rt
            .presented_pose("cap")
            .ok_or("missing press pose")?
            .scale();
        let expected = if tick < 8 {
            POP_PRESS
                .enter
                .sample(1., 0., PRESS_SCALE, tick as f32 / 120.)
                .0
        } else {
            let (p, v) = POP_PRESS.enter.sample(1., 0., PRESS_SCALE, 8. / 120.);
            POP_PRESS.exit.sample(p, v, 1., (tick - 8) as f32 / 120.).0
        };
        if !actual.is_finite() || (actual - expected).abs() * 80. * scale > 0.25 {
            return Err(format!(
                "press pose @{tick} scale={actual} expected={expected}"
            ));
        }
        rt.frame(1. / 120.);
    }
    Ok(())
}
pub fn curves(scale: f32) -> Result {
    press(scale)?;
    let baseline = track(scale, 120, false, None, false)?;
    for (hz, drop) in [(60, false), (120, true)] {
        if track(scale, hz, drop, None, false)? != baseline {
            return Err(format!("settled geometry mismatch {hz}Hz drop={drop}"));
        }
    }
    for tick in [3, 6, 7, 8, 9, 10, 11, 12, 14] {
        let end = track(scale, 120, false, Some(tick), false)?;
        if end != track(scale, 120, false, Some(tick), true)?
            || end.iter().any(|rect| rect[0] != 0.)
        {
            return Err(format!("retarget failed @{tick}: {end:?}"));
        }
    }
    Ok(())
}
fn q4(r: [f32; 4]) -> [f32; 4] {
    r.map(|x| {
        let v = (x * 1000.).round() / 1000.;
        if v == 0. { 0. } else { v }
    })
}
fn snapshot<S: Demo>(rt: &Runtime<S>) -> Vec<String> {
    let mut rows = vec![format!(
        "{:?} {}",
        rt.presented_focus_key(),
        rt.state.state()
    )];
    rt.visit_layout(|node| {
        if node.scroll_axes.contains(&true) {
            rows.push(format!("scroll {:?} {:?}", q4(node.rect), node.scroll_offset))
        }
    });
    for e in rt.elements().into_iter().filter(|e| !e.exiting) {
        let scroll = if e.scroll_axes.contains(&true) {
            rt.scroll_offset_f64(e.key.as_deref().unwrap_or(&e.path))
        } else {
            None
        };
        rows.push(format!(
            "{} {:?} {:?} {:?} {:?} {:?} {} {:?} {:?} {:?} {:?}",
            e.path,
            q4(e.target),
            q4(e.rect),
            e.text,
            e.label,
            e.selected,
            e.item_selected,
            e.edit_range,
            e.expanded,
            scroll,
            (e.disabled, e.focused, e.scale)
        ))
    }
    rows
}
// A paint offset (for example Folio's arrow inset) is not travel. Keep the
// initial residual at each destination and compare subsequent frames to it;
// comparing adjacent frames would miss a slow drift of <0.25px per tick.
#[derive(Default)]
struct Travel(HashMap<String, ([f32; 4], [f32; 4])>);
impl Travel {
    fn sample(
        &mut self,
        path: String,
        target: [f32; 4],
        presented: [f32; 4],
        scale: f32,
    ) -> Option<String> {
        let (goal, start) = self.0.entry(path.clone()).or_insert((target, presented));
        if *goal != target {
            *goal = target;
            *start = presented;
        }
        start
            .iter()
            .zip(presented)
            .any(|(a, b)| (a - b).abs() * scale > 0.25)
            .then(|| format!("{path} {start:?} → {presented:?} target={target:?}"))
    }
}
pub fn paired<S: Demo>(c: Case, a: Appearance, theme: rune_ui::DirectionTheme) -> Result {
    let mut normal = a.mount::<S>(c, false);
    let mut reduced = a.mount::<S>(c, true);
    normal.frame(0.);
    reduced.frame(0.);
    let mut errors = BTreeSet::new();
    let mut travel = None;
    let mut tracks = Travel::default();
    let mut seen = BTreeSet::new();
    if !reduced.reduced_motion() || normal.reduced_motion() {
        return Err("motion preference overridden".into());
    }
    let mut commits = [0; 2];
    let mut wake_reported = [false; 2];
    for t in 0..=c.end() + 132 {
        for (reduced_mode, rt) in [(false, &mut normal), (true, &mut reduced)] {
            let before = (rt.stats.rebuilds, rt.stats.relayouts);
            let mut hover = None;
            for action in c.actions(t, 120) {
                if let Action::HoverOnly(k, ..) = action {
                    hover = Some(k);
                }
                dispatch(rt, action).map_err(|e| format!("@{t} reduced={reduced_mode} {e}"))?
            }
            rt.frame(if t == 0 { 0. } else { 1. / 120. });
            if let Some(key) = hover {
                let after = (rt.stats.rebuilds, rt.stats.relayouts);
                if before != after {
                    errors.insert(format!("[HOVER_REBUILD_LEAK] {key} @{t} reduced={reduced_mode}: (rebuilds, layouts) {before:?} -> {after:?}"));
                }
            }
            if !reduced_mode && (t == 4 || t == c.end() + 120) {
                errors.extend(crate::gate::inspect(rt, theme, t == 4));
            }
            if t >= c.end() + 120 {
                let mode = usize::from(reduced_mode);
                if t == c.end() + 120 {
                    commits[mode] = rt.stats.commits;
                } else if commits[mode] != rt.stats.commits {
                    errors.insert(format!("[IDLE_WAKE_LEAK] reduced={reduced_mode}: commits after settlement (baseline={})",commits[mode]));
                }
                if !wake_reported[mode]
                    && let Some(reason) = crate::gate::idle(rt)
                {
                    wake_reported[mode] = true;
                    errors.insert(format!(
                        "[IDLE_WAKE_LEAK] @{t} reduced={reduced_mode}: {reason}"
                    ));
                }
            }
            if let Some(e) = S::verify(rt, c, t) {
                errors.insert(format!("@{t} reduced={reduced_mode}: {e}"));
            }
            if reduced_mode && travel.is_none() {
                let mut active = BTreeSet::new();
                for e in rt.elements() {
                    if e.visible[2] <= 0. || e.visible[3] <= 0. {
                        continue;
                    }
                    if e.flying || (e.scale - 1.).abs() > 0.0001 {
                        travel = Some(format!(
                            "reduced flight/scale @{t} {} scale={}",
                            e.path, e.scale
                        ));
                        break;
                    }
                    if e.scrolling || e.target[2] <= 0. || e.target[3] <= 0. {
                        continue;
                    }
                    let mut rect = e.rect;
                    rect[0] += e.scrolled[0];
                    rect[1] += e.scrolled[1];
                    if e.moving || tracks.0.contains_key(&e.path) {
                        active.insert(e.path.clone());
                        if let Some(detail) = tracks.sample(e.path, e.target, rect, a.scale) {
                            travel = Some(format!("reduced travel @{t} {detail}"));
                            break;
                        }
                    }
                }
                tracks.0.retain(|k, _| active.contains(k));
            }
            if !reduced_mode && (c.scene::<S>() != "view" || c.name == "settings") {
                for issue in rt.a11y_audit_with(&rune::A11yAuditOptions::all()) {
                    if !seen.insert(format!("{:?} {:?}", issue.key, issue.rule)) {
                        continue;
                    }
                    errors.insert(format!(
                        "a11y {:?} {:?}: {}",
                        issue.key, issue.rule, issue.detail
                    ));
                }
            }
        }
    }
    if let Some(e) = travel {
        errors.insert(e);
    }
    let (left, right) = (snapshot(&normal), snapshot(&reduced));
    if left != right {
        let i = left.iter().zip(&right).take_while(|(x, y)| x == y).count();
        errors.insert(format!(
            "settled mismatch {:?} vs {:?}",
            left.get(i),
            right.get(i)
        ));
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.into_iter().collect::<Vec<_>>().join("\n"))
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn pure_hover_detects_a_rebuilt_tree() {
        use super::*;
        #[derive(Default)]
        struct Hover(bool);
        impl Demo for Hover {
            const CASES: &'static [Case] = &[Case {
                name: "hover",
                roi: "pad",
                tape: &[(6, Action::HoverOnly("pad", 1., 1.))],
            }];
            fn spec() -> rune::AppSpec<Self> {
                rune::AppSpec::new("Hover", (240., 100.), Self::default, |s, _| {
                    el().key("pad")
                        .fill(if s.0 {
                            rune::Color::WHITE
                        } else {
                            rune::Color::BLACK
                        })
                        .on_hover_change(|s: &mut Hover, on, _| s.0 = on)
                })
            }
        }
        let error = paired::<Hover>(Hover::CASES[0], Appearance::default(), Default::default())
            .unwrap_err();
        assert!(error.contains("[HOVER_REBUILD_LEAK]"), "{error}");
    }
    #[test]
    fn static_inset_is_not_travel() {
        let mut track = super::Travel::default();
        let sample = |t: &mut super::Travel, x| {
            t.sample("arrow".into(), [0., 0., 10., 10.], [x, 0., 10., 10.], 1.5)
        };
        assert!(sample(&mut track, 8.).is_none());
        assert!(sample(&mut track, 8.1).is_none());
        assert!(sample(&mut track, 8.2).is_some());
    }
    #[test]
    fn spring_tracks() {
        super::curves(2.).unwrap()
    }
}
