use crate::{Result, tape::*};
use rune::{
    FramePixels,
    tooling::headless::{HeadlessStepper, HeadlessStepperConfig, PassTimings, RgbaFrame},
};
pub mod gallery;
pub mod shader;
use std::{fs, path::Path};
mod pixels;
type Stepper<S> = HeadlessStepper<S>;
fn config(a: Appearance, c: Case, fps: usize) -> HeadlessStepperConfig {
    HeadlessStepperConfig::default()
        .scene(c.scene())
        .size(a.size.0, a.size.1)
        .scale(a.scale)
        .dark(a.dark)
        .fps(fps as f64)
        .settle_passes(0)
}
fn step<S: Demo>(s: &mut Stepper<S>, c: Case, tick: usize, fps: usize) -> Result<PassTimings> {
    for a in c.actions(tick, fps) {
        dispatch(s.runtime_mut(), a).map_err(|e| format!("{} @{tick}: {e}", c.name))?
    }
    s.step_frame()
}
fn sequence<S: Demo>(
    a: Appearance,
    cases: &[Case],
    fps: usize,
    timing: bool,
    mut run: impl FnMut(&mut Stepper<S>, Case) -> Result,
) -> Result {
    let mut gpu = None;
    for &c in cases {
        let cfg = config(a, c, fps).gpu_timestamps(timing);
        let mut s = match gpu.take() {
            Some(g) => S::app(S::spec()).headless_stepper_with_gpu(g, cfg)?,
            None => S::app(S::spec()).headless_stepper(cfg)?,
        };
        gpu = Some(s.gpu().clone());
        run(&mut s, c)?;
        s.finish()?;
    }
    Ok(())
}
fn save(path: &Path, width: usize, bytes: Vec<u8>) -> Result {
    let frame = FramePixels {
        width: width as u32,
        height: (bytes.len() / 4 / width) as u32,
        scale: 1.,
        rgba: bytes.into(),
    };
    let png = frame.to_png().ok_or("invalid PNG dimensions")?;
    fs::write(path, png).map_err(|e| format!("{}: {e}", path.display()))
}
fn percentiles(times: &mut [f64]) -> Option<[f64; 3]> {
    if times.is_empty() || times.iter().any(|x| !x.is_finite() || *x < 0.) {
        return None;
    }
    times.sort_by(f64::total_cmp);
    Some([50usize, 95, 99].map(|p| times[(p * times.len()).div_ceil(100) - 1]))
}

pub fn perf<S: Demo>(cases: &[Case], o: &crate::Options) -> Result {
    let (mut rebuilds, mut relayouts, mut instances) = (0, 0, 0);
    let mut first = None;
    let mut samples: [Vec<f64>; 6] = Default::default();
    let cases = cases.repeat(o.runs);
    sequence::<S>(o.a, &cases, 120, true, |s, c| {
        if first.is_none() {
            let info = s.gpu().adapter.get_info();
            println!("adapter={} {:?}", info.name, info.backend);
            if o.cmd == "bench"
                && (format!("{:?}", info.backend) != "Vulkan"
                    || format!("{:?}", info.device_type) == "Cpu")
            {
                return Err("bench requires hardware Vulkan".into());
            }
        }
        // Mount each scene and prime pipelines and glyphs before its first input.
        let cold = step(s, c, 0, 120)?;
        first.get_or_insert(cold.total_cpu_ms());
        // A layout callback may change the virtual viewport on the next frame.
        // Prime the final geometry as well, never consuming a scripted action.
        let start = if o.cmd == "bench" {
            c.tape[0].0.clamp(1, 5)
        } else {
            1
        };
        for t in 1..start {
            step(s, c, t, 120)?;
        }
        let before = (s.runtime().stats.rebuilds, s.runtime().stats.relayouts);
        let mut peak = (0., 0);
        for t in start..=c.end() {
            let p = step(s, c, t, 120)?;
            instances = instances.max(p.instance_count);
            if p.total_cpu_ms() > peak.0 {
                peak = (p.total_cpu_ms(), t);
            }
            for (stage, ms) in samples.iter_mut().zip([
                Some(p.total_cpu_ms()),
                p.gpu_ms,
                Some(p.update_ms),
                Some(p.layout_ms),
                Some(p.paint_ms),
                Some(p.encode_ms),
            ]) {
                stage.extend(ms);
            }
        }
        println!("{} peak CPU {:.3}ms @{}", c.name, peak.0, peak.1);
        rebuilds += s.runtime().stats.rebuilds - before.0;
        relayouts += s.runtime().stats.relayouts - before.1;
        Ok(())
    })?;
    let first = first.ok_or("no scenes")?;
    let count = samples[0].len();
    let gpu_frames = samples[1].len();
    let mut fields = vec![format!(
        r#""frames":{count},"gpu_frames":{gpu_frames},"runs":{},"first_frame_ms":{first},"rebuilds":{rebuilds},"relayouts":{relayouts},"instances_peak":{instances}"#,
        o.runs
    )];
    println!("first-frame CPU {first:.3} ms");
    let mut failed = false;
    for (name, times) in ["cpu", "gpu", "update", "layout", "paint", "encode"]
        .into_iter()
        .zip(&mut samples)
    {
        let values = percentiles(times);
        if let Some([mid, high, tail]) = values {
            let misses = |hz: f64| times.iter().filter(|&&v| v > 1000. / hz).count();
            println!(
                "{name} n={} p50={mid:.3} p95={high:.3} p99={tail:.3} max={:.3} ms misses 8.33ms={} 16.67ms={}",
                times.len(),
                times[times.len() - 1],
                misses(120.),
                misses(60.)
            );
        } else {
            println!("{name}: unavailable");
        }
        for (i, p) in [50, 95, 99].into_iter().enumerate() {
            let value = values.map_or_else(|| "null".into(), |v| v[i].to_string());
            fields.push(format!(r#""{name}_p{p}_ms":{value}"#));
        }
        if let Some(limit) = o.budget
            && (times.len() != count || values.is_none_or(|v| v[2] >= limit))
        {
            failed = true;
            eprintln!("{name} p99 >= {limit}ms or timing incomplete");
        }
    }
    println!("LAB_JSON {{{}}}", fields.join(","));
    if failed {
        return Err("frame budget failed".into());
    }
    Ok(())
}
pub fn capture<S: Demo>(c: Case, o: &crate::Options, many: bool) -> Result {
    let mut path = o.out.clone().ok_or("missing --out")?;
    let key = o.key.as_deref().unwrap_or(c.roi);
    if o.cmd == "filmstrip" {
        if many {
            path = path.with_file_name(format!(
                "{}-{}.png",
                path.file_stem()
                    .ok_or("missing filename")?
                    .to_string_lossy(),
                c.name
            ))
        }
        return strip::<S>(c, o, key, &path);
    }
    if many {
        path = path.join(c.name)
    }
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    let mut s = S::app(S::spec()).headless_stepper(config(o.a, c, 120))?;
    let mut count = 0;
    let mut errors = vec![];
    for t in 0..=c.end() {
        step(&mut s, c, t, 120)?;
        if ![c.tape[0].0 + 1, c.tape[0].0 + 10, 54, c.end()].contains(&t) {
            continue;
        }
        if let Some(rect) = pixels::resolve(s.runtime(), key)? {
            let dir = path.join(format!("tick-{t}"));
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let frame = s.read_rgba_buffer()?;
            let result = pixels::inspect(&s, c, t, &frame, &[(key, rect)], &dir, o);
            save(&dir.join("context.png"), frame.width as usize, frame.bytes)?;
            count += 1;
            if let Err(e) = result {
                errors.push(format!("@{t} {key}: {e}"))
            }
        }
    }
    s.finish()?;
    if count == 0 {
        return Err(format!("missing selector {key}"));
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}
fn strip<S: Demo>(c: Case, o: &crate::Options, key: &str, path: &Path) -> Result {
    let fps = o.fps;
    let end = (c.end() * fps).div_ceil(120);
    let n = o.frames;
    if n < 2 || n > end + 1 {
        return Err(format!("choose 2..={} frames", end + 1));
    }
    // Measure every presented frame (including unsampled peaks), then replay on
    // the same GPU, retaining only the last tile for the signed difference.
    let cfg = config(o.a, c, fps);
    let mut s = S::app(S::spec()).headless_stepper(cfg.clone())?;
    let mut roi = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for t in 0..=end {
        step(&mut s, c, t, fps)?;
        if let Some([x, y, w, h]) = pixels::resolve(s.runtime(), key)? {
            roi = [
                roi[0].min(x),
                roi[1].min(y),
                roi[2].max(x + w),
                roi[3].max(y + h),
            ]
        }
    }
    let [x, y, r, b] = roi;
    if !x.is_finite() {
        return Err(format!("missing selector {key}"));
    }
    let bounds = pixels::crop(
        [x, y, r - x, b - y],
        &s.read_rgba_buffer()?,
        o.pad as f32,
        o.a.scale,
    )?;
    let gpu = s.gpu().clone();
    s.finish()?;
    let [l, top, r, b] = bounds;
    let (w, h) = (r - l, b - top);
    let cols = n.min(4);
    let width = w * cols;
    let height = h * n.div_ceil(cols) * (1 + usize::from(o.diff));
    if width * height > 128 * 1024 * 1024 {
        return Err("sheet exceeds 512 MiB; reduce --frames or --crop".into());
    }
    let mut sheet = vec![0; 4 * width * height];
    let mut prev = vec![0; 4 * w * h];
    let mut i = 0;
    let mut stamps = String::from("tile,tick,seconds,x,y,width,height\n");
    let mut s = S::app(S::spec()).headless_stepper_with_gpu(gpu, cfg)?;
    for t in 0..=end {
        step(&mut s, c, t, fps)?;
        if t != i * end / (n - 1) {
            continue;
        }
        let frame = s.read_rgba_buffer()?;
        let seconds = t as f64 / fps as f64;
        stamps.push_str(&format!("{i},{t},{seconds:.6},{l},{top},{w},{h}\n"));
        println!("{} tile={i} tick={t} t={seconds:.6}s", c.name);
        for y in 0..h {
            let src = ((top + y) * frame.width as usize + l) * 4;
            let dst = ((i / cols * h + y) * width + i % cols * w) * 4;
            let row = &frame.bytes[src..src + w * 4];
            sheet[dst..dst + w * 4].copy_from_slice(row);
            if o.diff {
                let d = dst + 2 * width * height;
                for (j, &v) in row.iter().enumerate() {
                    let last = &mut prev[y * w * 4 + j];
                    sheet[d + j] = if j % 4 == 3 {
                        255
                    } else if i == 0 {
                        128
                    } else {
                        (128 + i16::from(v) - i16::from(*last)).clamp(0, 255) as u8
                    };
                    *last = v;
                }
            }
        }
        i += 1;
    }
    s.finish()?;
    save(path, width, sheet)?;
    fs::write(path.with_extension("csv"), stamps).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_rank_rejects_invalid_timings_and_preserves_the_tail() {
        assert_eq!(percentiles(&mut []), None);
        assert_eq!(percentiles(&mut [1., f64::NAN]), None);
        assert_eq!(percentiles(&mut [-1.]), None);
        let mut times = (1..=100).rev().map(f64::from).collect::<Vec<_>>();
        assert_eq!(percentiles(&mut times), Some([50., 95., 99.]));
        assert_eq!(percentiles(&mut [8.33]), Some([8.33; 3]));
    }
}
