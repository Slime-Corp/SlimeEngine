//! uwui's color (`docs/adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md`),
//! and OKLCH, the space in which themes compute.
//!
//! A color's numbers have two meanings: *encoded* by sRGB's curve, as `#4C8DFF`, design tools and the
//! web write them, or *linear*, in proportion to light. Half grey is 0.5 in one, about 0.21 in the
//! other. Each function of [`Color`] names which it takes or gives, and nothing converts unasked.
//!
//! ```
//! use uwui_types::color::Color;
//!
//! let amber = Color::srgb8(0xE8, 0xA3, 0x3D);
//! assert_eq!(amber.to_srgb8(), [0xE8, 0xA3, 0x3D, 0xFF]);
//! // 0xA3, 163, is about 0.366 in linear light, not 163 / 255 = 0.639.
//! assert!((amber.to_linear()[1] - 0.366).abs() < 0.001);
//!
//! let light = Color::linear(0.5, 0.25, 0.0).with_alpha(0.8);
//! assert_eq!(light.to_linear(), [0.5, 0.25, 0.0, 0.8]);
//! ```

use std::sync::LazyLock;

/// A color: red, green and blue of sRGB's primaries and white, and its opacity.
///
/// Its numbers have no bounds: 1.0 is *SDR white*, the white of an ordinary interface, above it is
/// brighter, and a number below 0 or above 1 may lie outside sRGB's gamut. Beyond 0 to 1, the
/// encoding is sRGB's curve, mirrored below 0, as CSS defines it. What draws a color may show less:
/// uwui's canvas cuts what lies below 0, and above 1 where it encodes. The opacity, `alpha`, is
/// straight, not multiplied into the rest: from 0, transparent, to 1, opaque.
///
/// What it promises: linear numbers given are read back the same to the bit, and so are encoded
/// numbers of 8 bits. What it stores is no promise, neither its layout nor its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

impl Color {
    /// Opaque black.
    pub const BLACK: Self = Self::linear(0.0, 0.0, 0.0);
    /// Opaque SDR white.
    pub const WHITE: Self = Self::linear(1.0, 1.0, 1.0);
    /// Black of no opacity: nothing.
    pub const TRANSPARENT: Self = Self::BLACK.with_alpha(0.0);

    /// The opaque color of linear red, green and blue.
    #[must_use]
    pub const fn linear(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// The opaque color of sRGB-encoded red, green and blue, 1.0 being a full channel.
    #[must_use]
    pub fn srgb(r: f32, g: f32, b: f32) -> Self {
        Self::linear(decoded(r), decoded(g), decoded(b))
    }

    /// The opaque color of sRGB-encoded bytes, as color pickers, image editors and web colors give
    /// them: `#E8A33D` is `Color::srgb8(0xE8, 0xA3, 0x3D)`.
    #[must_use]
    pub fn srgb8(r: u8, g: u8, b: u8) -> Self {
        let [r, g, b] = [r, g, b].map(|byte| DECODED_BYTES[usize::from(byte)]);
        Self::linear(r, g, b)
    }

    /// The same color, of the opacity `alpha`.
    #[must_use]
    pub const fn with_alpha(self, alpha: f32) -> Self {
        Self { a: alpha, ..self }
    }

    /// Its opacity.
    #[must_use]
    pub const fn alpha(self) -> f32 {
        self.a
    }

    /// Its linear red, green and blue, and its opacity.
    #[must_use]
    pub const fn to_linear(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// Its sRGB-encoded red, green and blue, 1.0 being a full channel to `f32`'s last bit, and its
    /// opacity.
    #[must_use]
    pub fn to_srgb(self) -> [f32; 4] {
        [encoded(self.r), encoded(self.g), encoded(self.b), self.a]
    }

    /// Its sRGB-encoded red, green and blue, and its opacity, each as the nearest byte: a number
    /// below 0 or above 1 is held within them, and one that is no number gives 0.
    #[must_use]
    pub fn to_srgb8(self) -> [u8; 4] {
        self.to_srgb()
            .map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)
    }

    /// The color in OKLCH, its opacity kept.
    #[must_use]
    pub fn to_oklch(self) -> Oklch {
        // Björn Ottosson's Oklab, from linear sRGB through the cone responses' cube roots.
        let l = (0.412_221_47 * self.r + 0.536_332_55 * self.g + 0.051_445_995 * self.b).cbrt();
        let m = (0.211_903_5 * self.r + 0.680_699_5 * self.g + 0.107_396_96 * self.b).cbrt();
        let s = (0.088_302_46 * self.r + 0.281_718_85 * self.g + 0.629_978_7 * self.b).cbrt();
        let lightness = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
        let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
        let b = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
        Oklch {
            l: lightness,
            c: (a * a + b * b).sqrt(),
            h: b.atan2(a).to_degrees().rem_euclid(360.0),
            a: self.a,
        }
    }
}

/// A color in OKLCH: its lightness, its chroma and its hue in Oklab, a space in which equal steps
/// look equal, so that a color lightened by a step looks one step lighter whatever its hue, and its
/// opacity. Themes compute their colors in it (`docs/adr/0149-the-looks-foundations.md`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    /// Lightness, from 0, black, to 1, white.
    pub l: f32,
    /// Chroma, how far from grey: 0 for a grey, about 0.37 at most within sRGB.
    pub c: f32,
    /// Hue, in degrees from 0 to 360: about 30 for red, 140 for green, 265 for blue. A grey's hue
    /// means nothing.
    pub h: f32,
    /// Opacity, as the color's.
    pub a: f32,
}

impl Oklch {
    /// The color itself, outside sRGB's gamut where the lightness and the chroma lie outside it
    /// ([`Oklch::to_color_in_gamut`] keeps it in).
    #[must_use]
    pub fn to_color(self) -> Color {
        let (sin, cos) = self.h.to_radians().sin_cos();
        let (a, b) = (self.c * cos, self.c * sin);
        let l = (self.l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let m = (self.l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let s = (self.l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        Color {
            r: 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            g: -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            b: -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
            a: self.a,
        }
    }

    /// The color, its chroma lowered as little as keeps it in sRGB's gamut, its lightness and its
    /// hue kept: a lightened or darkened color that left the gamut comes back to its nearest of the
    /// same lightness and hue, as CSS maps colors into a gamut.
    #[must_use]
    pub fn to_color_in_gamut(self) -> Color {
        let l = self.l.clamp(0.0, 1.0);
        let inside = |color: Color| {
            [color.r, color.g, color.b]
                .iter()
                .all(|component| (-1e-4..=1.0 + 1e-4).contains(component))
        };
        let color = Self { l, ..self }.to_color();
        if inside(color) {
            return clamped(color);
        }
        // Halving the range of the chroma twenty times places it within a millionth.
        let (mut low, mut high) = (0.0, self.c.max(0.0));
        for _ in 0..20 {
            let c = (low + high) / 2.0;
            if inside(Self { l, c, ..self }.to_color()) {
                low = c;
            } else {
                high = c;
            }
        }
        clamped(Self { l, c: low, ..self }.to_color())
    }
}

/// `color` with each of red, green and blue from 0 to 1.
fn clamped(color: Color) -> Color {
    Color {
        r: color.r.clamp(0.0, 1.0),
        g: color.g.clamp(0.0, 1.0),
        b: color.b.clamp(0.0, 1.0),
        a: color.a,
    }
}

/// The linear value of each sRGB-encoded byte, worked out once: a theme's colors are read as bytes.
static DECODED_BYTES: LazyLock<[f32; 256]> =
    LazyLock::new(|| std::array::from_fn(|byte| decoded(byte as f32 / 255.0)));

/// The linear value of an sRGB-encoded one, by sRGB's transfer function (IEC 61966-2-1), mirrored
/// below 0.
fn decoded(encoded: f32) -> f32 {
    let size = encoded.abs();
    let linear = if size <= 0.04045 {
        size / 12.92
    } else {
        ((size + 0.055) / 1.055).powf(2.4)
    };
    linear.copysign(encoded)
}

/// The sRGB encoding of a linear value, the inverse of [`decoded`].
fn encoded(linear: f32) -> f32 {
    let size = linear.abs();
    let encoded = if size <= 0.003_130_8 {
        size * 12.92
    } else {
        1.055 * size.powf(1.0 / 2.4) - 0.055
    };
    encoded.copysign(linear)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_numbers_are_read_back_to_the_bit() {
        let numbers = [
            [0.0, -0.0, 1.0, 0.5],
            [0.1, 0.2, 0.3, 0.4],
            [-1.5, 65_504.0, f32::MIN_POSITIVE, 2.0],
            [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::NAN],
        ];
        for given in numbers {
            let [r, g, b, a] = given;
            let read = Color::linear(r, g, b).with_alpha(a).to_linear();
            assert_eq!(read.map(f32::to_bits), given.map(f32::to_bits));
        }
    }

    #[test]
    fn encoded_bytes_are_read_back_the_same() {
        for byte in 0..=255 {
            let color = Color::srgb8(byte, 255 - byte, byte / 2);
            assert_eq!(color.to_srgb8(), [byte, 255 - byte, byte / 2, 255]);
            let faded = Color::BLACK.with_alpha(f32::from(byte) / 255.0);
            assert_eq!(faded.to_srgb8(), [0, 0, 0, byte]);
        }
    }

    #[test]
    fn encoded_numbers_are_decoded_to_light() {
        assert_eq!(Color::srgb8(0, 255, 0), Color::linear(0.0, 1.0, 0.0));
        // The straight segment below 0.04045, then ((c + 0.055) / 1.055)^2.4.
        let decoded = Color::srgb8(10, 128, 232).to_linear();
        let expected = [10.0 / 255.0 / 12.92, 0.215_860_5, 0.806_952, 1.0];
        for (component, expected) in decoded.into_iter().zip(expected) {
            assert!((component - expected).abs() < 1e-6, "{decoded:?}");
        }
        // Half the light is sRGB's 188 of 255.
        let half = Color::linear(0.5, 0.5, 0.5).to_srgb();
        assert!((half[0] * 255.0 - 187.5).abs() < 0.1, "{half:?}");
    }

    #[test]
    fn the_curve_goes_on_above_one_and_is_mirrored_below_zero() {
        let beyond = Color::srgb(-0.5, 1.5, -0.02);
        let [r, g, b, _] = beyond.to_linear();
        let [half, _, dark, _] = Color::srgb(0.5, 0.0, 0.02).to_linear();
        assert_eq!([r, b], [-half, -dark]);
        assert!(g > 2.0, "{g}");
        let back = beyond.to_srgb();
        for (back, given) in back.into_iter().zip([-0.5, 1.5, -0.02, 1.0]) {
            assert!((back - given).abs() < 1e-6, "{back} {given}");
        }
    }

    #[test]
    fn a_byte_holds_what_lies_beyond_it() {
        let color = Color::linear(-1.0, 2.0, f32::NAN).with_alpha(3.0);
        assert_eq!(color.to_srgb8(), [0, 255, 0, 255]);
    }

    #[test]
    fn oklch_gives_known_values_and_back() {
        // White, black and sRGB's red as Oklab's author gives them.
        let white = Color::WHITE.to_oklch();
        assert!((white.l - 1.0).abs() < 1e-3 && white.c < 1e-3, "{white:?}");
        let black = Color::BLACK.to_oklch();
        assert!(black.l.abs() < 1e-3 && black.c < 1e-3, "{black:?}");
        let red = Color::linear(1.0, 0.0, 0.0).to_oklch();
        assert!((red.l - 0.628).abs() < 1e-3, "{red:?}");
        assert!((red.c - 0.258).abs() < 1e-3, "{red:?}");
        assert!((red.h - 29.23).abs() < 0.1, "{red:?}");
        for color in [
            Color::srgb8(0x4C, 0x8D, 0xFF),
            Color::srgb8(0x16, 0x17, 0x1A),
            Color::linear(0.2, 0.7, 0.1).with_alpha(0.5),
        ] {
            let back = color.to_oklch().to_color();
            for (a, b) in color.to_linear().into_iter().zip(back.to_linear()) {
                assert!((a - b).abs() < 1e-4, "{color:?} {back:?}");
            }
        }
    }

    #[test]
    fn a_color_out_of_gamut_keeps_its_lightness_and_hue_with_less_chroma() {
        let accent = Color::srgb8(0x4C, 0x8D, 0xFF).to_oklch();
        let lighter = Oklch {
            l: accent.l + 0.25,
            ..accent
        };
        assert!(lighter.to_color().b > 1.0, "out of sRGB's gamut");
        let mapped = lighter.to_color_in_gamut();
        assert!(
            [mapped.r, mapped.g, mapped.b]
                .iter()
                .all(|c| (0.0..=1.0).contains(c))
        );
        let back = mapped.to_oklch();
        assert!((back.l - lighter.l).abs() < 2e-3, "{back:?}");
        assert!((back.h - lighter.h).abs() < 1.0, "{back:?}");
        assert!(back.c < lighter.c);
    }
}
