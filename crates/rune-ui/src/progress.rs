//! Determinate indicators. All fractions and segment weights are unitless.
use crate::Paint;
use rune::{Color, El, Shape, canvas, el, row, text};

pub struct ProgressRing {
    key: String,
    label: String,
    fraction: f32,
    size: f32,
    accent: Option<Color>,
}
impl ProgressRing {
    pub fn new(key: impl Into<String>, fraction: f32) -> Self {
        Self {
            key: key.into(),
            label: "Progress".into(),
            fraction: if fraction.is_finite() {
                fraction.clamp(0., 1.)
            } else {
                0.
            },
            size: 16.,
            accent: None,
        }
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    /// At 48 points and up the dial includes a tabular percentage.
    pub fn size(mut self, size: f32) -> Self {
        if size.is_finite() {
            self.size = size.max(12.)
        }
        self
    }
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }
    pub fn build(self, p: Paint) -> El {
        let d = self.size;
        let c = d / 2.;
        let stroke = (d / 12.).clamp(2., 8.);
        let r = c - stroke / 2. - p.hair / 2.;
        let arc = |f: f32| {
            let n = (r * f * 4.).ceil().clamp(2., 512.) as usize;
            (0..=n)
                .map(|i| {
                    let (x, y) = (std::f32::consts::TAU * f * i as f32 / n as f32).sin_cos();
                    [c + r * x, c - r * y]
                })
                .collect::<Vec<_>>()
        };
        let mut shape = Shape::new().stroke(arc(1.), stroke, p.spec.border);
        if self.fraction > 0. {
            shape = shape.stroke(
                arc(self.fraction),
                stroke,
                self.accent.unwrap_or(p.accent_fill()),
            )
        }
        let pct = self.fraction * 100.;
        let display = format!("{pct:.0}%");
        let dial = el()
            .key(self.key)
            .size(d, d)
            .center()
            .role("progressbar")
            .label(self.label)
            .range_value(pct as f64, 0., 100.)
            .a11y_value(display.clone())
            .child(
                canvas(shape.view_box(d, d))
                    .absolute(0., 0.)
                    .size(d, d)
                    .a11y_hidden(),
            );
        if d < 48. {
            return dial;
        }
        let mut face = p.tabular(p.strong());
        face.size = (d * 0.22).min(40.);
        face.line_height = face.size * 1.2;
        dial.child(
            text(display)
                .key("readout")
                .font(face)
                .color(p.text())
                .nowrap()
                .a11y_hidden(),
        )
    }
}

pub struct SegmentedTrack {
    key: String,
    label: String,
    segments: Vec<(String, f32, Color)>,
    height: f32,
}
impl SegmentedTrack {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: "Breakdown".into(),
            segments: vec![],
            height: 8.,
        }
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        if h.is_finite() {
            self.height = h.max(2.)
        }
        self
    }
    pub fn segment(mut self, label: impl Into<String>, weight: f32, color: Color) -> Self {
        if weight.is_finite() && weight > 0. {
            self.segments.push((label.into(), weight, color))
        }
        self
    }
    pub fn build(self, p: Paint) -> El {
        let total: f64 = self.segments.iter().map(|s| s.1 as f64).sum();
        let mut track = row()
            .key(self.key)
            .role("group")
            .label(self.label)
            .w_full()
            .h(self.height)
            .clip_rounded(p.round(self.height / 2.))
            .fill(p.spec.border);
        let n = self.segments.len() as f64;
        for (i, (name, weight, color)) in self.segments.into_iter().enumerate() {
            let share = weight as f64 / total;
            let info = format!("{name}: {weight} ({:.1}%)", share * 100.);
            track = track.child(
                el().key(format!("segment-{i}"))
                    .w(0.)
                    .grow((n * share) as f32)
                    .h(self.height)
                    .fill(color)
                    .role("img")
                    .label(info.clone())
                    .help(info),
            );
        }
        track
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_and_readout() {
        let mut rt = rune::Runtime::new(
            (),
            |_, _| {
                let p = Paint::new(false, crate::Density::Standard, 2.);
                rune::col()
                    .w(240.)
                    .child(ProgressRing::new("inline", f32::NAN).build(p))
                    .child(ProgressRing::new("dial", 1.2).size(64.).build(p))
                    .child(
                        SegmentedTrack::new("split")
                            .segment("Bad", -1., p.text())
                            .segment("First", 1., p.text())
                            .segment("Second", 3., p.accent())
                            .build(p),
                    )
            },
            (240., 150.),
            rune::Env::new(false, 2.),
        );
        rt.frame(0.);
        for (id, w) in [
            ("inline", 16.),
            ("dial", 64.),
            ("segment-0", 60.),
            ("segment-1", 180.),
        ] {
            assert_eq!(rt.presented(id).unwrap().0[2], w)
        }
        assert_eq!(
            rt.elements()
                .iter()
                .filter(|e| e.role == "progressbar")
                .count(),
            2
        );
        assert!(rt.presented("readout").is_some());
        assert!(rt.presented("segment-2").is_none());
    }
}
