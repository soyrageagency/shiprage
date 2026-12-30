//! Colour parsing, conversions shown in the guidelines, WCAG contrast, and the Adobe
//! Swatch Exchange (.ase) file designers import into Illustrator, Photoshop and InDesign.

use anyhow::{Result, bail};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn parse(s: &str) -> Result<Self> {
        let h = s.trim().trim_start_matches('#');
        let h = match h.len() {
            3 => h.chars().flat_map(|c| [c, c]).collect::<String>(),
            6 => h.to_string(),
            _ => bail!("colour must be #RGB or #RRGGBB, got {s}"),
        };
        let v = u32::from_str_radix(&h, 16).map_err(|_| anyhow::anyhow!("invalid hex colour {s}"))?;
        Ok(Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
    }

    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }

    fn channels(self) -> [f64; 3] {
        [self.0 as f64 / 255.0, self.1 as f64 / 255.0, self.2 as f64 / 255.0]
    }

    fn linear(self) -> [f64; 3] {
        self.channels().map(|c| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) })
    }

    /// WCAG relative luminance.
    pub fn luminance(self) -> f64 {
        let [r, g, b] = self.linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    pub fn contrast(self, other: Rgb) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }

    pub fn hsl(self) -> (u16, u8, u8) {
        let [r, g, b] = self.channels();
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        let d = max - min;
        if d == 0.0 {
            return (0, 0, (l * 100.0).round() as u8);
        }
        let s = d / (1.0 - (2.0 * l - 1.0).abs());
        let h = if max == r {
            60.0 * (((g - b) / d) % 6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        (((h + 360.0) % 360.0).round() as u16, (s * 100.0).round() as u8, (l * 100.0).round() as u8)
    }

    /// Naive CMYK. Printers must convert with their ICC profile; the guide says so.
    pub fn cmyk(self) -> (u8, u8, u8, u8) {
        let [r, g, b] = self.channels();
        let k = 1.0 - r.max(g).max(b);
        if k >= 1.0 {
            return (0, 0, 0, 100);
        }
        let f = |c: f64| (((1.0 - c - k) / (1.0 - k)) * 100.0).round() as u8;
        (f(r), f(g), f(b), (k * 100.0).round() as u8)
    }

    /// OKLCH (lightness %, chroma, hue degrees), the space modern CSS uses.
    pub fn oklch(self) -> (f64, f64, f64) {
        let [r, g, b] = self.linear();
        let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        let ll = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
        let a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
        let bb = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
        let c = (a * a + bb * bb).sqrt();
        let h = bb.atan2(a).to_degrees().rem_euclid(360.0);
        (ll * 100.0, c, if c < 1e-4 { 0.0 } else { h })
    }
}

/// Adobe Swatch Exchange, version 1.0, RGB process colours.
pub fn ase(colors: &[(String, Rgb)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"ASEF");
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&(colors.len() as u32).to_be_bytes());
    for (name, c) in colors {
        let utf16: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let len = 2 + utf16.len() * 2 + 4 + 12 + 2;
        out.extend_from_slice(&0x0001u16.to_be_bytes());
        out.extend_from_slice(&(len as u32).to_be_bytes());
        out.extend_from_slice(&(utf16.len() as u16).to_be_bytes());
        utf16.iter().for_each(|u| out.extend_from_slice(&u.to_be_bytes()));
        out.extend_from_slice(b"RGB ");
        for v in [c.0, c.1, c.2] {
            out.extend_from_slice(&(v as f32 / 255.0).to_be_bytes());
        }
        out.extend_from_slice(&2u16.to_be_bytes()); // normal (process) colour
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_format() {
        assert_eq!(Rgb::parse("#1a86e0").unwrap(), Rgb(0x1A, 0x86, 0xE0));
        assert_eq!(Rgb::parse("fff").unwrap().hex(), "#FFFFFF");
        assert!(Rgb::parse("#12345").is_err());
    }

    #[test]
    fn contrast_matches_wcag_reference() {
        let r = Rgb(0, 0, 0).contrast(Rgb(255, 255, 255));
        assert!((r - 21.0).abs() < 0.01);
        let r = Rgb::parse("#767676").unwrap().contrast(Rgb(255, 255, 255));
        assert!((r - 4.54).abs() < 0.02);
    }

    #[test]
    fn conversions() {
        assert_eq!(Rgb(255, 0, 0).hsl(), (0, 100, 50));
        assert_eq!(Rgb(255, 0, 0).cmyk(), (0, 100, 100, 0));
        let (l, c, h) = Rgb(255, 0, 0).oklch();
        assert!((l - 62.8).abs() < 0.2 && (c - 0.2577).abs() < 0.002 && (h - 29.2).abs() < 0.3);
    }

    #[test]
    fn ase_layout() {
        let a = ase(&[("Ink".into(), Rgb(0, 0, 0))]);
        assert_eq!(&a[..4], b"ASEF");
        assert_eq!(u32::from_be_bytes([a[8], a[9], a[10], a[11]]), 1);
        // block: type(2) len(4) namelen(2) name(4*2) model(4) floats(12) kind(2)
        assert_eq!(a.len(), 12 + 6 + 2 + 8 + 4 + 12 + 2);
    }
}
