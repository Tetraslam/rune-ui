use crate::{Result, tape::*};
use rune::{
    FramePixels,
    tooling::headless::{HeadlessStepper, HeadlessStepperConfig, PassTimings, RgbaFrame},
};
pub mod gallery;
pub mod shader;
use std::{fs, path::Path};
pub mod pixels;
type Stepper<S> = HeadlessStepper<S>;
fn config<S: Demo>(a: Appearance, c: Case, fps: usize) -> HeadlessStepperConfig {
    scene_config(a, c.scene::<S>(), fps)
}
fn scene_config(a: Appearance, scene: &str, fps: usize) -> HeadlessStepperConfig {
    HeadlessStepperConfig::default()
        .scene(scene)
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
        let cfg = config::<S>(a, c, fps).gpu_timestamps(timing);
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

pub fn check_cold_budget(cold_ms: &PassTimings, budget_cold_ms: f64) -> Result {
    let p = cold_ms;
    let cpu = p.total_cpu_ms();
    let limit = budget_cold_ms;
    // Rune update includes layout and paint. Compare exclusive costs.
    let stages = [
        ("update", (p.update_ms - p.layout_ms - p.paint_ms).max(0.)),
        ("layout", p.layout_ms),
        ("paint", p.paint_ms),
        ("encode", p.encode_ms),
    ];
    let (stage, ms) = stages
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or("no CPU stages")?;
    if !limit.is_finite()
        || limit <= 0.
        || cpu >= limit
        || p.gpu_ms
            .is_none_or(|g| !g.is_finite() || g < 0. || g >= limit)
    {
        let gpu = p
            .gpu_ms
            .map_or_else(|| "unavailable".into(), |g| format!("{g:.2}ms"));
        return Err(format!(
            "[COLD_START_STALL] CPU {cpu:.2}ms ({stage}={ms:.2}ms), GPU {gpu}; both must be < {limit}ms"
        ));
    }
    Ok(())
}
fn check_instances(peak: u32) -> Result {
    if peak > 24_000 {
        return Err(format!("[INSTANCE_CEILING] instances_peak={peak} > 24000"));
    }
    Ok(())
}

pub fn perf_with_cold_budget<S: Demo>(
    cases: &[Case],
    o: &crate::Options,
    budget_cold_ms: Option<f64>,
) -> Result {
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
        instances = instances.max(cold.instance_count);
        first.get_or_insert(cold);
        // A layout callback may change the virtual viewport on the next frame.
        // Prime the final geometry as well, never consuming a scripted action.
        let start = if o.cmd == "bench" {
            c.tape[0].0.clamp(1, 5)
        } else {
            1
        };
        for t in 1..start {
            instances = instances.max(step(s, c, t, 120)?.instance_count);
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
    let cold = first.ok_or("no scenes")?;
    let first = cold.total_cpu_ms();
    let count = samples[0].len();
    let gpu_frames = samples[1].len();
    let mut fields = vec![format!(
        r#""frames":{count},"gpu_frames":{gpu_frames},"runs":{},"first_frame_ms":{first},"rebuilds":{rebuilds},"relayouts":{relayouts},"instances_peak":{instances}"#,
        o.runs
    )];
    for (name, value) in [
        ("cpu", Some(first)),
        ("gpu", cold.gpu_ms),
        ("update", Some(cold.update_ms)),
        ("layout", Some(cold.layout_ms)),
        ("paint", Some(cold.paint_ms)),
        ("encode", Some(cold.encode_ms)),
    ] {
        let ms = value
            .filter(|v| v.is_finite())
            .map_or_else(|| "null".into(), |v| v.to_string());
        fields.push(format!(r#""cold_{name}_ms":{ms}"#));
    }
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
            eprintln!("[WARM_P99_BUDGET] {name} p99 >= {limit}ms or timing incomplete");
        }
    }
    println!("LAB_JSON {{{}}}", fields.join(","));
    check_instances(instances)?;
    if let Some(limit) = budget_cold_ms {
        check_cold_budget(&cold, limit)?;
    }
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
    let mut s = S::app(S::spec()).headless_stepper(config::<S>(o.a, c, 120))?;
    let mut count = 0;
    let mut errors = vec![];
    for t in 0..=c.end() {
        step(&mut s, c, t, 120)?;
        // Enter and Escape can unmount the initial overlay before the first sample.
        if !(t == 4 && matches!(c.tape[0].1, Action::Enter | Action::Escape))
            && ![c.tape[0].0 + 1, c.tape[0].0 + 10, 54, c.end()].contains(&t)
        {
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
    let cfg = config::<S>(o.a, c, fps);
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
    fn cold_gate_attributes_nested_cpu_and_requires_gpu() {
        let mut p = PassTimings {
            update_ms: 30.,
            paint_ms: 26.1,
            encode_ms: 4.2,
            gpu_ms: Some(3.),
            ..Default::default()
        };
        let error = check_cold_budget(&p, 25.).unwrap_err();
        assert!(error.contains("[COLD_START_STALL]") && error.contains("paint=26.10"));
        p.update_ms = 2.;
        p.paint_ms = 1.;
        assert!(check_cold_budget(&p, 25.).is_ok());
        for gpu in [None, Some(25.), Some(f64::NAN)] {
            p.gpu_ms = gpu;
            assert!(check_cold_budget(&p, 25.).is_err());
        }
        assert!(check_instances(24000).is_ok());
        assert!(check_instances(24001).is_err());
    }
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
