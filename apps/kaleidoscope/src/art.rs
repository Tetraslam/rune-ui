//! Small screen prints. Work in film coordinates, then sample either a full
//! one-sheet or a wide extraction from its optical centre. Cache the negatives,
//! not their titles: type stays sharp even when resizing the library.
use super::COUNT;
use rune::{El, Pixels, el, text, tok::TextStyle};
use rune_ui::{color::srgb, fonts};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
    sync::OnceLock,
};
static PRINTS: [[OnceLock<Pixels>; COUNT]; 2] = [const { [const { OnceLock::new() }; COUNT] }; 2];
const PALETTES: [[u32; 4]; 12] = [
    [0x131824, 0xbe3926, 0xff9758, 0xffefb0],
    [0x061627, 0x095363, 0x86cbc7, 0xfff6d6],
    [0x251321, 0xb02d26, 0xe85632, 0xffeace],
    [0x0a1428, 0x594e77, 0xdf9285, 0xffd4ae],
    [0x081b21, 0x21615a, 0x98c7ac, 0xffe3ac],
    [0x171228, 0xbe552b, 0xfaa932, 0xffeed0],
    [0x191727, 0x6b3e75, 0xf09485, 0xffd5b2],
    [0x06131e, 0x16618e, 0x65c4d5, 0xfaf1dc],
    [0x181517, 0x603132, 0xcd1a2c, 0xffdcaf],
    [0x052626, 0x367576, 0x73b5ae, 0xedebbd],
    [0x1d2033, 0x4b6698, 0xaebdd3, 0xffeddb],
    [0x221524, 0x80302b, 0xe67130, 0xffce78],
];
fn hash(n: u32) -> f32 {
    let a = (n ^ 0x5ad417).wrapping_mul(0x7feb352d);
    let b = (a ^ (a >> 16)).wrapping_mul(0x846ca68b);
    b as f32 / u32::MAX as f32
}
fn noise(x: f32) -> f32 {
    let i = x.floor() as i32 as u32;
    hash(i) + (hash(i.wrapping_add(1)) - hash(i)) * (x - x.floor())
}
fn ridge(x: f32) -> f32 {
    noise(x) * 0.17 + noise(x * 4.) * 0.065 + noise(x * 19.) * 0.024 + noise(x * 87.) * 0.011
}
fn print(id: usize, wide: bool, w: usize, h: usize) -> Vec<u8> {
    // Dispatch once per print so each scanline has a single illustration and
    // the compiler can lift its constant colours and geometry out of the loop.
    macro_rules! draw {
        ($($kind:literal),*) => {
            match (id + id / 12 * 3) % 12 {
                $($kind => render::<$kind>(id, wide, w, h),)*
                _ => unreachable!(),
            }
        };
    }
    draw!(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11)
}

fn render<const KIND: usize>(id: usize, wide: bool, w: usize, h: usize) -> Vec<u8> {
    let mut data = vec![255; w * h * 4];
    let [black, shade, mid, light] = PALETTES[(id + id / 12 * 5) % 12];
    let phase = id as f32 * 13.77;
    let kind = KIND;
    // Mountain profiles depend on the column, not the pixel. The six layers
    // used to evaluate 24 octaves of noise for every scanline.
    let mut profiles = vec![[0.; 7]; w];
    if matches!(kind, 0 | 1 | 4 | 10) {
        for (i, profile) in profiles[..w].iter_mut().enumerate() {
            let x = i as f32 / w as f32;
            let seed = x + phase;
            match kind {
                1 => profile[0] = ridge(seed * 2.),
                10 => profile[0] = ridge(seed * 5.),
                _ => {
                    for (k, edge) in profile[..6].iter_mut().enumerate() {
                        let f = k as f32;
                        *edge = 0.44
                            + f * 0.127
                            + ridge(seed * 3.4 + f * 4.2)
                            + (x - 0.5) * (f * 2.).cos() * 0.37;
                    }
                    if kind == 4 {
                        profile[6] = noise(seed * 109.) * 0.075;
                    }
                }
            }
        }
    }
    if kind == 6 {
        for (i, profile) in profiles.iter_mut().enumerate() {
            let x = i as f32 / w as f32;
            for (k, top) in profile[..4].iter_mut().enumerate() {
                let f = k as f32;
                let z = x * (20. - 3. * f) + f * 7. + phase;
                *top = 0.52 + 0.12 * f + hash(z.floor() as u32) * 0.37;
            }
        }
    }
    for (j, row) in data.chunks_exact_mut(w * 4).enumerate() {
        let y = (j as f32 - h as f32 / 2.) / w as f32
            + if wide && matches!(kind, 0 | 4 | 10) {
                0.61
            } else {
                0.75
            };
        let snow_ridge = if kind == 10 { ridge(y * 5.) } else { 0. };
        let fade = if wide {
            0.
        } else {
            ((y - 1.02) * 2.4).clamp(0., 0.91)
        };
        let v = y - 0.71;
        let wave = if kind == 9 && v > 0. {
            (noise(y * 290.) - 0.5) * v * 0.32
        } else {
            0.
        };
        let ripple_y = if kind == 1 && y > 0.88 {
            noise(y * 270.) * 0.17
        } else {
            0.
        };
        let dark = (fade * 256.) as i32;
        for (i, (profile, pixel)) in profiles.iter().zip(row.as_chunks_mut::<4>().0).enumerate() {
            let x = i as f32 / w as f32;
            let u = x - 0.5;
            let r = (u * u + v * v).sqrt();
            let grain = hash((j * w + i) as u32);
            let seed = x + phase;
            let (a, b, t) = match kind {
                8 => {
                    // A shaft of light in a concrete passage.
                    let d = u.abs().max(v.abs() * 0.6);
                    if d < 0.055 {
                        (light, mid, y * 0.43)
                    } else if v * 0.6 > u.abs() && u.abs() < 0.035 + (v - 0.09) * 0.44 {
                        (mid, black, v * 1.7)
                    } else if u.abs() > v.abs() * 0.6 {
                        (
                            black,
                            mid,
                            (d * 11.).fract().powi(4) * if u < 0. { 0.9 } else { 0.55 },
                        )
                    } else {
                        (black, shade, 0.3 + d)
                    }
                }
                9 => {
                    let d = u + wave;
                    if v.abs() < 0.018 + 0.056 * (1. - (d * 5.).abs()).max(0.)
                        || ((d - 0.06).abs() < 0.027 && v.abs() < 0.18)
                        || (d - 0.06).powi(2) + (v.abs() - 0.2).powi(2) < 0.0023
                    {
                        (black, shade, v.max(0.) * 3.)
                    } else if d * d + (v.abs() - 0.16).powi(2) < 0.034 {
                        (light, mid, v.max(0.) * 2.)
                    } else {
                        (shade, mid, 1. - v.abs() * 1.7 + wave)
                    }
                }
                10 => {
                    let peak = 0.38 + (u + 0.04).abs() * 0.87 + profile[0] * 0.52;
                    let snow = u + 0.04 + (snow_ridge - 0.12) * (y - 0.42) * 2.4;
                    if y > peak {
                        if snow > 0. {
                            (shade, black, (y - 0.5) * 1.27)
                        } else {
                            (light, shade, (y - peak) * 2.8 + noise(92. * (x + y)) * 0.36)
                        }
                    } else if grain > 0.996 {
                        (light, light, 0.)
                    } else {
                        (shade, mid, y)
                    }
                }
                11 => {
                    let angle = v + u * 0.47;
                    let orbit = (u * u + angle * angle * 19.).sqrt();
                    if (0.31..0.48).contains(&orbit) && (angle > 0. || r > 0.253) {
                        (light, mid, (orbit * 117.).fract() * 0.8)
                    } else if r < 0.253 {
                        (
                            mid,
                            black,
                            0.5 + u * 2.1 + v + noise((v + u * 0.47) * 51.) * 0.14,
                        )
                    } else if grain > 0.998 {
                        (light, light, 0.)
                    } else {
                        (black, shade, 1. - r * 1.4)
                    }
                }
                0 | 4 => {
                    let offset = if kind == 0 { 0.14 } else { -0.18 };
                    let mut c = if (u - offset).powi(2) + (v + 0.17).powi(2) < 0.033 {
                        (light, light, 0.)
                    } else {
                        (mid, light, y * 0.61)
                    };
                    for (k, &edge) in profile[..6].iter().enumerate() {
                        let f = k as f32;
                        if y > edge - profile[6] {
                            c = (shade, black, (f / 5. + (y - edge) * 0.33).min(1.))
                        }
                    }
                    for (bx, by) in [(0.28, 0.43), (0.36, 0.46), (0.31, 0.5)] {
                        let dx = (x - bx).abs();
                        if dx < 0.031 && (y - by + dx * 0.42).abs() < 0.004 - dx * 0.09 {
                            c = (black, black, 0.)
                        }
                    }
                    c
                }
                1 => {
                    let dx = x - 0.54;
                    let dy = 0.88 - y;
                    if dy < 0. {
                        let ripple = ripple_y + noise(x * 9. + (y * 170.).floor()) * 0.13;
                        if dx.abs() + ripple < 0.23 && dy > -0.35 {
                            (light, mid, -dy * 3.)
                        } else {
                            (shade, black, -dy * 2. + ripple)
                        }
                    } else if dy < 0.03 && dx.abs() < 0.065 + dy * 0.63 {
                        (black, black, 0.)
                    } else if dy > 0.04
                        && dy < 0.35
                        && dx.abs() < (0.36 - dy) * 0.32
                        && dx.abs() > 0.005
                    {
                        (light, mid, if dx < 0. { 0. } else { 0.52 })
                    } else if y > 0.59 + profile[0] + 0.19 - u.abs() * 0.43 {
                        (shade, black, 0.15)
                    } else {
                        (shade, light, y * 1.2)
                    }
                }
                2 => {
                    let k = (y * 46.).floor() / 46.;
                    let arch = (u * u + (v + 0.04).min(0.).powi(2)).sqrt();
                    if k > 0.89 - u * 0.52 {
                        (black, shade, (y * 46.).fract() * 0.8)
                    } else if arch < 0.163 {
                        (light, mid, y * 0.65)
                    } else if arch < 0.39 {
                        (shade, black, (arch * 36.).fract() * 0.57 + 0.28)
                    } else {
                        (mid, shade, x)
                    }
                }
                3 => {
                    if r < 0.245 {
                        (black, shade, r.powi(8) * 23000.)
                    } else if (v + u * 0.36).abs() < 0.004 || grain > 0.9985 {
                        (light, light, 0.)
                    } else {
                        (
                            black,
                            light,
                            (0.024 / (r - 0.244)).powf(0.79) + 0.21 * (1. - r),
                        )
                    }
                }
                5 => {
                    let d = (u * u + v * v).sqrt();
                    if d < 0.055 {
                        (black, black, 0.)
                    } else if d < 0.4 && (d * 53. + v.atan2(u) * 0.96).fract() > 0.34 {
                        (black, shade, d)
                    } else {
                        (mid, light, x * y * 0.6)
                    }
                }
                6 => {
                    let mut c = if r < 0.27 {
                        (light, mid, r)
                    } else {
                        (shade, mid, y)
                    };
                    for (k, &top) in profile[..4].iter().enumerate().rev() {
                        if y <= top {
                            continue;
                        }
                        let f = k as f32;
                        let z = x * (20. - 3. * f) + f * 7. + phase;
                        c = if z.fract() < 0.82
                            && (z * 6.).fract() < 0.33
                            && (y * 62.).fract() < 0.48
                            && hash((z * 6.).floor() as u32 + (y * 62.).floor() as u32 * 57) > 0.61
                        {
                            (light, mid, f * 0.26)
                        } else {
                            (shade, black, 0.27 * f + 0.1)
                        };
                        break;
                    }
                    c
                }
                _ => {
                    let z = v + 0.16 * (x * 4. + y * 3.).sin() + 0.06 * (seed * 7. + y).cos();
                    if (z * 36. - (z * 36.).floor()) < 0.18 && z > -0.4 {
                        (light, mid, y * 0.55)
                    } else {
                        (shade, black, y * 0.65)
                    }
                }
            };
            // Fixed-point weights sum to 256. Quantize once for all three inks.
            let hi = (t.clamp(0., 1.) * (256 - dark) as f32) as i32;
            let lo = 256 - dark - hi;
            let grain = ((grain - 0.5) * 6912.) as i32;
            for (channel, shift) in pixel.iter_mut().zip([16, 8, 0]) {
                let ch = |c: u32| ((c >> shift) & 255u32) as i32;
                *channel =
                    ((ch(a) * lo + ch(b) * hi + ch(black) * dark + grain) >> 8).clamp(0, 255) as u8;
            }
        }
    }
    data
}
#[derive(Clone, Copy)]
struct Negative {
    id: usize,
    wide: bool,
    image: &'static Pixels,
}

fn expose(batch: &[Negative]) {
    let draw = |group: &[Negative]| {
        for &Negative { id, wide, image } in group {
            let (w, h) = if wide { (320, 180) } else { (192, 288) };
            image.set(w as u32, h as u32, print(id, wide, w, h));
        }
    };
    if batch.len() < 3 || cfg!(target_arch = "wasm32") {
        return draw(batch);
    }
    let workers = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(6);
    std::thread::scope(|scope| {
        let mut groups = batch.chunks(batch.len().div_ceil(workers));
        let first = groups.next().unwrap_or_default();
        for group in groups {
            if std::thread::Builder::new()
                .spawn_scoped(scope, move || draw(group))
                .is_err()
            {
                draw(group);
            }
        }
        draw(first);
    });
}

// Virtualization probes rows against an estimated viewport before it clips to
// the shelf. Bind the handle now, expose the negative only on actual mount.
pub fn still(id: usize, wide: bool) -> El {
    let image = PRINTS[usize::from(wide)][id].get_or_init(Pixels::new);
    let still = el()
        .key(format!("print-{id}-{wide}"))
        .pixels(image)
        .a11y_hidden();
    if image.size().0 != 0 {
        return still;
    }
    still.on_mount_any(move |tx| {
        tx.live_only();
        if image.size().0 != 0 {
            return;
        }
        // Rune delivers a round of mounts together, then resolves their layout
        // reads before painting. The callback owns this batch; dropping a
        // cancelled transaction cannot strand negatives in the next round.
        thread_local! {
            static PENDING: RefCell<Weak<RefCell<Vec<Negative>>>> = const { RefCell::new(Weak::new()) };
        }
        PENDING.with_borrow_mut(|pending| {
            let negative = Negative { id, wide, image };
            if let Some(batch) = pending.upgrade() {
                let mut batch = batch.borrow_mut();
                if !batch.iter().any(|n| n.id == id && n.wide == wide) {
                    batch.push(negative);
                }
            } else {
                let batch = Rc::new(RefCell::new(vec![negative]));
                *pending = Rc::downgrade(&batch);
                tx.read_layout_erased(format!("print-{id}-{wide}"), move |_, _, tx| {
                    expose(&batch.borrow());
                    tx.live_only();
                });
            }
        });
    })
}
// Keep only the current full-size gallery negative, independent of thumbnail cache.
pub fn enlargement(id: usize) -> El {
    thread_local! {static FULL:RefCell<Option<(usize,Pixels)>>=const {RefCell::new(None)};}
    FULL.with_borrow_mut(|slot| {
        if let Some((cached, image)) = slot
            && *cached == id
        {
            return el().pixels(image).a11y_hidden();
        }
        el().pixels(
            &slot
                .insert((id, Pixels::from_rgba(1280, 720, print(id, true, 1280, 720))))
                .1,
        )
    })
}
pub fn poster(id: usize, title: &str, w: f32, wide: bool) -> El {
    if wide {
        return still(id, true);
    }
    let family = [
        fonts::INSCRIPTION,
        fonts::GARAMOND,
        fonts::CONDENSED,
        fonts::SQUARE,
        fonts::MINCHO,
        fonts::GEOMETRIC,
    ][id % 6];
    let name = if id % 6 == 1 {
        title.to_owned()
    } else {
        title.to_uppercase()
    };
    let base = TextStyle::new(32., 700.).family(family).tracking(1.12);
    let measured = fonts::measure_cached(base, &name);
    let size = (w * 0.86 * 32. / measured.max(1.)).min(w * 0.19);
    still(id, false).child(
        el().absolute(0., w * 1.09)
            .size(w, w * 0.28)
            .center()
            .child(
                text(name)
                    .nowrap()
                    .font(
                        TextStyle::new(size, 700.)
                            .family(family)
                            .tracking(size * 0.035)
                            .lh(size * 1.4),
                    )
                    .color(srgb(0xfff1d8)),
            ),
    )
}

#[test]
fn opening_shelf_only_exposes_visible_negatives() {
    let spec = super::spec();
    let mut s = super::Library::default();
    s.ws.set_theme(rune_ui::DirectionTheme::Lens);
    s.ws.dark = Some(true);
    let mut rt = rune::Runtime::new(s, spec.view, spec.size, rune::Env::new(true, 1.5));
    rt.frame(0.);
    let cold: Vec<_> = PRINTS[0]
        .iter()
        .enumerate()
        .filter_map(|(i, p)| p.get().filter(|image| image.size().0 > 0).map(|_| i))
        .collect();
    assert_eq!(cold, (0..12).collect::<Vec<_>>());
    assert!(PRINTS[1].iter().all(|p| p.get().is_none()));
}
