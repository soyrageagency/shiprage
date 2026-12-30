//! Puts the brand's own artwork on a blank card in a real photograph, so a change in brand.json
//! changes the photo too.
//!
//! The artwork is laid on the card in perspective and takes its light: every shadow and fold that
//! falls on the blank card falls on the print. What does not have the card's colour, such as the
//! fingers holding it, stays in front.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use base64::Engine;
use resvg::tiny_skia::Pixmap;
use serde::Deserialize;

use super::render::Renderer;

/// A photograph with one or more blank cards, sheets or screens.
#[derive(Deserialize, Clone)]
pub struct Photo {
    /// File name in the kit.
    pub name: String,
    pub image: PathBuf,
    pub places: Vec<Place>,
    /// Author, licence and link. Printed in the kit's credits.
    #[serde(default)]
    pub credit: String,
}

#[derive(Deserialize, Clone)]
pub struct Place {
    /// `card-front`, `card-back`, or the path of an SVG.
    pub art: String,
    /// Corners of the blank card in pixels of the photo, clockwise from the art's top left.
    pub corners: [[f64; 2]; 4],
    /// White where something is in front of the card. Only needed when colour is not enough,
    /// for instance a white glove.
    #[serde(default)]
    pub mask: Option<PathBuf>,
}

/// Size the photo is worked at. Enough for a full page in print, light enough to send.
const WIDTH: u32 = 2400;

pub fn compose(r: &Renderer, photo: &Photo, art: impl Fn(&str) -> Result<String>) -> Result<Vec<u8>> {
    let (mut picture, scale) = load(r, &photo.image, WIDTH)?;
    for place in &photo.places {
        let corners = place.corners.map(|[x, y]| [x * scale, y * scale]);
        let wide = distance(corners[0], corners[1]).max(distance(corners[3], corners[2]));
        // Twice the size it is seen at, so small type stays clean.
        let sheet = r.raster(&art(&place.art)?, ((wide * 2.0) as u32).clamp(16, 6000))?;
        let mask = match &place.mask {
            Some(path) => Some(load(r, path, picture.width())?.0),
            None => None,
        };
        print(&mut picture, &sheet, corners, mask.as_ref())
            .with_context(|| format!("`{}` in the photo `{}`", place.art, photo.name))?;
    }
    picture.encode_png().context("PNG encoding failed")
}

/// Reads a photo no wider than `limit`; returns how much it was scaled.
fn load(r: &Renderer, path: &Path, limit: u32) -> Result<(Pixmap, f64)> {
    let data = std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    let size = imagesize::blob_size(&data).with_context(|| format!("{} is not an image", path.display()))?;
    let kind = match data.get(..4) {
        Some([0x89, b'P', ..]) => "png",
        Some(b"RIFF") => "webp",
        _ => "jpeg",
    };
    let (w, h) = (size.width, size.height);
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><image width="{w}" height="{h}" href="data:image/{kind};base64,{}"/></svg>"#,
        base64::engine::general_purpose::STANDARD.encode(&data)
    );
    let width = limit.min(w as u32);
    Ok((r.raster(&svg, width)?, f64::from(width) / w as f64))
}

fn print(picture: &mut Pixmap, art: &Pixmap, corners: [[f64; 2]; 4], mask: Option<&Pixmap>) -> Result<()> {
    let to_art = invert(square_to(corners)).context("the four corners do not make a card")?;
    let (w, h) = (picture.width() as usize, picture.height() as usize);
    let bound = |axis: usize, max: usize| {
        let v = corners.map(|c| c[axis]);
        let low = v.iter().copied().fold(f64::MAX, f64::min).floor().max(0.0) as usize;
        let high = v.iter().copied().fold(0.0, f64::max).ceil() as usize;
        (low.min(max), (high + 1).min(max))
    };
    let ((x0, x1), (y0, y1)) = (bound(0, w), bound(1, h));

    // The blank card's own white: the brightest tenth of what is inside the corners.
    let mut inside: Vec<[f64; 3]> = Vec::new();
    for y in (y0..y1).step_by(3) {
        for x in (x0..x1).step_by(3) {
            if within(map(&to_art, x as f64 + 0.5, y as f64 + 0.5)) {
                inside.push(pixel(picture, x, y));
            }
        }
    }
    if inside.len() < 100 {
        bail!("the corners are outside the photo or too close together");
    }
    inside.sort_by(|a, b| light(*b).total_cmp(&light(*a)));
    let top = &inside[..inside.len() / 10];
    let white = [0, 1, 2].map(|i| top.iter().map(|p| p[i]).sum::<f64>() / top.len() as f64);

    for y in y0..y1 {
        for x in x0..x1 {
            // Sixteen samples keep the edge of the card as soft as the photo's.
            let mut cover = 0.0;
            for i in 0..16 {
                let (dx, dy) = (f64::from(i % 4) / 4.0 + 0.125, f64::from(i / 4) / 4.0 + 0.125);
                cover += f64::from(u8::from(within(map(&to_art, x as f64 + dx, y as f64 + dy)))) / 16.0;
            }
            if cover == 0.0 {
                continue;
            }
            let under = pixel(picture, x, y);
            cover *= match mask {
                Some(m) => 1.0 - pixel(m, x.min(m.width() as usize - 1), y.min(m.height() as usize - 1))[1],
                None => likeness(under, white),
            };
            let (u, v) = map(&to_art, x as f64 + 0.5, y as f64 + 0.5);
            let ink = sample(art, u.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
            let at = (y * w + x) * 4;
            for i in 0..3 {
                let lit = ink[i] * (under[i] / white[i].max(0.01)).min(1.25);
                let mixed = under[i] + (lit - under[i]) * cover;
                picture.data_mut()[at + i] = encode(mixed);
            }
        }
    }
    Ok(())
}

/// 1 where the pixel has the colour of the card in any light, 0 where it is something else.
fn likeness(p: [f64; 3], white: [f64; 3]) -> f64 {
    let sum = |c: [f64; 3]| c.iter().sum::<f64>().max(1e-6);
    let away: f64 = (0..3).map(|i| (p[i] / sum(p) - white[i] / sum(white)).abs()).sum();
    // Almost black has no colour to compare: it is a gap or a sleeve, never the card.
    let dark = (light(p) / light(white).max(0.01) / 0.06).min(1.0);
    let t = ((away - 0.09) / 0.09).clamp(0.0, 1.0);
    (1.0 - t * t * (3.0 - 2.0 * t)) * dark
}

fn light(c: [f64; 3]) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn pixel(p: &Pixmap, x: usize, y: usize) -> [f64; 3] {
    let at = (y * p.width() as usize + x) * 4;
    [0, 1, 2].map(|i| decode(p.data()[at + i]))
}

fn sample(p: &Pixmap, u: f64, v: f64) -> [f64; 3] {
    let (w, h) = (p.width() as usize, p.height() as usize);
    // Average of 2 × 2, because the art is drawn at twice the size.
    let (x, y) = ((u * w as f64 - 0.5).max(0.0), (v * h as f64 - 0.5).max(0.0));
    let (xi, yi) = (x as usize, y as usize);
    let (fx, fy) = (x.fract(), y.fract());
    let mut out = [0.0; 3];
    for (dx, wx) in [(0, 0.5 - fx / 2.0), (1, 0.5), (2, fx / 2.0)] {
        for (dy, wy) in [(0, 0.5 - fy / 2.0), (1, 0.5), (2, fy / 2.0)] {
            let c = pixel(p, (xi + dx).min(w - 1), (yi + dy).min(h - 1));
            (0..3).for_each(|i| out[i] += c[i] * wx * wy);
        }
    }
    out
}

fn decode(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn encode(c: f64) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let v = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (v * 255.0).round() as u8
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn within((u, v): (f64, f64)) -> bool {
    (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)
}

type Matrix = [f64; 9];

/// Perspective that takes the unit square to four corners.
fn square_to(c: [[f64; 2]; 4]) -> Matrix {
    let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = c;
    let (dx1, dy1, dx2, dy2) = (x1 - x2, y1 - y2, x3 - x2, y3 - y2);
    let (sx, sy) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    let det = dx1 * dy2 - dx2 * dy1;
    let (g, h) = ((sx * dy2 - dx2 * sy) / det, (dx1 * sy - sx * dy1) / det);
    [x1 - x0 + g * x1, x3 - x0 + h * x3, x0, y1 - y0 + g * y1, y3 - y0 + h * y3, y0, g, h, 1.0]
}

fn invert(m: Matrix) -> Option<Matrix> {
    let [a, b, c, d, e, f, g, h, i] = m;
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if !det.is_finite() || det.abs() < 1e-6 {
        return None;
    }
    let raw = [
        e * i - f * h,
        c * h - b * i,
        b * f - c * e,
        f * g - d * i,
        a * i - c * g,
        c * d - a * f,
        d * h - e * g,
        b * g - a * h,
        a * e - b * d,
    ];
    Some(raw.map(|v| v / det))
}

fn map(m: &Matrix, x: f64, y: f64) -> (f64, f64) {
    let z = m[6] * x + m[7] * y + m[8];
    ((m[0] * x + m[1] * y + m[2]) / z, (m[3] * x + m[4] * y + m[5]) / z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_takes_the_light_and_stays_behind_the_finger() {
        let (r, _) = Renderer::new(&[]).unwrap();
        // A grey wall, a warm white card with a shadow on its right half, and a thumb over it.
        let scene = r##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="300"><rect width="400" height="300" fill="#777"/>
            <path d="M80 60 330 80 320 230 70 210z" fill="#f6f2ea"/><path d="M200 69.6 330 80 320 230 200 220z" fill="#a19e99"/>
            <circle cx="90" cy="200" r="30" fill="#c98e6b"/></svg>"##;
        let mut picture = r.raster(scene, 400).unwrap();
        let art = r
            .raster(r##"<svg xmlns="http://www.w3.org/2000/svg" width="50" height="30"><rect width="50" height="30" fill="#0a7d43"/></svg>"##, 500)
            .unwrap();
        let before = picture.clone();
        print(&mut picture, &art, [[80.0, 60.0], [330.0, 80.0], [320.0, 230.0], [70.0, 210.0]], None).unwrap();
        let at = |p: &Pixmap, x: u32, y: u32| {
            let c = p.pixel(x, y).unwrap();
            [c.red(), c.green(), c.blue()].map(i32::from)
        };
        let close = |a: [i32; 3], b: [i32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 9);
        assert!(close(at(&picture, 140, 120), [10, 125, 67]), "{:?}", at(&picture, 140, 120));
        assert!(at(&picture, 280, 150)[1] < 95, "the shadow falls on the print");
        for (x, y) in [(95, 195), (20, 20), (380, 280)] {
            assert_eq!(at(&picture, x, y), at(&before, x, y), "nothing else changes");
        }
        assert!(print(&mut picture, &art, [[5.0, 5.0]; 4], None).is_err());
    }

    #[test]
    fn perspective_goes_and_comes_back() {
        let c = [[10.0, 12.0], [210.0, 30.0], [190.0, 140.0], [20.0, 120.0]];
        let back = invert(square_to(c)).unwrap();
        for (corner, (u, v)) in c.iter().zip([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]) {
            let (a, b) = map(&back, corner[0], corner[1]);
            assert!((a - u).abs() < 1e-9 && (b - v).abs() < 1e-9);
        }
    }
}
