//! SVG to pixels with resvg, plus text measuring so layouts wrap with the real fonts.

use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result, anyhow};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, Options, Tree, fontdb};

pub struct Renderer {
    opt: Options<'static>,
}

impl Renderer {
    /// Loads the brand's font files first, then system fonts as fallback.
    pub fn new(font_files: &[&Path]) -> Result<(Self, Vec<String>)> {
        let mut db = fontdb::Database::new();
        for f in font_files {
            db.load_font_file(f).with_context(|| format!("cannot load font {}", f.display()))?;
        }
        let families: Vec<String> = db.faces().flat_map(|f| f.families.iter().map(|(n, _)| n.clone())).collect();
        db.load_system_fonts();
        let opt = Options { fontdb: Arc::new(db), ..Options::default() };
        Ok((Renderer { opt }, families))
    }

    pub fn tree(&self, svg: &str) -> Result<Tree> {
        Tree::from_str(svg, &self.opt).map_err(|e| anyhow!("invalid SVG: {e}"))
    }

    /// Renders to `width` pixels wide, keeping the aspect ratio.
    pub fn raster(&self, svg: &str, width: u32) -> Result<Pixmap> {
        let tree = self.tree(svg)?;
        let size = tree.size();
        let scale = width as f32 / size.width();
        let height = (size.height() * scale).round().max(1.0) as u32;
        let mut pm = Pixmap::new(width, height).ok_or_else(|| anyhow!("image too large"))?;
        resvg::render(&tree, Transform::from_scale(scale, scale), &mut pm.as_mut());
        Ok(pm)
    }

    pub fn png(&self, svg: &str, width: u32) -> Result<Vec<u8>> {
        self.raster(svg, width)?.encode_png().map_err(|e| anyhow!("PNG encoding failed: {e}"))
    }

    /// Same drawing with text converted to outlines: opens anywhere, no fonts needed.
    pub fn outlined(&self, svg: &str) -> Result<String> {
        let tree = self.tree(svg)?;
        let w = usvg::WriteOptions { indent: usvg::Indent::None, ..Default::default() };
        Ok(tree.to_string(&w))
    }

    /// Bounds of an SVG drawing (x, y, width, height) in user units; line box for text.
    pub fn bounds(&self, svg: &str) -> Result<(f32, f32, f32, f32)> {
        let tree = self.tree(svg)?;
        match tree.root().abs_bounding_box() {
            Some(b) => Ok((b.x(), b.y(), b.width(), b.height())),
            None => Ok((0.0, 0.0, 0.0, 0.0)),
        }
    }

    /// Bounds of the visible shapes. usvg reports the line box for text, so the text is
    /// converted to outlines before measuring.
    pub fn ink_bounds(&self, svg: &str) -> Result<(f32, f32, f32, f32)> {
        self.bounds(&self.outlined(svg)?)
    }

    /// Width of a single line of text.
    pub fn text_width(&self, text: &str, family: &str, size: f32, weight: u16) -> f32 {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="8000" height="400"><text x="0" y="300" font-family="{}" font-size="{size}" font-weight="{weight}">{}</text></svg>"#,
            esc(&family_list(family)),
            esc(text)
        );
        self.bounds(&svg).map(|b| b.2).unwrap_or(text.chars().count() as f32 * size * 0.52)
    }

    /// Greedy word wrap with measured widths.
    pub fn wrap(&self, text: &str, family: &str, size: f32, weight: u16, max: f32) -> Vec<String> {
        let mut lines = Vec::new();
        for para in text.split('\n') {
            let mut line = String::new();
            for word in para.split_whitespace() {
                let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if !line.is_empty() && self.text_width(&candidate, family, size, weight) > max {
                    lines.push(std::mem::take(&mut line));
                    line = word.to_string();
                } else {
                    line = candidate;
                }
            }
            lines.push(line);
        }
        lines
    }
}

/// CSS font-family list with a generic fallback.
pub fn family_list(family: &str) -> String {
    format!("'{}', 'Inter', 'Arial', sans-serif", family.replace('\'', ""))
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Packed RGB from an opaque pixmap (pages always paint their background).
pub fn rgb(pm: &Pixmap) -> Vec<u8> {
    pm.data().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
}

/// ICO with PNG-compressed entries (supported by every current browser and Windows).
pub fn ico(pngs: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(pngs.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * pngs.len() as u32;
    for (size, data) in pngs {
        let s = if *size >= 256 { 0 } else { *size as u8 };
        out.extend_from_slice(&[s, s, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in pngs {
        out.extend_from_slice(data);
    }
    out
}

/// The files of a typeface for a web page, with the weights each one covers. `files` come before the ones
/// installed on this computer.
pub fn webfont(family: &str, files: &[&Path]) -> Vec<(String, Vec<u8>)> {
    let packed = files.iter().find_map(|f| std::fs::read(f).ok().filter(|d| d.starts_with(b"wOF")));
    if let Some(data) = packed {
        return vec![("100 900".into(), data)];
    }
    let mut db = fontdb::Database::new();
    for file in files {
        let _ = db.load_font_file(file);
    }
    db.load_system_fonts();
    let find = |weight: u16| {
        let id = db.query(&fontdb::Query {
            families: &[fontdb::Family::Name(family)],
            weight: fontdb::Weight(weight),
            ..Default::default()
        })?;
        // A page cannot read the second face of a collection.
        db.with_face_data(id, |data, index| (index == 0 && !data.starts_with(b"ttcf")).then(|| data.to_vec())).flatten()
    };
    match (find(400), find(600)) {
        (Some(regular), Some(bold)) if regular != bold => {
            vec![("100 500".into(), regular), ("501 900".into(), bold)]
        }
        (Some(one), _) | (None, Some(one)) => vec![("100 900".into(), one)],
        (None, None) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_outlines() {
        let (r, _) = Renderer::new(&[]).unwrap();
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect x="10" y="5" width="80" height="40" fill="#123456"/></svg>"##;
        let pm = r.raster(svg, 200).unwrap();
        assert_eq!((pm.width(), pm.height()), (200, 100));
        let b = r.bounds(svg).unwrap();
        assert_eq!((b.0, b.1, b.2, b.3), (10.0, 5.0, 80.0, 40.0));
        assert!(r.outlined(svg).unwrap().contains("<path"));
    }

    #[test]
    fn ink_bounds_follow_the_glyphs() {
        let (r, _) = Renderer::new(&[]).unwrap();
        let top = |g: &str| {
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="400"><text x="50" y="300" font-family="Arial, sans-serif" font-size="200">{g}</text></svg>"#
            );
            r.ink_bounds(&svg).unwrap()
        };
        let (cap, x) = (top("H"), top("x"));
        if cap.2 == 0.0 {
            return; // no fonts on this machine
        }
        assert!(cap.1 < x.1 && x.1 < 300.0, "cap {} x {}", cap.1, x.1);
        assert!((cap.1 + cap.3 - 300.0).abs() < 2.0, "H stands on the baseline");
    }

    #[test]
    fn ico_header() {
        let i = ico(&[(16, vec![1, 2, 3]), (32, vec![4])]);
        assert_eq!(&i[..6], &[0, 0, 1, 0, 2, 0]);
        assert_eq!(i.len(), 6 + 32 + 4);
    }
}
