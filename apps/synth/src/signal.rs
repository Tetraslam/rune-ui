use super::*;
use rune::{Color, Shape, canvas, el};
use rune_ui::{
    audio_controls::LevelMeter,
    color::{mix_srgb, srgb},
};
use std::f32::consts::TAU;

const ROOT: f32 = 110.;
fn quality(res: f32) -> f32 {
    0.54 * 16_f32.powf(res / 100.)
}
fn gain(drive: f32) -> f32 {
    10_f32.powf(drive * 0.09 / 20.)
}
// Real and imaginary components of the denominator of H(jw).
fn poles(r: f32, q: f32) -> (f32, f32) {
    (1. - r * r, r / q)
}
// Plot the filter relative to DC. Drive belongs to the downstream saturator.
fn response(freq: f32, cut: f32, res: f32) -> f32 {
    let (a, b) = poles(freq / cut, quality(res));
    -10. * (a * a + b * b).log10()
}
// Band-limit to the smaller of audio Nyquist and the displayed sample budget.
// Lanczos sigma rounds a discontinuity without oscillations on the ramp.
fn oscillator(wave: usize, samples_per_period: usize) -> Vec<f32> {
    let limit = (samples_per_period / 2).min((24000. / ROOT) as usize);
    (1..=if wave == 3 { 1 } else { limit })
        .map(|n| {
            let k = n as f32;
            let x = TAU * 0.5 * k / (limit + 1) as f32;
            let amplitude = match wave {
                0 => -4. / (TAU * k),
                1 if n % 2 == 1 => 8. / (TAU * k),
                2 if n % 2 == 1 => 32. * (k * TAU / 4.).sin() / (TAU * k).powi(2),
                3 => 1.,
                _ => 0.,
            };
            amplitude * x.sin() / x
        })
        .collect()
}
// Solve the steady-state two-pole response per partial (including phase).
// Rotate the phasor instead of calling sin and cos for every harmonic.
fn trace(partials: &[f32], phase: f32, cut: f32, res: f32, drive: f32, env: f32) -> f32 {
    let phase = phase.rem_euclid(1.);
    let cutoff = cut * 2_f32.powf(env * 0.02 * (1. - phase));
    let q = quality(res);
    let (sin, cos) = (phase * TAU).sin_cos();
    let (mut s, mut c) = (sin, cos);
    let mut y = 0.;
    for (i, &amp) in partials.iter().enumerate() {
        let (a, b) = poles((i + 1) as f32 * ROOT / cutoff, q);
        y += amp * (a * s - b * c) / (a * a + b * b);
        (s, c) = (s * cos + c * sin, c * cos - s * sin);
    }
    (y * gain(drive)).tanh()
}
pub fn signal_color(p: Paint) -> Color {
    match p.theme {
        DirectionTheme::BraunFunctionalism => srgb(if p.dark() { 0xff773e } else { 0xe3480d }),
        DirectionTheme::EvangelionNerv => srgb(0xff751d),
        DirectionTheme::RetroClassicMac => p.text(),
        DirectionTheme::HardwareSpecimen => srgb(if p.dark() { 0x70ffc0 } else { 0x01785e }),
        _ => p.accent_fill(),
    }
}
// Keep the original samples for measurement, but send only chords whose
// vertical error stays below a tenth of a point to the stroke tessellator.
fn chords(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut start = points[0];
    let mut result = vec![start];
    let (mut low, mut high) = (f32::NEG_INFINITY, f32::INFINITY);
    for (i, &[x, y]) in points.iter().enumerate().skip(1) {
        let slope = (y - start[1]) / (x - start[0]);
        if slope < low || slope > high {
            start = points[i - 1];
            result.push(start);
            low = f32::NEG_INFINITY;
            high = f32::INFINITY;
        }
        let dx = x - start[0];
        low = low.max((y - start[1] - 0.1) / dx);
        high = high.min((y - start[1] + 0.1) / dx);
    }
    result.push(points[points.len() - 1]);
    result
}
pub fn screen(s: &Synth, p: Paint, scope: bool, w: f32, h: f32) -> El {
    let [cut, res, drive, env, _, _] = s.knobs.map(|k| k.value());
    let ink = p.text();
    let led = signal_color(p);
    let mut shape = Shape::new();
    let divisions = if scope { 8 } else { 12 };
    for i in 1..divisions {
        let y = i as f32 * h / divisions as f32;
        let zero = i == if scope { 4 } else { 5 };
        shape = shape.stroke(
            vec![[0., y], [w, y]],
            if zero { 1.2 } else { 0.7 },
            ink.alpha(if zero { 0.42 } else { 0.17 }),
        );
    }
    for i in 1..if scope { 16 } else { 27 } {
        let x = if scope {
            i as f32 / 16.
        } else {
            ((i / 9) as f32 + ((i % 9 + 1) as f32).log10()) / 3.
        } * w;
        shape = shape.stroke(vec![[x, 0.], [x, h]], 0.7, ink.alpha(0.17));
    }
    // Sample both periods on the same phase grid, including both edges.
    let count = ((w * 2.) as usize).max(4).next_multiple_of(4);
    let mut points: Vec<[f32; 2]> = Vec::with_capacity(count + 1);
    let partials = if scope {
        oscillator(s.wave, count / 2)
    } else {
        Vec::new()
    };
    for i in 0..=count {
        let t = i as f32 / count as f32;
        if scope && i >= count / 2 {
            points.push([w * t, points[i - count / 2][1]]);
            continue;
        }
        let y = if scope {
            0.5 - 0.42 * trace(&partials, 0.5 + 2. * t, cut, res, drive, env)
        } else {
            (30. - response(20. * 1000_f32.powf(t), cut, res)) / 72.
        };
        points.push([w * t, h * y.clamp(0.01, 0.99)]);
    }
    let marker = if !scope {
        let x = w * (cut / 20.).log10() / 3.;
        Some((x, points[(x / w * count as f32) as usize][1]))
    } else {
        None
    };
    let points = chords(&points);
    if let Some((x, y)) = marker {
        let mut fill = points.clone();
        fill.extend([[w, h], [0., h]]);
        shape = shape
            .fill(fill, led.alpha(0.09))
            .stroke(vec![[x, 0.], [x, h]], 1., led.alpha(0.75))
            .fill(
                (0..24)
                    .map(|i| {
                        let t = i as f32 * TAU / 24.;
                        [x + 4.5 * t.cos(), y + 4.5 * t.sin()]
                    })
                    .collect::<Vec<_>>(),
                led,
            );
    }
    if p.dark() {
        shape = shape.stroke(points.clone(), 6., led.alpha(0.12));
    }
    let mut well = el()
        .size(w, h)
        .fill(mix_srgb(
            p.spec.bg_panel,
            Color::BLACK,
            if p.dark() { 0.28 } else { 0.04 },
        ))
        .child(
            canvas(shape.stroke(points, 2., led).view_box(w, h))
                .size(w, h)
                .inert()
                .a11y_hidden(),
        );
    well = if p.theme == DirectionTheme::RetroWin95 {
        well.border_sides([2., 0., 0., 2.], srgb(0x555555)).child(
            el().absolute(0., 0.)
                .size(w, h)
                .border_sides([0., 2., 2., 0.], Color::WHITE)
                .inert(),
        )
    } else {
        well.border(1., ink.alpha(0.4))
    };
    well.inert().a11y_hidden()
}
pub fn meter(s: &Synth, p: Paint, height: f32) -> El {
    if s.next.is_none() {
        return LevelMeter::stereo("out", -60., -60.)
            .height(height)
            .build(p);
    }
    let pan = s.knobs[4].value() / 100.;
    let levels = |i: usize| {
        let mut v = 0.;
        for j in 0..4 {
            if s.audible(j) {
                v += s.grid().velocity(j, i).unwrap_or(0) as f32 * [0.18, 0.15, 0.13, 0.12][j];
            }
        }
        v
    };
    // Hold for the previous two beats, wrapping at the loop seam.
    let peak = (0..8)
        .map(|age| levels((s.step + 16 - age) % 16))
        .fold(0., f32::max);
    let db = |v: f32, side: f32| 20. * (v * (1. + pan * side).sqrt()).max(0.001).log10();
    let now = levels(s.step);
    LevelMeter::stereo("out", db(now, -1.), db(now, 1.))
        .height(height)
        .peaks(db(peak, -1.), db(peak, 1.))
        .build(p)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chords_preserve_ramps_and_transients() {
        let samples: Vec<_> = (0..=1000)
            .map(|i| {
                let x = i as f32 / 2.;
                [x, if i == 500 { 80. } else { (x / 32.).sin() * 20. }]
            })
            .collect();
        let line = chords(&samples);
        assert!(line.len() < 100);
        for pair in line.windows(2) {
            let [[a, b], [c, d]] = [pair[0], pair[1]];
            for &[x, y] in &samples[(a * 2.) as usize..=(c * 2.) as usize] {
                assert!((b + (x - a) * (d - b) / (c - a) - y).abs() <= 0.101);
            }
        }
    }
    #[test]
    fn knee_follows_cutoff_and_peak_follows_resonance() {
        let db = response;
        assert_eq!(db(0., 1800., 42.), 0.);
        assert!(db(20., 1800., 42.).abs() < 0.001);
        assert!(db(2000., 2000., 90.) > db(2000., 2000., 42.) + 10.);
        assert!(db(2000., 2000., 42.) > db(2000., 200., 42.) + 40.);
        assert!((db(10000., 200., 0.) - db(20000., 200., 0.) - 12.).abs() < 0.1);
    }
    #[test]
    fn saw_edge_rings_then_settles() {
        let saw = oscillator(0, 440);
        let step = |periods: f32, res| trace(&saw, periods * ROOT / 5600., 5600., res, 24., 0.);
        let swing = |n: f32, res| step(n, res) - step(n + 0.5, res);
        assert!(swing(1., 86.) > 0.8);
        assert!(swing(1., 86.) > 6. * swing(1., 42.));
        assert!(swing(8., 86.).abs() < 0.05);
    }
    #[test]
    fn bounded_two_cycle_scope() {
        for wave in 0..4 {
            let partials = oscillator(wave, 440);
            for cut in [80., 1800., 14000.] {
                for env in [-100., 0., 100.] {
                    for i in 0..100 {
                        let phase = i as f32 / 100.;
                        let sample = |t| trace(&partials, t, cut, 86., 100., env);
                        assert!(sample(phase).abs() <= 1.);
                        assert!((sample(phase) - sample(phase + 1.)).abs() < 0.001);
                    }
                }
            }
        }
    }
}
