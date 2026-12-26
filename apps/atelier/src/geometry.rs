//! Model space is millimetres, positive Z out of the sketch plane.
use std::f32::consts::{FRAC_PI_2, TAU};
pub type Pt = [f32; 2];
pub type Vertex = [f32; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Projection {
    #[default]
    Iso,
    Top,
    Front,
    Right,
}
pub const VIEWS: [Projection; 4] = [
    Projection::Iso,
    Projection::Top,
    Projection::Front,
    Projection::Right,
];
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub pan: Pt,
    pub zoom: f32,
    pub proj: Projection,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            pan: [0.; 2],
            zoom: 4.2,
            proj: Projection::Iso,
        }
    }
}
impl Camera {
    pub fn project(self, [x, y, z]: Vertex, [cx, cy]: Pt) -> Pt {
        let (u, v) = match self.proj {
            Projection::Iso => ((x - y) * 0.866_025_4, (x + y) * 0.5 - z),
            Projection::Top => (x, -y),
            Projection::Front => (x, -z),
            Projection::Right => (y, -z),
        };
        [
            cx + self.pan[0] + u * self.zoom,
            cy + self.pan[1] + v * self.zoom,
        ]
    }
    /// Elevations have a free depth coordinate. Pick the section through the origin.
    pub fn world(self, [x, y]: Pt, [cx, cy]: Pt) -> Vertex {
        let u = (x - cx - self.pan[0]) / self.zoom;
        let v = (y - cy - self.pan[1]) / self.zoom;
        match self.proj {
            Projection::Iso => [v + u / 3f32.sqrt(), v - u / 3f32.sqrt(), 0.],
            Projection::Top => [u, -v, 0.],
            Projection::Front => [u, 0., -v],
            Projection::Right => [0., u, -v],
        }
    }
    pub fn unproject_xy(self, pt: Pt, center: Pt) -> Pt {
        let [x, y, _] = self.world(pt, center);
        [x, y]
    }
    pub fn zoom_at(&mut self, pt: Pt, center: Pt, dy: f32) {
        let anchor = self.world(pt, center);
        self.zoom = (self.zoom * (1. + dy * 0.0015)).clamp(1.2, 12.);
        let q = self.project(anchor, center);
        self.pan[0] += pt[0] - q[0];
        self.pan[1] += pt[1] - q[1];
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub fillet: f64,
    pub bevel: f64,
    pub extrude: f64,
    pub instances: f64,
    pub g2: bool,
}
impl Params {
    pub fn evaluate(self) -> Assembly {
        self.evaluate_at(f32::INFINITY)
    }
    pub(crate) fn evaluate_at(self, zoom: f32) -> Assembly {
        let h = self.extrude as f32;
        let r = self.fillet as f32;
        let cut = (h * 0.16).min(4.);
        let inset = cut / (self.bevel as f32).to_radians().tan();
        let n = self.instances.round() as usize;
        let holes = (0..n)
            .map(|i| {
                let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
                let center = [35. * c, 35. * s];
                // Bound the extra faceting of small rings to 0.35 pt even
                // along the long axis of the isometric projection.
                let ring = |r| polygon(center, r, ring_sides(r * zoom));
                Boss {
                    center,
                    shell: ring(6.),
                    bevel: ring(4.8),
                    bore: ring(3.),
                }
            })
            .collect();
        Assembly {
            h,
            r,
            cut,
            base: profile(48., 48., r, self.g2),
            rim: profile(48. - inset, 48. - inset, (r - inset).max(0.), self.g2),
            rib: profile(7., 21., (r * 0.8).min(7.), self.g2),
            collar: [24., 21., 13.].map(|r| circle([0., 0.], r)),
            pitch: circle([0., 0.], 35.),
            holes,
        }
    }
}
pub struct Boss {
    pub center: Pt,
    pub shell: Vec<Pt>,
    pub bevel: Vec<Pt>,
    pub bore: Vec<Pt>,
}
pub struct Assembly {
    pub h: f32,
    pub r: f32,
    pub cut: f32,
    pub base: Vec<Pt>,
    pub rim: Vec<Pt>,
    pub rib: Vec<Pt>,
    pub holes: Vec<Boss>,
    pub collar: [Vec<Pt>; 3],
    pub pitch: Vec<Pt>,
}
/// Counterclockwise, indexed in four runs of nine vertices. Keep even collapsed corners
/// so the bevel stitches to its shoulder without dropping triangles at radius zero.
pub fn profile(x: f32, y: f32, r: f32, g2: bool) -> Vec<Pt> {
    let mut v = Vec::with_capacity(36);
    let blend = |u: f32| {
        if g2 {
            u.signum() * u.abs().powf(2. / 2.6)
        } else {
            u
        }
    };
    for (i, [a, b]) in [[1., 1.], [-1., 1.], [-1., -1.], [1., -1.]]
        .into_iter()
        .enumerate()
    {
        for j in 0..=8 {
            let (s, c) = (FRAC_PI_2 * (i as f32 + j as f32 / 8.)).sin_cos();
            v.push([a * (x - r) + r * blend(c), b * (y - r) + r * blend(s)]);
        }
    }
    v
}
fn ring_sides(radius: f32) -> usize {
    if radius <= 14. {
        16
    } else if radius <= 30. {
        24
    } else {
        32
    }
}
pub fn circle(center: Pt, r: f32) -> Vec<Pt> {
    polygon(center, r, 32)
}
fn polygon([x, y]: Pt, r: f32, sides: usize) -> Vec<Pt> {
    (0..sides)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            [x + r * c, y + r * s]
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projected_ring_error() {
        for radius in [14., 30.] {
            let half_angle = TAU / (2. * ring_sides(radius) as f32);
            let iso_radius = radius * 1.5_f32.sqrt();
            assert!(iso_radius * (1. - half_angle.cos()) < 0.35);
        }
        assert_eq!(ring_sides(31.), 32);
    }
    #[test]
    fn anchor() {
        for proj in VIEWS {
            let mut c = Camera {
                proj,
                ..Default::default()
            };
            let p = [417., 208.];
            let center = [388., 420.];
            let w = c.world(p, center);
            for dy in [-1000., 300., 10000.] {
                c.zoom_at(p, center, dy);
                let q = c.project(w, center);
                assert!((q[0] - p[0]).hypot(q[1] - p[1]) < 0.001);
            }
        }
    }
    #[test]
    fn evaluation() {
        let start = std::time::Instant::now();
        for i in 0..1000 {
            let p = Params {
                fillet: 4.5,
                bevel: 45.,
                extrude: 22.,
                instances: 12.,
                g2: i % 2 == 0,
            };
            let a = std::hint::black_box(p).evaluate();
            assert_eq!(a.holes.len(), 12);
            assert_eq!(a.base.len(), 36);
            std::hint::black_box(a);
        }
        eprintln!("assembly evaluation {:?}", start.elapsed() / 1000);
    }
}
