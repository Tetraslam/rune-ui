//! Status colours, sRGB/OKLab blending helpers, and WCAG / Stevens / CVD contrast verification.

use rune::Color;
use rune_kit::StateColors;

/// How much of a role's signal tints the card under a callout or badge.
pub const WASH: f32 = 0.09;
/// How much of a role's signal tints a callout's or badge's hairline rim.
pub const RIM: f32 = 0.24;

/// An sRGB colour written `0xRRGGBB`, decoded to Rune's linear [`Color`] with the exact IEC
/// 61966-2-1 transfer curve.
pub fn srgb(rgb: u32) -> Color {
    let channel = |shift: u32| decode(((rgb >> shift) & 0xff) as f32 / 255.0);
    Color { r: channel(16), g: channel(8), b: channel(0), a: 1.0 }
}

fn decode(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn encode(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// `t` of the way from `a` to `b` in gamma-encoded sRGB, as a browser composites a translucent
/// tint over an opaque card.
pub fn mix_srgb(a: Color, b: Color, t: f32) -> Color {
    let m = |x: f32, y: f32| decode(encode(x) + (encode(y) - encode(x)) * t);
    Color { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: 1.0 }
}

/// One status role's optical materials in one appearance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Role {
    /// Words and line icons.
    pub ink: Color,
    /// Status dots and other marks under 10 pt.
    pub signal: Color,
}

impl Role {
    pub const fn new(ink: Color, signal: Color) -> Self {
        Self { ink, signal }
    }

    /// The role over `card`: a quiet wash, a restrained rim, the ink, and the signal for marks.
    pub fn over(self, card: Color) -> StateColors {
        StateColors {
            bg: mix_srgb(card, self.signal, WASH),
            border: mix_srgb(card, self.signal, RIM),
            fg: self.ink,
            icon: self.signal,
        }
    }
}

/// The four status roles in one appearance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatusPalette {
    pub success: Role,
    pub warning: Role,
    pub danger: Role,
    pub info: Role,
}

impl StatusPalette {
    pub fn dark() -> Self {
        Self {
            success: Role::new(srgb(0x8de8b8), srgb(0x46c97f)),
            warning: Role::new(srgb(0xfcbe54), srgb(0xf0b429)),
            danger: Role::new(srgb(0xfc9382), srgb(0xeb5a46)),
            info: Role::new(srgb(0x8cb8ff), srgb(0x5b8def)),
        }
    }

    pub fn light() -> Self {
        Self {
            success: Role::new(srgb(0x1d6746), srgb(0x04a341)),
            warning: Role::new(srgb(0x7c4b02), srgb(0xc27c08)),
            danger: Role::new(srgb(0x7f1f29), srgb(0xd0121c)),
            info: Role::new(srgb(0x2558b8), srgb(0x086feb)),
        }
    }

    pub fn for_appearance(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }

    /// Ok, Warn, Danger: the triple a colour-blind reader must still tell apart.
    pub fn triple(self) -> [Role; 3] {
        [self.success, self.warning, self.danger]
    }
}

/// Relative luminance `Y` of an opaque colour (Rune colours are already linear).
pub fn luminance(c: Color) -> f32 {
    c.luminance()
}

/// WCAG 2.1 contrast ratio of `fg` composited over `bg`, from 1 (none) to 21.
pub fn wcag(fg: Color, bg: Color) -> f32 {
    let fg = rune_kit::over(fg, bg);
    let (a, b) = (fg.luminance(), bg.luminance());
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

/// Polarity-aware perceptual contrast Φ of `fg` over `bg`, from Stevens' brightness power law
/// with a 1% flare veil: positive for dark text on a light ground, negative for light on dark.
pub fn stevens(fg: Color, bg: Color) -> f32 {
    let fg = rune_kit::over(fg, bg);
    let (yf, yb) = (fg.luminance() + 0.01, bg.luminance() + 0.01);
    if yb >= yf { 115.0 * (yb.powf(0.55) - yf.powf(0.55)) } else { -115.0 * (yf.powf(0.62) - yb.powf(0.62)) }
}

/// A full dichromacy to simulate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cvd {
    Deuteranopia,
    Protanopia,
}

impl Cvd {
    pub const ALL: [Cvd; 2] = [Cvd::Deuteranopia, Cvd::Protanopia];

    /// Machado, Oliveira & Fernandes (2009), severity 1, on linear sRGB.
    const fn matrix(self) -> [[f32; 3]; 3] {
        match self {
            Cvd::Deuteranopia => [
                [0.367_322, 0.860_646, -0.227_968],
                [0.280_085, 0.672_501, 0.047_413],
                [-0.011_820, 0.042_940, 0.968_881],
            ],
            Cvd::Protanopia => [
                [0.152_286, 1.052_583, -0.204_868],
                [0.114_503, 0.786_281, 0.099_216],
                [-0.003_882, -0.048_116, 1.051_998],
            ],
        }
    }
}

/// `c` as a reader with `cvd` sees it.
pub fn simulate(c: Color, cvd: Cvd) -> Color {
    let m = cvd.matrix();
    let row = |r: [f32; 3]| (r[0] * c.r + r[1] * c.g + r[2] * c.b).clamp(0.0, 1.0);
    Color { r: row(m[0]), g: row(m[1]), b: row(m[2]), a: c.a }
}

/// Euclidean distance in OKLab (`ΔE_OK`); 0.02 is about one just-noticeable difference.
pub fn delta_e(a: Color, b: Color) -> f32 {
    let (a, b) = (a.to_oklab(), b.to_oklab());
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// OKLab lightness `L`, from 0 (black) to 1 (white).
pub fn lightness(c: Color) -> f32 {
    c.to_oklab()[0]
}
