#![forbid(unsafe_code)]

mod fuzz;
mod gate;
mod gpu;
mod tape;

use std::{path::PathBuf, process::ExitCode};
use tape::*;

type Result<T = ()> = std::result::Result<T, String>;
const HELP: &str = "cargo run -p rune-ui-lab --
  gate CASE | --all [--theme ID] [--dark]
  loupe CASE [--theme ID] [--dark] --out DIR [--zoom 4|8] [--key SELECTOR]
  filmstrip CASE --out FILE.png [--frames N] [--fps N]
  fuzz [--seed N] [--steps N] | --trace Compose,Esc
  perf [--runs N]
CASE: hover button tab list reply modal toast (or showcase/NAME); filmstrip also accepts --all";

fn main() -> ExitCode {
    match cli() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
fn cli() -> Result {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        return Err(HELP.into());
    };
    if matches!(cmd.as_str(), "help" | "--help" | "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let mut cases = Vec::new();
    if matches!(cmd.as_str(), "gate" | "loupe" | "filmstrip") {
        let name = args.next().ok_or(HELP)?;
        if name == "--all" && cmd != "loupe" {
            cases.extend(CASES)
        } else {
            cases.push(Case::lookup(&name)?)
        }
    }
    let (mut seed, mut steps, mut runs, mut frames, mut fps, mut zoom) =
        (714u64, 128, 1, 12, 120, 4);
    let mut trace = None;
    let (mut out, mut key) = (None, None);
    let mut appearance = Appearance::default();
    while let Some(flag) = args.next() {
        if flag == "--dark" && matches!(cmd.as_str(), "gate" | "loupe") {
            appearance.dark = true;
            continue;
        }
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        let n = |max| {
            value
                .parse::<usize>()
                .ok()
                .filter(|v| (1..=max).contains(v))
                .ok_or_else(|| format!("{flag} expects 1..={max}"))
        };
        match (cmd.as_str(), flag.as_str()) {
            ("gate" | "loupe", "--theme") => {
                appearance.theme = Some(
                    rune_ui::DirectionTheme::from_id(&value)
                        .ok_or_else(|| format!("unknown theme {value}"))?,
                )
            }
            ("loupe" | "filmstrip", "--out") => out = Some(PathBuf::from(value)),
            ("loupe", "--key") => key = Some(value),
            ("loupe", "--zoom") if matches!(value.as_str(), "4" | "8") => zoom = n(8)?,
            ("filmstrip", "--fps") => fps = n(480)?,
            ("filmstrip", "--frames") => frames = n(256)?,
            ("fuzz", "--trace") => trace = Some(value),
            ("fuzz", "--seed") => seed = value.parse().map_err(|_| "invalid seed")?,
            ("fuzz", "--steps") => steps = n(100000)?,
            ("perf", "--runs") => runs = n(1000)?,
            _ => return Err(HELP.into()),
        }
    }
    let output = || out.as_deref().ok_or("missing --out");
    match cmd.as_str() {
        "gate" => gate::check(&cases, appearance),
        "fuzz" => match trace {
            Some(t) => fuzz::trace(&t),
            None => fuzz::check(seed, steps),
        },
        "perf" => gpu::perf(runs),
        "loupe" => gpu::loupe(cases[0], output()?, key.as_deref(), zoom, appearance),
        "filmstrip" => gpu::filmstrip(&cases, output()?, frames, fps),
        _ => Err(HELP.into()),
    }
}
