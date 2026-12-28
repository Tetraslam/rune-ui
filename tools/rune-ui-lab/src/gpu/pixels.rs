use super::*;
use rune::{Color, Cx, El};

type Rect = [f32; 4];
pub(super) fn resolve<S: Demo>(rt: &rune::Runtime<S>, k: &str) -> Result<Option<Rect>> {
    let mut found = None;
    for e in rt.elements() {
        if e.exiting
            || !(e.path == k
                || e.key.as_deref() == Some(k)
                || k == "palette-panel"
                    && e.key.as_deref() == Some("palette")
                    && e.role == "dialog"
                || k == "seven-seg"
                    && e.label.as_deref().or(e.text.as_deref()).is_some_and(|v| {
                        v.len() == 8
                            && v.bytes().enumerate().all(|(i, b)| {
                                if i == 2 || i == 5 {
                                    b == b':'
                                } else {
                                    b.is_ascii_digit()
                                }
                            })
                    })
                || k == "toast"
                    && e.key
                        .as_deref()
                        .is_some_and(|id| id.starts_with("toast-card-")))
        {
            continue;
        }
        if found.replace(e.rect).is_some() {
            return Err(format!("ambiguous selector {k}, use full path"));
        }
    }
    Ok(found)
}
// Replay independent transparent/black/white plates for text and vectors.
// Recolor the ink itself: hiding a canvas element would also hide its fill.
fn vector_ink(node: &mut El, ink: Color) {
    use rune::shape::Op;
    if !node.vis.has_shape() && node.vis.cold.icon.is_none() {
        return;
    }
    let cold = node.vis.cold_mut();
    if let Some((_, color)) = &mut cold.icon {
        *color = ink;
        cold.icon_inked = true;
    }
    if let Some(shape) = &mut cold.shape {
        for op in &mut std::rc::Rc::make_mut(shape).ops {
            match op {
                Op::Fill { color, .. }
                | Op::Stroke { color, .. }
                | Op::Segment { color, .. }
                | Op::FillArea { color, .. }
                | Op::FillCompound { color, .. }
                | Op::FillDiagram { color, .. }
                | Op::Rect { color, .. } => *color = ink,
                Op::StrokeStyled(v) => v.color = ink,
                Op::RectCorners(v) => v.color = ink,
                Op::Tris(v) => v.colors.fill(ink),
                _ => {}
            }
        }
    }
}
fn probe<S: Demo, const MODE: u8>(s: &S, cx: &mut Cx<S>) -> El {
    fn tint<const MODE: u8>(node: &mut El, color: Color) {
        // Lazy rows don't exist during view construction. Wrap just the source,
        // leaving the original axis, estimates, keys and viewport intact.
        if let Some(source) = node.cold.rare_get().and_then(|r| r.virtual_rows.clone()) {
            let keys = source.clone();
            let mut wrapped = rune::el().virtual_rows_erased_key_with(
                source.count,
                1.,
                move |s, i, emit| {
                    emit(keys.collect_keys_range(s.into_inner(), i..i + 1)[0].as_str());
                },
                move |s, i| {
                    let mut row = source.build_row_unrecorded(s.into_inner(), i);
                    tint::<MODE>(&mut row, color);
                    row
                },
            );
            node.cold_mut().virtual_rows = wrapped.cold_mut().virtual_rows.take();
        }
        if MODE >= 3 {
            vector_ink(node, color)
        } else {
            if let Some(input) = node
                .cold
                .get_mut_if_some()
                .and_then(|c| c.input.as_deref_mut())
            {
                input.placeholder_color = color;
                input.placeholder_inked = true;
                input.caret = color;
                input.caret_inked = true;
            }
            if node.text.is_some() {
                *node = std::mem::replace(node, rune::el()).color(color)
            }
        }
        for child in &mut node.children {
            tint::<MODE>(child, color)
        }
    }
    let mut tree = (S::spec().view)(s, cx);
    tint::<MODE>(
        &mut tree,
        match MODE % 3 {
            0 => Color::TRANSPARENT,
            1 => Color::BLACK,
            _ => Color::WHITE,
        },
    );
    tree
}
fn plate<S: Demo, const MODE: u8>(
    a: Appearance,
    s: &Stepper<S>,
    c: Case,
    tick: usize,
    regions: &[(&str, Rect)],
) -> Result<RgbaFrame> {
    let mut cfg = S::spec();
    cfg.view = probe::<S, MODE>;
    // Recreate the initial projection, not the already-dispatched state being sampled.
    let mut other =
        S::app(cfg).headless_stepper_with_gpu(s.gpu().clone(), config::<S>(a, c, 120))?;
    for t in 0..=tick {
        step(&mut other, c, t, 120)?;
    }
    for &(key, rect) in regions {
        if resolve(other.runtime(), key)? != Some(rect) {
            return Err(format!("{key} reflow in plate {MODE}"));
        }
    }
    let frame = other.read_rgba_buffer()?;
    other.finish()?;
    Ok(frame)
}
pub(super) fn linear(x: u8) -> f64 {
    let x = x as f64 / 255.;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}
fn luma(p: &[u8]) -> f64 {
    0.2126 * linear(p[0]) + 0.7152 * linear(p[1]) + 0.0722 * linear(p[2])
}
fn contrast(a: &[u8], b: &[u8]) -> f64 {
    let (x, y) = (luma(a), luma(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}
fn seam(left: &[u8], pixel: &[u8], right: &[u8]) -> bool {
    (0..3).all(|i| left[i].abs_diff(right[i]) <= 3)
        && (0..3).any(|i| pixel[i].abs_diff(left[i]) > 24)
}
// Sample edge normals against both neighbouring fills, excluding rounded corners.
// Whether an edge is required to identify a control remains a human decision.
fn boundary(frame: &RgbaFrame, [l, t, r, b]: [usize; 4]) -> (String, bool) {
    let mut ratios = Vec::new();
    let mut sample = |x: usize, y: usize, dx: i32, dy: i32| {
        let at = |i: i32| {
            frame
                .pixel(
                    (x as i32 + i * dx).clamp(0, frame.width as i32 - 1) as u32,
                    (y as i32 + i * dy).clamp(0, frame.height as i32 - 1) as u32,
                )
                .filter(|p| p[3] == 255)
        };
        let (Some(outside), Some(inside)) = (at(-5), at(5)) else {
            return;
        };
        let line = (-2..=2)
            .filter_map(at)
            .map(|p| contrast(&p, &outside).min(contrast(&p, &inside)))
            .fold(1., f64::max);
        ratios.push(line.max(contrast(&outside, &inside)));
    };
    for x in l + (r - l) / 4..r - (r - l) / 4 {
        sample(x, t, 0, 1);
        sample(x, b - 1, 0, -1)
    }
    for y in t + (b - t) / 4..b - (b - t) / 4 {
        sample(l, y, 1, 0);
        sample(r - 1, y, -1, 0)
    }
    if ratios.is_empty() {
        return ("edge=unproven".into(), true);
    }
    (
        format!(
            "edge<3.0={}/{}",
            ratios.iter().filter(|&&v| v < 3.).count(),
            ratios.len()
        ),
        ratios.iter().any(|v| *v < 3.),
    )
}
pub(super) fn crop(
    [x, y, w, h]: Rect,
    frame: &RgbaFrame,
    pad: f32,
    scale: f32,
) -> Result<[usize; 4]> {
    let x0 = (x * scale - pad).floor() as usize;
    let y0 = (y * scale - pad).floor() as usize;
    let x1 = (((x + w) * scale + pad).ceil() as usize).min(frame.width as usize);
    let y1 = (((y + h) * scale + pad).ceil() as usize).min(frame.height as usize);
    if x0 >= x1 || y0 >= y1 {
        return Err("empty or offscreen crop".into());
    }
    Ok([x0, y0, x1, y1])
}
fn zoomed(frame: &RgbaFrame, [x0, y0, x1, y1]: [usize; 4], zoom: usize, path: &Path) -> Result {
    let w = (x1 - x0) * zoom;
    let mut out = Vec::with_capacity(w * (y1 - y0) * zoom * 4);
    for y in y0..y1 {
        let start = out.len();
        for x in x0..x1 {
            let i = (y * frame.width as usize + x) * 4;
            for _ in 0..zoom {
                out.extend_from_slice(&frame.bytes[i..i + 4])
            }
        }
        for _ in 1..zoom {
            out.extend_from_within(start..start + 4 * w)
        }
    }
    save(path, w, out)
}
pub(super) fn inspect<S: Demo>(
    s: &Stepper<S>,
    c: Case,
    tick: usize,
    frame: &RgbaFrame,
    regions: &[(&str, Rect)],
    out: &Path,
    o: &crate::Options,
) -> Result {
    let zoom = o.zoom;
    let mut failed = false;
    let Plates {
        vector,
        vector_black,
        vector_white,
        bg,
        black,
        white,
    } = Plates::render(o.a, s, c, tick, frame, regions)?;
    // Otherwise the scan would classify the glyphs of an icon as seams.
    let structural = |j: usize| vector_black.bytes[j..j + 4] == vector_white.bytes[j..j + 4];
    let stride = frame.width as usize * 4;
    for (i, &(key, rect)) in regions.iter().enumerate() {
        let [x0, y0, x1, y1] = crop(rect, frame, o.pad as f32, o.a.scale)?;
        let mut scores = Vec::new();
        let mut vectors = vec![];
        let mut splits = 0;
        let mut first_split = None;
        let mut fringe = 0;
        let mut seams = 0;
        let mut first_seam = None;
        let mut unresolved = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                let j = y * stride + x * 4;
                let a = &frame.bytes[j..j + 4];
                let b = &bg.bytes[j..j + 4];
                let v = &vector.bytes[j..j + 4];
                if (0..3).all(|d| {
                    vector_white.bytes[j + d].saturating_sub(vector_black.bytes[j + d]) >= 230
                }) && a[3] == 255
                    && v[3] == 255
                {
                    vectors.push(contrast(a, v));
                }
                let coverage = (0..3)
                    .map(|n| white.bytes[j + n].saturating_sub(black.bytes[j + n]))
                    .min()
                    .unwrap_or(0);
                if a[3] != 255 || b[3] != 255 {
                    unresolved += 1;
                    continue;
                }
                if coverage >= 230 {
                    scores.push((contrast(a, b), x, y))
                } else if coverage > 0 {
                    fringe += 1
                } else if a != b {
                    unresolved += 1
                }
                for d in [4, stride] {
                    if x > x0
                        && x + 1 < x1
                        && y > y0
                        && y + 1 < y1
                        && [j - d, j, j + d].into_iter().all(structural)
                        && seam(&bg.bytes[j - d..], b, &bg.bytes[j + d..])
                    {
                        first_seam.get_or_insert((x, y));
                        seams += 1
                    }
                }
            }
        }
        if o.a.scale.fract() != 0. {
            for y in y0 + 2..y1.saturating_sub(2) {
                for x in x0 + 2..x1.saturating_sub(2) {
                    let j = y * stride + x * 4;
                    for d in [4, stride] {
                        if [j - d, j, j + d, j + 2 * d].into_iter().all(structural)
                            && split(
                                &bg.bytes[j - d..],
                                &bg.bytes[j..],
                                &bg.bytes[j + d..],
                                &bg.bytes[j + 2 * d..],
                            )
                        {
                            first_split.get_or_insert((x, y));
                            splits += 1
                        }
                    }
                }
            }
        }
        let (edge, bad_edge) = boundary(&bg, crop(rect, frame, 0., o.a.scale)?);
        scores.sort_by(|a, b| a.0.total_cmp(&b.0));
        let under = |floor| scores.iter().filter(|s| s.0 < floor).count();
        let worst = scores.first().map_or_else(
            || "unproven: no opaque glyph core".into(),
            |(ratio, x, y)| {
                format!(
                    "worst={ratio:.2}:1 at ({x},{y}) p05={:.2}:1",
                    scores[scores.len() / 20].0
                )
            },
        );
        let vector_low = vectors.iter().filter(|&&ratio| ratio < 3.).count();
        failed |= bad_edge
            || under(4.5) > 0
            || seams > 0
            || splits > 0
            || unresolved > 0
            || (scores.is_empty() && vectors.is_empty())
            || vector_low > 0;
        println!(
            "vector-core={} below3.0={vector_low} splits={splits} first={first_split:?}",
            vectors.len()
        );
        println!(
            "@{tick} {key} {rect:?} {worst} core={} below4.5={} below3.0={} AA-fringe={fringe} 1px-edge-extrema={seams} first={first_seam:?} unresolved={unresolved} {}",
            scores.len(),
            under(4.5),
            under(3.),
            edge
        );
        let [l, t, r, b] = crop(rect, frame, 10., o.a.scale)?;
        // Bound allocations for full-pane selectors and retain both opposing corners.
        for (label, area) in [
            ("start", [l, t, r.min(l + 320), b.min(t + 200)]),
            (
                "end",
                [
                    l.max(r.saturating_sub(320)),
                    t.max(b.saturating_sub(200)),
                    r,
                    b,
                ],
            ),
        ] {
            if label == "end" && r - l <= 320 && b - t <= 200 {
                continue;
            }
            zoomed(
                frame,
                area,
                zoom,
                &out.join(format!("{i}-{label}-{zoom}x.png")),
            )?;
        }
    }
    if failed {
        Err("contrast, edge or seam violation (see pixel counts)".into())
    } else {
        Ok(())
    }
}
fn split(l: &[u8], a: &[u8], b: &[u8], r: &[u8]) -> bool {
    (0..3).all(|i| l[i].abs_diff(r[i]) <= 3)
        && (0..3).any(|i| {
            a[i].abs_diff(l[i]) > 24 && b[i].abs_diff(r[i]) > 24 && a[i].abs_diff(b[i]) > 24
        })
}
use rune_ui::{DirectionTheme, Selection, theme::TabStyle};
type Bounds = [usize; 4];
struct Plates {
    vector: RgbaFrame,
    vector_black: RgbaFrame,
    vector_white: RgbaFrame,
    bg: RgbaFrame,
    black: RgbaFrame,
    white: RgbaFrame,
}
impl Plates {
    fn render<S: Demo>(
        a: Appearance,
        s: &Stepper<S>,
        c: Case,
        tick: usize,
        frame: &RgbaFrame,
        regions: &[(&str, Rect)],
    ) -> Result<Self> {
        let vector = plate::<S, 3>(a, s, c, tick, regions)?;
        let vector_black = plate::<S, 4>(a, s, c, tick, regions)?;
        let vector_white = plate::<S, 5>(a, s, c, tick, regions)?;
        let bg = plate::<S, 0>(a, s, c, tick, regions)?;
        let black = plate::<S, 1>(a, s, c, tick, regions)?;
        let white = plate::<S, 2>(a, s, c, tick, regions)?;
        if [&vector, &vector_black, &vector_white, &bg, &black, &white]
            .iter()
            .any(|p| p.size() != frame.size())
        {
            return Err("plate dimensions changed".into());
        }
        Ok(Self {
            vector,
            vector_black,
            vector_white,
            bg,
            black,
            white,
        })
    }
    fn index(&self, x: usize, y: usize) -> usize {
        4 * (y * self.bg.width as usize + x)
    }
    fn structural(&self, i: usize) -> bool {
        self.vector_black.bytes[i..i + 4] == self.vector_white.bytes[i..i + 4]
            && self.bg.bytes[i + 3] == 255
    }
    fn median(&self, bounds: Bounds) -> Option<[u8; 3]> {
        let mut hist = [[0usize; 256]; 3];
        let mut n = 0;
        for (x, y) in coords(bounds) {
            let i = self.index(x, y);
            if self.structural(i) {
                n += 1;
                for (c, bins) in hist.iter_mut().enumerate() {
                    bins[self.bg.bytes[i + c] as usize] += 1;
                }
            }
        }
        (n > 0).then(|| {
            hist.map(|bins| {
                let mut count = 0;
                for (v, k) in bins.into_iter().enumerate() {
                    count += k;
                    if count > n / 2 {
                        return v as u8;
                    }
                }
                0
            })
        })
    }
    fn glyphs(&self, frame: &RgbaFrame, bounds: Bounds) -> Option<f64> {
        let mut scores = vec![];
        for (x, y) in coords(bounds) {
            let i = self.index(x, y);
            if core(&self.white, &self.black, i) {
                scores.push(contrast(&frame.bytes[i..], &self.bg.bytes[i..]));
            }
        }
        percentiles(&mut scores).map(|p| p[0])
    }
    fn selection(&self, frame: &RgbaFrame, row: Row, kind: Selection, scale: f32) -> Vec<String> {
        let Row {
            bounds: [l, t, r, b],
            parent: [pl, pt, pr, pb],
            has_vector,
            tab,
            ticks,
        } = row;
        let mut errors = vec![];
        let mut count = 0;
        let mut bad = 0;
        let mut worst = 21_f64;
        let floor = if kind == Selection::Invert { 4.5 } else { 3.5 };
        for (x, y) in coords(row.bounds) {
            let i = self.index(x, y);
            if core(&self.vector_white, &self.vector_black, i) {
                count += 1;
                let ratio = contrast(&frame.bytes[i..], &self.vector.bytes[i..]);
                worst = worst.min(ratio);
                bad += usize::from(ratio < floor);
            }
        }
        if count == 0 && has_vector {
            errors.push("[SELECTED_ICON_WCAG] vector present without an opaque core".into());
        } else if bad > 0 {
            errors.push(format!(
                "[SELECTED_ICON_WCAG] {bad}/{count} below {floor}:1, worst={worst:.2}"
            ));
        }
        let px = |v: f32| (v * scale).round().max(1.) as usize;
        let dy = px(4.).min((b - t - 1) / 2);
        let dx = px(6.).min((r - l - 1) / 2);
        let interior = self.median([l + dx, t + dy, r - dx, b - dy]);
        // Never cross the viewport. Prefer a full 5-pixel sample, then a narrower
        // strip when the selected row abuts the viewport boundary.
        let x0 = (l + dx).max(pl);
        let x1 = (r - dx).min(pr);
        let above = t.saturating_sub(px(4.));
        let below = b + px(4.);
        let ground = [
            (pt.max(above.saturating_sub(5)), above),
            (below, pb.min(below + 5)),
            (pt.max(t.saturating_sub(5)), t),
            (b, pb.min(b + 5)),
        ]
        .into_iter()
        .find_map(|(lo, hi)| self.median([x0, lo, x1, hi]));
        let (Some(fill), Some(base)) = (interior, ground) else {
            errors.push(
                "[SELECTION_INVISIBLE] unproven: no structural interior or enclosing ground".into(),
            );
            return errors;
        };
        let ratio = contrast(&fill, &base);
        let hit = |x, y, ref_color: &[u8], floor| {
            let i = self.index(x, y);
            self.structural(i) && contrast(&self.bg.bytes[i..], ref_color) >= floor
        };
        // A tab's active indicator is independent of the list-row idiom.
        // Require coverage across half the label, not a lone bright pixel.
        let rule = |y| {
            (l + dx..r - dx)
                .filter(|&x| hit(x, y, &fill, 2.) && hit(x, y, &base, 2.))
                .count()
                * 2
                >= r - l - 2 * dx
        };
        let invisible = match tab {
            Some(TabStyle::Underline) => !(b.saturating_sub(px(3.)).max(t)..b).any(rule),
            // Braun's pill carries a bottom accent rather than the list's left bar.
            Some(TabStyle::Pill) if (b.saturating_sub(px(3.)).max(t)..b).any(rule) => false,
            Some(TabStyle::Folder) => {
                let side = |x| {
                    (t + dy..b - dy).filter(|&y| hit(x, y, &fill, 2.)).count() * 2 >= b - t - 2 * dy
                };
                !(t.saturating_sub(px(3.)).max(pt)..t + 1).any(rule)
                    || !(l..(l + px(2.)).min(r)).any(side)
                    || !(r.saturating_sub(px(2.)).max(l)..r).any(side)
            }
            _ => match kind {
                Selection::Rules => {
                    if ratio > 1.15 {
                        errors.push(format!("[SELECTION_BRICK_VIOLATION] {ratio:.2}:1 > 1.15"));
                    }
                    let band = px(2.).min(b - t);
                    ![t, b - band].into_iter().any(|y| {
                        (y..y + band).any(|y| {
                            (l + dx..r - dx).filter(|&x| hit(x, y, &base, 2.)).count() * 2
                                >= r - l - 2 * dx
                        })
                    })
                }
                Selection::Bar => {
                    let width = px(4.).min(r - l);
                    ratio < 1.20
                        && coords([l, t, l + width, b])
                            .filter(|&(x, y)| hit(x, y, &base, 2.8))
                            .count()
                            * 5
                            < 3 * width * (b - t)
                }
                _ => {
                    ratio < 1.25
                        && (0..3)
                            .map(|i| f64::from(fill[i].abs_diff(base[i])).powi(2))
                            .sum::<f64>()
                            < 14. * 14.
                }
            },
        };
        if invisible {
            errors.push(format!(
                "[SELECTION_INVISIBLE] {kind:?} {ratio:.2}:1 {fill:?} vs {base:?}"
            ));
        }
        if ratio >= 1.25
            && let Some(x) = (l + px(4.)..r.saturating_sub(px(4.))).find(|&x| {
                !ticks.iter().any(|tick| tick.contains(&x))
                    && (t + dy..b - dy).filter(|&y| hit(x, y, &fill, 1.30)).count() * 10
                        >= 7 * (b - t - 2 * dy)
            })
        {
            errors.push(format!("[SELECTION_GUIDE_GASH] x={x}"));
        }
        errors
    }
}
struct Row {
    bounds: Bounds,
    parent: Bounds,
    has_vector: bool,
    tab: Option<TabStyle>,
    ticks: Vec<std::ops::Range<usize>>,
}
// Waterfall lanes draw a calibrated grid behind a duration bar. Only exempt
// the ticks themselves, never the whole lane or the tree's indentation guides.
fn axis_ticks([l, t, w, h]: Rect, children: &[Rect], scale: f32) -> Vec<std::ops::Range<usize>> {
    let mut xs = Vec::new();
    let mut bar = false;
    for &[x, y, width, height] in children {
        if width <= 1.5 && y == t && height == h {
            xs.push(x);
        } else if width >= 2. && height < h * 0.6 && y > t && y + height < t + h {
            bar = true;
        }
    }
    if !bar
        || xs.len() < 4
        || xs
            .iter()
            .enumerate()
            .any(|(i, x)| (x - l - w * i as f32 / (xs.len() - 1) as f32).abs() > 0.51)
    {
        return vec![];
    }
    xs.into_iter()
        .map(|x| (x * scale).floor() as usize..((x + 1.) * scale).ceil() as usize)
        .collect()
}
fn coords([l, t, r, b]: Bounds) -> impl Iterator<Item = (usize, usize)> {
    (t..b).flat_map(move |y| (l..r).map(move |x| (x, y)))
}
fn core(white: &RgbaFrame, black: &RgbaFrame, i: usize) -> bool {
    (i..i + 3).all(|j| white.bytes[j].saturating_sub(black.bytes[j]) >= 220)
}
fn fade(top: Option<f64>, bottom: Option<f64>) -> Result {
    if let Some(top) = top
        && bottom.is_none_or(|v| v < 0.80 * top)
    {
        return Err(format!(
            "[SPURIOUS_SCROLL_FADE] bottom={bottom:?} vs top={top:.2}:1"
        ));
    }
    Ok(())
}

/// One resting frame and six shared probes per distinct scene. The app host
/// must set RUNE_THEME before mount, just as for the gallery cells.
pub fn audit_selections<S: Demo>(cases: &[Case], a: Appearance, theme: DirectionTheme) -> Result {
    let app = S::ID;
    let mode = if a.dark { "dark" } else { "light" };
    let mut seen = std::collections::HashSet::new();
    let scenes: Vec<_> = cases
        .iter()
        .copied()
        .filter(|c| seen.insert(c.scene::<S>()))
        .collect();
    let mut errors = vec![];
    sequence::<S>(a, &scenes, 120, false, |s, c| {
        for t in 0..=4 {
            step(s, c, t, 120)?;
        }
        let report = |selector: &str, error: &str| {
            let (id, detail) = error.split_once(' ').unwrap_or((error, ""));
            format!(
                "{id} {app} {} {mode} {} {selector}: {detail}",
                theme.id(),
                c.scene::<S>()
            )
        };
        let frame = s.read_rgba_buffer()?;
        let rt = s.runtime();
        let elements = rt.elements();
        let tree = &rt.core().tree;
        let spec = theme.spec(a.dark);
        let visible = |i: usize| {
            let e = &elements[i];
            !e.exiting && e.opacity > 0.01 && e.visible[2] > 0. && e.visible[3] > 0.
        };
        let ancestors =
            |i: usize| std::iter::successors(elements[i].parent, |&p| elements[p].parent);
        // ElementInfo.selected is selected *text*. The independent boolean
        // selection lives on AccessKit's proxy, e.g. list options and tabs.
        let accessible: std::collections::HashSet<_> = tree
            .walk_present_nodes()
            .filter(|(_, n)| {
                n.a11y
                    .more
                    .as_deref()
                    .is_some_and(|m| m.proxy.selected == Some(true))
            })
            .map(|(_, n)| n.path.as_str())
            .collect();
        let scrims: Vec<_> = elements
            .iter()
            .enumerate()
            .filter(|(i, e)| visible(*i) && e.key.as_deref().is_some_and(|k| k.ends_with("-scrim")))
            .collect();
        let selected: Vec<_> = elements
            .iter()
            .enumerate()
            .filter(|(i, e)| {
                visible(*i)
                    && e.visible[3] >= 14.
                    && !(e.inert
                        && scrims
                            .iter()
                            .any(|(j, s)| j > i && covers(s.visible, e.visible)))
                    && (e.item_selected || accessible.contains(e.path.as_str()))
                    && matches!(
                        e.role,
                        "treeitem" | "listitem" | "option" | "tab" | "gridcell"
                    )
            })
            .collect();
        let regions: Vec<_> = selected
            .iter()
            .map(|(_, e)| (e.path.as_str(), e.rect))
            .collect();
        let plates = Plates::render(a, s, c, 4, &frame, &regions)?;
        println!("{} selected={}", c.scene::<S>(), selected.len());
        let vectors: std::collections::HashSet<_> = tree
            .walk_present_nodes()
            .filter(|(_, n)| n.vis.has_shape() || n.vis.cold.icon.is_some())
            .map(|(_, n)| n.path.as_str())
            .collect();
        let bounds = |i: usize| crop(elements[i].visible, &frame, 0., a.scale);
        for (i, e) in selected {
            let row = bounds(i)?;
            let parent = ancestors(i)
                .find_map(|j| {
                    let area = bounds(j).ok()?;
                    // Skip identity wrappers but never leave an enclosing clip.
                    (elements[j].clips || area[1] < row[1] || area[3] > row[3]).then_some(area)
                })
                .unwrap_or(row);
            let has_vector = elements.iter().enumerate().any(|(k, v)| {
                !v.exiting
                    && v.visible[2] > 0.
                    && v.visible[3] > 0.
                    && vectors.contains(v.path.as_str())
                    && (k == i || ancestors(k).any(|j| j == i))
            });
            let ticks = elements
                .iter()
                .enumerate()
                .filter(|(k, v)| {
                    visible(*k)
                        && v.parent == Some(i)
                        && v.role == "group"
                        && v.rect[3] == e.rect[3]
                })
                .flat_map(|(k, v)| {
                    let children: Vec<_> = elements
                        .iter()
                        .filter(|child| child.parent == Some(k) && !child.exiting)
                        .map(|child| child.rect)
                        .collect();
                    axis_ticks(v.rect, &children, a.scale)
                })
                .collect();
            for error in plates.selection(
                &frame,
                Row {
                    bounds: row,
                    parent,
                    has_vector,
                    tab: (e.role == "tab").then_some(spec.idiom.tab),
                    ticks,
                },
                spec.idiom.selection,
                a.scale,
            ) {
                errors.push(report(&e.path, &error));
            }
        }
        for (i, vp) in elements
            .iter()
            .enumerate()
            .filter(|(i, e)| visible(*i) && e.scroll_axes[1])
        {
            let slot = tree
                .find_present_slot(|n| n.path.as_str() == vp.path)
                .ok_or("missing scrollport")?;
            if rt.core().scroll_overflow(slot) > 1. {
                continue;
            }
            let mut rows: Vec<_> = elements
                .iter()
                .enumerate()
                .filter(|(j, e)| {
                    visible(*j)
                        && !e.item_selected
                        && !accessible.contains(e.path.as_str())
                        && !(e.role == "gridcell"
                            && ancestors(*j)
                                .take_while(|&k| k != i)
                                .any(|k| elements[k].role == "row"))
                        && matches!(
                            e.role,
                            "treeitem" | "listitem" | "option" | "row" | "gridcell"
                        )
                        && ancestors(*j).find(|&k| elements[k].scroll_axes[1]) == Some(i)
                })
                .map(|(j, _)| j)
                .collect();
            rows.sort_by(|&j, &k| elements[j].visible[1].total_cmp(&elements[k].visible[1]));
            if let [top, .., bottom] = rows.as_slice()
                && let Err(e) = fade(
                    plates.glyphs(&frame, bounds(*top)?),
                    plates.glyphs(&frame, bounds(*bottom)?),
                )
            {
                errors.push(report(&vp.path, &e));
            }
        }
        let controls = elements
            .iter()
            .enumerate()
            .filter(|(i, e)| {
                visible(*i)
                    && (e.focusable
                        || small_chrome(e.rect, e.fill.a > 0. || e.border_color.is_some())
                        || e.rect[2] <= 2.
                        || e.rect[3] <= 2.
                        || matches!(
                            e.role,
                            "button" | "textbox" | "slider" | "switch" | "tab" | "checkbox"
                        ))
            })
            .map(|(_, e)| e.visible);
        if let Err(e) = ground_audit(&plates, a, theme, controls) {
            errors.extend(e.lines().map(|line| report("ground", line)));
        }
        Ok(())
    })?;
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

// Sample logical points (not device pixels). Never count chrome transitions
// toward the atmospheric variance: compare samples on the same ground only.
fn ground_audit(
    p: &Plates,
    a: Appearance,
    theme: DirectionTheme,
    controls: impl Iterator<Item = Rect>,
) -> Result {
    // These two draw a ground, and it must show. Editorial prints on paper
    // stock, which must not repeat; Drafting's grid is supposed to.
    let atmospheric = matches!(theme, DirectionTheme::Dither | DirectionTheme::Drafting);
    let organic = theme == DirectionTheme::Editorial;
    if !atmospheric && !organic {
        return Ok(());
    }
    let (w, h) = (a.size.0 as usize, a.size.1 as usize);
    let mut mask = vec![false; w * h];
    for [x, y, width, height] in controls {
        // Do not discard the ground of a focusable pane or scrollport.
        if width * height > a.size.0 * a.size.1 * 0.15 {
            continue;
        }
        for (x, y) in coords([
            x as usize,
            y as usize,
            ((x + width).ceil() as usize).min(w),
            ((y + height).ceil() as usize).min(h),
        ]) {
            mask[y * w + x] = true;
        }
    }
    let sample = |x: usize, y: usize| {
        if mask[y * w + x] {
            return None;
        }
        let i = p.index(
            (((x as f32 + 0.5) * a.scale) as usize).min(p.bg.width as usize - 1),
            (((y as f32 + 0.5) * a.scale) as usize).min(p.bg.height as usize - 1),
        );
        p.structural(i)
            .then(|| [p.bg.bytes[i], p.bg.bytes[i + 1], p.bg.bytes[i + 2]])
    };
    let mut failures = vec![];
    if atmospheric {
        // Device pixels: at 2x every one-pixel rule falls between logical points.
        let (pw, ph) = (p.bg.width as usize, p.bg.height as usize);
        let margin: Vec<_> = coords([0, 0, pw, ph])
            .filter_map(|(px, py)| {
                let x = (((px as f32 + 0.5) / a.scale) as usize).min(w - 1);
                let y = (((py as f32 + 0.5) / a.scale) as usize).min(h - 1);
                let ring = (3..=10).contains(&x.min(w - 1 - x).min(y.min(h - 1 - y)));
                let i = p.index(px, py);
                (ring && !mask[y * w + x] && p.structural(i))
                    .then(|| [p.bg.bytes[i], p.bg.bytes[i + 1], p.bg.bytes[i + 2]])
            })
            .collect();
        let shows = if theme == DirectionTheme::Dither {
            let inks = rune_ui::reactive_field::FieldInks::of(a.dark);
            dither_field(&margin, srgb8(inks.back), srgb8(inks.dormant))
        } else {
            atmosphere(&margin)
        };
        if let Err(e) = shows {
            failures.push(e);
        }
    }
    if organic {
        let (pw, ph) = (w.min(512), h.min(256));
        let mut patch = vec![f64::NAN; pw * ph];
        let mut best = 0;
        for (l, t) in [(0, 0), ((w - pw) / 2, (h - ph) / 2), (w - pw, h - ph)] {
            let pixels: Vec<_> = coords([l, t, l + pw, t + ph])
                .map(|(x, y)| sample(x, y))
                .collect();
            let Some(base) = dominant(&pixels.iter().flatten().copied().collect::<Vec<_>>()) else {
                continue;
            };
            let mut n = 0;
            let values: Vec<_> = pixels
                .into_iter()
                .map(|pixel| match pixel {
                    Some(rgb) if near(rgb, base) => {
                        n += 1;
                        luma(&rgb)
                    }
                    _ => f64::NAN,
                })
                .collect();
            if n > best {
                best = n;
                patch = values;
            }
        }
        if let Err(e) = tiling(&patch, pw, ph) {
            failures.push(e);
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}
// Repeated non-interactive keycaps and badges survive the transparent text
// plate. Their edges are chrome, not evidence of a repeating paper stock.
fn small_chrome([_, _, w, h]: Rect, painted: bool) -> bool {
    painted && w <= 64. && h <= 32.
}
fn covers([x, y, w, h]: Rect, [l, t, width, height]: Rect) -> bool {
    x <= l && y <= t && x + w >= l + width && y + h >= t + height
}
fn dominant(samples: &[[u8; 3]]) -> Option<[u8; 3]> {
    let mut bins = [0usize; 4096];
    for &[r, g, b] in samples {
        bins[(r as usize >> 4) * 256 + (g as usize >> 4) * 16 + (b as usize >> 4)] += 1;
    }
    let (i, &n) = bins.iter().enumerate().max_by_key(|&(_, n)| n)?;
    (n > 0).then(|| [8, 4, 0].map(|shift| (((i >> shift) & 15) * 16 + 8) as u8))
}
fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    (0..3).all(|i| a[i].abs_diff(b[i]) <= 18)
}
fn srgb8(c: Color) -> [u8; 3] {
    [c.r, c.g, c.b].map(|v| {
        let v = if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1. / 2.4) - 0.055
        };
        (v * 255.).round() as u8
    })
}
// The warp is two exact inks further apart than `near` allows, so its variance
// says nothing. Both must be present: about one cell in seven is lit at rest.
fn dither_field(samples: &[[u8; 3]], back: [u8; 3], dot: [u8; 3]) -> Result {
    let share = |ink: [u8; 3]| {
        let n = samples
            .iter()
            .filter(|rgb| (0..3).all(|i| rgb[i].abs_diff(ink[i]) <= 2))
            .count();
        n as f64 / samples.len().max(1) as f64
    };
    let (ground, dots) = (share(back), share(dot));
    if ground < 0.02 || dots < 0.02 {
        return Err(format!(
            "[ATMOSPHERE_BLACKOUT] dither ground={ground:.3} dots={dots:.3}, each needs 0.02 n={}",
            samples.len()
        ));
    }
    Ok(())
}
fn atmosphere(samples: &[[u8; 3]]) -> Result {
    let base = dominant(samples).ok_or("[ATMOSPHERE_BLACKOUT] no visible ground")?;
    let mut sum = [0.; 3];
    let mut sq = [0.; 3];
    let mut n = 0.;
    for &rgb in samples.iter().filter(|&&rgb| near(rgb, base)) {
        n += 1.;
        for c in 0..3 {
            let v = f64::from(rgb[c]);
            sum[c] += v;
            sq[c] += v * v;
        }
    }
    let sigma = (0..3)
        .map(|c| (sq[c] / n - (sum[c] / n).powi(2)).sqrt())
        .fold(0., f64::max);
    if sigma < 1.2 {
        return Err(format!(
            "[ATMOSPHERE_BLACKOUT] ground σ={sigma:.2} < 1.2 n={n}"
        ));
    }
    Ok(())
}

// Remove slow gradients and panel offsets with a symmetric high-pass filter.
// Masked pairs never contribute, including to either normalization term.
fn tiling(patch: &[f64], w: usize, h: usize) -> Result {
    for (axis, len, lines, stride, step) in [("x", w, h, 1, w), ("y", h, w, w, 1)] {
        let mut detail = vec![f64::NAN; len * lines];
        for line in 0..lines {
            for x in 2..len.saturating_sub(2) {
                let i = line * step + x * stride;
                detail[line * len + x] =
                    2. * patch[i] - patch[i - 2 * stride] - patch[i + 2 * stride];
            }
        }
        let correlation = |lag: usize| {
            let (mut product, mut aa, mut bb, mut n) = (0., 0., 0., 0usize);
            for line in detail.chunks_exact(len) {
                for (&a, &b) in line.iter().zip(line.iter().skip(lag)) {
                    if a.is_finite() && b.is_finite() {
                        product += a * b;
                        aa += a * a;
                        bb += b * b;
                        n += 1;
                    }
                }
            }
            if n < 256 || aa * bb <= 0. {
                0.
            } else {
                product / (aa * bb).sqrt()
            }
        };
        let r: Vec<_> = (63..=241).map(correlation).collect();
        if let Some((i, peak)) = r
            .windows(3)
            .enumerate()
            .filter(|(_, v)| v[1] > 0.45 && v[1] > v[0] && v[1] >= v[2])
            .max_by(|a, b| a.1[1].total_cmp(&b.1[1]))
        {
            return Err(format!(
                "[TEXTURE_TILING_PEAK] {axis} R({}pt)={:.3}",
                64 + i,
                peak[1]
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn origin_and_fractional_padding() {
        let frame = RgbaFrame::new(12, 12, vec![255; 12 * 12 * 4]);
        assert_eq!(
            crop([0., 0., 4.5, 4.5], &frame, 2., 1.25).unwrap(),
            [0, 0, 8, 8]
        );
        assert_eq!(
            boundary(&frame, [0, 0, 12, 12]),
            ("edge<3.0=24/24".into(), true)
        );
        assert!(crop([-12., 0., 4., 5.], &frame, 1., 1.5).is_err());
    }
    #[test]
    fn two_tone_split() {
        assert!(split(&[0; 3], &[255; 3], &[128; 3], &[0; 3]));
        assert!(!split(&[0; 3], &[255; 3], &[255; 3], &[0; 3]));
    }
    #[test]
    fn one_pixel_fringe() {
        let fill = [230; 3];
        let line = [230, 20, 230];
        assert!(seam(&fill, &line, &fill));
        assert!(!seam(&fill, &line, &line));
    }
    #[test]
    fn srgb_floors() {
        assert!((contrast(&[0; 3], &[255; 3]) - 21.).abs() < 1e-6);
        assert!(contrast(&[118; 3], &[255; 3]) > 4.5);
        assert!(contrast(&[119; 3], &[255; 3]) < 4.5)
    }
    fn fixture(fill: u8) -> Plates {
        let mut bg = RgbaFrame::new(60, 60, vec![255; 60 * 60 * 4]);
        for (x, y) in coords([5, 15, 55, 45]) {
            let i = (60 * y + x) * 4;
            bg.bytes[i..i + 3].fill(fill);
        }
        Plates {
            vector: bg.clone(),
            vector_black: bg.clone(),
            vector_white: bg.clone(),
            black: bg.clone(),
            white: bg.clone(),
            bg,
        }
    }
    fn check(p: &Plates, kind: Selection, has_vector: bool) -> String {
        p.selection(
            &p.bg,
            Row {
                bounds: [5, 15, 55, 45],
                parent: [0, 0, 60, 60],
                has_vector,
                tab: None,
                ticks: vec![],
            },
            kind,
            1.,
        )
        .join(" ")
    }
    #[test]
    fn mask_painted_keycaps_but_not_text_or_panes() {
        assert!(small_chrome([898., 760., 17., 17.], true));
        assert!(!small_chrome([898., 760., 17., 17.], false));
        assert!(!small_chrome([0., 0., 230., 256.], true));
    }
    #[test]
    fn chart_ticks_require_a_regular_scale_and_data() {
        let lane = [10., 0., 60., 25.];
        let mut children = [10., 30., 50., 70.].map(|x| [x, 0., 1., 25.]).to_vec();
        assert!(axis_ticks(lane, &children, 1.25).is_empty());
        children.push([15., 8., 23., 9.]);
        assert_eq!(
            axis_ticks(lane, &children, 1.25),
            [12..14, 37..39, 62..64, 87..89]
        );
        children[1][0] += 2.;
        assert!(axis_ticks(lane, &children, 1.25).is_empty());
    }
    #[test]
    fn partial_scrims_do_not_exempt_a_selection() {
        let scrim = [10., 0., 90., 100.];
        assert!(covers(scrim, [10., 10., 90., 25.]));
        assert!(!covers(scrim, [9., 10., 90., 25.]));
        assert!(!covers(scrim, [10., 90., 90., 25.]));
    }
    #[test]
    #[ignore = "requires headless GPU"]
    fn virtual_tree_icons_and_table_rows_are_probed() {
        let a = Appearance {
            scale: 1.25,
            dark: true,
            ..Default::default()
        };
        audit_selections::<atelier::Atelier>(atelier::Atelier::CASES, a, DirectionTheme::Studio)
            .unwrap();
        audit_selections::<telemetry::App>(telemetry::App::CASES, a, DirectionTheme::Studio)
            .unwrap();
    }
    #[test]
    fn tab_marks_are_not_list_bars() {
        let test = |p: &Plates, tab| {
            p.selection(
                &p.bg,
                Row {
                    bounds: [5, 15, 55, 45],
                    parent: [0, 0, 60, 60],
                    has_vector: false,
                    tab: Some(tab),
                    ticks: vec![],
                },
                Selection::Bar,
                1.25,
            )
        };
        let mut p = fixture(255);
        let paint = |p: &mut Plates, bounds| {
            for (x, y) in coords(bounds) {
                let i = p.index(x, y);
                p.bg.bytes[i..i + 3].fill(0);
            }
        };
        paint(&mut p, [5, 44, 12, 45]);
        assert!(!test(&p, TabStyle::Underline).is_empty());
        assert!(!test(&p, TabStyle::Pill).is_empty());
        paint(&mut p, [5, 43, 55, 45]);
        assert!(test(&p, TabStyle::Underline).is_empty());
        assert!(test(&p, TabStyle::Pill).is_empty());
        assert!(!check(&p, Selection::Bar, false).is_empty());
        paint(&mut p, [5, 13, 55, 14]);
        assert!(!test(&p, TabStyle::Folder).is_empty());
        paint(&mut p, [5, 13, 6, 45]);
        paint(&mut p, [54, 13, 55, 45]);
        assert!(test(&p, TabStyle::Folder).is_empty());
    }
    #[test]
    fn selection_uses_parent_ground_and_edge_idiom() {
        let mut p = fixture(255);
        assert!(check(&p, Selection::Wash, false).contains("[SELECTION_INVISIBLE]"));
        assert!(check(&p, Selection::Rules, false).contains("[SELECTION_INVISIBLE]"));
        for x in 5..55 {
            let i = p.index(x, 15);
            p.bg.bytes[i..i + 3].fill(0);
        }
        assert!(check(&p, Selection::Rules, false).is_empty());
        assert!(check(&p, Selection::Bar, false).contains("[SELECTION_INVISIBLE]"));
        for (x, y) in coords([5, 15, 8, 45]) {
            let i = p.index(x, y);
            p.bg.bytes[i..i + 3].fill(0);
        }
        assert!(check(&p, Selection::Bar, false).is_empty());
        assert!(
            check(&fixture(50), Selection::Rules, false).contains("[SELECTION_BRICK_VIOLATION]")
        );
    }
    #[test]
    fn gash_excludes_vectors_and_invert_is_stricter() {
        let mut p = fixture(0);
        assert!(check(&p, Selection::Invert, false).is_empty());
        assert!(check(&p, Selection::Invert, true).contains("[SELECTED_ICON_WCAG]"));
        for y in 15..45 {
            let i = p.index(20, y);
            p.bg.bytes[i..i + 3].fill(110);
        }
        assert!(check(&p, Selection::Invert, false).contains("[SELECTION_GUIDE_GASH]"));
        for y in 15..45 {
            let i = p.index(20, y);
            p.vector_white.bytes[i..i + 3].fill(220);
        }
        assert!(check(&p, Selection::Wash, true).is_empty());
        assert!(check(&p, Selection::Invert, true).contains("[SELECTED_ICON_WCAG]"));
    }
    #[test]
    fn glyph_cores_and_missing_ink() {
        let mut p = fixture(0);
        let mut frame = p.bg.clone();
        let i = p.index(20, 20);
        p.white.bytes[i..i + 3].fill(255);
        frame.bytes[i..i + 3].fill(255);
        let top = p.glyphs(&frame, [5, 15, 55, 24]);
        assert_eq!(top, Some(21.));
        assert!(
            fade(top, None)
                .unwrap_err()
                .contains("[SPURIOUS_SCROLL_FADE]")
        );
        assert!(fade(Some(10.), Some(8.)).is_ok());
        assert!(fade(Some(10.), Some(7.9)).is_err());
    }
    #[test]
    fn dither_needs_both_inks() {
        let inks = rune_ui::reactive_field::FieldInks::of(true);
        let (back, dot) = (srgb8(inks.back), srgb8(inks.dormant));
        assert_eq!((back, dot), ([0x07, 0x09, 0x0d], [0x0f, 0x1a, 0x24]));
        let mut field = vec![back; 86];
        assert!(dither_field(&field, back, dot).is_err());
        field.extend([dot; 14]);
        assert!(dither_field(&field, back, dot).is_ok());
        assert!(dither_field(&[], back, dot).is_err());
    }
    #[test]
    fn blackout_ignores_solid_chrome() {
        let mut flat = vec![[32; 3]; 100];
        flat.extend([[255; 3]; 20]);
        assert!(
            atmosphere(&flat)
                .unwrap_err()
                .contains("[ATMOSPHERE_BLACKOUT]")
        );
        flat.extend([[36; 3]; 100]);
        assert!(atmosphere(&flat).is_ok());
    }
    #[test]
    fn catches_either_axis_without_flagging_a_gradient() {
        let (w, h) = (280, 256);
        for axis in [0, 1] {
            let patch: Vec<_> = coords([0, 0, w, h])
                .map(|(x, y)| {
                    let i = [x, y][axis] % 160;
                    ((i * i * 31 + i * 11) % 113) as f64
                })
                .collect();
            let error = tiling(&patch, w, h).unwrap_err();
            assert!(
                error.contains("[TEXTURE_TILING_PEAK]") && error.contains("160pt"),
                "{error}"
            );
        }
        let ramp: Vec<_> = (0..w * h).map(|i| i as f64).collect();
        assert!(tiling(&ramp, w, h).is_ok());
    }
    struct Fixture;
    impl Demo for Fixture {
        const CASES: &'static [Case] = &CASES;
        fn spec() -> rune::AppSpec<Self> {
            rune::AppSpec {
                scenes: &[("view", |_| {})],
                ..rune::AppSpec::new(
                    "audit",
                    (180., 100.),
                    || Fixture,
                    |_, _| {
                        rune::el()
                            .size(180., 100.)
                            .fill(Color::WHITE)
                            .child(
                                rune::el()
                                    .absolute(10., 10.)
                                    .size(160., 28.)
                                    .key("aria")
                                    .role("option")
                                    .a11y_selected(true),
                            )
                            .child(
                                rune::el()
                                    .absolute(10., 55.)
                                    .size(160., 28.)
                                    .key("focus")
                                    .role("treeitem")
                                    .focus_selected(true),
                            )
                    },
                )
            }
        }
    }
    #[test]
    #[ignore = "requires headless GPU"]
    fn gpu_auto_discovers_proxy_and_focus_selection() {
        let error = audit_selections::<Fixture>(
            &CASES[..2],
            Appearance {
                size: (180., 100.),
                scale: 1.25,
                dark: false,
            },
            DirectionTheme::Studio,
        )
        .unwrap_err();
        assert_eq!(error.matches("[SELECTION_INVISIBLE]").count(), 2, "{error}");
        assert!(error.contains("aria") && error.contains("focus"), "{error}");
    }
}
