//! Small line graphics for figures: a [`sparkline`] that sits in a table cell, and a
//! [`LineChart`] with a labelled axis. Both draw in the direction's inks and say what they
//! show with labels on the lines, not with a legend.

use rune::{Color, El, Shape, canvas, col, el, row, text};

use crate::theme::{ChartStyle, Paint};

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

fn sample_x(i: usize, count: usize, width: f32) -> f32 {
    i as f32 / (count.max(2) - 1) as f32 * width
}

fn scale(values: &[f32], lo: f32, hi: f32, total: usize, w: f32, h: f32, pad: f32) -> Vec<[f32; 2]> {
    let span = (hi - lo).max(f32::EPSILON);
    values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let y = if v.is_finite() { pad + (1.0 - ((v - lo) / span).clamp(0.0, 1.0)) * (h - 2.0 * pad) } else { f32::NAN };
            [sample_x(i, total, w), y]
        })
        .collect()
}

/// The way this direction draws data: drawn by hand where it sketches, on the pixel grid where
/// it is made of pixels, and otherwise as its idiom says.
pub fn style_of(p: Paint) -> ChartStyle {
    use crate::theme::SurfaceStyle;
    if p.spec.sketch {
        ChartStyle::Rough
    } else if p.spec.surface_style == SurfaceStyle::PixelStep {
        ChartStyle::Stepped
    } else {
        p.spec.idiom.chart
    }
}

fn jitter(i: usize, seed: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9e37_79b9) ^ seed.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65_535.0 - 0.5
}

// Sample boundaries coincide with the inspector's nearest-sample changes.
// Both end samples own half an interval, including on incomplete runs.
fn stairs(points: &[[f32; 2]], pixel: bool) -> Vec<[f32; 2]> {
    let snap = |v: f32| if pixel { (v / 2.0).round() * 2.0 } else { v };
    let mut path = Vec::with_capacity(points.len() * 2);
    if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
        path.push(first.map(snap));
        for pair in points.windows(2) {
            let [[x0, y0], [x1, y1]] = [pair[0], pair[1]];
            let mid = snap(x0.midpoint(x1));
            path.push([mid, snap(y0)]);
            path.push([mid, snap(y1)]);
        }
        path.push(last.map(snap));
    }
    path
}

/// Draws one series into `shape` the way `style` draws a line.
fn draw_series(shape: Shape, style: ChartStyle, points: &[[f32; 2]], width: f32, color: Color, lead: bool) -> Shape {
    // Preserve missing time on the x axis. Never send NaNs to the renderer, or
    // imply that a continuous sample was observed during a collector outage.
    if points.iter().any(|p| !p[1].is_finite()) {
        let mut shape = shape;
        let mut previous = None;
        for run in points.split(|p| !p[1].is_finite()).filter(|r| !r.is_empty()) {
            if let Some(last) = previous {
                shape = dotted(shape, last, run[0], 4.0, 1.0, color);
            }
            shape = draw_series(shape, style, run, width, color, lead);
            previous = run.last().copied();
        }
        return shape;
    }
    if points.len() < 2 {
        return shape;
    }
    match style {
        ChartStyle::Stepped | ChartStyle::Cells => {
            let mut shape = shape;
            if style == ChartStyle::Cells && lead {
                // Thin witness marks may be decimated; the signal never is.
                let mut next_tick = 0.0;
                for &[x, y] in points {
                    if x >= next_tick {
                        shape = shape.rect([x - 0.5, y - 2.5, 1.0, 5.0], color.alpha(0.55));
                        next_tick = x + 7.0;
                    }
                }
            }
            shape.stroke(stairs(points, style == ChartStyle::Stepped), width, color)
        }
        ChartStyle::Rough => {
            // Two passes that wander apart, as a pen does when a line is gone over.
            let pass = |seed: u32, reach: f32| points.iter().enumerate().map(|(i, &[x, y])| [x, y + jitter(i / 3, seed) * reach]).collect::<Vec<_>>();
            shape.stroke(pass(3, 1.6), width, color).stroke(pass(11, 2.2), (width - 0.4).max(0.8), color.alpha(0.7))
        }
        _ => shape.stroke(points.to_vec(), width, color),
    }
}

/// A row of dots from `a` to `b`, `gap` points apart.
fn dotted(mut shape: Shape, a: [f32; 2], b: [f32; 2], gap: f32, size: f32, color: Color) -> Shape {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let steps = ((dx * dx + dy * dy).sqrt() / gap).floor().max(1.0) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        shape = shape.rect([a[0] + dx * t - size / 2.0, a[1] + dy * t - size / 2.0, size, size], color);
    }
    shape
}

/// A word-sized line of `values` across `width` by `height` points, scaled between `lo` and
/// `hi`. `total` is how many points a complete series has: a series still arriving stops
/// short, and ends on a dot. Pass equal bounds for a fitted range with 10% headroom.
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
    let (lo, hi) = if hi > lo { (lo, hi) } else {
        let (min, max) = values.iter().copied().chain(datum).filter(|v| v.is_finite())
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
        let pad = if max > min { (max - min) * 0.1 } else { (min.abs() * 0.05).max(0.5) };
        if min.is_finite() { (min - pad, max + pad) } else { (0., 1.) }
    };
    let sw = stroke_width(p).min(1.5);
    let points = scale(values, lo, hi, total, width, height, sw + 1.0);
    let mut shape = Shape::new();
    if let Some(datum) = datum.filter(|d| d.is_finite()) {
        let y = scale(&[datum], lo, hi, 2, width, height, sw + 1.0)[0][1].round() + p.hair.max(0.5) / 2.0;
        shape = shape.stroke(vec![[0.0, y], [width, y]], p.hair.max(0.5), p.spec.border_strong);
    }
    // A word-sized line is a measurement against a rule: it is never roughened, or a run that
    // equals the baseline would seem to wander from it.
    let style = match style_of(p) {
        // Keep the word-sized trace free of witness marks.
        ChartStyle::Rough => ChartStyle::Line,
        other => other,
    };
    if p.theme == crate::DirectionTheme::RawText {
        // Bucket by glyph cell rather than sample, keeping missing intervals blank.
        let slots = total.max(1);
        let stride = slots.div_ceil((width / 4.).floor().max(1.) as usize);
        let cell = width / slots.div_ceil(stride) as f32;
        for (i, chunk) in points.chunks(stride).enumerate() {
            let top = chunk.iter().map(|pt| pt[1]).fold(f32::INFINITY, f32::min);
            if top.is_finite() {
                let y = (top / height * 8.).round().min(7.) * height / 8.;
                shape = shape.rect([i as f32 * cell, y, (cell - p.hair).max(p.hair), height - y], color);
            }
        }
    } else {
        shape = draw_series(shape, style, &points, sw, color, false);
    }
    if let (true, Some(&[x, y])) = (values.len() < total, points.last().filter(|p| p[1].is_finite())) {
        shape = shape.rounded_rect([x - 2.0, y - 2.0, 4.0, 4.0], if p.m.radii.md == 0.0 { 0.0 } else { 2.0 }, color);
    }
    canvas(shape.view_box(width, height)).key("sparkline").size(width, height).a11y_hidden()
}

/// One line on a [`LineChart`].
#[derive(Clone, Debug)]
pub struct Series {
    pub label: String,
    /// Non-finite samples reserve their time slots. A dotted bridge marks interior gaps.
    pub values: Vec<f32>,
    pub color: Color,
    /// The series the chart is about: drawn heavier, labelled in full ink.
    pub lead: bool,
}

impl Series {
    pub fn new(label: impl Into<String>, values: Vec<f32>, color: Color) -> Self {
        Self { label: label.into(), values, color, lead: false }
    }

    fn end_label(&self, style: ChartStyle) -> String {
        if style == ChartStyle::RangeFrame && !self.label.contains(char::is_numeric)
            && let Some(last) = self.values.iter().rev().find(|v| v.is_finite())
        {
            return format!("{}  {}", self.label, tick_label(*last));
        }
        self.label.clone()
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
    inspected: Option<usize>,
    inspector: Option<Inspector>,
}

type Inspector = Box<dyn FnOnce(El, usize) -> El>;

fn sample_index(x: f32, width: f32, count: usize) -> Option<usize> {
    if !x.is_finite() || width <= 0.0 || count == 0 { return None; }
    Some(((x / width).clamp(0.0, 1.0) * (count - 1) as f32).round() as usize)
}

/// Avoid floating point noise without rounding tiny measurements to zero.
fn tick_label(tick: f32) -> String {
    if tick == 0. { return "0".into(); }
    if !(0.01..1e7).contains(&tick.abs()) {
        let sci = format!("{tick:.2e}");
        if let Some((base, exp)) = sci.split_once('e') {
            return format!("{}e{exp}", base.trim_end_matches('0').trim_end_matches('.'));
        }
        return sci;
    }
    let places = if tick.abs() >= 10. { 1 } else { 2 };
    format!("{tick:.places$}").trim_end_matches('0').trim_end_matches('.').into()
}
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
            inspected: None,
            inspector: None,
        }
    }

    /// Scrub the shared time axis. The host can use the same sample in linked plots.
    pub fn inspect<S: 'static>(mut self, sample: Option<usize>, set: fn(&mut S, Option<usize>)) -> Self {
        self.inspected = sample;
        self.inspector = Some(Box::new(move |area, total| {
            area.on_pointer_move_local(move |s: &mut S, ev, tx| {
                let next = sample_index(ev.x, ev.w, total);
                if next == sample { tx.live_only(); } else { set(s, next); tx.instant(); }
            }).on_hover_change(move |s: &mut S, over, _| {
                if !over { set(s, None); }
            })
        }));
        self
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

    // The frame describes observed extents, not the requested viewport or missing slots.
    fn frame_bounds(&self) -> Option<(usize, usize, f32, f32)> {
        let samples = self.series.iter().flat_map(|s| s.values.iter().copied().enumerate());
        let mut bounds = (usize::MAX, 0, f32::INFINITY, f32::NEG_INFINITY);
        for (i, v) in samples.filter(|(_, v)| v.is_finite()) {
            bounds = (bounds.0.min(i), bounds.1.max(i), bounds.2.min(v), bounds.3.max(v));
        }
        bounds.2.is_finite().then_some(bounds)
    }

    pub fn build(mut self, p: Paint) -> El {
        if self.description.is_empty()
            && let Some(lead) = self.series.iter().find(|s| s.lead).or_else(|| self.series.first())
        {
            self.description = match lead.values.iter().rev().find(|v| v.is_finite()) {
                Some(value) => format!("{}: {}", lead.label, tick_label(*value)),
                None => lead.label.clone(),
            };
        }
        let style = style_of(p);
        let frame = if style == ChartStyle::RangeFrame { self.frame_bounds() } else { None };
        if style == ChartStyle::RangeFrame {
            self.y_ticks.clear();
            if let Some((_, _, min, max)) = frame {
                self.y_ticks.push(min);
                if max > min {
                    self.y_ticks.push(max);
                    self.range = (min, max);
                }
            }
        }
        let (lo, hi) = self.range;
        let figure = p.tabular(p.meta());
        let labels: Vec<_> = self.y_ticks.iter().copied().map(tick_label).collect();
        let measure = |s: &str| crate::fonts::measure_cached(figure, s).ceil();
        let end_label = |s: &Series| s.end_label(style);
        let margin_r = self.series.iter().map(|s| measure(&end_label(s)) + 14.0).fold(MARGIN_R, f32::max);
        let margin_l = labels.iter().map(|s| measure(s) + 8.0).fold(26.0, f32::max);
        let plot_w = (self.width - margin_l - margin_r).max(40.0);
        let plot_h = self.height;
        // Keep the full line box of each range label within the plot.
        let pad = if frame.is_some() { (figure.line_height / 2.0).min(plot_h / 2.0) } else { 4.0 };
        let y_of = |v: f32| pad + (1.0 - ((v - lo) / (hi - lo).max(f32::EPSILON)).clamp(0.0, 1.0)) * (plot_h - 2.0 * pad);
        let hair = p.hair.max(0.5);

        let grid = p.spec.border;
        let mut shape = Shape::new();
        if let Some((first, last, min, max)) = frame {
            let step = plot_w / (self.total - 1) as f32;
            if max > min {
                shape = shape.stroke(vec![[0.0, y_of(min)], [0.0, y_of(max)]], hair, grid);
            }
            if last > first {
                shape = shape.stroke(vec![[first as f32 * step, plot_h], [last as f32 * step, plot_h]], hair, grid);
            }
        }
        for &tick in &self.y_ticks {
            let y = y_of(tick).round() + hair / 2.0;
            shape = match style {
                ChartStyle::RangeFrame => {
                    let y = y_of(tick);
                    shape.stroke(vec![[-4.0, y], [0.0, y]], hair, grid)
                }
                ChartStyle::Reticle => dotted(shape, [0.0, y], [plot_w, y], 6.0, 1.0, p.spec.border_strong),
                ChartStyle::Drafting => dotted(shape, [0.0, y], [plot_w, y], 4.0, 1.0, grid),
                _ => shape.stroke(vec![[0.0, y], [plot_w, y]], hair, grid),
            };
        }
        if matches!(style, ChartStyle::Reticle | ChartStyle::Drafting | ChartStyle::Cells) {
            // The grid closes: an upright at every labelled step.
            let n = self.x_labels.len().max(2) - 1;
            for i in 0..=n {
                let x = (plot_w * i as f32 / n as f32).round().min(plot_w - 0.5);
                shape = match style {
                    ChartStyle::Cells => shape.stroke(vec![[x, pad], [x, plot_h - pad]], hair, grid),
                    ChartStyle::Drafting => dotted(shape, [x, pad], [x, plot_h - pad], 6.0, 1.0, grid.alpha(grid.a * 0.55)),
                    _ => dotted(shape, [x, pad], [x, plot_h - pad], 6.0, 1.0, p.spec.border_strong),
                };
            }
        }
        let sw = stroke_width(p);
        // The lead series is drawn last, over the ones it is compared with.
        let mut order: Vec<&Series> = self.series.iter().collect();
        order.sort_by_key(|s| s.lead);
        let mut ends = Vec::new();
        for s in order {
            let points = scale(&s.values, lo, hi, self.total, plot_w, plot_h, pad);
            shape = draw_series(shape, style, &points, if s.lead { sw } else { (sw - 0.5).max(1.0) }, s.color, s.lead);
            if let Some(&[x, y]) = points.iter().rev().find(|p| p[1].is_finite()) {
                if s.values.len() < self.total && style != ChartStyle::RangeFrame {
                    shape = shape.rounded_rect([x - 2.5, y - 2.5, 5.0, 5.0], if p.m.radii.md == 0.0 { 0.0 } else { 2.5 }, s.color);
                }
                ends.push((if style == ChartStyle::RangeFrame { plot_w } else { x }, y, s));
            }
        }
        let lead_end = ends.iter().find(|(_, _, s)| s.lead).map(|&(x, y, _)| [x, y]);
        if let (ChartStyle::Reticle, Some([x, y])) = (style, lead_end) {
                // A crosshair held on the latest reading, and a box round it.
                let line = p.spec.accent.alpha(0.55);
                shape = shape
                    .stroke(vec![[0.0, y], [x - 7.0, y]], hair.max(1.0), line)
                    .stroke(vec![[x, pad], [x, y - 7.0]], hair.max(1.0), line)
                    .stroke(vec![[x, y + 7.0], [x, plot_h - pad]], hair.max(1.0), line)
                    .stroke(vec![[x - 5.0, y - 5.0], [x + 5.0, y - 5.0], [x + 5.0, y + 5.0], [x - 5.0, y + 5.0], [x - 5.0, y - 5.0]], 1.0, p.spec.accent);
        }

        if style == ChartStyle::Drafting && let [a, b, ..] = ends.as_slice() {
            let x = (a.0.max(b.0) - 6.0).max(4.0);
            shape = shape.stroke(vec![[x, a.1], [x, b.1]], hair, p.spec.accent);
            for y in [a.1, b.1] {
                shape = shape.stroke(vec![[x - 5., y], [x + 5., y]], hair, p.spec.accent)
                    .stroke(vec![[x - 3., y + 3.], [x + 3., y - 3.]], 1.25, p.spec.accent);
            }
        }
        let sample = self.inspected.filter(|&i| i < self.total);
        if let Some(i) = sample {
            let x = sample_x(i, self.total, plot_w);
            shape = shape.stroke(vec![[x, pad], [x, plot_h - pad]], hair, p.spec.accent);
            for series in &self.series {
                if let Some(&v) = series.values.get(i).filter(|v| v.is_finite()) {
                    shape = shape.rounded_rect([x - 2.5, y_of(v) - 2.5, 5.0, 5.0], 2.5, series.color);
                }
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
                text(match sample {
                    Some(i) => s.values.get(i).filter(|v| v.is_finite()).map_or_else(|| "–".into(), |v| format!("{v:.3}")),
                    None => end_label(s),
                })
                .key(format!("name-{i}"))
                    .absolute(x + 8.0, top)
                    .font(figure)
                    .color(if s.lead { p.text() } else { p.faint() })
                    .nowrap()
                    .a11y_hidden(),
            );
        }

        if let Some(wire) = self.inspector {
            let area = el().key("inspect").absolute(0.0, 0.0).size(plot_w, plot_h);
            plot = plot.child(wire(area, self.total));
        }
        let mut ticks = el().key("ticks").w(margin_l).h(plot_h);
        for (i, &tick) in self.y_ticks.iter().enumerate() {
            ticks = ticks.child(
                row().key(format!("tick-{i}")).absolute(0.0, y_of(tick) - line / 2.0).w(margin_l - 8.0).justify_end().child(
                    text(labels[i].clone()).font(figure).color(p.faint()).nowrap(),
                ),
            );
        }

        let mut axis = row().key("x-axis").w(plot_w).ml(margin_l).h(line + 4.0);
        for (i, label) in self.x_labels.iter().enumerate() {
            let width = measure(label);
            let center = sample_x(i, self.x_labels.len(), plot_w);
            // Endpoint labels can straddle the rails, using the chart's side margins.
            let x = (center - width / 2.0).clamp(-margin_l, (plot_w + margin_r - width).max(-margin_l));
            axis = axis.child(text(label.clone()).key(format!("x-{i}")).absolute(x, 4.0).font(figure).color(p.faint()).nowrap());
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

    #[test]
    fn steps_hold_both_endpoints_and_switch_at_scrub_boundaries() {
        for pixel in [false, true] {
            assert_eq!(stairs(&[[12., 8.], [32., 2.], [52., 14.]], pixel),
                [[12., 8.], [22., 8.], [22., 2.], [42., 2.], [42., 14.], [52., 14.]]);
        }
    }

    #[test]
    fn scrub_endpoints_and_empty_plot() {
        assert_eq!(sample_index(0., 100., 0), None);
        assert_eq!(sample_index(-1., 100., 7), Some(0));
        assert_eq!(sample_index(50., 100., 7), Some(3));
        assert_eq!(sample_index(110., 100., 7), Some(6));
    }

    #[test]
    fn numeric_guides_are_already_complete() {
        for (label, value) in [("100 ms", 100.), ("5 k/s", 5.)] {
            let guide = Series::new(label, vec![value; 2], Color::BLACK);
            assert_eq!(guide.end_label(ChartStyle::RangeFrame), label);
        }
        let line = Series::new("ms", vec![37.76379, f32::NAN], Color::BLACK);
        assert_eq!(line.end_label(ChartStyle::RangeFrame), "ms  37.8");
    }

    #[test]
    fn fractional_and_wide_ticks() {
        assert_eq!([103.574585, 37.76379].map(tick_label), ["103.6", "37.8"]);
        assert_eq!([0., 0.25, 0.5, 1., -12345.5, 1e-8].map(tick_label), ["0", "0.25", "0.5", "1", "-12345.5", "1e-8"]);
    }
    use crate::theme::{Density, DirectionTheme};

    #[test]
    fn accessible_name_prefers_explicit_copy_then_the_last_observed_lead_value() {
        let p = Paint::themed(DirectionTheme::TufteDataInk, false, Density::Standard, 2.);
        let chart = || LineChart::new("range", 360., 140.)
            .series(Series::new("Baseline", vec![2., 4.], Color::BLACK))
            .series(Series::new("Requests", vec![3., 8.5, f32::NAN], Color::BLACK).lead());
        assert_eq!(chart().build(p).label_ref(), Some("Requests: 8.5"));
        assert_eq!(chart().description("Traffic").build(p).label_ref(), Some("Traffic"));
    }

    #[test]
    fn frame_uses_observations_not_axis_limits_or_missing_slots() {
        let chart = LineChart::new("range", 360.0, 140.0).range(-100.0, 100.0)
            .series(Series::new("a", vec![f32::NAN, 1.2, -2.0, f32::NAN], Color::BLACK))
            .series(Series::new("b", vec![f32::NAN, 7.0, 1.0, 3.0, f32::INFINITY], Color::BLACK))
            .total(10);
        assert_eq!(chart.frame_bounds(), Some((1, 3, -2.0, 7.0)));
        assert_eq!(LineChart::new("empty", 320.0, 120.0).frame_bounds(), None);
    }

    #[test]
    fn range_frame_labels_center_on_axis_endpoints() {
        let p = Paint::themed(DirectionTheme::TufteDataInk, false, Density::Standard, 1.25);
        let mut rt = rune::Runtime::new(p, |&p, _| {
            LineChart::new("trace", 320., 110.)
                .series(Series::new("Sales", vec![210., 450., 738.7], p.text()))
                .x_labels(&["Jan", "Feb", "Mar"]).build(p)
        }, (320., 150.), rune::Env::new(false, 1.25));
        rt.frame(0.);
        let rect = |key: &str| rt.presented(key).unwrap().0;
        let [x, y, w, h] = rect("lines");
        for (key, end) in [("x-0", x), ("x-2", x + w)] {
            let [left, _, width, _] = rect(key);
            assert!((left + width / 2. - end).abs() <= 1.);
        }
        let pad = p.meta().line_height / 2.;
        for (key, end) in [("tick-0", y + h - pad), ("tick-1", y + pad)] {
            let [_, top, _, height] = rect(key);
            assert!((top + height / 2. - end).abs() <= 1.);
        }
    }

    #[test]
    fn month_labels_center_on_every_sample() {
        for &theme in DirectionTheme::VANGUARD {
            let p = Paint::themed(theme, true, Density::Standard, 2.);
            for (width, labels) in [
                (306., ["J", "F", "M", "A", "M", "J", "J", "A"]),
                (620., ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]),
            ] {
                let mut rt = rune::Runtime::new((p, width, labels), |&(p, width, labels), _| {
                    LineChart::new("trace", width, 110.)
                        .series(Series::new("Spend", vec![1.; 8], p.accent()).lead())
                        .y_ticks(&[0., 800.]).x_labels(&labels).build(p)
                }, (width, 150.), rune::Env::new(true, 2.));
                rt.frame(0.);
                let [x, _, w, _] = rt.presented("lines").unwrap().0;
                for i in 0..8 {
                    let [left, _, size, _] = rt.presented(&format!("x-{i}")).unwrap().0;
                    let delta = left + size / 2. - (x + w * i as f32 / 7.);
                    assert!(delta.abs() <= 0.5, "{theme:?} {width} x-{i}: {delta}");
                }
            }
        }
    }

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
    fn missing_samples_keep_their_time_slots() {
        let data = [0., f32::NAN, f32::INFINITY, 1.];
        let pts = scale(&data, 0., 1., 4, 90., 30., 0.);
        assert_eq!(pts[0], [0., 30.]);
        assert!(pts[1][1].is_nan() && pts[2][1].is_nan());
        assert_eq!(pts[3], [90., 0.]);
    }

    #[test]
    fn a_series_maps_onto_its_plot() {
        let pts = scale(&[0.0, 10.0], 0.0, 10.0, 2, 100.0, 50.0, 5.0);
        assert_eq!(pts[0], [0.0, 45.0]);
        assert_eq!(pts[1], [100.0, 5.0]);
    }
}
