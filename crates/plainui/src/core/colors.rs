//! PlainUI's original colour system.
//!
//! Colours are authored in the perceptually uniform **OKLCH** colour
//! space and converted to GPUI's [`Rgba`]/[`Hsla`] types at the boundary.
//! The built-in palette is *original*: families are defined by an OKLCH
//! hue and base chroma, a shared perceptual lightness ladder and chroma
//! profile, and gamut mapping by chroma reduction in OKLCH (preserving
//! perceptual lightness and hue). No Tailwind (or any other library's)
//! palette values, names-as-data, or generation algorithm are copied;
//! only the general idea of numbered tonal steps per family is shared.
//!
//! Default palette values are compile-time constants
//! ([`palette_data`] holds sRGB bytes generated once from the published
//! ladder/profile/family parameters with the same algorithm implemented
//! here — tests assert the two agree). Runtime families built with
//! [`ColorFamily::from_hue_chroma`] compute their ramp on demand with the
//! same conversion code; [`Oklch`] conversions are pure, allocation-free
//! functions.
//!
//! Conventions:
//! - `l` is OKLCH lightness in `0.0..=1.0`.
//! - `c` is OKLCH chroma, normally `0.0..=0.4`.
//! - `h` is OKLCH hue in **degrees**, normalised to `0.0..360.0`.
//! - `a` is alpha in `0.0..=1.0`.
//!
//! # Example
//!
//! ```rust
//! use plainui::colors::{Oklch, Shade, palette};
//!
//! let scarlet_500 = palette::SCARLET.get(Shade::S500);
//! let custom = Oklch::new(0.62, 0.15, 250.0); // perceptually balanced blue
//! let rgba = custom.to_rgba(); // gamut-mapped into sRGB
//! assert_eq!(rgba.a, 1.0);
//! ```

use gpui::{Hsla, Rgba};

#[path = "colors_palette_data.rs"]
#[allow(clippy::unreadable_literal)]
mod palette_data;

/// Perceptual lightness (OKLCH `L`) for each [`Shade`], light → dark.
///
/// One shared ladder keeps every family's tonal steps perceptually
/// comparable: step *N* of any family has the same OKLCH lightness.
pub const SHADE_LIGHTNESS: [f32; 11] = [
    0.975, 0.945, 0.895, 0.825, 0.735, 0.645, 0.555, 0.465, 0.380, 0.300, 0.225,
];

/// Chroma profile multiplier for each [`Shade`], relative to a family's
/// base chroma. Chroma peaks in the middle steps and tapers at both ends,
/// which keeps very light/dark steps from clipping harshly at the gamut
/// boundary and preserves a soft, print-like character at the extremes.
pub const SHADE_CHROMA_PROFILE: [f32; 11] = [
    0.16, 0.32, 0.52, 0.72, 0.90, 1.00, 1.00, 0.92, 0.80, 0.62, 0.45,
];

/// Opaque black.
pub const BLACK: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

/// Opaque white.
pub const WHITE: Rgba = Rgba {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};

/// Fully transparent black (`rgb(0,0,0)` with alpha `0`).
pub const TRANSPARENT: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

/// One tonal step of a colour family: `50` (lightest) through `950`
/// (darkest). The numbering is a perceptual ladder shared by every
/// family, not a copy of any other system's scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Shade {
    /// Lightest step (50).
    S50,
    /// Step 100.
    S100,
    /// Step 200.
    S200,
    /// Step 300.
    S300,
    /// Step 400.
    S400,
    /// Step 500 — the family's reference step.
    #[default]
    S500,
    /// Step 600.
    S600,
    /// Step 700.
    S700,
    /// Step 800.
    S800,
    /// Step 900.
    S900,
    /// Darkest step (950).
    S950,
}

impl Shade {
    /// All shades, lightest first.
    pub const ALL: [Shade; 11] = [
        Shade::S50,
        Shade::S100,
        Shade::S200,
        Shade::S300,
        Shade::S400,
        Shade::S500,
        Shade::S600,
        Shade::S700,
        Shade::S800,
        Shade::S900,
        Shade::S950,
    ];

    /// Numeric step label (`50`, `100`, …, `950`).
    #[must_use]
    pub const fn step(self) -> u32 {
        match self {
            Shade::S50 => 50,
            Shade::S100 => 100,
            Shade::S200 => 200,
            Shade::S300 => 300,
            Shade::S400 => 400,
            Shade::S500 => 500,
            Shade::S600 => 600,
            Shade::S700 => 700,
            Shade::S800 => 800,
            Shade::S900 => 900,
            Shade::S950 => 950,
        }
    }

    /// Index into per-family arrays (`0` for step 50 … `10` for step 950).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Shade::S50 => 0,
            Shade::S100 => 1,
            Shade::S200 => 2,
            Shade::S300 => 3,
            Shade::S400 => 4,
            Shade::S500 => 5,
            Shade::S600 => 6,
            Shade::S700 => 7,
            Shade::S800 => 8,
            Shade::S900 => 9,
            Shade::S950 => 10,
        }
    }

    /// Shade at `index` (`0..=10`), or `None` when out of range.
    #[must_use]
    pub const fn from_index(index: usize) -> Option<Shade> {
        match index {
            0 => Some(Shade::S50),
            1 => Some(Shade::S100),
            2 => Some(Shade::S200),
            3 => Some(Shade::S300),
            4 => Some(Shade::S400),
            5 => Some(Shade::S500),
            6 => Some(Shade::S600),
            7 => Some(Shade::S700),
            8 => Some(Shade::S800),
            9 => Some(Shade::S900),
            10 => Some(Shade::S950),
            _ => None,
        }
    }

    /// OKLCH lightness of this step (from [`SHADE_LIGHTNESS`]).
    #[must_use]
    pub const fn lightness(self) -> f32 {
        SHADE_LIGHTNESS[self.index()]
    }

    /// Chroma-profile multiplier of this step.
    #[must_use]
    pub const fn chroma_profile(self) -> f32 {
        SHADE_CHROMA_PROFILE[self.index()]
    }
}

fn srgb_channel_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb_channel(linear: f32) -> f32 {
    if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

/// Colour in the OKLab colour space (perceptual opponent coordinates).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklab {
    /// Lightness `L`, normally `0.0..=1.0`.
    pub l: f32,
    /// Green–red opponent axis `a`.
    pub a: f32,
    /// Blue–yellow opponent axis `b`.
    pub b: f32,
    /// Alpha `0.0..=1.0`.
    pub alpha: f32,
}

/// Colour in the OKLCH colour space: perceptual lightness, chroma, hue.
///
/// This is PlainUI's authoring space. Convert to GPUI colours with
/// [`Oklch::to_rgba`] (gamut-mapped) or [`Oklch::to_hsla`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    /// Lightness `L` in `0.0..=1.0` (clamped by constructors).
    pub l: f32,
    /// Chroma `C`, `>= 0.0` (negatives are clamped to `0.0`).
    pub c: f32,
    /// Hue `h` in degrees, normalised to `0.0..360.0`.
    pub h: f32,
    /// Alpha `0.0..=1.0` (clamped by constructors).
    pub alpha: f32,
}

impl Oklch {
    /// Create an opaque OKLCH colour. Lightness/alpha are clamped to
    /// `0.0..=1.0`, chroma to `>= 0.0`, hue wraps into `0.0..360.0`.
    #[must_use]
    pub fn new(l: f32, c: f32, h: f32) -> Oklch {
        Oklch {
            l: l.clamp(0.0, 1.0),
            c: c.max(0.0),
            h: h.rem_euclid(360.0),
            alpha: 1.0,
        }
    }

    /// Create an OKLCH colour with an explicit alpha (`0.0..=1.0`).
    #[must_use]
    pub fn with_alpha(l: f32, c: f32, h: f32, alpha: f32) -> Oklch {
        let mut colour = Oklch::new(l, c, h);
        colour.alpha = alpha.clamp(0.0, 1.0);
        colour
    }

    /// Same colour with a different alpha (`0.0..=1.0`, clamped).
    #[must_use]
    pub fn alpha(self, alpha: f32) -> Oklch {
        Oklch {
            alpha: alpha.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Same colour with lightness shifted by `delta` (clamped `0.0..=1.0`).
    #[must_use]
    pub fn shifted_lightness(self, delta: f32) -> Oklch {
        Oklch {
            l: (self.l + delta).clamp(0.0, 1.0),
            ..self
        }
    }

    /// Same colour with chroma multiplied by `factor` (`>= 0.0`).
    #[must_use]
    pub fn scaled_chroma(self, factor: f32) -> Oklch {
        Oklch {
            c: (self.c * factor).max(0.0),
            ..self
        }
    }

    /// Convert to OKLab (LCh → Lab, preserving alpha).
    #[must_use]
    pub fn to_oklab(self) -> Oklab {
        let hue_rad = self.h.to_radians();
        Oklab {
            l: self.l,
            a: self.c * hue_rad.cos(),
            b: self.c * hue_rad.sin(),
            alpha: self.alpha,
        }
    }

    /// Build from OKLab (Lab → LCh, preserving alpha).
    #[must_use]
    pub fn from_oklab(lab: Oklab) -> Oklch {
        let c = lab.a.hypot(lab.b);
        #[allow(clippy::manual_clamp)]
        let h = if c == 0.0 {
            0.0
        } else {
            lab.b.atan2(lab.a).to_degrees().rem_euclid(360.0)
        };
        Oklch {
            l: lab.l.clamp(0.0, 1.0),
            c,
            h,
            alpha: lab.alpha.clamp(0.0, 1.0),
        }
    }

    // Published Ottosson matrix coefficients: truncating them to satisfy
    // readable-literal lints would measurably shift converted colours.
    #[allow(clippy::excessive_precision, clippy::unreadable_literal)]
    fn to_linear_srgb(self) -> [f32; 3] {
        let lab = self.to_oklab();
        let l_ = lab.l + 0.3963377774 * lab.a + 0.2158037573 * lab.b;
        let m_ = lab.l - 0.1055613458 * lab.a - 0.0638541728 * lab.b;
        let s_ = lab.l - 0.0894841775 * lab.a - 1.2914855480 * lab.b;
        let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
        [
            4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3,
            -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3,
            -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3,
        ]
    }

    fn in_srgb_gamut(self) -> bool {
        self.to_linear_srgb()
            .iter()
            .all(|channel| (-1e-6..=1.0 + 1e-6).contains(channel))
    }

    /// Reduce chroma (preserving lightness and hue) until the colour fits
    /// the sRGB gamut. Bisection over chroma scale; allocation-free.
    #[must_use]
    pub fn gamut_mapped(self) -> Oklch {
        if self.in_srgb_gamut() {
            return self;
        }
        let (mut lo, mut hi) = (0.0_f32, self.c);
        for _ in 0..24 {
            let mid = f32::midpoint(lo, hi);
            let candidate = Oklch { c: mid, ..self };
            if candidate.in_srgb_gamut() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Oklch { c: lo, ..self }
    }

    /// Convert to GPUI [`Rgba`], gamut-mapping chroma into sRGB.
    #[must_use]
    pub fn to_rgba(self) -> Rgba {
        let [r, g, b] = self.gamut_mapped().to_linear_srgb();
        Rgba {
            r: linear_to_srgb_channel(r).clamp(0.0, 1.0),
            g: linear_to_srgb_channel(g).clamp(0.0, 1.0),
            b: linear_to_srgb_channel(b).clamp(0.0, 1.0),
            a: self.alpha,
        }
    }

    /// Convert to GPUI [`Rgba`] by clamping channels (no chroma search).
    ///
    /// Prefer [`Oklch::to_rgba`]: clamping can shift hue noticeably for
    /// highly saturated colours.
    #[must_use]
    pub fn to_rgba_clamped(self) -> Rgba {
        let [r, g, b] = self.to_linear_srgb();
        Rgba {
            r: linear_to_srgb_channel(r).clamp(0.0, 1.0),
            g: linear_to_srgb_channel(g).clamp(0.0, 1.0),
            b: linear_to_srgb_channel(b).clamp(0.0, 1.0),
            a: self.alpha,
        }
    }

    /// Convert from GPUI [`Rgba`] (sRGB → linear → OKLab → OKLCH).
    #[must_use]
    #[allow(clippy::excessive_precision, clippy::unreadable_literal)]
    pub fn from_rgba(colour: Rgba) -> Oklch {
        let r = srgb_channel_to_linear(colour.r.clamp(0.0, 1.0));
        let g = srgb_channel_to_linear(colour.g.clamp(0.0, 1.0));
        let b = srgb_channel_to_linear(colour.b.clamp(0.0, 1.0));
        let l_ = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let m_ = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let s_ = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        Oklch::from_oklab(Oklab {
            l: 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
            a: 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
            b: 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
            alpha: colour.a.clamp(0.0, 1.0),
        })
    }

    /// Convert to GPUI [`Hsla`] (via the gamut-mapped sRGB value).
    #[must_use]
    pub fn to_hsla(self) -> Hsla {
        Hsla::from(self.to_rgba())
    }

    /// Convert from GPUI [`Hsla`].
    #[must_use]
    pub fn from_hsla(colour: Hsla) -> Oklch {
        Oklch::from_rgba(Rgba::from(colour))
    }
}

impl From<Rgba> for Oklch {
    fn from(colour: Rgba) -> Oklch {
        Oklch::from_rgba(colour)
    }
}

impl From<Oklch> for Rgba {
    fn from(colour: Oklch) -> Rgba {
        colour.to_rgba()
    }
}

impl From<Hsla> for Oklch {
    fn from(colour: Hsla) -> Oklch {
        Oklch::from_hsla(colour)
    }
}

impl From<Oklch> for Hsla {
    fn from(colour: Oklch) -> Hsla {
        colour.to_hsla()
    }
}

/// Colour manipulation and metrics on GPUI [`Rgba`] values.
///
/// [`lighten`]/[`darken`]/[`saturate`]/[`desaturate`] operate in OKLCH
/// (perceptually uniform); [`tint`]/[`shade`]/[`mix`] operate in sRGB
/// space, matching how designers usually mean those words.
pub mod manipulate {
    use super::{Oklch, WHITE};
    use gpui::Rgba;

    /// Set alpha to `alpha` (clamped `0.0..=1.0`), keeping RGB.
    #[must_use]
    pub fn with_opacity(colour: Rgba, alpha: f32) -> Rgba {
        Rgba {
            a: alpha.clamp(0.0, 1.0),
            ..colour
        }
    }

    /// Multiply alpha by `factor` (clamped `0.0..=1.0`).
    #[must_use]
    pub fn multiply_opacity(colour: Rgba, factor: f32) -> Rgba {
        Rgba {
            a: colour.a * factor.clamp(0.0, 1.0),
            ..colour
        }
    }

    /// Linear interpolation between two colours in sRGB space.
    /// `t = 0.0` yields `from`, `t = 1.0` yields `to` (clamped).
    #[must_use]
    pub fn mix(from: Rgba, to: Rgba, t: f32) -> Rgba {
        let t = t.clamp(0.0, 1.0);
        Rgba {
            r: from.r + (to.r - from.r) * t,
            g: from.g + (to.g - from.g) * t,
            b: from.b + (to.b - from.b) * t,
            a: from.a + (to.a - from.a) * t,
        }
    }

    /// Mix toward white by `amount` (`0.0..=1.0`).
    #[must_use]
    pub fn tint(colour: Rgba, amount: f32) -> Rgba {
        mix(colour, WHITE, amount)
    }

    /// Mix toward black by `amount` (`0.0..=1.0`).
    #[must_use]
    pub fn shade(colour: Rgba, amount: f32) -> Rgba {
        mix(colour, super::BLACK, amount)
    }

    /// Increase perceptual lightness by `delta` in OKLCH `L`.
    #[must_use]
    pub fn lighten(colour: Rgba, delta: f32) -> Rgba {
        Oklch::from_rgba(colour).shifted_lightness(delta).to_rgba()
    }

    /// Decrease perceptual lightness by `delta` in OKLCH `L`.
    #[must_use]
    pub fn darken(colour: Rgba, delta: f32) -> Rgba {
        lighten(colour, -delta)
    }

    /// Scale OKLCH chroma by `factor` (`1.5` saturates, `0.5` desaturates).
    #[must_use]
    pub fn saturate(colour: Rgba, factor: f32) -> Rgba {
        Oklch::from_rgba(colour)
            .scaled_chroma(factor.max(0.0))
            .to_rgba()
    }

    /// Scale OKLCH chroma by `factor` (`0.0` fully desaturates).
    #[must_use]
    pub fn desaturate(colour: Rgba, factor: f32) -> Rgba {
        saturate(colour, factor.max(0.0))
    }

    /// WCAG relative luminance (`0.0` black … `1.0` white).
    #[must_use]
    pub fn relative_luminance(colour: Rgba) -> f32 {
        let linear = |channel: f32| {
            let c = channel.clamp(0.0, 1.0);
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(colour.r) + 0.7152 * linear(colour.g) + 0.0722 * linear(colour.b)
    }

    /// WCAG contrast ratio between two colours (`1.0` … `21.0`).
    #[must_use]
    pub fn contrast_ratio(first: Rgba, second: Rgba) -> f32 {
        let l1 = relative_luminance(first);
        let l2 = relative_luminance(second);
        let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (lighter + 0.05) / (darker + 0.05)
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn rgba_to_hex_u32(colour: Rgba) -> u32 {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u32;
    (byte(colour.r) << 16) | (byte(colour.g) << 8) | byte(colour.b)
}

/// Format a colour as `#rrggbb` when fully opaque, else `#rrggbbaa`.
/// Allocates a `String`; intended for display/clipboard, not render paths.
#[must_use]
pub fn to_hex_string(colour: Rgba) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let alpha = (colour.a.clamp(0.0, 1.0) * 255.0).round() as u32;
    if alpha >= 255 {
        format!("#{:06x}", rgba_to_hex_u32(colour))
    } else {
        format!("#{:06x}{:02x}", rgba_to_hex_u32(colour), alpha)
    }
}

/// Parse `#rgb`, `#rgba`, `#rrggbb`, or `#rrggbbaa` (leading `#` optional).
/// Returns `None` for malformed input. Allocation-free.
#[must_use]
pub fn parse_hex(input: &str) -> Option<Rgba> {
    let digits = input.strip_prefix('#').unwrap_or(input);
    let nibble = |byte: u8| -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    };
    // Values here are at most 255, exactly representable in f32.
    let pair =
        |hi: u8, lo: u8| -> Option<f32> { Some(f32::from(nibble(hi)? * 16 + nibble(lo)?) / 255.0) };
    let bytes = digits.as_bytes();
    match bytes.len() {
        3 | 4 => {
            let expanded = |index: usize| -> Option<f32> {
                let v = nibble(bytes[index])?;
                Some(f32::from(v * 16 + v) / 255.0)
            };
            Some(Rgba {
                r: expanded(0)?,
                g: expanded(1)?,
                b: expanded(2)?,
                a: if bytes.len() == 4 { expanded(3)? } else { 1.0 },
            })
        }
        6 | 8 => Some(Rgba {
            r: pair(bytes[0], bytes[1])?,
            g: pair(bytes[2], bytes[3])?,
            b: pair(bytes[4], bytes[5])?,
            a: if bytes.len() == 8 {
                pair(bytes[6], bytes[7])?
            } else {
                1.0
            },
        }),
        _ => None,
    }
}

/// A named colour family: one hue with an 11-step perceptual ramp.
///
/// Built-in families are compile-time constants in [`palette`]. Custom
/// families are built with [`ColorFamily::from_hue_chroma`] (computed
/// ramp) or [`ColorFamily::from_values`] (caller-supplied colours).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorFamily {
    /// Display name (e.g. `"Scarlet"`); custom families keep `&'static`
    /// names, which suits the compile-time-oriented design.
    pub name: &'static str,
    /// OKLCH hue in degrees (`0.0..360.0`) this family is built around.
    pub hue: f32,
    /// Base OKLCH chroma before the per-shade profile is applied.
    /// For caller-supplied families this records the requested chroma.
    pub chroma: f32,
    values: [u32; 11],
}

impl ColorFamily {
    /// Compile-time constructor used for the built-in palette data.
    #[must_use]
    pub const fn from_packed(
        name: &'static str,
        hue: f32,
        chroma: f32,
        values: [u32; 11],
    ) -> ColorFamily {
        ColorFamily {
            name,
            hue,
            chroma,
            values,
        }
    }

    /// Build the ramp for `hue`/`base_chroma` on demand (custom families).
    /// Uses the same ladder/profile/gamut-mapping as the built-in palette.
    #[must_use]
    pub fn from_hue_chroma(name: &'static str, hue: f32, base_chroma: f32) -> ColorFamily {
        let mut values = [0_u32; 11];
        for shade in Shade::ALL {
            let colour = Oklch::new(
                shade.lightness(),
                base_chroma.max(0.0) * shade.chroma_profile(),
                hue,
            );
            values[shade.index()] = rgba_to_hex_u32(colour.to_rgba());
        }
        ColorFamily {
            name,
            hue: hue.rem_euclid(360.0),
            chroma: base_chroma.max(0.0),
            values,
        }
    }

    /// Build a family from 11 caller-supplied colours (in [`Shade::ALL`] order).
    #[must_use]
    pub fn from_values(
        name: &'static str,
        hue: f32,
        chroma: f32,
        colours: [Rgba; 11],
    ) -> ColorFamily {
        let mut values = [0_u32; 11];
        for (index, colour) in colours.iter().enumerate() {
            values[index] = rgba_to_hex_u32(*colour);
        }
        ColorFamily {
            name,
            hue: hue.rem_euclid(360.0),
            chroma: chroma.max(0.0),
            values,
        }
    }

    /// Colour at `shade`.
    #[must_use]
    pub fn get(&self, shade: Shade) -> Rgba {
        gpui::rgb(self.values[shade.index()])
    }

    /// All 11 colours, lightest (`50`) first.
    #[must_use]
    pub fn values(&self) -> [Rgba; 11] {
        let mut out = [TRANSPARENT; 11];
        for shade in Shade::ALL {
            out[shade.index()] = self.get(shade);
        }
        out
    }

    /// Packed sRGB values (`0xRRGGBB`) in [`Shade::ALL`] order.
    #[must_use]
    pub const fn packed_values(&self) -> &[u32; 11] {
        &self.values
    }
}

/// PlainUI's built-in, original colour palette.
///
/// Fifteen families × 11 perceptual steps. Neutral families come first
/// (true neutral, cool, warm), then the chromatic families from red to
/// rose. Values are compile-time constants (see module docs); names are
/// PlainUI's own (`Mist`, `Ink`, `Stone`, `Scarlet`, …), not inherited
/// from any other design system.
pub mod palette {
    use super::ColorFamily;

    /// True neutral grey (minimal chroma).
    pub const MIST: ColorFamily =
        ColorFamily::from_packed("Mist", 85.0, 0.012, super::palette_data::MIST);
    /// Cool blue-grey neutral.
    pub const INK: ColorFamily =
        ColorFamily::from_packed("Ink", 255.0, 0.024, super::palette_data::INK);
    /// Warm neutral.
    pub const STONE: ColorFamily =
        ColorFamily::from_packed("Stone", 62.0, 0.024, super::palette_data::STONE);
    /// Red.
    pub const SCARLET: ColorFamily =
        ColorFamily::from_packed("Scarlet", 28.0, 0.190, super::palette_data::SCARLET);
    /// Orange.
    pub const EMBER: ColorFamily =
        ColorFamily::from_packed("Ember", 58.0, 0.175, super::palette_data::EMBER);
    /// Yellow-orange.
    pub const AMBER: ColorFamily =
        ColorFamily::from_packed("Amber", 82.0, 0.145, super::palette_data::AMBER);
    /// Yellow.
    pub const SOLAR: ColorFamily =
        ColorFamily::from_packed("Solar", 98.0, 0.125, super::palette_data::SOLAR);
    /// Green.
    pub const MEADOW: ColorFamily =
        ColorFamily::from_packed("Meadow", 140.0, 0.145, super::palette_data::MEADOW);
    /// Teal-green.
    pub const JADE: ColorFamily =
        ColorFamily::from_packed("Jade", 168.0, 0.125, super::palette_data::JADE);
    /// Turquoise.
    pub const LAGOON: ColorFamily =
        ColorFamily::from_packed("Lagoon", 190.0, 0.110, super::palette_data::LAGOON);
    /// Blue.
    pub const AZURE: ColorFamily =
        ColorFamily::from_packed("Azure", 248.0, 0.135, super::palette_data::AZURE);
    /// Violet.
    pub const VIOLET: ColorFamily =
        ColorFamily::from_packed("Violet", 288.0, 0.150, super::palette_data::VIOLET);
    /// Purple.
    pub const PLUM: ColorFamily =
        ColorFamily::from_packed("Plum", 312.0, 0.135, super::palette_data::PLUM);
    /// Pink.
    pub const BERRY: ColorFamily =
        ColorFamily::from_packed("Berry", 338.0, 0.155, super::palette_data::BERRY);
    /// Rose (red-pink).
    pub const BLOOM: ColorFamily =
        ColorFamily::from_packed("Bloom", 356.0, 0.170, super::palette_data::BLOOM);

    /// Every built-in family, in display order (neutrals first).
    pub const ALL: [ColorFamily; 15] = [
        MIST, INK, STONE, SCARLET, EMBER, AMBER, SOLAR, MEADOW, JADE, LAGOON, AZURE, VIOLET, PLUM,
        BERRY, BLOOM,
    ];
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::manipulate::{contrast_ratio, darken, lighten, mix, shade, tint, with_opacity};
    use super::*;

    fn channels_close(a: Rgba, b: Rgba, tolerance: f32) -> bool {
        (a.r - b.r).abs() <= tolerance
            && (a.g - b.g).abs() <= tolerance
            && (a.b - b.b).abs() <= tolerance
    }

    #[test]
    fn oklch_roundtrip_for_primary_red() {
        let red = Rgba {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let oklch = Oklch::from_rgba(red);
        // Reference OKLCH for sRGB pure red (Ottosson): L .627955 C .257683 h 29.234.
        assert!((oklch.l - 0.627_955).abs() < 0.01, "{oklch:?}");
        assert!((oklch.c - 0.257_683).abs() < 0.01, "{oklch:?}");
        assert!((oklch.h - 29.234).abs() < 0.5, "{oklch:?}");
        assert!(channels_close(oklch.to_rgba(), red, 0.01));
    }

    #[test]
    fn gamut_mapping_stays_in_gamut_and_preserves_hue() {
        let wild = Oklch::new(0.55, 0.32, 250.0);
        let mapped = wild.gamut_mapped();
        assert!(mapped.c < wild.c);
        assert_eq!(mapped.l, wild.l);
        assert_eq!(mapped.h, wild.h);
        let rgba = wild.to_rgba();
        for channel in [rgba.r, rgba.g, rgba.b] {
            assert!((0.0..=1.0).contains(&channel), "{rgba:?}");
        }
        let back = Oklch::from_rgba(rgba);
        let hue_delta = (back.h - 250.0).abs().min(360.0 - (back.h - 250.0).abs());
        assert!(hue_delta < 6.0, "hue drifted: {back:?}");
    }

    #[test]
    fn shade_ladder_is_monotonic_and_complete() {
        assert_eq!(Shade::ALL.len(), 11);
        for window in Shade::ALL.windows(2) {
            assert!(window[0].lightness() > window[1].lightness());
            assert_eq!(window[1].index(), window[0].index() + 1);
        }
        assert_eq!(Shade::from_index(11), None);
        assert_eq!(Shade::S950.step(), 950);
    }

    #[test]
    fn builtin_palette_is_monotonic_in_luminance() {
        for family in palette::ALL {
            let values = family.values();
            for window in values.windows(2) {
                assert!(
                    manipulate::relative_luminance(window[0])
                        > manipulate::relative_luminance(window[1]),
                    "{} luminance not decreasing in {}",
                    family.name,
                    "shade order"
                );
            }
            for colour in values {
                assert_eq!(colour.a, 1.0);
            }
        }
    }

    #[test]
    fn builtin_palette_matches_runtime_generation() {
        for family in palette::ALL {
            let generated = ColorFamily::from_hue_chroma(family.name, family.hue, family.chroma);
            for shade in Shade::ALL {
                assert!(
                    channels_close(family.get(shade), generated.get(shade), 2.0 / 255.0),
                    "{} {} mismatch",
                    family.name,
                    shade.step()
                );
            }
        }
    }

    #[test]
    fn neutral_families_are_low_chroma() {
        for family in [palette::MIST, palette::INK, palette::STONE] {
            assert!(family.chroma <= 0.03, "{} chroma", family.name);
            let mid = Oklch::from_rgba(family.get(Shade::S500));
            assert!(mid.c <= 0.045, "{} mid chroma {}", family.name, mid.c);
        }
    }

    #[test]
    fn manipulations_behave_as_documented() {
        let base = palette::AZURE.get(Shade::S500);
        let halfway = mix(base, WHITE, 0.5);
        assert!(
            manipulate::relative_luminance(tint(base, 0.5)) > manipulate::relative_luminance(base)
        );
        assert!(
            manipulate::relative_luminance(shade(base, 0.5)) < manipulate::relative_luminance(base)
        );
        assert_eq!(halfway, tint(base, 0.5));
        assert!(
            manipulate::relative_luminance(lighten(base, 0.15))
                > manipulate::relative_luminance(base)
        );
        assert!(
            manipulate::relative_luminance(darken(base, 0.15))
                < manipulate::relative_luminance(base)
        );
        assert_eq!(with_opacity(base, 0.25).a, 0.25);
        let saturated = super::manipulate::saturate(base, 1.5);
        let desaturated = super::manipulate::desaturate(base, 0.25);
        assert!(Oklch::from_rgba(saturated).c > Oklch::from_rgba(desaturated).c);
    }

    #[test]
    fn contrast_ratio_endpoints() {
        assert!((contrast_ratio(BLACK, WHITE) - 21.0).abs() < 0.01);
        assert_eq!(contrast_ratio(BLACK, BLACK), 1.0);
        let a = palette::SCARLET.get(Shade::S600);
        let b = palette::MEADOW.get(Shade::S300);
        assert_eq!(contrast_ratio(a, b), contrast_ratio(b, a));
    }

    #[test]
    fn hex_parse_and_format_roundtrip() {
        let colour = parse_hex("#3a7bd5").expect("valid hex");
        assert_eq!(to_hex_string(colour), "#3a7bd5");
        assert_eq!(parse_hex("3a7bd5"), Some(colour));
        assert_eq!(parse_hex("#f00"), parse_hex("#ff0000"));
        assert_eq!(parse_hex("#ff000080").map(|c| c.a), Some(128.0 / 255.0));
        assert_eq!(
            to_hex_string(parse_hex("#ff000080").expect("valid")),
            "#ff000080"
        );
        assert_eq!(parse_hex("#12"), None);
        assert_eq!(parse_hex("#gggggg"), None);
        assert_eq!(parse_hex(""), None);
    }

    #[test]
    fn custom_family_from_hue_chroma() {
        let custom = ColorFamily::from_hue_chroma("Custom", 200.0, 0.12);
        assert_eq!(custom.name, "Custom");
        let lightest = manipulate::relative_luminance(custom.get(Shade::S50));
        let darkest = manipulate::relative_luminance(custom.get(Shade::S950));
        assert!(lightest > darkest);
        assert_eq!(
            custom.get(Shade::S500),
            custom.values()[Shade::S500.index()]
        );
    }
}
