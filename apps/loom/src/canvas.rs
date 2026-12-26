use super::*;
use rune::{Color, LineCap, Phase, Shape, TextStyle};
use rune_ui::color::mix_srgb;
const W: f32 = 208.;
const H: f32 = 124.;
pub const HOME: [Pt; N] = [
    [0., 0.],
    [320., 0.],
    [640., 0.],
    [640., 200.],
    [320., 200.],
    [0., 200.],
    [0., 400.],
    [320., 400.],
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
    let hot = m.severe(i);
    let accent = if hot { p.danger() } else { accent };
    let signage = p.theme == DirectionTheme::TransitSignage;
    let edge = if hot || selected {
        accent
    } else if s.hover == Some(i) || signage {
        ink
    } else {
        mix_srgb(p.spec.bg_panel, ink, 0.40)
    };
    let face = if hot || selected {
        mix_srgb(p.spec.bg_panel, accent, if hot { 0.13 } else { 0.065 })
    } else {
        p.spec.bg_panel
    };
    let meta = ink::quiet(p, face);
    let metrics = [0.84, 0.93, 1.]
        .map(|t| mix_srgb(face, ink, t))
        .into_iter()
        .find(|&c| color::wcag(c, face) >= 4.6)
        .unwrap_or(ink);
    let mono = font(p.mono(), 11. * z);
    let mut tile = col()
        .key(IDS[i])
        .absolute(x, y)
        .size(W * z, H * z)
        .px(13. * z)
        .py(10. * z)
        .role("button")
        .focusable(true)
        .fill(face)
        .border(
            if selected {
                2.5
            } else if signage || hot {
                1.5
            } else {
                1.
            },
            edge,
        )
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
    } else if hot {
        "HBM!"
    } else if n.hbm() {
        "HBM"
    } else {
        "COMP"
    };
    let mut header = row()
        .center_y()
        .w_full()
        .gap(5. * z)
        .child(
            text(format!("{:02} {}", i + 1, n.kind))
                .font(mono)
                .color(meta)
                .nowrap(),
        )
        .child(space());
    for (on, label) in [(n.ckpt, "C"), (m.cfg.fuse[i], "F")] {
        if on && !m.cfg.bypass[i] {
            header = header.child(
                el().size(14. * z, 14. * z)
                    .center()
                    .border(z, meta)
                    .radius(p.round(3. * z))
                    .child(text(label).font(mono).color(ink)),
            )
        }
    }
    let alert = if hot && color::wcag(p.danger(), face) >= 4.6 {
        p.danger()
    } else {
        meta
    };
    tile = tile
        .child(
            header
                .child(ink::marker(p, m, i, z))
                .child(text(bound).font(mono).color(alert).nowrap())
                .inert(),
        )
        .child(space())
        .child(
            text(n.title)
                .font(font(p.strong(), 16. * z))
                .color(ink)
                .nowrap()
                .inert(),
        )
        .child(
            text(m.shape(i))
                .font(font(
                    p.mono(),
                    if p.theme == DirectionTheme::GameBoyDmg {
                        10.5
                    } else {
                        12.
                    } * z,
                ))
                .color(metrics)
                .nowrap()
                .inert(),
        )
        .child(space());
    let data = ink::ramp(p);
    for (value, peak, label, color) in [
        (
            n.flops,
            m.nodes.iter().map(|v| v.flops).max().unwrap_or(1),
            flops(n.flops),
            data[0],
        ),
        (
            n.weights + n.active,
            m.nodes
                .iter()
                .map(|v| v.weights + v.active)
                .max()
                .unwrap_or(1),
            bytes(n.weights + n.active),
            if hot { p.danger() } else { data[2] },
        ),
    ] {
        let width = 82. * (value as f32 / peak.max(1) as f32).sqrt();
        tile = tile.child(
            row()
                .w_full()
                .h(18. * z)
                .center_y()
                .child(text(label).font(mono).color(metrics).nowrap())
                .child(space())
                .child(
                    el().size(82. * z, 5. * z)
                        .fill(ink.alpha(0.12))
                        .child(el().size(width * z, 5. * z).fill(color)),
                )
                .inert(),
        );
    }
    if p.theme == DirectionTheme::EvangelionNerv {
        for (x, y, sides) in [
            (0., 0., [2., 0., 0., 2.]),
            (W - 16., H - 10., [0., 2., 2., 0.]),
        ] {
            tile = tile.child(
                el().absolute(x * z, y * z)
                    .size(16. * z, 10. * z)
                    .border_sides(sides, accent)
                    .inert(),
            );
        }
    }
    if p.theme == DirectionTheme::RetroWin95 {
        rune_ui::surface::bevel(tile, p, true)
    } else {
        tile
    }
}
// A skip that jumps over the selected operator is in neither traversal.
fn reachable(root: usize, reverse: bool, bypass: bool) -> [bool; N] {
    let mut seen = [false; N];
    seen[root] = true;
    let mut queue = std::collections::VecDeque::from([root]);
    while let Some(at) = queue.pop_front() {
        for (i, j) in EDGES {
            let (from, to) = if reverse { (j, i) } else { (i, j) };
            if from == at && !seen[to] && !(bypass && [i, j].contains(&6)) {
                seen[to] = true;
                queue.push_back(to);
            }
        }
    }
    seen
}
fn route(pos: &[Pt; N], i: usize, j: usize) -> (Pt, Pt, bool) {
    let v = matches!((i, j), (2, 3) | (0, 5) | (5, 6) | (5, 7));
    let port = |[x, y]: Pt, output: bool| {
        if v {
            let fraction = if (i, j) == (5, 7) {
                if output { 0.75 } else { 0.25 }
            } else {
                0.5
            };
            [x + W * fraction, y + if output { H } else { 0. }]
        } else {
            [
                x + if (!(3..=4).contains(&i)) == output {
                    W
                } else {
                    0.
                },
                y + H / 2.,
            ]
        }
    };
    (port(pos[i], true), port(pos[j], false), v)
}
#[test]
fn skip_paths_do_not_light_up_through_an_unrelated_selection() {
    for (i, j, selected) in [(0, 5, 3), (5, 7, 6)] {
        let up = reachable(selected, true, false);
        let down = reachable(selected, false, false);
        assert!(up[i] && !up[j] && down[j] && !down[i]);
    }
    assert!(reachable(5, false, true)[8]);
    assert!(!reachable(5, false, true)[6]);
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
// Candidate rectangles live in graph coordinates. Reject a label before it
// can obscure any wire, including a skip crossing a dragged operator's path.
#[derive(Clone, Copy)]
struct Badge {
    left: f32,
    top: f32,
    width: f32,
}
impl Badge {
    fn overlaps(self, [x, y]: Pt, [w, h]: Pt) -> bool {
        self.left < x + w + 3.
            && self.left + self.width + 3. > x
            && self.top < y + h + 3.
            && self.top + 35. > y
    }
    fn fits(self, pos: &[Pt; N], placed: &[Badge]) -> bool {
        if pos.iter().any(|&q| self.overlaps(q, [W, H]))
            || placed
                .iter()
                .any(|b| self.overlaps([b.left, b.top], [b.width, 32.]))
        {
            return false;
        }
        for (i, j) in EDGES {
            let (a, b, v) = route(pos, i, j);
            let mut prev = a;
            for n in 1..=24 {
                let q = bez(a, b, v, n as f32 / 24.);
                if self.overlaps(
                    [q[0].min(prev[0]), q[1].min(prev[1])],
                    [(q[0] - prev[0]).abs(), (q[1] - prev[1]).abs()],
                ) {
                    return false;
                }
                prev = q;
            }
        }
        true
    }
}
fn badge(pos: &[Pt; N], placed: &[Badge], i: usize, j: usize, width: f32) -> Option<Badge> {
    let (a, b, v) = route(pos, i, j);
    let [x, y] = bez(a, b, v, 0.5);
    let west = [x - width - 13., y - 16.];
    let east = [x + 13., y - 16.];
    let north = [x - width / 2., y - 46.];
    let south = [x - width / 2., y + 14.];
    let candidates = match (i, j) {
        (5, 7) => [
            [north[0], north[1] - 6.],
            [south[0], south[1] + 6.],
            west,
            east,
        ],
        (5, 6) => [west, east, north, south],
        _ if v => [east, west, north, south],
        _ => [north, south, east, west],
    };
    candidates
        .into_iter()
        .map(|[left, top]| Badge { left, top, width })
        .find(|b| b.fits(pos, placed))
}
#[test]
fn every_default_connection_has_clear_badge_space() {
    for root in 0..N {
        let mut placed = vec![];
        for (i, j) in EDGES {
            if [i, j].contains(&root) {
                placed.push(
                    badge(&HOME, &placed, i, j, 100.)
                        .unwrap_or_else(|| panic!("{root}: {i} -> {j}")),
                );
            }
        }
    }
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
    let mut lo = pos[0];
    let mut hi = pos[0];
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

    let up = reachable(s.selected, true, m.cfg.bypass[6]);
    let down = reachable(s.selected, false, m.cfg.bypass[6]);
    let mut labels = vec![];
    let mut placed = vec![];
    let mut ports = vec![];
    // LiveShape recycles both operation arenas. Tessellate directly into the
    // retained buffer: no path vectors or per-segment heap allocations.
    s.wires.update(|buffer| {
        let mut shape = grid(buffer, p, [w, h], origin, z);
        for (i, j) in EDGES {
            let (a, b, v) = route(&s.pos, i, j);
            let (a, b) = (project(a), project(b));
            let skip = matches!((i, j), (0, 5) | (5, 7));
            let direct =
                [i, j].contains(&s.selected) || s.hover.is_some_and(|k| [i, j].contains(&k));
            let color = if (i == 6 || j == 6) && m.cfg.bypass[6] {
                p.text().alpha(0.15)
            } else if direct {
                accent
            } else if up[j] {
                mix_srgb(p.spec.bg_window, p.text(), 0.55)
            } else if down[i] {
                mix_srgb(p.spec.bg_window, accent, 0.44)
            } else {
                mix_srgb(p.spec.bg_window, p.text(), 0.30)
            };
            let mut prev = a;
            let stroke = if direct { 2.6 } else { 1.6 };
            let steps = if skip {
                ((b[0] - a[0]).hypot(b[1] - a[1]) / 6.).clamp(12., 180.) as usize | 1
            } else {
                24
            };
            for k in 1..=steps {
                let q = bez(a, b, v, k as f32 / steps as f32);
                if skip && k % 2 == 0 {
                    prev = q;
                    continue;
                }
                shape = shape.segment(prev, q, stroke, LineCap::Round, color);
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
                shape = shape.segment(mid, end, stroke + 1.5, LineCap::Round, color)
            }
            for [x, y] in [a, b] {
                ports.push(
                    el().absolute(x - 4., y - 4.)
                        .size(8., 8.)
                        .fill(p.spec.bg_panel)
                        .border(2., color)
                        .radius(p.round(4.))
                        .inert(),
                )
            }
            if direct && z > 0.65 {
                let label = if i == 7 {
                    "loss · 4 B".into()
                } else {
                    bytes(m.nodes[i].output)
                };
                let dims = if i == 7 {
                    "[]".into()
                } else {
                    m.shape(i).replace(", ", "×")
                };
                let size = if p.theme == DirectionTheme::GameBoyDmg {
                    8.
                } else {
                    9.
                };
                let chars = dims.chars().count() as f32;
                let width = (chars * size * 0.66 + 14.).clamp(78., 100.);
                let Some(rect) = badge(&s.pos, &placed, i, j, width) else {
                    continue;
                };
                placed.push(rect);
                let [left, top] = project([rect.left, rect.top]);
                let size = size.min((width - 8.) / (chars * 0.68));
                labels.push(
                    col()
                        .key(format!("edge-{i}-{j}"))
                        .absolute(left, top)
                        .size(width * z, 32. * z)
                        .center()
                        .fill(p.spec.bg_panel)
                        .border(1., mix_srgb(p.spec.bg_panel, accent, 0.6))
                        .radius(p.round(6. * z))
                        .child(
                            text(dims)
                                .font(font(p.mono(), size * z))
                                .color(ink::quiet(p, p.spec.bg_panel))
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
    let [min, max] = bounds(&s.pos);
    let k = (104. / (max[0] - min[0])).min(48. / (max[1] - min[1]));
    let offset = [
        62. - (min[0] + max[0]) * k / 2.,
        32. - (min[1] + max[1]) * k / 2.,
    ];
    let mini = |[x, y]: Pt| [offset[0] + x * k, offset[1] + y * k];
    let selected_ink = if m.severe(s.selected) {
        p.danger()
    } else {
        accent
    };
    let mut trace = Shape::with_capacity(90);
    for (i, j) in EDGES {
        let (a, b, v) = route(&s.pos, i, j);
        let mut prev = mini(a);
        for n in 1..=8 {
            let next = mini(bez(a, b, v, n as f32 / 8.));
            trace = trace.segment(
                prev,
                next,
                1.,
                LineCap::Round,
                if [i, j].contains(&s.selected) {
                    selected_ink
                } else {
                    p.text().alpha(0.55)
                },
            );
            prev = next;
        }
    }
    let mut map = el()
        .key("minimap")
        .absolute(w - 137., h - 72.)
        .size(124., 64.)
        .fill(p.spec.bg_panel)
        .border(1., p.spec.border_strong)
        .radius(p.round(5.))
        .role("group")
        .label("Graph overview · drag to pan")
        .on_drag(move |s: &mut Loom, d, _| {
            if d.cancelled() {
                s.cancel_drag();
                return;
            }
            if d.phase == Phase::Down {
                s.drag = Some((None, s.pan));
            }
            if s.drag.is_none() {
                return;
            }
            s.pan = std::array::from_fn(|a| {
                ((lo[a] + hi[a]) / 2. - ([d.x, d.y][a] - offset[a]) / k) * z
            });
            if d.phase == Phase::Up {
                s.drag = None;
            }
        })
        .child(
            rune::canvas(trace.view_box(124., 64.))
                .a11y_hidden()
                .absolute(0., 0.)
                .size(124., 64.)
                .inert(),
        );
    for (i, pos) in s.pos.into_iter().enumerate() {
        let [x, y] = mini(pos);
        map = map.child(
            el().absolute(x, y)
                .size(W * k, H * k)
                .fill(if m.severe(i) {
                    p.danger()
                } else if s.selected == i {
                    accent
                } else {
                    mix_srgb(p.spec.bg_panel, p.text(), 0.48)
                })
                .inert(),
        );
    }
    let viewport = |a: usize, len: f32, limit: f32| {
        let start = offset[a] - origin[a] * k / z;
        let end = start + len * k / z;
        let left = start.clamp(3., limit - 5.);
        (left, end.clamp(left + 2., limit - 3.) - left)
    };
    let (x, mw) = viewport(0, w, 124.);
    let (y, mh) = viewport(1, h, 64.);
    map = map.child(
        el().key("minimap-frustum")
            .absolute(x, y)
            .size(mw, mh)
            .border(1., accent)
            .radius(p.round(2.))
            .inert(),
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
            row()
                .key("canvas-hints")
                .absolute(24., h - 44.)
                .gap(6.)
                .center_y()
                .child(
                    text("Drag to pan")
                        .font(p.meta())
                        .color(ink::quiet(p, p.spec.bg_window)),
                )
                .child(el().w(8.))
                .child(keycap(p, "fine-key", "Shift", KeySize::Small, false))
                .child(
                    text("Fine move")
                        .font(p.meta())
                        .color(ink::quiet(p, p.spec.bg_window)),
                )
                .child(el().w(8.))
                .child(keycap(p, "next-key", "J", KeySize::Small, false))
                .child(keycap(p, "prev-key", "K", KeySize::Small, false))
                .child(
                    text("Trace")
                        .font(p.meta())
                        .color(ink::quiet(p, p.spec.bg_window)),
                )
                .inert(),
        )
}
