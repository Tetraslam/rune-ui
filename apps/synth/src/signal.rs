use super::*;
use rune::{Shape, canvas};
use rune_ui::{audio_controls::LevelMeter, color::srgb};
use std::f32::consts::TAU;

// Two-pole low-pass magnitude, plotted against a three-decade frequency axis.
fn response(freq: f32, cut: f32, res: f32, drive: f32) -> f32 {
    let r = freq / cut;
    let q = 0.54 * 16_f32.powf(res / 100.);
    drive * 0.09 - 10. * ((1. - r * r).powi(2) + (r / q).powi(2)).log10()
}
// Truncate the Fourier series before Nyquist. Four samples per pixel below
// also smooth the corners introduced by the saturator.
fn trace(wave: usize, phase: f32, cut: f32, drive: f32, env: f32) -> f32 {
    let cutoff = cut * 2_f32.powf(env * 0.02 * (1. - phase.fract()));
    let mut y = 0.;
    for n in 1..=48 {
        let k = n as f32;
        let a = match wave {
            0 => -0.637 / k,
            1 if n % 2 == 1 => 1.273 / k,
            2 if n % 2 == 1 => 0.811 * (k * TAU / 4.).sin() / k.powi(2),
            3 if n == 1 => 1.,
            _ => continue,
        };
        let r = k * 110. / cutoff;
        y += a * (phase * TAU * k - 2. * r.atan()).sin() / (1. + r * r);
    }
    (y * (1. + drive * 0.026)).tanh()
}
pub fn screen(s: &Synth, p: Paint, scope: bool, w: f32, h: f32) -> El {
    let [cut, res, drive, env, _, _] = s.knobs.map(|k| k.value());
    let ink = p.text();
    let led = match p.theme {
        DirectionTheme::BraunFunctionalism => srgb(if p.dark() { 0xff773e } else { 0xe3480d }),
        DirectionTheme::HardwareSpecimen => srgb(if p.dark() { 0x70ffc0 } else { 0x01785e }),
        _ => p.accent_fill(),
    };
    let mut shape = Shape::new();
    for i in 0..=8 {
        let y = i as f32 * h / 8.;
        shape = shape.stroke(
            vec![[0., y], [w, y]],
            if i == 4 { 1.2 } else { 0.7 },
            ink.alpha(0.19),
        );
    }
    for i in 0..=if scope { 16 } else { 27 } {
        let x = if scope {
            i as f32 / 16.
        } else {
            ((i / 9) as f32 + ((i % 9 + 1) as f32).log10()) / 3.
        } * w;
        shape = shape.stroke(vec![[x, 0.], [x, h]], 0.7, ink.alpha(0.17));
    }
    let mut points = vec![];
    let count = (w * 1.5) as usize;
    for i in 0..=count {
        let t = i as f32 / count as f32;
        let y = if scope {
            0.5 - 0.42
                * (0..4)
                    .map(|j| {
                        trace(
                            s.wave,
                            2. * (t + j as f32 / (4. * count as f32)),
                            cut,
                            drive,
                            env,
                        )
                    })
                    .sum::<f32>()
                / 4.
        } else {
            (24. - response(20. * 1000_f32.powf(t), cut, res, drive)) / 72.
        };
        points.push([w * t, h * y.clamp(0.01, 0.99)]);
    }
    if !scope {
        let x = w * (cut / 20.).log10() / 3.;
        let y = points[(x / w * count as f32) as usize][1];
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
    canvas(shape.stroke(points, 2.1, led).view_box(w, h))
        .size(w, h)
        .inert()
        .a11y_hidden()
}
pub fn meter(s: &Synth, p: Paint) -> El {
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
        .peaks(db(peak, -1.), db(peak, 1.))
        .build(p)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn knee_follows_cutoff_and_peak_follows_resonance() {
        let db = |f, c, q| response(f, c, q, 0.);
        assert!(db(2000., 2000., 90.) > db(2000., 2000., 42.) + 10.);
        assert!(db(2000., 2000., 42.) > db(2000., 200., 42.) + 40.);
        assert!((db(10000., 200., 0.) - db(20000., 200., 0.) - 12.).abs() < 0.1);
    }
    #[test]
    fn bounded_two_cycle_scope() {
        for wave in 0..4 {
            for cut in [80., 1800., 14000.] {
                for env in [-100., 0., 100.] {
                    for i in 0..100 {
                        let phase = i as f32 / 100.;
                        let sample = |t| trace(wave, t, cut, 100., env);
                        assert!(sample(phase).abs() <= 1.);
                        assert!((sample(phase) - sample(phase + 1.)).abs() < 0.001);
                    }
                }
            }
        }
    }
}
