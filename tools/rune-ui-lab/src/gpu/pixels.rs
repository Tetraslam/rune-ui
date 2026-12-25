use super::*;
use rune::{Color, Cx, El};
use rune_ui_showcase::{app_with_spec, spec};
type Rect = [f32; 4];
pub(super) fn resolve(rt: &Rt, k: &str) -> Result<Option<Rect>> {
    let mut found = None;
    for e in rt.elements() {
        if e.exiting
            || !(e.path == k
                || e.key.as_deref() == Some(k)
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
// Pinned Rune exposes the authored tree before layout. Only touch text paint;
// flattening the screenshot alone cannot recover the backdrop of a glyph.
fn probe<const MODE: u8>(s: &App, cx: &mut Cx<App>) -> El {
    fn tint(node: &mut El, color: Color) {
        if node.text.is_some() {
            *node = std::mem::replace(node, rune::el()).color(color)
        }
        for child in &mut node.children {
            tint(child, color)
        }
    }
    let mut tree = (spec().view)(s, cx);
    tint(
        &mut tree,
        match MODE {
            0 => Color::TRANSPARENT,
            1 => Color::BLACK,
            _ => Color::WHITE,
        },
    );
    tree
}
fn plate<const MODE: u8>(
    s: &Stepper,
    c: Case,
    tick: usize,
    regions: &[(&str, Rect)],
) -> Result<RgbaFrame> {
    let mut cfg = spec();
    cfg.view = probe::<MODE>;
    // Recreate the initial projection, not the already-dispatched state being sampled.
    let current = &s.runtime().state;
    let state = Appearance {
        theme: Some(current.theme),
        dark: current.is_dark(),
    }
    .state();
    let mut other = app_with_spec(cfg)
        .init(move || state)
        .headless_stepper_with_gpu(s.gpu().clone(), config(120).dark(current.is_dark()))?;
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
fn boundary(frame: &RgbaFrame, [l, t, r, b]: [usize; 4]) -> String {
    let mut ratios = Vec::new();
    let mut sample = |x: usize, y: usize, dx: i32, dy: i32| {
        let at = |i: i32| {
            frame
                .pixel((x as i32 + i * dx) as u32, (y as i32 + i * dy) as u32)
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
        return "edge=unproven".into();
    }
    format!(
        "edge<3.0={}/{}",
        ratios.iter().filter(|&&v| v < 3.).count(),
        ratios.len()
    )
}
fn crop([x, y, w, h]: Rect, frame: &RgbaFrame, pad: f32) -> Result<[usize; 4]> {
    let x0 = (x * SCALE - pad).floor() as usize;
    let y0 = (y * SCALE - pad).floor() as usize;
    let x1 = (((x + w) * SCALE + pad).ceil() as usize).min(frame.width as usize);
    let y1 = (((y + h) * SCALE + pad).ceil() as usize).min(frame.height as usize);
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
pub(super) fn inspect(
    s: &Stepper,
    c: Case,
    tick: usize,
    frame: &RgbaFrame,
    regions: &[(&str, Rect)],
    out: &Path,
    zoom: usize,
) -> Result {
    let bg = plate::<0>(s, c, tick, regions)?;
    let black = plate::<1>(s, c, tick, regions)?;
    let white = plate::<2>(s, c, tick, regions)?;
    let stride = frame.width as usize * 4;
    for (i, &(key, rect)) in regions.iter().enumerate() {
        let [x0, y0, x1, y1] = crop(rect, frame, 0.)?;
        let mut scores = Vec::new();
        let mut fringe = 0;
        let mut seams = 0;
        let mut first_seam = None;
        let mut unresolved = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                let j = y * stride + x * 4;
                let a = &frame.bytes[j..j + 4];
                let b = &bg.bytes[j..j + 4];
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
                        && seam(&bg.bytes[j - d..], b, &bg.bytes[j + d..])
                    {
                        first_seam.get_or_insert((x, y));
                        seams += 1
                    }
                }
            }
        }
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
        println!(
            "@{tick} {key} {rect:?} {worst} core={} below4.5={} below3.0={} AA-fringe={fringe} 1px-edge-extrema={seams} first={first_seam:?} unresolved={unresolved} {}",
            scores.len(),
            under(4.5),
            under(3.),
            boundary(&bg, [x0, y0, x1, y1])
        );
        let [l, t, r, b] = crop(rect, frame, 10.)?;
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
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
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
