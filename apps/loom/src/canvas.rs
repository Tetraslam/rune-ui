use super::*;
use rune::{Color, LineCap, Phase, Shape, TextStyle};
use rune_ui::color::mix_srgb;
const W: f32 = 208.;
const H: f32 = 124.;
pub const HOME: [Pt; N] = [
    [0., 0.],
    [320., 24.],
    [640., 0.],
    [640., 200.],
    [320., 224.],
    [0., 200.],
    [0., 400.],
    [320., 424.],
    [640., 400.],
];
fn gesture(s: &mut Loom, d: &rune::Drag, tx: &mut Tx, i: Option<usize>, scale: f32) {
    if d.cancelled() {
        s.cancel_drag();
        return;
    }
    if d.phase == Phase::Down {
        let old = if let Some(j) = i {
            s.selected = j;
            tx.focus(IDS[j], false);
            s.pos[j]
        } else {
            s.pan
        };
        s.drag = Some((i, old));
        return;
    }
    let Some((id, old)) = s.drag else { return };
    if id != i {
        return;
    }
    let delta = [d.dx, d.dy];
    if let Some(j) = i {
        let fine = tx.mods().shift;
        if d.dx.hypot(d.dy) <= 2. {
            s.pos[j] = old
        } else {
            s.pos[j] = std::array::from_fn(|k| {
                let a = old[k] + delta[k] / scale * if fine { 0.2 } else { 1. };
                if fine { a } else { (a / 8.).round() * 8. }
            })
        }
        if d.phase == Phase::Up {
            let mut before = s.snapshot();
            before.pos[j] = old;
            s.record(before, "Move operator", tx)
        }
    } else {
        s.pan = [old[0] + d.dx, old[1] + d.dy]
    }
    if d.phase == Phase::Up {
        s.drag = None
    }
}
fn font(base: TextStyle, size: f32) -> TextStyle {
    TextStyle {
        size,
        line_height: size * 1.3,
        ..base
    }
}
fn card(s: &Loom, p: Paint, m: &Model, i: usize, [x, y]: Pt, z: f32, accent: Color) -> El {
    let n = m.nodes[i];
    let selected = s.selected == i;
    let ink = p.text();
    let edge = if selected {
        accent
    } else if s.hover == Some(i) {
        ink
    } else {
        mix_srgb(p.spec.bg_panel, ink, 0.32)
    };
    let mono = font(p.mono(), 11. * z);
    let face = if selected {
        mix_srgb(p.spec.bg_panel, accent, 0.085)
    } else {
        p.spec.bg_panel
    };
    let mut tile = col()
        .key(IDS[i])
        .absolute(x, y)
        .size(W * z, H * z)
        .role("button")
        .focusable(true)
        .fill(face)
        .border(if selected { 2.5 } else { 1. }, edge)
        .radius(p.round(7. * z))
        .on_drag(move |s: &mut Loom, d, tx| gesture(s, d, tx, Some(i), z))
        .on_key_preview(key)
        .on_secondary_press(move |s: &mut Loom, point, _| {
            s.selected = i;
            s.menu.open(point)
        })
        .on_hover_change(move |s: &mut Loom, over, _| {
            if over {
                s.hover = Some(i)
            } else if s.hover == Some(i) {
                s.hover = None
            }
        });
    let bound = if m.cfg.bypass[i] {
        "OFF"
    } else if n.hbm() {
        "HBM"
    } else {
        "COMP"
    };
    let signal = if n.hbm() {
        p.spec.status.warning.signal
    } else {
        p.spec.status.success.signal
    };
    let at = |a: f32, b: f32, t: String, f: TextStyle| {
        text(t)
            .font(f)
            .color(ink)
            .absolute(a * z, b * z)
            .nowrap()
            .inert()
    };
    tile = tile
        .child(at(13., 10., format!("{:02}  {}", i + 1, n.kind), mono))
        .child(
            el().absolute(144. * z, 14. * z)
                .size(7. * z, 7. * z)
                .fill(signal)
                .radius(p.round(4. * z))
                .inert(),
        )
        .child(at(158., 10., bound.into(), mono))
        .child(at(13., 30., n.title.into(), font(p.strong(), 16. * z)))
        .child(at(13., 54., m.shape(i), font(p.mono(), 12. * z)));
    for (j, label, value, peak, color) in [
        (
            0,
            "TF",
            n.flops,
            m.nodes.iter().map(|v| v.flops).max().unwrap_or(1),
            accent,
        ),
        (
            1,
            "GB",
            n.weights + n.active,
            m.nodes
                .iter()
                .map(|v| v.weights + v.active)
                .max()
                .unwrap_or(1),
            ink,
        ),
    ] {
        let top = 78. + 19. * j as f32;
        let v = value as f64 / if j == 0 { 1e12 } else { 1e9 };
        let number = if v >= 1000. {
            format!("{:.1}k", v / 1000.)
        } else if v > 0. && v < 0.001 {
            "<.001".into()
        } else {
            format!("{v:.3}")
        };
        let width = 82. * (value as f32 / peak.max(1) as f32).sqrt();
        tile = tile
            .child(at(13., top, format!("{number:>7} {label}"), mono))
            .child(
                el().absolute(111. * z, (top + 5.) * z)
                    .size(82. * z, 5. * z)
                    .fill(ink.alpha(0.12))
                    .child(el().size(width * z, 5. * z).fill(color))
                    .inert(),
            );
    }
    if !m.cfg.bypass[i] && (n.ckpt || m.cfg.fuse[i]) {
        tile = tile.child(at(
            99.,
            10.,
            format!(
                "{}{}",
                if n.ckpt { "C" } else { "" },
                if m.cfg.fuse[i] { "F" } else { "" }
            ),
            mono,
        ))
    }
    if p.theme == DirectionTheme::RetroWin95 {
        rune_ui::surface::bevel(tile, p, true)
    } else {
        tile
    }
}
fn bez(a: Pt, b: Pt, v: bool, t: f32) -> Pt {
    let u = 1. - t;
    std::array::from_fn(|k| {
        let mid = (a[k] + b[k]) * 0.5;
        let (c, d) = if k == usize::from(v) {
            (mid, mid)
        } else {
            (a[k], b[k])
        };
        u * u * u * a[k] + 3. * u * u * t * c + 3. * u * t * t * d + t * t * t * b[k]
    })
}
fn grid(mut shape: Shape, p: Paint, [w, h]: Pt, origin: Pt, z: f32) -> Shape {
    shape.ops.reserve(660);
    let gap = (24. * z).max(16.).max((w + h) / 320.);
    let ink = p.text();
    for k in 0..2 {
        let mut v = origin[k].rem_euclid(4. * gap) - 4. * gap;
        let mut n = 0;
        while v < [w, h][k] {
            let rect = if k == 0 {
                [v, 0., 0.75, h]
            } else {
                [0., v, w, 0.75]
            };
            shape = shape.rect(rect, ink.alpha(if n % 4 == 0 { 0.12 } else { 0.047 }));
            n += 1;
            v += gap;
        }
    }
    shape
}
pub fn bounds(pos: &[Pt; N]) -> [Pt; 2] {
    let mut lo = [0f32; 2];
    let mut hi = [848f32, 548.];
    for pos in *pos {
        for j in 0..2 {
            lo[j] = lo[j].min(pos[j]);
            hi[j] = hi[j].max(pos[j] + [W, H][j]);
        }
    }
    [lo, hi]
}
pub fn draw(s: &Loom, p: Paint, m: &Model, [w, h]: Pt) -> El {
    let accent = if p.accent() == p.spec.bg_panel {
        p.text()
    } else {
        p.accent()
    };
    let [lo, hi] = s.frame;
    let fit = ((w - 56.) / (hi[0] - lo[0]))
        .min((h - 94.) / (hi[1] - lo[1]))
        .max(0.1);
    let z = fit * s.zoom;
    let origin = [
        w * 0.5 - (lo[0] + hi[0]) * z * 0.5 + s.pan[0],
        (h - 64.) * 0.5 - (lo[1] + hi[1]) * z * 0.5 + s.pan[1],
    ];
    let project = |[x, y]: Pt| [origin[0] + x * z, origin[1] + y * z];

    let mut labels = vec![];
    let mut ports = vec![];
    // LiveShape recycles both operation arenas. Tessellate directly into the
    // retained buffer: no path vectors or per-segment heap allocations.
    s.wires.update(|buffer| {
        let mut shape = grid(buffer, p, [w, h], origin, z);
        for (i, j) in EDGES {
            let v = matches!((i, j), (2, 3) | (0, 5) | (5, 6) | (5, 7));
            let port = |k: usize, output: bool| {
                let [x, y] = s.pos[k];
                let forward = !(3..=4).contains(&i);
                if v {
                    project([
                        x + if (i, j) == (5, 7) {
                            if output { W * 0.85 } else { W * 0.18 }
                        } else {
                            W / 2.
                        },
                        y + if output { H } else { 0. },
                    ])
                } else {
                    project([x + if forward == output { W } else { 0. }, y + H / 2.])
                }
            };
            let a = port(i, true);
            let b = port(j, false);
            let direct =
                [i, j].contains(&s.selected) || s.hover.is_some_and(|k| [i, j].contains(&k));
            let color = if (i == 6 || j == 6) && m.cfg.bypass[6] {
                p.text().alpha(0.15)
            } else if direct {
                accent
            } else if j <= s.selected {
                mix_srgb(p.spec.bg_window, p.text(), 0.65)
            } else {
                mix_srgb(p.spec.bg_window, accent, 0.62)
            };
            let mut prev = a;
            for k in 1..=24 {
                let q = bez(a, b, v, k as f32 / 24.);
                shape = shape.segment(
                    prev,
                    q,
                    if direct { 2.75 } else { 1.7 },
                    LineCap::Round,
                    color,
                );
                prev = q
            }
            let mid = bez(a, b, v, 0.5);
            let [u, t] = bez(a, b, v, 0.52);
            let angle = (t - mid[1]).atan2(u - mid[0]);
            for d in [-0.55, 0.55] {
                let end = [
                    mid[0] - 8. * (angle + d).cos(),
                    mid[1] - 8. * (angle + d).sin(),
                ];
                shape = shape.segment(mid, end, 2.3, LineCap::Round, color)
            }
            for [x, y] in [a, b] {
                ports.push(
                    el().absolute(x - 4., y - 4.)
                        .size(8., 8.)
                        .fill(p.spec.bg_panel)
                        .border(2., color)
                        .radius(4.)
                        .inert(),
                )
            }
            if direct && z > 0.65 {
                let label = if i == 7 {
                    "loss · 4 B".into()
                } else {
                    format!("{} MB", m.nodes[i].output as f64 / 1e6)
                };
                let left = if (i, j) == (5, 6) {
                    mid[0] - 108. * z
                } else if v {
                    mid[0] + 10.
                } else {
                    mid[0] - 49. * z
                };
                let top = if (i, j) == (5, 7) {
                    mid[1] - 49. * z
                } else if v {
                    mid[1] - 17. * z
                } else {
                    mid[1] - 45. * z
                };
                let shape_text = if i == 7 {
                    "[]".into()
                } else {
                    m.shape(i).replace(", ", "×")
                };
                labels.push(
                    col()
                        .absolute(left, top)
                        .size(98. * z, 34. * z)
                        .center()
                        .fill(p.spec.bg_window)
                        .child(
                            text(shape_text)
                                .font(font(p.mono(), 9. * z))
                                .color(p.text())
                                .nowrap(),
                        )
                        .child(
                            text(label)
                                .font(font(p.mono(), 10. * z))
                                .color(p.text())
                                .nowrap(),
                        )
                        .inert(),
                );
            }
        }
        debug_assert!(shape.ops.len() < 2500);
        shape.view_box(w, h)
    });
    let [lo, hi] = bounds(&s.pos);
    let mut map = el()
        .key("minimap")
        .absolute(w - 137., h - 72.)
        .size(124., 64.)
        .fill(p.spec.bg_panel)
        .border(1., p.spec.border)
        .clip_soft(0.)
        .inert();
    let k = (100. / (hi[0] - lo[0])).min(50. / (hi[1] - lo[1]));
    for (i, [x, y]) in s.pos.into_iter().enumerate() {
        map = map.child(
            el().absolute(12. + (x - lo[0]) * k, 7. + (y - lo[1]) * k)
                .size(W * k, H * k)
                .fill(if s.selected == i {
                    accent
                } else {
                    p.text().alpha(0.4)
                }),
        )
    }
    map = map.child(
        el().absolute(
            12. - (origin[0] / z + lo[0]) * k,
            7. - (origin[1] / z + lo[1]) * k,
        )
        .size(w * k / z, h * k / z)
        .border(1., accent),
    );
    let plane = el()
        .key("graph-canvas")
        .absolute(0., 0.)
        .size(w, h)
        .fill(p.spec.bg_window)
        .children(rune_ui::atmosphere::layer(p))
        .child(
            rune::canvas_live(&s.wires)
                .absolute(0., 0.)
                .size(w, h)
                .inert()
                .a11y_hidden(),
        )
        .on_drag(move |s: &mut Loom, d, tx| gesture(s, d, tx, None, z))
        .on_wheel(move |s: &mut Loom, e, _| {
            let next = (s.zoom * (1. + e.dy * 0.0015)).clamp(0.45, 3.);
            for (j, q) in [e.x - w / 2., e.y - (h - 64.) / 2.].into_iter().enumerate() {
                s.pan[j] = q - (q - s.pan[j]) * next / s.zoom
            }
            s.zoom = next;
            true
        });
    el().absolute(0., 0.)
        .size(w, h)
        .child(plane)
        .children(labels)
        .children((0..N).map(|i| card(s, p, m, i, project(s.pos[i]), z, accent)))
        .children(ports)
        .child(map)
        .child(
            text("Drag to pan     Shift · fine move     J / K · trace")
                .font(p.meta())
                .color(p.text())
                .absolute(24., h - 38.)
                .inert(),
        )
}
