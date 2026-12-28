use super::*;
use crate::Options;
use rune_ui::{DirectionTheme, SpecimenPalette};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

// Box-filter full-resolution pixels, preserving the aspect ratio even at fractional DPI.
fn tile_size(a: Appearance, long: f32) -> (usize, usize) {
    let (w, h) = a.size;
    let scale = long / w.max(h);
    (
        (w * scale).round().max(1.) as usize,
        (h * scale).round().max(1.) as usize,
    )
}
// Both sheets come out near 2,450px wide: 3 directions or 5 palettes across.
const GALLERY_TILE: f32 = 800.;
const PALETTE_TILE: f32 = 480.;
fn thumbnail(frame: &RgbaFrame, (w, h): (usize, usize)) -> Vec<u8> {
    let (fw, fh) = (frame.width as usize, frame.height as usize);
    let mut bytes = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 4];
            let mut count = 0;
            let (l, t) = (x * fw / w, y * fh / h);
            for j in t..((y + 1) * fh / h).max(t + 1) {
                for i in l..((x + 1) * fw / w).max(l + 1) {
                    let offset = 4 * (j * fw + i);
                    for (k, v) in sum.iter_mut().enumerate() {
                        *v += u32::from(frame.bytes[offset + k]);
                    }
                    count += 1;
                }
            }
            bytes.extend(sum.map(|v| ((v + count / 2) / count) as u8));
        }
    }
    bytes
}

// At 1280×800 each patch spans 10pt, keeping adjacent grid rows and
// their gutters distinct instead of averaging a whole row into its ground.
const SWATCH: (usize, usize) = (128, 80);

// IEC sRGB -> D65 XYZ -> CIE L*a*b*. Average the image spatially before
// comparing corresponding patches; averaging Lab over a whole window loses accents.
fn lab(rgb: &[u8]) -> [f64; 3] {
    let [r, g, b] = [0, 1, 2].map(|i| super::pixels::linear(rgb[i]));
    let f = |t: f64| {
        if t > 216. / 24389. {
            t.cbrt()
        } else {
            (841. / 108.) * t + 4. / 29.
        }
    };
    let x = f((0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047);
    let y = f(0.2126729 * r + 0.7151522 * g + 0.072175 * b);
    let z = f((0.0193339 * r + 0.119192 * g + 0.9503041 * b) / 1.08883);
    [116. * y - 16., 500. * (x - y), 200. * (y - z)]
}
fn delta_e76(left: &[[f64; 3]], right: &[[f64; 3]]) -> f64 {
    left.iter()
        .zip(right)
        .map(|(p, q)| (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt())
        .sum::<f64>()
        / left.len() as f64
}

pub fn plate<S: Demo>(o: &Options) -> Result {
    let base = o.out.as_ref().ok_or("missing output")?;
    render::<S>(
        base,
        o.a,
        o.sheet,
        o.scene.as_deref().ok_or("missing scene")?,
    )
}
fn render<S: Demo>(base: &Path, a: Appearance, sheet: bool, scene: &str) -> Result {
    let mut s = S::app(S::spec()).headless_stepper(scene_config(a, scene, 120))?;
    s.step_frames(4)?;
    // Repaint static shader layers after the renderer has compiled their pipelines.
    s.runtime_mut().invalidate();
    s.step_frame()?;
    let frame = s.read_rgba_buffer()?;
    s.finish()?;
    write_plate(base, frame, sheet.then(|| tile_size(a, GALLERY_TILE)))
}
/// The full plate, plus the reduced copies [`assemble`] consumes and removes.
fn write_plate(base: &Path, frame: RgbaFrame, tile: Option<(usize, usize)>) -> Result {
    fs::write(base.with_extension("swatch"), thumbnail(&frame, SWATCH))
        .map_err(|e| e.to_string())?;
    if let Some(tile) = tile {
        fs::write(base.with_extension("rgba"), thumbnail(&frame, tile))
            .map_err(|e| e.to_string())?;
    }
    save(
        &base.with_extension("png"),
        frame.width as usize,
        frame.bytes,
    )
}

/// One contact sheet. Its plates must all be distinguishable from each other.
struct Sheet {
    file: String,
    plates: Vec<(String, Value)>,
}
fn directions(app: &str, themes: &[DirectionTheme]) -> Vec<Sheet> {
    ["light", "dark"]
        .into_iter()
        .map(|mode| Sheet {
            file: format!("{app}-{mode}-contact.png"),
            plates: themes
                .iter()
                .map(|t| {
                    (
                        format!("{app}-{}-{mode}", t.id()),
                        json!({"theme": t.id(), "appearance": mode}),
                    )
                })
                .collect(),
        })
        .collect()
}
pub fn manifest(o: &Options, app: &str) -> Result {
    let out = o.out.as_deref().ok_or("missing output")?;
    let scene = o.scene.as_deref().ok_or("missing scene")?;
    assemble(
        out,
        json!({"app": app, "scene": scene, "scale": o.a.scale, "logical_size": o.a.size}),
        &directions(app, &DirectionTheme::ALL),
        o.sheet.then(|| tile_size(o.a, GALLERY_TILE)),
        o.min_delta_e,
    )
}

/// Showcase in Specimen, once per palette on that palette's own ground.
pub fn specimen_palettes(o: &Options) -> Result {
    use rune_ui_showcase::App;
    let out = o
        .out
        .as_deref()
        .ok_or("specimen-palettes requires --out DIR")?;
    let scenes: Vec<_> = App::spec().scenes.iter().map(|s| s.0).collect();
    let scene = o.scene.as_deref().unwrap_or("view");
    if !scenes.contains(&scene) {
        return Err(format!(
            "unknown showcase scene {scene}; choose from {scenes:?}"
        ));
    }
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let tile = tile_size(o.a, PALETTE_TILE);
    let mut plates = vec![];
    let mut gpu = None;
    for palette in SpecimenPalette::ALL.iter().copied() {
        let dark = palette.dark();
        let cfg = scene_config(Appearance { dark, ..o.a }, scene, 120);
        let app = App::app(App::spec());
        let mut s = match gpu.take() {
            Some(g) => app.headless_stepper_with_gpu(g, cfg)?,
            None => app.headless_stepper(cfg)?,
        };
        gpu = Some(s.gpu().clone());
        s.step_frame()?;
        s.runtime_mut().update(|state, tx| {
            state.set_specimen_palette(palette);
            tx.instant();
        });
        // Half a second lets any colour spring from the first frame settle.
        s.step_frames(60)?;
        let frame = s.read_rgba_buffer()?;
        s.finish()?;
        let name = format!("specimen-{}", palette.id());
        println!(
            "{name} {} {}",
            if dark { "dark" } else { "light" },
            palette.label()
        );
        write_plate(&out.join(&name), frame, Some(tile))?;
        plates.push((
            name,
            json!({"palette": palette.id(), "label": palette.label(), "dark": dark}),
        ));
    }
    assemble(
        out,
        json!({"app": "showcase", "theme": DirectionTheme::Specimen.id(), "scene": scene,
            "scale": o.a.scale, "logical_size": o.a.size}),
        &[Sheet {
            file: "specimen-palettes-contact.png".into(),
            plates,
        }],
        Some(tile),
        o.min_delta_e,
    )
}

fn grid(count: usize) -> (usize, usize) {
    // Widen by one tile when that eliminates a ragged last row.
    let mut cols = count.saturating_sub(1).isqrt() + 1;
    if !count.is_multiple_of(cols) && count.is_multiple_of(cols + 1) {
        cols += 1;
    }
    (cols, count.div_ceil(cols))
}
fn assemble(
    out: &Path,
    mut manifest: Value,
    sheets: &[Sheet],
    tile: Option<(usize, usize)>,
    min_delta_e: f64,
) -> Result {
    let mut errors = vec![];
    let mut distances = vec![];
    let mut fingerprints = HashMap::new();
    let mut plates = vec![];
    let mut files = vec![];
    for sheet in sheets {
        let (w, h) = tile.unwrap_or_default();
        let (cols, rows) = grid(sheet.plates.len());
        let width = cols * (w + 8) + 8;
        let mut pixels = if tile.is_some() {
            [30, 30, 31, 255].repeat(width * (rows * (h + 8) + 8))
        } else {
            vec![]
        };
        let mut palette: Vec<(&str, Vec<[f64; 3]>)> = vec![];
        for (i, (name, info)) in sheet.plates.iter().enumerate() {
            // All cells use the same PNG encoder. Catch accidental theme fallback
            // before publishing a plausible-looking but duplicated gallery.
            let path = out.join(format!("{name}.png"));
            let bytes = fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
            let mut hash = DefaultHasher::new();
            bytes.hash(&mut hash);
            if let Some(previous) = fingerprints.insert(hash.finish(), path)
                && fs::read(&previous).map_err(|e| e.to_string())? == bytes
            {
                errors.push(format!("{name} duplicates {}", previous.display()));
            }
            let swatch = out.join(format!("{name}.swatch"));
            let data = fs::read(&swatch).map_err(|e| format!("{name}: {e}"))?;
            if data.len() != SWATCH.0 * SWATCH.1 * 4 {
                return Err(format!("invalid fingerprint {name}"));
            }
            let colors: Vec<_> = data.as_chunks::<4>().0.iter().map(|p| lab(p)).collect();
            for (other, prior) in &palette {
                let distance = delta_e76(prior, &colors);
                let pair = format!("{other} vs {name}: mean ΔE76={distance:.3}");
                println!("{pair}");
                distances.push(json!({"a":other,"b":name,"delta_e76":distance}));
                if distance < min_delta_e {
                    errors.push(format!("[PALETTE_COLLISION] {pair} < {min_delta_e}"));
                }
            }
            palette.push((name.as_str(), colors));
            fs::remove_file(swatch).map_err(|e| e.to_string())?;
            let mut plate = info.clone();
            plate["file"] = format!("{name}.png").into();
            plates.push(plate);
            if tile.is_none() {
                continue;
            }
            let reduced = out.join(format!("{name}.rgba"));
            let data = fs::read(&reduced).map_err(|e| e.to_string())?;
            if data.len() != w * h * 4 {
                return Err(format!("invalid tile {name}"));
            }
            for (y, row) in data.chunks_exact(4 * w).enumerate() {
                let dst = 4 * ((8 + i / cols * (h + 8) + y) * width + 8 + i % cols * (w + 8));
                pixels[dst..dst + row.len()].copy_from_slice(row);
            }
            fs::remove_file(reduced).map_err(|e| e.to_string())?;
        }
        if tile.is_some() {
            save(&out.join(&sheet.file), width, pixels)?;
            files.push(json!({"file": sheet.file, "cols": cols, "rows": rows}));
        }
    }
    manifest["contact_sheets"] = files.into();
    manifest["plates"] = plates.into();
    manifest["swatch_size"] = json!(SWATCH);
    manifest["min_delta_e"] = min_delta_e.into();
    manifest["distances"] = distances.into();
    fs::write(out.join("manifest.json"), manifest.to_string()).map_err(|e| e.to_string())?;
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directions_and_palettes_fill_their_sheets() {
        let sheets = directions("showcase", &DirectionTheme::ALL);
        assert_eq!(sheets.len(), 2);
        assert!(sheets.iter().all(|s| grid(s.plates.len()) == (3, 2)));
        assert_eq!(grid(SpecimenPalette::ALL.len()), (5, 4));
        let ids: std::collections::HashSet<_> =
            SpecimenPalette::ALL.iter().map(|p| p.id()).collect();
        assert_eq!(ids.len(), SpecimenPalette::ALL.len());
        assert_eq!(crate::APPS.len() * DirectionTheme::ALL.len() * 2, 36);
    }
    #[test]
    fn swatch_preserves_adjacent_bands_with_the_same_mean() {
        let bands = |a, b| {
            let mut frame = RgbaFrame::new(1280, 800, vec![255; 1280 * 800 * 4]);
            for (i, pixel) in frame.bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                pixel[..3].fill(if i / 1280 % 40 < 20 { a } else { b });
            }
            thumbnail(&frame, SWATCH)
        };
        assert_ne!(bands(160, 240), bands(240, 160));
    }
    #[test]
    fn partial_last_row_fits() {
        assert_eq!(grid(16), (4, 4));
        assert_eq!(grid(17), (5, 4));
        for count in 1..=SpecimenPalette::ALL.len() {
            let (cols, rows) = grid(count);
            assert!((rows - 1) * cols < count && count <= rows * cols);
        }
    }
    #[test]
    fn d65_and_near_duplicate() {
        let red = lab(&[255, 0, 0]);
        for (got, want) in red.into_iter().zip([53.24, 80.09, 67.20]) {
            assert!((got - want).abs() < 0.01);
        }
        let left = [red; 640];
        let mut right = [lab(&[253, 1, 2]); 640];
        right[0] = lab(&[0, 0, 255]);
        assert!(delta_e76(&left, &right) < 1.5);
        assert!(delta_e76(&left, &[lab(&[0, 0, 255]); 640]) > 1.5);
    }

    // Exercise the library's entire registry, even if the CLI registry drifts.
    #[test]
    #[ignore = "requires Vulkan and RUNE_GALLERY_OUT"]
    fn directions_gpu() -> Result {
        let dir =
            std::path::PathBuf::from(std::env::var("RUNE_GALLERY_OUT").map_err(|e| e.to_string())?);
        let a = Appearance::default();
        if let Ok(name) = std::env::var("RUNE_GALLERY_CELL") {
            return render::<rune_ui_showcase::App>(
                &dir.join(name),
                Appearance {
                    dark: std::env::var("RUNE_DARK").as_deref() == Ok("1"),
                    ..a
                },
                true,
                "view",
            );
        }
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        for theme in &DirectionTheme::ALL {
            for mode in ["light", "dark"] {
                let name = format!("showcase-{}-{mode}", theme.id());
                let status =
                    std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
                        .args([
                            "--ignored",
                            "--exact",
                            "gpu::gallery::tests::directions_gpu",
                        ])
                        .env_remove("DISPLAY")
                        .env_remove("WAYLAND_DISPLAY")
                        .env_remove("WAYLAND_SOCKET")
                        .env("RUNE_GALLERY_CELL", &name)
                        .env("RUNE_VIEW", "inbox")
                        .env("RUNE_THEME", theme.id())
                        .env("RUNE_DARK", if mode == "dark" { "1" } else { "0" })
                        .status()
                        .map_err(|e| e.to_string())?;
                if !status.success() {
                    return Err(name);
                }
            }
        }
        assemble(
            &dir,
            json!({"app": "showcase", "scene": "view"}),
            &directions("showcase", &DirectionTheme::ALL),
            Some(tile_size(a, GALLERY_TILE)),
            1.5,
        )
    }
}
