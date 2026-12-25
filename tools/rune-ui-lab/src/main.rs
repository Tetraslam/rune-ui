#![forbid(unsafe_code)]
mod audit_clip;
mod audit_layout;
mod audit_text;
mod audit_theme;
mod fuzz;
mod gate;
mod gpu;
mod motion_oracle;
mod tape;
use rune_ui::DirectionTheme::{self, *};
use std::{
    path::PathBuf,
    process::{Command, ExitCode},
};
use tape::*;
type Result<T = ()> = std::result::Result<T, String>;
const HELP: &str = "rune-ui-lab gate|loupe|filmstrip|perf|bench|gallery|fuzz [CASE|--all]
  --app showcase|kaleidoscope|telemetry|folio|meridian|all --theme ID|vanguard|all
  --appearance light|dark|both --scale 1|1.25|1.5|2 --size WxH [--jobs N]
  loupe --out DIR [--strict] [--key SELECTOR] [--zoom 4|8] [--pad PX]
  filmstrip --out FILE.png [--crop SELECTOR] [--frames N] [--fps N] [--diff]
  perf [--runs N] [--json FILE] [--budget-p99-ms MS]
  bench [--scale 1.25|1.5] [--runs 3] [--budget 8.33] [--json FILE] (release only)
  gallery --out DIR [--app showcase|kaleidoscope|telemetry|folio|meridian] [--contact-sheet]
  fuzz [--seed N] [--steps N] [--trace Compose,Esc,Wait]
  shader-proof [--scale N]

Omit CASE to run every tape. APP/CASE selects one. Default: showcase, app-native
appearance, 1280x800 at 2x. Loupe is strict by default. Use --key seven-seg for
telemetry uptime. Filmstrip writes native pixels and a timestamp CSV; --diff
adds signed RGB below the strip (neutral 128). Perf budgets both warm CPU and
GPU p99, failing on missing timing. Fuzz --trace replays showcase layer events.";
const APPS: [(&str, DirectionTheme, bool); 5] = [
    ("showcase", BraunFunctionalism, false),
    ("kaleidoscope", Lens, true),
    ("telemetry", EvangelionNerv, true),
    ("folio", EditorialGrandeur, false),
    ("meridian", HardwareSpecimen, true),
];
const VANGUARD: &[DirectionTheme] = DirectionTheme::VANGUARD;
fn main() -> ExitCode {
    match cli() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
struct Options {
    cmd: String,
    name: Option<String>,
    a: Appearance,
    out: Option<PathBuf>,
    key: Option<String>,
    diff: bool,
    sheet: bool,
    zoom: usize,
    pad: usize,
    frames: usize,
    fps: usize,
    runs: usize,
    budget: Option<f64>,
    trace: Option<String>,
    seed: u64,
    steps: usize,
}
fn cli() -> Result {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().ok_or(HELP)?;
    if matches!(cmd.as_str(), "--help" | "help" | "-h") {
        println!("{HELP}");
        for ((app, _, _), cases) in APPS.into_iter().zip([
            rune_ui_showcase::App::CASES,
            kaleidoscope::Library::CASES,
            telemetry::App::CASES,
            rune_ui_folio::Folio::CASES,
            meridian::Meridian::CASES,
        ]) {
            println!(
                "{app}: {}",
                cases.iter().map(|c| c.name).collect::<Vec<_>>().join(" ")
            );
        }
        return Ok(());
    }
    let mut o = Options {
        cmd,
        name: None,
        a: Appearance::default(),
        out: None,
        key: None,
        diff: false,
        sheet: false,
        zoom: 4,
        pad: 6,
        frames: 12,
        fps: 120,
        runs: 1,
        budget: None,
        trace: None,
        seed: 714,
        steps: 128,
    };
    let mut app = String::from("showcase");
    let bench = o.cmd == "bench";
    let gallery = o.cmd == "gallery";
    if bench {
        if cfg!(debug_assertions) {
            return Err("bench requires --release".into());
        }
        app = "all".into();
        o.runs = 3;
        o.budget = Some(8.33);
    }
    let cpus = std::thread::available_parallelism().map_or(1, usize::from);
    let mut jobs = if o.cmd == "gate" { cpus } else { cpus.min(4) };
    let mut explicit_scale = false;

    let mut theme = None;
    let mut modes = None;
    let mut json = None;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--contact-sheet" if gallery => {
                o.sheet = true;
                continue;
            }
            "--diff" if o.cmd == "filmstrip" => {
                o.diff = true;
                continue;
            }
            "--strict" if o.cmd == "loupe" => continue,
            "--all" => continue,
            "--dark" => {
                modes = Some(vec![true]);
                continue;
            }
            name if !name.starts_with('-') && o.name.is_none() => {
                let name = if let Some((id, k)) = name.split_once('/') {
                    app = id.into();
                    k
                } else {
                    name
                };
                o.name = Some(name.into());
                continue;
            }
            _ => {}
        }
        let v = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        let n = |max| {
            v.parse::<usize>()
                .ok()
                .filter(|v| (1..=max).contains(v))
                .ok_or_else(|| format!("{flag} expects 1..={max}"))
        };
        match flag.as_str() {
            "--app" => app = v,
            "--jobs" => jobs = n(usize::MAX)?,
            "--theme" => theme = Some(v),
            "--appearance" => {
                modes = Some(match v.as_str() {
                    "light" => vec![false],
                    "dark" => vec![true],
                    "both" => vec![false, true],
                    _ => return Err(HELP.into()),
                })
            }
            "--scale" => {
                explicit_scale = true;
                o.a.scale = v
                    .parse()
                    .ok()
                    .filter(|x| matches!(*x, 1. | 1.25 | 1.5 | 2.))
                    .ok_or(HELP)?
            }
            "--size" => {
                let (w, h) = v.split_once('x').ok_or(HELP)?;
                let dim = |x: &str| {
                    x.parse::<u16>()
                        .ok()
                        .filter(|n| (1..=4096).contains(n))
                        .map(f32::from)
                        .ok_or(HELP)
                };
                o.a.size = (dim(w)?, dim(h)?)
            }
            "--out" if matches!(o.cmd.as_str(), "loupe" | "filmstrip" | "gallery") => {
                o.out = Some(v.into())
            }
            "--key" if o.cmd == "loupe" => o.key = Some(v),
            "--crop" if o.cmd == "filmstrip" => o.key = Some(v),
            "--pad" if matches!(o.cmd.as_str(), "loupe" | "filmstrip") => o.pad = n(128)?,
            "--zoom" if o.cmd == "loupe" && matches!(v.as_str(), "4" | "8") => o.zoom = n(8)?,
            "--frames" if o.cmd == "filmstrip" => o.frames = n(256)?,
            "--fps" if o.cmd == "filmstrip" => o.fps = n(480)?,
            "--runs" if o.cmd == "perf" || bench => o.runs = n(1000)?,
            "--budget" | "--budget-p99-ms" if o.cmd == "perf" || bench => {
                o.budget = Some(
                    v.parse::<f64>()
                        .ok()
                        .filter(|x| x.is_finite() && *x > 0.)
                        .ok_or(HELP)?,
                )
            }
            "--json" if o.cmd == "perf" || bench => json = Some(v),
            "--trace" if o.cmd == "fuzz" => o.trace = Some(v),
            "--steps" if o.cmd == "fuzz" => o.steps = n(100000)?,
            "--seed" if o.cmd == "fuzz" => o.seed = v.parse().map_err(|_| HELP)?,
            _ => return Err(HELP.into()),
        }
    }
    if o.cmd == "shader-proof" {
        return gpu::shader::proof(o.a.scale);
    }
    if gallery {
        if theme.is_some() || modes.is_some() || o.name.is_some() || app == "all" {
            return Err(HELP.into());
        }
        theme = Some("vanguard".into());
        modes = Some(vec![false, true]);
        let out = o.out.as_ref().ok_or("gallery requires --out DIR")?;
        std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    }
    let scales = if bench && !explicit_scale {
        vec![1.25, 1.5]
    } else {
        vec![o.a.scale]
    };
    let mut cells = vec![];
    for (id, default, dark) in APPS {
        if app != "all" && app != id {
            continue;
        }
        let themes = match theme.as_deref() {
            None if bench => vec![FrutigerAero, Lens, Painterly, LiveDither],
            None => vec![default],
            Some("all") => DirectionTheme::ALL.to_vec(),
            Some("vanguard") => VANGUARD.to_vec(),
            Some(t) => {
                vec![DirectionTheme::from_id(t).ok_or_else(|| format!("unknown theme {t}"))?]
            }
        };
        for t in themes {
            for &d in modes.as_deref().unwrap_or(&[dark]) {
                for &scale in &scales {
                    cells.push((id, t.id(), d, scale))
                }
            }
        }
    }
    if cells.is_empty() {
        return Err(HELP.into());
    }
    // Several apps expose appearance only at process initialization. Never mutate
    // process-global environment while the graphics and font workers are running.
    if let Ok(index) = std::env::var("RUNE_LAB_CELL") {
        let &(id, t, d, scale) = cells
            .get(index.parse::<usize>().map_err(|_| HELP)?)
            .ok_or(HELP)?;
        o.a.dark = d;
        o.a.scale = scale;
        let label = format!("{id}-{t}-{}", if d { "dark" } else { "light" });
        println!("{label} {:?} @{}x", o.a.size, o.a.scale);
        if gallery {
            o.out = o.out.map(|p| p.join(&label));
        } else if cells.len() > 1
            && let Some(path) = &mut o.out
        {
            *path = if o.cmd == "filmstrip" {
                path.with_file_name(format!(
                    "{}-{label}.png",
                    path.file_stem().ok_or(HELP)?.to_string_lossy()
                ))
            } else {
                path.join(label)
            }
        }
        let theme = DirectionTheme::from_id(t).ok_or(HELP)?;
        return match id {
            "showcase" => run::<rune_ui_showcase::App>(&o, theme),
            "kaleidoscope" => run::<kaleidoscope::Library>(&o, theme),
            "telemetry" => run::<telemetry::App>(&o, theme),
            "folio" => run::<rune_ui_folio::Folio>(&o, theme),
            "meridian" => run::<meridian::Meridian>(&o, theme),
            _ => Err(HELP.into()),
        };
    }
    if bench {
        println!(
            "bench: {} cells, {} run(s) each, scales {scales:?}, 120 Hz, p99 < {} ms",
            cells.len(),
            o.runs,
            o.budget.ok_or(HELP)?
        );
    }
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut failures = 0;
    let mut reports = vec![];
    use std::sync::atomic::{AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let outputs: Vec<_> = cells.iter().map(|_| std::sync::OnceLock::new()).collect();
    std::thread::scope(|scope| {
        for _ in 0..jobs.min(cells.len()) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(.., t, d, _)) = cells.get(i) else {
                        break;
                    };
                    let _output = outputs[i].get_or_init(|| {
                        Command::new(&executable)
                            .args(std::env::args_os().skip(1))
                            .env("RUNE_LAB_CELL", i.to_string())
                            .env("RUNE_THEME", t)
                            .env("RUNE_DARK", if d { "1" } else { "0" })
                            .env("RUNE_VIEW", "inbox")
                            .env_remove("DISPLAY")
                            .env_remove("WAYLAND_DISPLAY")
                            .env_remove("WAYLAND_SOCKET")
                            .output()
                    });
                }
            });
        }
    });
    for ((id, t, d, scale), slot) in cells.iter().zip(outputs) {
        let output = match slot.into_inner().ok_or("missing cell")? {
            Ok(output) => output,
            Err(e) => {
                failures += 1;
                eprintln!("{id} {t} dark={d}: {e}");
                continue;
            }
        };
        if json.is_some() {
            for line in String::from_utf8_lossy(&output.stdout).lines() {
                if let Some(data) = line.strip_prefix("LAB_JSON ") {
                    reports.push(format!(r#"{{"app":"{id}","theme":"{t}","dark":{d},"scale":{scale},"width":{},"height":{},"metrics":{data}}}"#,o.a.size.0,o.a.size.1))
                } else {
                    println!("{line}")
                }
            }
        } else {
            print!("{}", String::from_utf8_lossy(&output.stdout));
        }
        for line in String::from_utf8_lossy(&output.stderr).lines() {
            if o.cmd == "gate"
                && let Some((scene, finding)) = line.split_once(": [")
                && let Some((code, detail)) = finding.split_once("] ")
            {
                eprintln!(
                    "[{code}] {id} {t} {} {scene} {detail}",
                    if *d { "dark" } else { "light" }
                );
                continue;
            }
            eprintln!("{line}");
        }
        let status = output.status;
        if !status.success() {
            failures += 1;
            eprintln!("{id} {t} dark={d}: {status}")
        }
    }
    if let Some(path) = json {
        std::fs::write(path, format!("[{}]\n", reports.join(",\n"))).map_err(|e| e.to_string())?;
        if reports.len() != cells.len() {
            return Err("incomplete perf matrix".into());
        }
    }
    if failures > 0 {
        return Err(format!("{failures}/{} cells failed", cells.len()));
    }
    if gallery {
        gpu::gallery::manifest(&o, &app)?;
    }
    Ok(())
}
fn run<S: Demo>(o: &Options, theme: DirectionTheme) -> Result {
    let cases = S::CASES
        .iter()
        .copied()
        .filter(|c| o.name.as_deref().is_none_or(|k| k == c.name))
        .collect::<Vec<_>>();
    if cases.is_empty() {
        return Err(format!(
            "choose one of {:?}",
            S::CASES.iter().map(|c| c.name).collect::<Vec<_>>()
        ));
    }
    if matches!(o.cmd.as_str(), "perf" | "bench") {
        return gpu::perf::<S>(&cases, o);
    }
    if o.cmd == "gallery" {
        return gpu::gallery::plate::<S>(o);
    }
    if o.cmd == "fuzz" {
        return fuzz::check::<S>(o, &cases);
    }
    let mut errors = vec![];
    if o.cmd == "gate" {
        if let Err(e) = motion_oracle::curves(o.a.scale) {
            errors.push(e);
        }
        audit_theme::check(theme, o.a, &mut errors);
        if o.name.is_none() {
            gate::scenes::<S>(o.a, theme, &mut errors);
        }
    }
    for &c in &cases {
        let result = match o.cmd.as_str() {
            "gate" => gate::check::<S>(c, o.a, theme),
            "filmstrip" | "loupe" => gpu::capture::<S>(c, o, cases.len() > 1),
            _ => return Err(HELP.into()),
        };
        match result {
            Err(e) => errors.extend(e.lines().map(|line| format!("{}: {line}", c.name))),
            Ok(()) => println!("{} clean", c.name),
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}
