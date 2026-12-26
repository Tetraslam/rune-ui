#![forbid(unsafe_code)]
use loom::{Loom, app, spec};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_ui::DirectionTheme;
type Desk = Runtime<Loom>;
fn settle(r: &mut Desk) {
    r.frame(0.);
    r.settle_all();
    r.frame(0.02);
}
fn mount(scene: &str) -> Desk {
    let mut r = app().headless_runtime((1280., 800.), Env::new(false, 2.));
    spec()
        .scenes
        .iter()
        .find(|(k, _)| *k == scene)
        .unwrap_or_else(|| panic!("{scene}"))
        .1(&mut r.state);
    settle(&mut r);
    r
}
fn key(r: &mut Desk, key: Key, shift: bool) {
    r.key(KeyEvent {
        key,
        mods: Mods {
            shift,
            ..Default::default()
        },
    });
    settle(r)
}
fn click(r: &mut Desk, k: &str) {
    assert!(r.presented(k).is_some(), "{k}");
    r.click(k);
    settle(r)
}
fn center(r: &Desk, k: &str) -> (f32, f32) {
    let [x, y, w, h] = r.presented(k).unwrap_or_else(|| panic!("{k}")).0;
    (x + w / 2., y + h / 2.)
}
#[test]
fn roofline() {
    let mut r = mount("graph");
    let m = r.state.model();
    assert_eq!(m.nodes[4].flops, 6 * 2 * 4096 * 4096 * 4096u64);
    assert_eq!(m.nodes[4].weights, 2 * 4096 * 4096);
    assert_eq!(m.mfu, 100. * m.useful as f64 / (989e12 * m.ms / 1000.));
    click(&mut r, "flash");
    let n = r.state.model();
    assert!(n.memory[3] > m.memory[3]);
    assert!(n.nodes[3].hbm());
    assert_ne!(m.mfu, n.mfu);
    click(&mut r, "checkpoint");
    let q = r.state.model();
    assert!(q.memory[3] < n.memory[3]);
    assert!(q.nodes[3].flops > n.nodes[3].flops);
}
#[test]
fn skins() {
    for &(scene, _) in spec().scenes {
        let mut r = mount(scene);
        assert_eq!(DirectionTheme::VANGUARD.len(), 24);
        for &theme in DirectionTheme::VANGUARD {
            for dark in [false, true] {
                r.update(|s, _| {
                    s.ws.set_theme(theme);
                    s.ws.dark = Some(dark)
                });
                settle(&mut r);
                let [_, y, _, h] = r.presented("context").unwrap_or_else(|| panic!("chart")).0;
                assert!(
                    y + h <= 800.,
                    "{theme:?} {dark} {scene} chart bottom {}",
                    y + h
                );
                for e in r.elements() {
                    for t in e.text.iter().chain(e.label.iter()) {
                        for digits in t.split('.').skip(1) {
                            assert!(
                                digits.bytes().take_while(u8::is_ascii_digit).count() <= 2,
                                "{theme:?} {scene} {t}"
                            );
                        }
                    }
                }
                let issues = r.a11y_audit_with(&rune::A11yAuditOptions::all());
                assert!(issues.is_empty(), "{scene} {theme:?} {dark} {issues:?}");
                assert!(r.next_wake().is_none(), "{scene} {theme:?}");
            }
        }
    }
}
#[test]
#[ignore = "requires a headless GPU"]
fn proofs() -> Result<(), String> {
    use DirectionTheme::*;
    use rune::{FramePixels, tooling::headless::HeadlessStepperConfig};
    let path = std::env::var("LOOM_PROOF_DIR").unwrap_or_else(|_| "/tmp/opencode/loom".into());
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    for (theme, dark, name) in [
        (BraunFunctionalism, false, "braun-functionalism-light"),
        (HardwareSpecimen, true, "hardware-specimen-dark"),
        (Blueprint, true, "blueprint-dark"),
        (EvangelionNerv, true, "evangelion-nerv-dark"),
        (GameBoyDmg, false, "game-boy-dmg-light"),
        (TransitSignage, false, "transit-signage-light"),
        (HardwareSpecimen, true, "memory-sheet"),
        (BraunFunctionalism, false, "reset-guard"),
        (RetroWin95, false, "moe-preset"),
        (RetroClassicMac, false, "bottleneck"),
    ] {
        let mut s = app().headless_stepper(
            HeadlessStepperConfig::default()
                .scene(if spec().scenes.iter().any(|(id, _)| *id == name) {
                    name
                } else {
                    "graph"
                })
                .size(1280., 800.)
                .scale(2.)
                .dark(dark)
                .fps(120.),
        )?;
        s.runtime_mut().update(|s, _| {
            s.ws.set_theme(theme);
            s.ws.dark = Some(dark)
        });
        s.step_frames(5)?;
        let f = s.read_rgba_buffer()?;
        s.finish()?;
        assert_eq!((f.width, f.height), (2560, 1600));
        let png = FramePixels {
            width: f.width,
            height: f.height,
            scale: 2.,
            rgba: f.bytes.into(),
        }
        .to_png()
        .ok_or("png")?;
        std::fs::write(format!("{path}/{name}.png"), png).map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[test]
fn drag_history_and_cancel() {
    let mut r = mount("graph");
    let old = r.state.pos;
    let (x, y) = center(&r, "out");
    r.pointer_down(x, y);
    for i in 1..=5 {
        r.pointer_move(x + i as f32 * 8., y + 8.);
        r.frame(0.01);
    }
    r.pointer_up(x + 40., y + 8.);
    settle(&mut r);
    let moved = r.state.pos;
    assert_ne!(old, moved);
    assert_eq!(r.state.selected, 4);
    key(&mut r, Key::Command('z'), false);
    assert_eq!(r.state.pos, old);
    key(&mut r, Key::Command('z'), true);
    assert_eq!(r.state.pos, moved);
    let (x, y) = center(&r, "out");
    r.pointer_down(x, y);
    r.pointer_move(x + 30., y);
    key(&mut r, Key::Escape, false);
    r.pointer_up(x + 30., y);
    settle(&mut r);
    assert_eq!(r.state.pos, moved);
}
#[test]
fn traverse_and_profile() {
    let mut r = mount("graph");
    for (k, i) in [
        (Key::Text("j".into()), 4),
        (Key::Text("k".into()), 3),
        (Key::Left, 2),
        (Key::Tab, 3),
        (Key::Right, 4),
    ] {
        key(&mut r, k, false);
        assert_eq!(r.state.selected, i);
    }
    for k in [Key::Escape, Key::Text(" ".into()), Key::Enter] {
        key(&mut r, Key::Text(" ".into()), false);
        assert!(
            r.presented("memory-panel").is_some(),
            "{k:?} {:?}",
            r.presented_focus_key()
        );
        if k == Key::Enter {
            click(&mut r, "memory-close")
        } else {
            key(&mut r, k, false)
        }
        assert_eq!(r.presented_focus_key(), Some("out"));
        assert!(r.presented("memory-panel").is_none());
    }
}
#[test]
fn presets_and_menu() {
    let mut r = mount("graph");
    for (id, i) in [("tab-moe", 1), ("tab-vit", 2), ("tab-llama", 0)] {
        click(&mut r, id);
        assert_eq!(r.state.model().cfg.preset, i);
    }
    let (x, y) = center(&r, "mlp");
    r.secondary_down(x, y);
    r.secondary_up(x, y);
    settle(&mut r);
    assert_eq!(r.state.selected, 6);
    assert!(r.presented("actions-menu").is_some());
    key(&mut r, Key::Down, false);
    key(&mut r, Key::Enter, false);
    assert!(r.presented("actions-menu").is_none());
    assert!(r.state.model().nodes[6].ckpt || r.state.model().cfg.fuse[6]);
}
#[test]
fn reset_guard() {
    let mut r = mount("graph");
    click(&mut r, "flash");
    for cancel in [true, false] {
        click(&mut r, "reset");
        let (x, y) = center(&r, "confirm");
        r.pointer_down(x, y);
        r.frame(0.);
        r.frame(0.551);
        assert!(!r.state.model().cfg.flash);
        if cancel {
            key(&mut r, Key::Escape, false)
        }
        r.frame(0.05);
        r.pointer_up(x, y);
        settle(&mut r);
        assert_eq!(r.state.model().cfg.flash, !cancel);
        // Rune cancels pointer capture before routing Escape to the dialog.
        if cancel && r.presented("confirm").is_some() {
            key(&mut r, Key::Escape, false)
        }
        assert!(
            r.presented("confirm").is_none(),
            "cancel {cancel} {:?}",
            r.presented_focus_key()
        );
    }
    key(&mut r, Key::Command('z'), false);
    assert!(!r.state.model().cfg.flash);
}
#[test]
fn scrub() {
    let mut r = mount("graph");
    let m = r.state.model();
    let (x, y) = center(&r, "batch");
    r.pointer_down(x, y);
    r.pointer_move(x + 16., y);
    r.frame(0.01);
    r.pointer_up(x + 16., y);
    settle(&mut r);
    let n = r.state.model();
    assert!(n.cfg.dims[0] > 2);
    assert_eq!(n.memory[3] - 4, (m.memory[3] - 4) / 2 * n.cfg.dims[0]);
    assert_eq!(n.nodes[4].flops, m.nodes[4].flops / 2 * n.cfg.dims[0]);
    assert_ne!(n.mfu, m.mfu);
    assert_eq!(n.mfu, 100. * n.useful as f64 / (989e12 * n.ms / 1000.));
    key(&mut r, Key::Command('z'), false);
    assert_eq!(r.state.model().cfg, m.cfg);
}
#[test]
fn memory_traffic_and_branch_ablation() {
    let mut r = mount("bottleneck");
    let m = r.state.model();
    assert_eq!(m.cfg.dims[1], 16384);
    let a = m.nodes[3];
    assert!(a.hbm());
    assert_eq!(a.active, 2 * 16384 * (4096 + 32 * 16384) * 2);
    assert_eq!(a.flops, a.forward + a.backward);
    click(&mut r, "remat");
    let ckpt = r.state.model();
    assert_eq!(ckpt.nodes[3].active, 0);
    assert_eq!(ckpt.nodes[3].flops, a.flops + a.forward);
    assert_eq!(m.memory[3] - ckpt.memory[3], a.active);
    assert_eq!(ckpt.useful, m.useful);
    click(&mut r, "fuse");
    assert!(r.state.model().nodes[3].traffic < ckpt.nodes[3].traffic);
    click(&mut r, "mlp");
    click(&mut r, "bypass");
    let skip = r.state.model();
    assert_eq!(skip.nodes[6].ms, 0.);
    assert_eq!(m.memory[0] - skip.memory[0], m.nodes[6].weights);
    assert_eq!(skip.nodes[6].flops, 0);
    key(&mut r, Key::Command('z'), false);
    assert_eq!(r.state.model().memory[0], m.memory[0]);
}
#[test]
fn maximum_shape_is_finite() {
    for preset in 0..3 {
        for dtype in 0..3 {
            for h200 in [true, false] {
                let mut cfg = loom::graph::Config::preset(preset);
                cfg.dims = [128, 32768, 8192, 64];
                cfg.dtype = dtype;
                cfg.h200 = h200;
                cfg.flash = false;
                let m = cfg.estimate();
                assert!(m.ms.is_finite() && m.ms > 0.);
                assert!((0.0..=100.).contains(&m.mfu));
                assert!(m.gb() > cfg.capacity() as f64);
                assert_eq!(m.nodes[3].output, 128 * 32768 * 8192u64 * [4, 2, 1][dtype]);
            }
        }
    }
}
#[test]
fn camera_and_precision() {
    let mut r = mount("graph");
    let (x, y) = center(&r, "plane");
    let (x, y) = (x, y + 90.);
    r.pointer_down(x, y);
    r.pointer_move(x + 56., y + 10.);
    r.pointer_up(x + 56., y + 10.);
    settle(&mut r);
    assert_eq!(r.state.pan, [56., 10.]);
    click(&mut r, "in");
    assert!(r.state.zoom > 1.);
    key(&mut r, Key::Text("0".into()), false);
    assert_eq!(r.state.pan, [0., 0.]);
    assert_eq!(r.state.zoom, 1.);
    let m = r.state.model();
    click(&mut r, "FP8");
    assert_eq!(2 * r.state.model().memory[0], m.memory[0]);
    click(&mut r, "FP32");
    assert_eq!(r.state.model().memory[0], 2 * m.memory[0]);
    click(&mut r, "device");
    assert_eq!(r.state.model().cfg.capacity(), 80);
    click(&mut r, "toggle-inspector");
    assert!(r.presented("inspector").is_none());
}
#[test]
#[ignore = "requires GPU timestamps and a quiet device"]
fn drag_budget() -> Result<(), String> {
    use rune::tooling::headless::HeadlessStepperConfig;
    let mut step = app().headless_stepper(
        HeadlessStepperConfig::default()
            .scene("graph")
            .size(1280., 800.)
            .scale(2.)
            .fps(120.)
            .settle_passes(0)
            .gpu_timestamps(true),
    )?;
    step.step_frames(5)?;
    let (x, y) = center(step.runtime_mut(), "out");
    step.runtime_mut().pointer_down(x, y);
    let mut cpu = vec![];
    let mut gpu = vec![];
    for i in 0..132 {
        let a = i as f32 * 0.25;
        step.runtime_mut()
            .pointer_move(x + 42. * a.sin(), y + 28. * a.cos());
        let t = step.step_frame()?;
        if i >= 12 {
            cpu.push(t.total_cpu_ms());
            gpu.push(t.gpu_ms.ok_or("GPU timestamps unavailable")?);
        }
    }
    step.runtime_mut().pointer_up(x, y);
    step.finish()?;
    for (stage, mut samples) in [("CPU", cpu), ("GPU", gpu)] {
        samples.sort_by(f64::total_cmp);
        let p95 = samples[113];
        println!("{stage} · drag p95 {p95:.3} ms");
        assert!(p95 < 1000. / 120.);
    }
    Ok(())
}

#[test]
fn fitted_overview_and_drag() {
    let mut r = mount("graph");
    let [x, y, w, h] = r.presented("minimap").unwrap().0;
    let [a, b, c, d] = r.presented("minimap-frustum").unwrap().0;
    assert!(x < a && y < b && a + c < x + w && b + d < y + h);
    let (x, y) = center(&r, "minimap");
    r.pointer_down(x, y);
    r.pointer_move(x + 10., y - 8.);
    r.pointer_up(x + 10., y - 8.);
    settle(&mut r);
    assert!(r.state.pan[0] < -1. && r.state.pan[1] > 1.);
    click(&mut r, "fit");
    assert_eq!(r.state.pan, [0.; 2]);
}
#[test]
fn memory_sheet_reconciles_with_capacity() {
    let r = mount("memory-sheet");
    let cells: Vec<_> = r.elements().into_iter().filter_map(|e| e.text).collect();
    for expected in [
        "Subtotal",
        "5.68 GB",
        "17.76 GB",
        "Total allocated",
        "23.44 / 141 GB",
    ] {
        assert!(cells.iter().any(|t| t == expected), "{expected}");
    }
}
#[test]
fn chart_units_follow_live_device() {
    let mut r = mount("bottleneck");
    assert!(
        r.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("210 GB"))
    );
    assert!(center(&r, "axis-cap").1 - center(&r, "axis-high").1 > 20.);
    let label = |r: &Desk| {
        r.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("context"))
            .unwrap()
            .label
            .unwrap()
    };
    assert!(label(&r).contains("141 GB"));
    click(&mut r, "scale-unit-1");
    assert!(label(&r).contains("ms") && !label(&r).contains("GB"));
    click(&mut r, "device");
    click(&mut r, "scale-unit-0");
    assert!(label(&r).contains("80 GB") && !label(&r).contains("ms"));
}
#[test]
fn reset_preserves_current_preset_and_undo_baseline() {
    let mut r = mount("moe-preset");
    let preset = r.state.model().cfg;
    click(&mut r, "FP8");
    click(&mut r, "reset");
    let (x, y) = center(&r, "confirm");
    r.pointer_down(x, y);
    r.frame(0.);
    r.frame(0.551);
    r.frame(0.05);
    r.pointer_up(x, y);
    settle(&mut r);
    assert_eq!(r.state.model().cfg, preset);
    click(&mut r, "undo");
    assert_eq!(r.state.model().cfg.dtype, 2);
    assert_eq!(r.state.model().cfg.preset, 1);
}
