use super::*;
use geometry::*;
use rune::{Color, Drag, Phase, Shape, canvas};
use rune_ui::{
    color::{mix_srgb, srgb},
    physics::{Detent, DragDeadband, DragOutcome, Input},
};
#[derive(Default)]
pub enum Gesture {
    #[default]
    Idle,
    Pan(Pt),
    Marquee {
        origin: Pt,
        current: Pt,
        band: DragDeadband,
        active: bool,
    },
    Handle {
        before: Params,
        band: DragDeadband,
        index: usize,
    },
}
impl Atelier {
    pub fn cancel_drag(&mut self) -> bool {
        match std::mem::take(&mut self.gesture) {
            Gesture::Idle => return false,
            Gesture::Pan(p) => self.camera.pan = p,
            Gesture::Handle { before, .. } => {
                self.restore(before);
                self.hitstop = Hitstop::default()
            }
            _ => (),
        }
        true
    }
}
fn closed(mut v: Vec<Pt>) -> Vec<Pt> {
    if let Some(&p) = v.first() {
        v.push(p)
    }
    v
}
fn center(cam: Camera, [w, h]: Pt, height: f32) -> Pt {
    [
        w / 2.,
        h / 2.
            + cam.zoom
                * match cam.proj {
                    Projection::Top => 0.,
                    Projection::Iso => height / 2.,
                    _ => height / 2. + 8.,
                },
    ]
}
pub(crate) fn accent(p: Paint) -> Color {
    match p.theme {
        DirectionTheme::BraunFunctionalism if p.dark() => srgb(0xf2a41c),
        DirectionTheme::RisographZine => srgb(0xed397c),
        DirectionTheme::HardwareSpecimen if p.dark() => srgb(0x48d597),
        DirectionTheme::SwissTypographic => p.text(),
        _ => p.accent(),
    }
}
fn ground(p: Paint) -> Color {
    match (p.theme, p.dark()) {
        (DirectionTheme::BraunFunctionalism, true) => srgb(0x111110),
        (DirectionTheme::RetroWin95, true) => srgb(0x1b2028),
        (DirectionTheme::RetroWin95, false) => Color::WHITE,
        _ => p.spec.bg_window,
    }
}
struct Draft {
    shape: Shape,
    p: Paint,
    cam: Camera,
    c: Pt,
    notes: Vec<El>,
    paper: bool,
}
impl Draft {
    fn point(&self, v: Vertex) -> Pt {
        self.cam.project(v, self.c)
    }
    fn path(&self, src: &[Pt], z: f32) -> Vec<Pt> {
        src.iter().map(|&[x, y]| self.point([x, y, z])).collect()
    }
    fn stroke(&mut self, v: impl Into<Vec<Pt>>, w: f32, color: Color) {
        self.shape = std::mem::take(&mut self.shape).stroke(v, w, color)
    }
    fn fill(&mut self, v: impl Into<Vec<Pt>>, color: Color) {
        self.shape = std::mem::take(&mut self.shape).fill(v, color)
    }
    fn dash(&mut self, points: &[Pt], ink: Color) {
        for pair in points.windows(2) {
            let [x, y] = pair[0];
            let (u, v) = (pair[1][0] - x, pair[1][1] - y);
            let d = u.hypot(v);
            let at = |t: f32| [x + u * t / d, y + v * t / d];
            let mut t = 0.;
            while t < d {
                self.stroke([at(t), at((t + 4.).min(d))], 0.8, ink);
                t += 7.;
            }
        }
    }
    fn tag(&mut self, [x, y]: Pt, label: String, ink: Color) {
        self.notes.push(
            text(label)
                .font(rune::TextStyle {
                    size: 11.5,
                    line_height: 16.,
                    ..self.p.mono()
                })
                .color(ink)
                .px(4.)
                .fill(ground(self.p))
                .absolute(x, y)
                .inert(),
        )
    }
    fn grid(&mut self, [w, h]: Pt) {
        let origin = self.point([0.; 3]);
        // The cyanotype stock includes its own engraved 8/40/200 point grid.
        if self.p.theme == DirectionTheme::Blueprint {
            return;
        }
        let mut step = self.cam.zoom * 5.;
        if step < 12. {
            step *= 5.
        }
        if step > 42. {
            step /= 2.
        }
        let ink = self.p.text();
        let dots = self.p.theme == DirectionTheme::HardwareSpecimen;
        for axis in 0..2 {
            let extent = [w, h][axis];
            let x = origin[axis];
            let start = (-x / step).floor() as i32;
            let end = ((extent - x) / step).ceil() as i32;
            for i in start..=end {
                let q = x + i as f32 * step;
                let strong = i % 5 == 0;
                let a = if i % 25 == 0 {
                    0.16
                } else if strong {
                    0.1
                } else {
                    0.045
                };
                if dots && axis == 0 {
                    let mut y = origin[1].rem_euclid(step);
                    while y < h {
                        self.stroke([[q, y], [q + 0.2, y]], 1.4, ink.alpha(0.19));
                        y += step;
                    }
                }
                if !dots || strong {
                    self.stroke(
                        if axis == 0 {
                            [[q, 0.], [q, h]]
                        } else {
                            [[0., q], [w, q]]
                        },
                        if strong { 0.85 } else { 0.55 },
                        ink.alpha(a),
                    );
                }
            }
        }
    }
    fn shade(&self, t: f32) -> Color {
        let p = self.p;
        let ink = match p.theme {
            DirectionTheme::RisographZine => {
                if p.dark() {
                    srgb(0x90aaff)
                } else {
                    srgb(0x1245aa)
                }
            }
            DirectionTheme::Blueprint => p.spec.status.info.ink,
            _ => p.text(),
        };
        let t = if self.paper {
            0.045
        } else if p.theme == DirectionTheme::RisographZine {
            t * 1.65
        } else {
            t
        };
        mix_srgb(p.spec.bg_panel, ink, t)
    }
    fn edge(&mut self, v: Vec<Pt>, selected: bool, locked: bool) {
        if locked {
            self.dash(&v, self.p.muted());
            return;
        }
        if selected && !self.paper {
            let a = accent(self.p);
            self.stroke(v.clone(), 4.5, a.alpha(0.22));
            if self.p.theme == DirectionTheme::RisographZine {
                self.stroke(v.clone(), 1.35, self.p.text());
                self.stroke(
                    v.iter()
                        .map(|[x, y]| [x + 0.85, y + 0.85])
                        .collect::<Vec<_>>(),
                    2.25,
                    a,
                )
            } else {
                self.stroke(v, 2.25, a)
            }
        } else {
            self.stroke(v, 1.35, self.p.text())
        }
    }
    fn solid(&mut self, outline: &[Pt], bottom: f32, top: f32, selection: bool, locked: bool) {
        let low = self.path(outline, bottom);
        let high = self.path(outline, top);
        let p = self.p;
        let (left, right, face) = if p.dark() {
            (0.07, 0.12, 0.18)
        } else {
            (0.22, 0.15, 0.06)
        };
        if self.cam.proj != Projection::Top {
            let mut visible = vec![];
            for i in 0..low.len() {
                let j = (i + 1) % low.len();
                let dx = low[j][0] - low[i][0];
                if dx >= -0.001 {
                    continue;
                }
                let dy = low[j][1] - low[i][1];
                let t = (dy / dx.abs() + 0.58).clamp(0., 1.) / 1.16;
                let shade = self.shade(left * t + right * (1. - t));
                self.fill([low[i], low[j], high[j], high[i]], shade);
                visible.push((i, j));
            }
            for &(i, j) in &visible {
                self.stroke(
                    [low[i], low[j]],
                    1.35,
                    if locked { p.muted() } else { p.text() },
                );
                if !visible.iter().any(|&(_, b)| b == i) {
                    self.stroke([low[i], high[i]], 1.35, p.text());
                }
                if !visible.iter().any(|&(a, _)| a == j) {
                    self.stroke([low[j], high[j]], 1.35, p.text());
                }
            }
        }
        if !matches!(self.cam.proj, Projection::Front | Projection::Right) {
            self.fill(high.clone(), self.shade(face));
        }
        self.edge(closed(high), selection, locked);
    }
    fn body(&mut self, s: &Atelier, n: &Node, a: &Assembly) {
        let p = self.p;
        let selected = s.tree.is_selected(&n.id);
        let h = a.h;
        let locked = n.locked;
        match n.kind {
            BASE => {
                let z = h - a.cut;
                let sel = selected
                    || s.tool.command()
                    || s.tree.is_selected("fillet")
                    || s.tree.is_selected("extrude");
                self.solid(&a.base, 0., z, false, locked);
                let shoulder = self.path(&a.base, z);
                let rim = self.path(&a.rim, h);
                if matches!(self.cam.proj, Projection::Front | Projection::Right) {
                    for i in 0..rim.len() {
                        let j = (i + 1) % rim.len();
                        if shoulder[j][0] < shoulder[i][0] {
                            self.fill([shoulder[i], shoulder[j], rim[j], rim[i]], self.shade(0.25));
                        }
                    }
                } else {
                    self.fill(
                        shoulder.clone(),
                        self.shade(if p.dark() { 0.25 } else { 0.14 }),
                    );
                    self.fill(rim.clone(), self.shade(if p.dark() { 0.13 } else { 0.06 }));
                }
                if matches!(self.cam.proj, Projection::Front | Projection::Right) {
                    for side in [-1., 1.] {
                        let u = self.point([48. * side, 48. * side, z]);
                        let half = a.rim[0][0];
                        let v = self.point([half * side, half * side, h]);
                        self.stroke([u, v], 1.35, p.text());
                    }
                }
                self.stroke(closed(rim), 0.9, p.muted());
                self.edge(closed(shoulder.clone()), sel, locked);
                for (i, &pt) in shoulder.iter().enumerate() {
                    if i % 9 == 0 || i % 9 == 8 {
                        let end = self.point([a.base[i][0], a.base[i][1], 0.]);
                        if a.base[i][0] + a.base[i][1] > 1. && self.cam.proj == Projection::Iso {
                            self.stroke([pt, end], 0.8, p.muted());
                        }
                    }
                }
                if s.tool.command() && !self.paper && !locked {
                    for arc in shoulder.chunks(9) {
                        self.stroke(arc.to_vec(), 3.5, accent(p));
                    }
                }
            }
            "clevis-rib" => {
                let rib: Vec<_> = a.rib.iter().map(|[x, y]| [*x - 20., *y]).collect();
                self.solid(&rib, h, h + 16., selected, locked);
            }
            "boss-collar" => {
                self.solid(&a.collar[0], h, h + 4., selected, locked);
                self.solid(&a.collar[1], h + 4., h + 10., selected, locked);
                let bore = &a.collar[2];
                let opening = self.path(bore, h + 10.);
                let base = self.path(bore, 0.);
                if matches!(self.cam.proj, Projection::Front | Projection::Right) {
                    for i in if self.cam.proj == Projection::Front {
                        [0, 16]
                    } else {
                        [8, 24]
                    } {
                        self.dash(&[opening[i], base[i]], p.muted())
                    }
                } else {
                    self.fill(
                        opening.clone(),
                        if self.paper {
                            p.spec.bg_panel
                        } else {
                            ground(p)
                        },
                    );
                    if self.cam.proj == Projection::Iso {
                        // The inner wall is visible on the rear half of the bore only.
                        let mut wall: Vec<_> = (12..=28).map(|i| opening[i]).collect();
                        wall.extend((12..=28).rev().map(|i| {
                            let [x, y] = opening[i];
                            [
                                x,
                                y + self.cam.zoom
                                    * 4.
                                    * (std::f32::consts::PI * (i - 12) as f32 / 16.).sin(),
                            ]
                        }));
                        self.fill(wall.clone(), self.shade(if p.dark() { 0.045 } else { 0.3 }));
                        self.stroke(wall[17..].to_vec(), 0.8, p.muted());
                    }
                    self.stroke(closed(opening), 1.35, p.text());
                }
            }
            _ => (),
        }
    }
    fn holes(&mut self, s: &Atelier, a: &Assembly) {
        let p = self.p;
        let emph = s.tool == Tool::Array || s.tree.is_selected("polar-array");
        let ink = if emph { accent(p) } else { p.text() };
        let h = a.h;
        for boss in &a.holes {
            let [x, y] = boss.center;
            if matches!(self.cam.proj, Projection::Front | Projection::Right) {
                for sign in [-1., 1.] {
                    let point = |z| self.point([x + 3. * sign, y + 3. * sign, z]);
                    self.dash(&[point(h), point(0.)], p.muted().alpha(0.55))
                }
                continue;
            }
            self.solid(&boss.shell, h, h + 2., emph, false);
            for (ring, fill) in [(&boss.bevel, self.shade(0.26)), (&boss.bore, ground(p))] {
                let v = self.path(ring, h + 2.);
                self.fill(v.clone(), fill);
                self.stroke(closed(v), 0.9, ink)
            }
            let [u, v] = self.point([x, y, h + 2.]);
            let r = self.cam.zoom * 2.;
            for seg in [[[u - r, v], [u + r, v]], [[u, v - r], [u, v + r]]] {
                self.stroke(seg, 0.7, ink)
            }
        }
    }
    // The centered 960 × 580 blueprint sits in an opaque panel with 24 pt
    // margins and a caption. Keep a conservative inner box through the
    // entrance (minimum scale 0.92, rise up to 14.4 pt) and stroke widths.
    fn covered(&self, s: &Atelier, a: &Assembly, [w, h]: Pt) -> bool {
        let sidebar = if s.ws.sidebar.open {
            s.ws.sidebar.width
        } else {
            0.
        };
        if !s.blueprint_open
            || self.p.reduced_motion
            || !rune_ui::motion::opaque_sheets(self.p)
            || w + sidebar < 1080.
            || h < 760.
        {
            return false;
        }
        // Orthographic projection is affine. Check the corners of the
        // entire model, including the raised rib and translated copies.
        let cx = (w - sidebar) / 2.;
        for x in [-48., 48.] {
            for y in [-48., 48.] {
                for z in [0., a.h + 16.] {
                    let [u, v] = self.point([x, y, z]);
                    if (v - h / 2.).abs() > 265.
                        || (u - cx).abs() > 420.
                        || s.nodes.iter().any(|n| (u + n.offset - cx).abs() > 420.)
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
    fn assembly(&mut self, s: &Atelier, a: &Assembly, covered: bool) {
        let p = self.p;
        let ink = accent(p);
        let h = a.h;
        if !self.paper && s.visible("datum-xy") {
            let plane = self.path(&[[55., 55.], [-55., 55.], [-55., -55.], [55., -55.]], 0.);
            self.fill(plane.clone(), ink.alpha(0.025));
            self.dash(&closed(plane), ink.alpha(0.23));
        }
        if !covered {
            for kind in [BASE, "clevis-rib", "boss-collar"] {
                if kind == "clevis-rib" {
                    self.holes(s, a)
                }
                for n in s.nodes.iter().filter(|n| n.visible && n.kind == kind) {
                    self.c[0] += n.offset;
                    self.body(s, n, a);
                    self.c[0] -= n.offset;
                }
            }
        }
        let sketch = s.tool == Tool::Sketch || s.tree.is_selected("sketch-profile");
        let array = s.tool == Tool::Array || s.tree.is_selected("polar-array");
        if !self.paper && s.visible("sketch-profile") && sketch {
            let wire = self.path(&a.base, h + 0.5);
            self.dash(&closed(wire.clone()), ink);
            for corner in wire.chunks(9) {
                for i in [0, 8] {
                    let [x, y] = corner[i];
                    self.stroke([[x - 4., y - 4.], [x + 4., y + 4.]], 1.5, ink);
                }
            }
            for path in [[[-58., 0.], [58., 0.]], [[0., -58.], [0., 58.]]] {
                self.dash(&self.path(&path, h), ink);
            }
        }
        if s.visible("bolt-circle")
            && (array || sketch || self.paper || s.tree.is_selected("bolt-circle"))
        {
            self.dash(
                &closed(self.path(&a.pitch, h + 2.)),
                if self.paper { p.muted() } else { ink },
            );
            if array {
                for boss in &a.holes {
                    let [x, y] = boss.center;
                    self.dash(
                        &[self.point([0., 0., h + 2.]), self.point([x, y, h + 2.])],
                        ink,
                    )
                }
            }
        }
    }
    fn finish(self, [w, h]: Pt) -> El {
        el().size(w, h)
            .child(
                canvas(self.shape.view_box(w, h))
                    .size(w, h)
                    .absolute(0., 0.),
            )
            .children(self.notes)
            .inert()
            .a11y_hidden()
    }
}
pub fn drawing(s: &Atelier, p: Paint, cam: Camera, size: Pt) -> El {
    let a = s.effective().evaluate_at(cam.zoom);
    let mut d = Draft {
        shape: Shape::new(),
        p,
        cam,
        c: center(cam, size, a.h),
        notes: vec![],
        paper: true,
    };
    d.assembly(s, &a, false);
    d.finish(size)
}
impl Draft {
    fn arrow(&mut self, [x, y]: Pt, [u, v]: Pt, ink: Color) {
        let l = (u - x).hypot(v - y).max(1.);
        let (a, b) = ((u - x) * 7. / l, (v - y) * 7. / l);
        if self.p.theme == DirectionTheme::Blueprint {
            self.stroke([[x - 4., y + 4.], [x + 4., y - 4.]], 1.5, ink)
        } else {
            self.fill(
                [
                    [x, y],
                    [x + a - b * 0.38, y + b + a * 0.38],
                    [x + a + b * 0.38, y + b - a * 0.38],
                ],
                ink,
            )
        }
    }
    fn dimension(&mut self, a: Pt, b: Pt, [dx, dy]: Pt, label: String, ink: Color) {
        let l = dx.hypot(dy).max(1.);
        let ext = |pt: Pt, t: f32| [pt[0] + dx * t, pt[1] + dy * t];
        for pt in [a, b] {
            self.stroke([ext(pt, 2. / l), ext(pt, 1. + 5. / l)], 0.75, ink)
        }
        let a = ext(a, 1.);
        let b = ext(b, 1.);
        self.stroke([a, b], 0.9, ink);
        self.arrow(a, b, ink);
        self.arrow(b, a, ink);
        self.tag(
            [(a[0] + b[0]) / 2. - 26., (a[1] + b[1]) / 2. - 8.],
            label,
            ink,
        )
    }
    fn dimensions(&mut self, s: &Atelier, a: &Assembly, handle: Pt) {
        let p = self.p;
        let ink = match p.theme {
            DirectionTheme::HardwareSpecimen => p.spec.status.warning.ink,
            DirectionTheme::SwissTypographic | DirectionTheme::Blueprint => {
                srgb(if p.dark() { 0xff7054 } else { 0xc63723 })
            }
            _ => accent(p),
        };
        let h = a.h;
        let m = s.tool == Tool::Measure;
        if m && s.visible("boss-collar") {
            self.dimension(
                self.point([-24., 0., h + 4.]),
                self.point([24., 0., h + 4.]),
                [0., -120.],
                "Ø48.0".into(),
                ink,
            );
        }
        if self.cam.proj != Projection::Top {
            let x = self.point([
                -48.,
                if self.cam.proj == Projection::Right {
                    -48.
                } else {
                    48.
                },
                0.,
            ]);
            let y = self.point([
                -48.,
                if self.cam.proj == Projection::Right {
                    -48.
                } else {
                    48.
                },
                h,
            ]);
            self.dimension(x, y, [-34., 0.], format!("{h:.1} mm"), ink);
        }
        if self.cam.proj == Projection::Iso || self.cam.proj == Projection::Top {
            self.dimension(
                self.point([-48., 48., 0.]),
                self.point([48., 48., 0.]),
                if self.cam.proj == Projection::Iso {
                    [-20., 35.]
                } else {
                    [0., -32.]
                },
                "96.0 mm".into(),
                p.muted(),
            );
        }
        let [x, y] = handle;
        self.stroke([handle, [x + 27., y + 32.], [x + 73., y + 32.]], 1., ink);
        self.tag([x + 30., y + 13.], format!("R {:.1}", a.r), ink);
        if m || s.tool.command() || s.tool == Tool::Array {
            let [x, y] = self.point([0., -48., h]);
            self.stroke([[x, y], [x + 24., y - 40.], [x + 100., y - 40.]], 1., ink);
            self.tag([x + 24., y - 58.], format!("{:.1}°", s.params().bevel), ink);
            if let Some(boss) = a.holes.first() {
                let [u, v] = boss.center;
                let [x, y] = self.point([u, v, h]);
                self.stroke([[x, y], [x + 54., y - 42.], [x + 130., y - 42.]], 1., ink);
                self.tag([x + 55., y - 61.], format!("{}× Ø6.0", a.holes.len()), ink);
                if m && a.holes.len() > 1 {
                    let [u2, v2] = a.holes[1].center;
                    self.dimension(
                        [x, y],
                        self.point([u2, v2, h]),
                        [0., 42.],
                        format!("{:.1} mm", (u - u2).hypot(v - v2)),
                        ink,
                    );
                }
            }
        }
    }
    fn triad(&mut self, [x, y]: Pt) {
        for (v, label, ink) in [
            ([1., 0., 0.], "X", self.p.spec.status.danger.ink),
            ([0., 1., 0.], "Y", self.p.spec.status.success.ink),
            ([0., 0., 1.], "Z", self.p.spec.status.info.ink),
        ] {
            let cam = Camera {
                zoom: 38.,
                pan: [0., 0.],
                proj: self.cam.proj,
            };
            let end = cam.project(v, [x, y]);
            if end == [x, y] {
                continue;
            }
            self.stroke([[x, y], end], 1.4, ink);
            self.arrow(end, [x, y], ink);
            self.tag(
                [
                    end[0] + (end[0] - x) * 0.36 - 7.,
                    end[1] + (end[1] - y) * 0.36 - 8.,
                ],
                label.into(),
                ink,
            );
        }
    }
}
fn band(d: &Drag, origin: f32) -> DragDeadband {
    DragDeadband::start(
        origin,
        if d.touch {
            Input::Touch
        } else if d.pointer_kind() == rune::PointerKind::Pen {
            Input::Pen
        } else {
            Input::Mouse
        },
    )
}
const fn detent(value: f32) -> Detent {
    Detent {
        value,
        capture_pt: 5.,
        label: "Radius",
    }
}
const FILLET_DETENTS: [Detent; 6] = [
    detent(0.),
    detent(2.),
    detent(4.),
    detent(6.),
    detent(8.),
    detent(12.),
];
fn handle(s: &mut Atelier, d: &Drag, tx: &mut Tx, index: usize, reduced: bool) {
    if d.cancelled() {
        s.cancel_drag();
        return;
    }
    if d.phase == Phase::Down {
        let before = s.params();
        s.hitstop = Default::default();
        s.gesture = Gesture::Handle {
            before,
            band: band(d, s.controls[index].value() as f32).units_per_point(if index == 0 {
                0.08
            } else {
                0.2
            }),
            index,
        };
        return;
    }
    let Gesture::Handle {
        before,
        band,
        index,
    } = &mut s.gesture
    else {
        return;
    };
    let i = *index;
    let old = *before;
    let mods = tx.mods();
    if let Some(DragOutcome::Drag(raw)) =
        band.update(if i == 0 { d.dx } else { -d.dy }, mods.shift, &[], true)
    {
        let value = if i == 0 {
            let snap = s.hitstop.evaluate_scaled(
                raw,
                &FILLET_DETENTS,
                mods.alt || !s.snap,
                tx.clock(),
                reduced,
                0.08,
            );
            if snap.just_snapped && !reduced {
                tx.wake_at(tx.clock())
            }
            snap.value
        } else {
            raw
        };
        s.controls[i].set(value as f64);
    }
    if d.phase == Phase::Up {
        s.gesture = Gesture::Idle;
        s.record(
            old,
            if i == 0 {
                "Fillet radius"
            } else {
                "Extrude depth"
            },
        )
    }
}
fn hit(s: &Atelier, cam: Camera, c: Pt, start: Pt, end: Pt) -> Vec<(String, [f32; 4])> {
    let a = s.effective().evaluate();
    let mut hits = vec![];
    for n in s
        .nodes
        .iter()
        .filter(|n| n.group == 0 && n.visible && !n.locked)
    {
        let (src, low, high) = match n.kind {
            BASE => (a.base.clone(), 0., a.h),
            "clevis-rib" => (
                a.rib.iter().map(|[x, y]| [x - 20., *y]).collect(),
                a.h,
                a.h + 16.,
            ),
            _ => (a.collar[0].clone(), a.h, a.h + 10.),
        };
        let mut bounds = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        for [x, y] in src {
            for z in [low, high] {
                let [u, v] = cam.project([x, y, z], [c[0] + n.offset, c[1]]);
                bounds = [
                    bounds[0].min(u),
                    bounds[1].min(v),
                    bounds[2].max(u),
                    bounds[3].max(v),
                ];
            }
        }
        if (0..2)
            .all(|i| bounds[i] <= start[i].max(end[i]) && bounds[i + 2] >= start[i].min(end[i]))
        {
            hits.push((n.id.clone(), bounds));
        }
    }
    hits
}
fn gesture(s: &mut Atelier, d: &Drag, tx: &mut Tx, cam: Camera, c: Pt) {
    if d.cancelled() {
        s.cancel_drag();
        return;
    }
    let pos = [d.x, d.y];
    if d.phase == Phase::Down {
        s.gesture = if tx.mods().alt || tx.mods().ctrl {
            Gesture::Pan(s.camera.pan)
        } else {
            Gesture::Marquee {
                origin: pos,
                current: pos,
                band: band(d, 0.),
                active: false,
            }
        };
        return;
    }
    match &mut s.gesture {
        Gesture::Pan(pan) => s.camera.pan = [pan[0] + d.dx, pan[1] + d.dy],
        Gesture::Marquee {
            origin,
            current,
            band,
            active,
        } => {
            *current = pos;
            *active |= band.update(d.dx.hypot(d.dy), false, &[], true).is_some();
            if d.phase == Phase::Up {
                let from = *origin;
                let multi = *active;
                let mut hits = hit(s, cam, c, from, if multi { pos } else { from });
                if !tx.mods().shift {
                    s.tree.clear_selection()
                }
                if !multi {
                    hits.reverse();
                    hits.truncate(1)
                }
                for (id, _) in hits {
                    s.tree.set_selected(&id, true)
                }
            }
        }
        _ => (),
    }
    if d.phase == Phase::Up {
        s.gesture = Gesture::Idle
    }
}
impl Atelier {
    fn cursor(&self, pt: Pt, cam: Camera, c: Pt) {
        let [x, y, z] = cam.world(pt, c);
        self.cursor_screen.set(pt);
        self.cursor_world.set([x, y]);
        self.coords
            .set(format!("X {x:+.2}  Y {y:+.2}  Z {z:+.2} mm"));
    }
}
pub fn build(s: &Atelier, p: Paint, size: Pt) -> El {
    let [w, h] = size;
    // Fit the drawing including witness lines between the floating instruments.
    let available = w - if s.inspector_open { 286. } else { 0. };
    let fit = ((available - 174.) / 700.)
        .min((h - 185.) / 550.)
        .clamp(0.5, 1.);
    let cam = Camera {
        zoom: s.camera.zoom * fit,
        ..s.camera
    };
    let a = s.effective().evaluate_at(cam.zoom);
    let c = center(
        Camera {
            zoom: 4.2 * fit,
            ..cam
        },
        [available + 96., h],
        a.h,
    );
    let mut d = Draft {
        shape: Shape::new(),
        p,
        cam,
        c,
        notes: vec![],
        paper: false,
    };
    d.grid(size);
    d.assembly(s, &a, d.covered(s, &a, size));
    let [x, y] = a.base[4];
    let pt = d.point([x, y, a.h - a.cut]);
    let [ex, ey] = a.base[31];
    let ext = d.point([ex, ey, a.h - a.cut]);
    let ink = accent(p);
    if s.visible(BASE)
        && (s.tree.is_selected(BASE)
            || s.tool.command()
            || matches!(s.tool, Tool::Measure | Tool::Array))
    {
        d.dimensions(s, &a, pt)
    }
    if s.visible("datum-axis-z") {
        d.triad([77., h - 110.]);
    }
    let mut ui = vec![];
    if s.visible(BASE)
        && !s.locked(BASE)
        && (s.tree.is_selected(BASE)
            || s.tool.command()
            || s.tree.is_selected("fillet")
            || s.tree.is_selected("extrude"))
    {
        for (i, [u, v], key, name) in [
            (0, pt, "gizmo-fillet", "Drag fillet radius"),
            (2, ext, "gizmo-extrude", "Drag extrusion depth"),
        ] {
            if s.locked(if i == 0 { "fillet" } else { "extrude" })
                || (i == 2 && cam.proj == Projection::Front)
            {
                continue;
            }
            if i == 0 && s.hitstop.pulse > 0. {
                d.stroke(
                    closed(circle(pt, 8. + 18. * (1. - s.hitstop.pulse))),
                    1.5,
                    ink.alpha(s.hitstop.pulse),
                );
                d.tag([u - 46., v - 39.], format!("SNAP {:.1} mm", a.r), ink);
            }
            ui.push(
                el().key(key)
                    .absolute(u - 12., v - 12.)
                    .size(24., 24.)
                    .center()
                    .label(name)
                    .on_drag(move |s: &mut Atelier, d, tx| handle(s, d, tx, i, p.reduced_motion))
                    .child(
                        el().size(13., 13.)
                            .radius(if i == 0 { 7. } else { 2. })
                            .fill(ink)
                            .border(2., ground(p))
                            .inert(),
                    ),
            );
        }
    }
    if let Gesture::Marquee {
        origin,
        current,
        active: true,
        ..
    } = s.gesture
    {
        for (_, [x, y, r, b]) in hit(s, cam, c, origin, current) {
            d.dash(&[[x, y], [r, y], [r, b], [x, b], [x, y]], ink)
        }
        ui.push(
            el().key("marquee")
                .absolute(origin[0].min(current[0]), origin[1].min(current[1]))
                .size(
                    (current[0] - origin[0]).abs(),
                    (current[1] - origin[1]).abs(),
                )
                .fill(ink.alpha(0.1))
                .border(1., ink)
                .inert(),
        );
    }
    let cross = Shape::new()
        .stroke([[0., 14.], [28., 14.]], 0.85, p.text())
        .stroke([[14., 0.], [14., 28.]], 0.85, p.text());
    let plane = el()
        .key("viewport-canvas")
        .size(w, h)
        .absolute(0., 0.)
        .fill(ground(p))
        .children(rune_ui::atmosphere::layer(p))
        .child(d.finish(size))
        .child(
            canvas(cross.view_box(28., 28.))
                .absolute(-14., -14.)
                .size(28., 28.)
                .live_offset(&s.cursor_screen)
                .inert()
                .a11y_hidden(),
        )
        .on_pointer_move_local(move |s: &mut Atelier, e, tx| {
            if matches!(s.gesture, Gesture::Idle) {
                s.cursor([e.x, e.y], cam, c);
                tx.live_only();
            }
        })
        .on_hover_change(|s: &mut Atelier, over, tx| {
            if !over {
                s.cursor_screen.set([-200., -200.]);
            }
            tx.live_only();
        })
        .on_drag(move |s: &mut Atelier, d, tx| gesture(s, d, tx, cam, c))
        .on_wheel(move |s: &mut Atelier, e, _| {
            let pt = [e.x, e.y];
            let anchor = cam.world(pt, c);
            s.camera.zoom = (s.camera.zoom * (1. + e.dy * 0.0015)).clamp(1.2, 12.);
            let mut next = Camera {
                zoom: s.camera.zoom * fit,
                ..s.camera
            };
            let q = next.project(anchor, c);
            next.pan[0] += pt[0] - q[0];
            next.pan[1] += pt[1] - q[1];
            s.camera.pan = next.pan;
            s.cursor(pt, next, c);
            true
        });
    el().key("stage")
        .size(w, h)
        .clip_soft(0.)
        .child(if p.theme == DirectionTheme::RetroWin95 {
            rune_ui::surface::bevel(plane, p, false)
        } else {
            plane
        })
        .children(ui)
}

#[test]
fn blueprint_occlusion_requires_full_coverage() {
    let mut s = Atelier::default();
    s.ws.sidebar.open = true;
    let a = s.effective().evaluate();
    let size = [1044., 800.];
    let mut d = Draft {
        shape: Shape::new(),
        p: Paint::themed(
            DirectionTheme::BraunFunctionalism,
            true,
            rune_ui::Density::Standard,
            1.5,
        ),
        cam: Camera {
            zoom: 3.,
            ..Camera::default()
        },
        c: [404., 400.],
        notes: vec![],
        paper: false,
    };
    assert!(!d.covered(&s, &a, size));
    s.sheet();
    assert!(d.covered(&s, &a, size));
    d.cam.pan[0] = -200.;
    assert!(!d.covered(&s, &a, size));
    d.cam.pan[0] = 0.;
    s.nodes[0].offset = 200.;
    assert!(!d.covered(&s, &a, size));
    s.nodes[0].offset = 0.;
    d.p = d.p.with_reduced_motion(true);
    assert!(!d.covered(&s, &a, size));
}
