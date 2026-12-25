use crate::{Result, tape::*};
use rune::{
    FramePixels,
    tooling::headless::{HeadlessStepper, HeadlessStepperConfig, PassTimings, RgbaFrame},
};
use rune_ui_showcase::{App, app};
use std::{fs, path::Path};
mod pixels;
type Stepper = HeadlessStepper<App>;
fn config(fps: usize) -> HeadlessStepperConfig {
    HeadlessStepperConfig::default()
        .scene("view")
        .size(SIZE.0, SIZE.1)
        .scale(SCALE)
        .dark(App::default().is_dark())
        .fps(fps as f64)
        .settle_passes(0)
}
fn step(s: &mut Stepper, c: Case, tick: usize, fps: usize) -> Result<PassTimings> {
    for a in c.actions(tick, fps) {
        dispatch(s.runtime_mut(), a).map_err(|e| format!("{} @{tick}: {e}", c.name))?
    }
    s.step_frame()
}
fn sequence(
    cases: &[Case],
    fps: usize,
    timing: bool,
    mut run: impl FnMut(&mut Stepper, Case) -> Result,
) -> Result {
    let mut gpu = None;
    for &c in cases {
        let cfg = config(fps).gpu_timestamps(timing);
        let mut s = match gpu.take() {
            Some(g) => app().headless_stepper_with_gpu(g, cfg)?,
            None => app().headless_stepper(cfg)?,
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
pub fn filmstrip(cases: &[Case], path: &Path, n: usize, fps: usize) -> Result {
    // One fixed camera per case. Decimate the sheet, never the stimulus.
    let (w, h) = (640, 400);
    let cols = n.min(4);
    let rows = n.div_ceil(cols);
    let len = cols * w * rows * h * cases.len() * 4;
    if len > 256 * 1024 * 1024 {
        return Err("sheet exceeds 256 MiB, reduce --frames".into());
    }
    let mut sheet = vec![0; len];
    let mut scene = 0;
    sequence(cases, fps, false, |s, c| {
        let end = (c.end() * fps).div_ceil(120);
        if n < 2 || n > end + 1 {
            return Err(format!("{}: choose 2..={} frames", c.name, end + 1));
        }
        let mut i = 0;
        for t in 0..=end {
            step(s, c, t, fps)?;
            if t != i * end / (n - 1) {
                continue;
            }
            let frame = s.read_rgba_buffer()?;
            let left = i % cols * w;
            let top = (scene * rows + i / cols) * h;
            for y in 0..h {
                for x in 0..w {
                    let dst = ((top + y) * cols * w + left + x) * 4;
                    let src = (y * frame.height as usize / h * frame.width as usize
                        + x * frame.width as usize / w)
                        * 4;
                    sheet[dst..dst + 4].copy_from_slice(&frame.bytes[src..src + 4]);
                }
            }
            println!(
                "{} tile={i} frame={t} t={:.4}s",
                c.name,
                t as f64 / fps as f64
            );
            i += 1;
        }
        scene += 1;
        Ok(())
    })?;
    save(path, cols * w, sheet)
}
fn report(name: &str, mut times: Vec<f64>) {
    if times.is_empty() {
        println!("{name}: unavailable");
        return;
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
}
pub fn perf(runs: usize) -> Result {
    let mut cold = vec![];
    let mut gpu = vec![];
    let mut cpu = vec![];
    let mut stages: [Vec<f64>; 4] = Default::default();
    let cases = CASES.repeat(runs);
    sequence(&cases, 120, true, |s, c| {
        for t in 0..=c.end() {
            let p = step(s, c, t, 120)?;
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
        Ok(())
    })?;
    report("first-frame CPU", cold);
    report("CPU", cpu);
    report("GPU", gpu);
    for (name, times) in ["update", "layout", "paint", "encode"]
        .into_iter()
        .zip(stages)
    {
        report(name, times)
    }
    Ok(())
}
pub fn loupe(
    c: Case,
    out: &Path,
    key: Option<&str>,
    zoom: usize,
    appearance: Appearance,
) -> Result {
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let state = appearance.state();
    let cfg = config(120).dark(state.is_dark());
    let mut s = app().init(move || state).headless_stepper(cfg)?;
    println!(
        "{} theme={} dark={}",
        c.name,
        s.runtime().state.theme.id(),
        s.runtime().state.is_dark()
    );
    let at = match c.name {
        "button" => 23,
        "hover" => 28,
        "tab" => 36,
        "list" => 52,
        _ => 54,
    };
    // An explicit selector can refer to an outgoing element (e.g. reply-key).
    let mut captured = None;
    for t in 0..=at {
        step(&mut s, c, t, 120)?;
        if t != at && !(c.name == "reply" && t == 17 && key.is_some()) {
            continue;
        }
        let k = key.unwrap_or(c.roi);
        if let Some(rect) = pixels::resolve(s.runtime(), k)? {
            captured = Some((t, rect, s.read_rgba_buffer()?))
        }
    }
    let (tick, rect, frame) =
        captured.ok_or_else(|| format!("missing selector {}", key.unwrap_or(c.roi)))?;
    let mut regions = vec![(key.unwrap_or(c.roi), rect)];
    if key.is_none() {
        for k in ["tab-people", "compose", "reply-key", "reader-foot"] {
            if k != c.roi
                && let Some(rect) = pixels::resolve(s.runtime(), k)?
            {
                regions.push((k, rect))
            }
        }
    }
    pixels::inspect(&s, c, tick, &frame, &regions, out, zoom)?;
    s.finish()?;
    save(&out.join("context.png"), frame.width as usize, frame.bytes)
}
