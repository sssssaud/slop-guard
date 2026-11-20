//! OKLab perceptual color space conversions
//!
//! Developed by Björn Ottosson (2020), OKLab is designed to approximate
//! perceptual uniformity in human vision, vastly outperforming raw sRGB or HSL
//! for comparing color differences and measuring aesthetic saturation.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Srgb {
    pub r: f32, // 0.0 .. 1.0
    pub g: f32, // 0.0 .. 1.0
    pub b: f32, // 0.0 .. 1.0
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklab {
    pub l: f32, // Perceived lightness: 0.0 (black) .. 1.0 (white)
    pub a: f32, // Green (-) to Red (+)
    pub b: f32, // Blue (-) to Yellow (+)
}

impl Srgb {
    pub fn from_u8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        }
    }

    /// Converts non-linear sRGB channel to linear RGB
    fn to_linear(c: f32) -> f32 {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    /// Convert sRGB to OKLab
    pub fn to_oklab(&self) -> Oklab {
        let lr = Self::to_linear(self.r);
        let lg = Self::to_linear(self.g);
        let lb = Self::to_linear(self.b);

        let l_cone = 0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb;
        let m_cone = 0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb;
        let s_cone = 0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb;

        let l_prime = l_cone.cbrt();
        let m_prime = m_cone.cbrt();
        let s_prime = s_cone.cbrt();

        let l = 0.2104542553 * l_prime + 0.7936177850 * m_prime - 0.0040720468 * s_prime;
        let a = 1.9779984951 * l_prime - 2.4285922050 * m_prime + 0.4505937099 * s_prime;
        let b = 0.0259040371 * l_prime + 0.7827717662 * m_prime - 0.8086757660 * s_prime;

        Oklab { l, a, b }
    }
}

impl Oklab {
    /// Perceptual Chroma (Saturation / Color intensity)
    /// Neutrals have C < 0.04; highly saturated colors have C > 0.15
    pub fn chroma(&self) -> f32 {
        (self.a * self.a + self.b * self.b).sqrt()
    }

    /// Perceptual Hue Angle in degrees (0..360)
    /// 0° ≈ Pink/Red, 90° ≈ Yellow, 140° ≈ Green, 220° ≈ Cyan, 280° ≈ Blue/Indigo, 320° ≈ Violet
    pub fn hue_degrees(&self) -> f32 {
        let mut deg = self.b.atan2(self.a).to_degrees();
        if deg < 0.0 {
            deg += 360.0;
        }
        deg
    }

    /// Perceptual color difference (Delta E in OKLab space)
    pub fn delta_e(&self, other: &Self) -> f32 {
        let dl = self.l - other.l;
        let da = self.a - other.a;
        let db = self.b - other.b;
        (dl * dl + da * da + db * db).sqrt()
    }

    /// Whether this color is considered a neutral (black, white, gray, charcoal, slate)
    pub fn is_neutral(&self) -> bool {
        self.chroma() < 0.04
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_black_white_neutrals() {
        let black = Srgb::from_u8(0, 0, 0).to_oklab();
        let white = Srgb::from_u8(255, 255, 255).to_oklab();
        assert!(black.is_neutral());
        assert!(white.is_neutral());
        assert!(black.l < 0.01);
        assert!(white.l > 0.99);
    }

    #[test]
    fn test_slop_purple_chroma_and_hue() {
        // Tailwind purple-600 #9333ea
        let purple = Srgb::from_u8(147, 51, 234).to_oklab();
        assert!(purple.chroma() > 0.15, "Purple should have high chroma");
        let hue = purple.hue_degrees();
        assert!(
            hue >= 290.0 && hue <= 330.0,
            "Purple hue should be ~305°, got {}",
            hue
        );
    }
}
