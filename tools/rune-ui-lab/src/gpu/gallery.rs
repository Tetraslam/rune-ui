use super::*;
use crate::{Options, VANGUARD};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

// Box-filter full-resolution pixels, preserving the aspect ratio even at fractional DPI.
fn tile_size(o: &Options) -> (usize, usize) {
    let (w, h) = o.a.size;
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

pub fn plate<S: Demo>(o: &Options) -> Result {
    let base = o.out.as_ref().ok_or("missing output")?;
    let mut s = S::app(S::spec()).headless_stepper(config(o.a, S::CASES[0], 120))?;
    s.step_frames(4)?;
    let frame = s.read_rgba_buffer()?;
    s.finish()?;
    if o.sheet {
        fs::write(base.with_extension("rgba"), thumbnail(&frame, tile_size(o)))
            .map_err(|e| e.to_string())?;
    }
    save(
        &base.with_extension("png"),
        frame.width as usize,
        frame.bytes,
    )
}

pub fn manifest(o: &Options, app: &str) -> Result {
    let out = o.out.as_ref().ok_or("missing output")?;
    let (w, h) = tile_size(o);
    let width = 3 * (w + 8) + 8;
    let height = VANGUARD.len().div_ceil(3) * (h + 8) + 8;
    let sheet = o.sheet;
    let mut fingerprints = HashMap::new();
    let mut plates = vec![];
    let mut sheets = vec![];
    for mode in ["light", "dark"] {
        let mut pixels = if sheet {
            [30, 30, 31, 255].repeat(width * height)
        } else {
            vec![]
        };
        for (i, theme) in VANGUARD.iter().enumerate() {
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
                return Err(format!("{name} duplicates {}", previous.display()));
            }
            plates.push(format!(
                r#"{{"theme":"{id}","appearance":"{mode}","file":"{name}.png"}}"#
            ));
            if !sheet {
                continue;
            }
            let tile = out.join(format!("{name}.rgba"));
            let data = fs::read(&tile).map_err(|e| e.to_string())?;
            if data.len() != w * h * 4 {
                return Err(format!("invalid tile {name}"));
            }
            for (y, row) in data.chunks_exact(4 * w).enumerate() {
                let dst = 4 * ((8 + i / 3 * (h + 8) + y) * width + 8 + i % 3 * (w + 8));
                pixels[dst..dst + row.len()].copy_from_slice(row);
            }
            fs::remove_file(tile).map_err(|e| e.to_string())?;
        }
        if sheet {
            let name = format!("{app}-{mode}-contact.png");
            save(&out.join(&name), width, pixels)?;
            sheets.push(format!(r#""{name}""#));
        }
    }
    let json = format!(
        r#"{{"app":"{app}","scale":{},"logical_size":[{},{}],"contact_sheets":[{}],"plates":[{}]}}"#,
        o.a.scale,
        o.a.size.0,
        o.a.size.1,
        sheets.join(","),
        plates.join(",\n")
    );
    fs::write(out.join("manifest.json"), json).map_err(|e| e.to_string())
}
