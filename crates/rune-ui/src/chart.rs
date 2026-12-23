//! Small line graphics for figures: a [`sparkline`] that sits in a table cell, and a
//! [`LineChart`] with a labelled axis. Both draw in the direction's inks and say what they
//! show with labels on the lines, not with a legend.

use rune::{Color, El, Shape, canvas, col, el, row, text};

use crate::theme::Paint;

/// The stroke a direction draws data in: pixel directions take a whole device step, hairline
/// ones a fine line, everything else a point and a quarter.
fn stroke_width(p: Paint) -> f32 {
    use crate::theme::SurfaceStyle;
    match p.spec.surface_style {
        SurfaceStyle::PixelStep => 2.0,
        SurfaceStyle::HardOffset => 2.0,
        SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline => 1.25,
        _ => 1.5,
    }
}

fn scale(values: &[f32], lo: f32, hi: f32, total: usize, w: f32, h: f32, pad: f32) -> Vec<[f32; 2]> {
    let span = (hi - lo).max(f32::EPSILON);
    let step = w / (total.max(2) - 1) as f32;
    values
        .iter()
        .enumerate()
        .map(|(i, v)| [i as f32 * step, pad + (1.0 - ((v - lo) / span).clamp(0.0, 1.0)) * (h - 2.0 * pad)])
        .collect()
}

/// A word-sized line of `values` across `width` by `height` points, scaled between `lo` and
/// `hi`. `total` is how many points a complete series has: a series still arriving stops
/// short, and ends on a dot.
pub fn sparkline(p: Paint, values: &[f32], total: usize, range: (f32, f32), size: (f32, f32), color: Color) -> El {
    sparkline_about(p, values, total, range, size, color, None)
}

/// [`sparkline`] with a hairline drawn at `datum` (zero, a target, a baseline), so the line
/// reads as above or below it without a figure.
pub fn sparkline_about(
    p: Paint,
    values: &[f32],
    total: usize,
    (lo, hi): (f32, f32),
    (width, height): (f32, f32),
    color: Color,
    datum: Option<f32>,
) -> El {
    let sw = stroke_width(p).min(1.5);
    let points = scale(values, lo, hi, total, width, height, sw + 1.0);
    let mut shape = Shape::new();
    if let Some(datum) = datum {
        let y = scale(&[datum], lo, hi, 2, width, height, sw + 1.0)[0][1].round() + p.hair.max(0.5) / 2.0;
        shape = shape.stroke(vec![[0.0, y], [width, y]], p.hair.max(0.5), p.spec.border_strong);
    }
    if points.len() >= 2 {
        shape = shape.stroke(points.clone(), sw, color);
    }
    if let (true, Some(&[x, y])) = (values.len() < total, points.last()) {
        shape = shape.rounded_rect([x - 2.0, y - 2.0, 4.0, 4.0], if p.m.radii.md == 0.0 { 0.0 } else { 2.0 }, color);
    }
    canvas(shape.view_box(width, height)).key("sparkline").size(width, height).a11y_hidden()
}

/// One line on a [`LineChart`].
#[derive(Clone, Debug)]
pub struct Series {
    pub label: String,
    pub values: Vec<f32>,
    pub color: Color,
    /// The series the chart is about: drawn heavier, labelled in full ink.
    pub lead: bool,
}

impl Series {
    pub fn new(label: impl Into<String>, values: Vec<f32>, color: Color) -> Self {
        Self { label: label.into(), values, color, lead: false }
    }

    pub fn lead(mut self) -> Self {
        self.lead = true;
        self
    }
}

/// A line chart of a few series over a shared horizontal axis, with horizontal rules at the
/// `y_ticks`, their figures in the left margin, the `x_labels` spread under the plot, and each
/// series named at its own end.
pub struct LineChart {
    key: String,
    series: Vec<Series>,
    total: usize,
    range: (f32, f32),
    y_ticks: Vec<f32>,
    x_labels: Vec<String>,
    width: f32,
    height: f32,
    description: String,
}

/// The left margin the tick figures sit in, and the right one the series names sit in.
const MARGIN_L: f32 = 26.0;
const MARGIN_R: f32 = 48.0;

impl LineChart {
    pub fn new(key: impl Into<String>, width: f32, height: f32) -> Self {
        Self {
            key: key.into(),
            series: Vec::new(),
            total: 2,
            range: (0.0, 1.0),
            y_ticks: Vec::new(),
            x_labels: Vec::new(),
            width,
            height,
            description: String::new(),
        }
    }

    pub fn series(mut self, series: Series) -> Self {
        self.total = self.total.max(series.values.len());
        self.series.push(series);
        self
    }

    /// How many points a complete series has, when the ones given may stop short.
    pub fn total(mut self, total: usize) -> Self {
        self.total = total.max(2);
        self
    }

    pub fn range(mut self, lo: f32, hi: f32) -> Self {
        self.range = (lo, hi);
        self
    }

    pub fn y_ticks(mut self, ticks: &[f32]) -> Self {
        self.y_ticks = ticks.to_vec();
        self
    }

    pub fn x_labels<L: AsRef<str>>(mut self, labels: &[L]) -> Self {
        self.x_labels = labels.iter().map(|l| l.as_ref().to_owned()).collect();
        self
    }

    /// What the chart shows, for a screen reader.
    pub fn description(mut self, said: impl Into<String>) -> Self {
        self.description = said.into();
        self
    }

    pub fn build(self, p: Paint) -> El {
        let (lo, hi) = self.range;
        let figure = p.tabular(p.meta());
        // The right margin holds the longest series name, set at the lines' ends.
        let longest = self.series.iter().map(|s| s.label.chars().count()).max().unwrap_or(0) as f32;
        let margin_r = (longest * figure.size * 0.6 + 14.0).max(MARGIN_R);
        let plot_w = (self.width - MARGIN_L - margin_r).max(40.0);
        let plot_h = self.height;
        let pad = 4.0;
        let y_of = |v: f32| pad + (1.0 - ((v - lo) / (hi - lo).max(f32::EPSILON)).clamp(0.0, 1.0)) * (plot_h - 2.0 * pad);
        let hair = p.hair.max(0.5);

        let mut shape = Shape::new();
        for &tick in &self.y_ticks {
            let y = y_of(tick).round() + hair / 2.0;
            shape = shape.stroke(vec![[0.0, y], [plot_w, y]], hair, p.spec.border);
        }
        let sw = stroke_width(p);
        // The lead series is drawn last, over the ones it is compared with.
        let mut order: Vec<&Series> = self.series.iter().collect();
        order.sort_by_key(|s| s.lead);
        let mut ends = Vec::new();
        for s in order {
            let points = scale(&s.values, lo, hi, self.total, plot_w, plot_h, pad);
            if points.len() >= 2 {
                shape = shape.stroke(points.clone(), if s.lead { sw } else { (sw - 0.5).max(1.0) }, s.color);
            }
            if let Some(&[x, y]) = points.last() {
                if s.values.len() < self.total {
                    shape = shape.rounded_rect([x - 2.5, y - 2.5, 5.0, 5.0], if p.m.radii.md == 0.0 { 0.0 } else { 2.5 }, s.color);
                }
                ends.push((x, y, s));
            }
        }

        // Names sit at the ends of their lines; two that would collide are nudged apart.
        ends.sort_by(|a, b| a.1.total_cmp(&b.1));
        let line = figure.line_height;
        let mut placed: Vec<(f32, f32, &Series)> = Vec::new();
        for (x, y, s) in ends {
            let top = (y - line / 2.0).max(placed.last().map_or(f32::MIN, |last: &(f32, f32, &Series)| last.1 + line));
            placed.push((x, top, s));
        }

        let mut plot = el().key("plot").w(plot_w + margin_r).h(plot_h).child(
            canvas(shape.view_box(plot_w, plot_h)).key("lines").absolute(0.0, 0.0).size(plot_w, plot_h).a11y_hidden(),
        );
        for (i, (x, top, s)) in placed.into_iter().enumerate() {
            plot = plot.child(
                text(s.label.clone())
                    .key(format!("name-{i}"))
                    .absolute(x + 8.0, top)
                    .font(figure)
                    .color(if s.lead { p.text() } else { p.faint() })
                    .nowrap()
                    .a11y_hidden(),
            );
        }

        let mut ticks = el().key("ticks").w(MARGIN_L).h(plot_h);
        for (i, &tick) in self.y_ticks.iter().enumerate() {
            ticks = ticks.child(
                row().key(format!("tick-{i}")).absolute(0.0, y_of(tick) - line / 2.0).w(MARGIN_L - 8.0).justify_end().child(
                    text(format!("{tick:.0}")).font(figure).color(p.faint()).nowrap(),
                ),
            );
        }

        let mut axis = row().key("x-axis").w(plot_w).ml(MARGIN_L).pt(4.0).justify_between();
        for (i, label) in self.x_labels.iter().enumerate() {
            axis = axis.child(text(label.clone()).key(format!("x-{i}")).font(figure).color(p.faint()).nowrap());
        }

        col()
            .key(self.key)
            .role("img")
            .label(self.description)
            .w(self.width)
            .child(row().key("chart-body").child(ticks).child(plot))
            .child(axis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn charts_build_in_every_direction() {
        for theme in DirectionTheme::ALL {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = sparkline(p, &[3.0, 2.0, 1.5], 8, (0.0, 4.0), (64.0, 18.0), p.text());
            let _ = sparkline_about(p, &[0.4, -0.2, -0.6], 8, (-1.0, 1.0), (64.0, 18.0), p.text(), Some(0.0));
            let _ = LineChart::new("chart", 400.0, 140.0)
                .series(Series::new("this", vec![4.0, 2.0, 1.0], p.text()).lead())
                .series(Series::new("that", vec![4.0, 3.0, 2.5], p.faint()))
                .range(0.0, 4.0)
                .y_ticks(&[1.0, 2.0, 3.0])
                .x_labels(&["0", "10k"])
                .description("Two lines falling")
                .build(p);
        }
    }

    #[test]
    fn a_series_maps_onto_its_plot() {
        let pts = scale(&[0.0, 10.0], 0.0, 10.0, 2, 100.0, 50.0, 5.0);
        assert_eq!(pts[0], [0.0, 45.0]);
        assert_eq!(pts[1], [100.0, 5.0]);
    }
}
