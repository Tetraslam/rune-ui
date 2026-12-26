use super::*;
use crate::{Options, VANGUARD};
use serde_json::json;
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

// Box-filter full-resolution pixels, preserving the aspect ratio even at fractional DPI.
fn tile_size(a: Appearance) -> (usize, usize) {
    let (w, h) = a.size;
    let scale = 480. / w.max(h);
    (
        (w * scale).round().max(1.) as usize,
        (h * scale).round().max(1.) as usize,
    )
}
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
    let frame = s.read_rgba_buffer()?;
    s.finish()?;
    fs::write(base.with_extension("swatch"), thumbnail(&frame, SWATCH))
        .map_err(|e| e.to_string())?;
    if sheet {
        fs::write(base.with_extension("rgba"), thumbnail(&frame, tile_size(a)))
            .map_err(|e| e.to_string())?;
    }
    save(
        &base.with_extension("png"),
        frame.width as usize,
        frame.bytes,
    )
}

pub fn manifest(o: &Options, app: &str) -> Result {
    assemble(
        o.out.as_deref().ok_or("missing output")?,
        o.a,
        o.sheet,
        app,
        o.scene.as_deref().ok_or("missing scene")?,
        VANGUARD,
        o.min_delta_e,
    )
}
fn grid(count: usize) -> (usize, usize) {
    // Widen by one tile when that eliminates a ragged last row (24 → 6×4).
    let mut cols = count.saturating_sub(1).isqrt() + 1;
    if !count.is_multiple_of(cols) && count.is_multiple_of(cols + 1) {
        cols += 1;
    }
    (cols, count.div_ceil(cols))
}
fn assemble(
    out: &Path,
    a: Appearance,
    sheet: bool,
    app: &str,
    scene: &str,
    themes: &[rune_ui::DirectionTheme],
    min_delta_e: f64,
) -> Result {
    let mut errors = vec![];
    let mut distances = vec![];
    let (w, h) = tile_size(a);
    let (cols, rows) = grid(themes.len());
    let width = cols * (w + 8) + 8;
    let height = rows * (h + 8) + 8;

    let mut fingerprints = HashMap::new();
    let mut plates = vec![];
    let mut sheets = vec![];
    for mode in ["light", "dark"] {
        let mut pixels = if sheet {
            [30, 30, 31, 255].repeat(width * height)
        } else {
            vec![]
        };
        let mut palette: Vec<(String, Vec<[f64; 3]>)> = vec![];
        for (i, theme) in themes.iter().enumerate() {
            let id = theme.id();
            let name = format!("{app}-{id}-{mode}");
            // All cells use the same PNG encoder. Catch accidental theme fallback
            // before publishing a plausible-looking but duplicated gallery.
            let path = out.join(format!("{name}.png"));
            let bytes = fs::read(&path).map_err(|e| e.to_string())?;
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
            palette.push((name.clone(), colors));
            fs::remove_file(swatch).map_err(|e| e.to_string())?;
            plates.push(json!({"theme":id,"appearance":mode,"file":format!("{name}.png")}));
            if !sheet {
                continue;
            }
            let tile = out.join(format!("{name}.rgba"));
            let data = fs::read(&tile).map_err(|e| e.to_string())?;
            if data.len() != w * h * 4 {
                return Err(format!("invalid tile {name}"));
            }
            for (y, row) in data.chunks_exact(4 * w).enumerate() {
                let dst = 4 * ((8 + i / cols * (h + 8) + y) * width + 8 + i % cols * (w + 8));
                pixels[dst..dst + row.len()].copy_from_slice(row);
            }
            fs::remove_file(tile).map_err(|e| e.to_string())?;
        }
        if sheet {
            let name = format!("{app}-{mode}-contact.png");
            save(&out.join(&name), width, pixels)?;
            sheets.push(name);
        }
    }
    let manifest = json!({
        "app": app, "scene": scene, "scale": a.scale, "logical_size": a.size,
        "contact_sheets": sheets, "plates": plates,
        "swatch_size": SWATCH, "min_delta_e": min_delta_e, "distances": distances,
    });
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
    fn vanguard_fills_both_sheets() {
        let (cols, rows) = grid(VANGUARD.len());
        assert_eq!((cols, rows), (6, 4));
        assert_eq!(cols * rows, VANGUARD.len());
        assert_eq!(crate::APPS.len() * VANGUARD.len() * 2, 480);
        assert_eq!(
            crate::APPS.len() * crate::DirectionTheme::ALL.len() * 2,
            540
        );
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
        for count in 1..=rune_ui::DirectionTheme::ALL.len() {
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
    fn vanguard_gpu() -> Result {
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
        let themes = rune_ui::DirectionTheme::VANGUARD;
        for theme in themes {
            for mode in ["light", "dark"] {
                let name = format!("showcase-{}-{mode}", theme.id());
                let status =
                    std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
                        .args(["--ignored", "--exact", "gpu::gallery::tests::vanguard_gpu"])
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
        assemble(&dir, a, true, "showcase", "view", themes, 1.5)
    }
}
