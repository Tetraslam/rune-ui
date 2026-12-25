use super::*;
use rune::{Color, Cx, El};

type Rect = [f32; 4];
pub(super) fn resolve<S: Demo>(rt: &rune::Runtime<S>, k: &str) -> Result<Option<Rect>> {
    let mut found = None;
    for e in rt.elements() {
        if e.exiting
            || !(e.path == k
                || e.key.as_deref() == Some(k)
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
    let mut other = S::app(cfg).headless_stepper_with_gpu(s.gpu().clone(), config(a, c, 120))?;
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
fn luma(p: &[u8]) -> f64 {
    let channel = |x: u8| {
        let x = x as f64 / 255.;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(p[0]) + 0.7152 * channel(p[1]) + 0.0722 * channel(p[2])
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
    let vector = plate::<S, 3>(o.a, s, c, tick, regions)?;
    let vector_black = plate::<S, 4>(o.a, s, c, tick, regions)?;
    let vector_white = plate::<S, 5>(o.a, s, c, tick, regions)?;
    let bg = plate::<S, 0>(o.a, s, c, tick, regions)?;
    let black = plate::<S, 1>(o.a, s, c, tick, regions)?;
    let white = plate::<S, 2>(o.a, s, c, tick, regions)?;
    if [&vector, &vector_black, &vector_white, &bg, &black, &white]
        .iter()
        .any(|p| p.size() != frame.size())
    {
        return Err("plate dimensions changed".into());
    }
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
}
