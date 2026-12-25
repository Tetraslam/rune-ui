use crate::{Result, tape::*};
use rune::{
    FramePixels,
    tooling::headless::{HeadlessStepper, HeadlessStepperConfig, PassTimings, RgbaFrame},
};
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
fn report(name: &str, mut times: Vec<f64>) -> Option<f64> {
    if times.is_empty() {
        println!("{name}: unavailable");
        return None;
    }
    times.sort_by(f64::total_cmp);
    let n = times.len();
    let at = |p: usize| times[(p * n).div_ceil(100) - 1];
    let misses = |hz: f64| times.iter().filter(|&&v| v > 1000. / hz).count();
    println!(
        "{name} n={n} p50={:.3} p95={:.3} p99={:.3} max={:.3} ms misses 8.33ms={} 16.67ms={}",
        at(50),
        at(95),
        at(99),
        at(100),
        misses(120.),
        misses(60.)
    );
    Some(at(99))
}
pub fn perf<S: Demo>(cases: &[Case], o: &crate::Options) -> Result {
    let (mut rebuilds, mut relayouts, mut instances) = (0, 0, 0);
    let mut cold = vec![];
    let mut gpu = vec![];
    let mut cpu = vec![];
    let mut stages: [Vec<f64>; 4] = Default::default();
    let cases = cases.repeat(o.runs);
    sequence::<S>(o.a, &cases, 120, true, |s, c| {
        for t in 0..=c.end() {
            let p = step(s, c, t, 120)?;
            instances = instances.max(p.instance_count);
            if t == 0 {
                cold.push(p.total_cpu_ms());
                continue;
            }
            cpu.push(p.total_cpu_ms());
            gpu.extend(p.gpu_ms);
            for (stage, ms) in
                stages
                    .iter_mut()
                    .zip([p.update_ms, p.layout_ms, p.paint_ms, p.encode_ms])
            {
                stage.push(ms)
            }
        }
        rebuilds += s.runtime().stats.rebuilds;
        relayouts += s.runtime().stats.relayouts;
        Ok(())
    })?;
    report("first-frame CPU", cold);
    let count = cpu.len();
    let cpu = report("CPU", cpu).ok_or("no CPU samples")?;
    let gpu = report("GPU", gpu);
    for (name, times) in ["update", "layout", "paint", "encode"]
        .into_iter()
        .zip(stages)
    {
        report(name, times);
    }
    let gpu_json = gpu.map_or("null".into(), |x| x.to_string());
    println!(
        r#"LAB_JSON {{"frames":{count},"cpu_p99_ms":{cpu},"gpu_p99_ms":{gpu_json},"rebuilds":{rebuilds},"relayouts":{relayouts},"instances_peak":{instances}}}"#
    );
    if let Some(limit) = o.budget
        && (cpu > limit || gpu.is_none_or(|v| v > limit))
    {
        return Err(format!(
            "p99 budget {limit}ms exceeded or unproven (CPU={cpu}, GPU={gpu_json})"
        ));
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
