//! Minimal PDF writer: one full-bleed image per page. Enough for a guidelines document
//! that looks identical everywhere, without a PDF dependency.

use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;

pub struct Page {
    pub width: u32,
    pub height: u32,
    /// Packed RGB, `width * height * 3` bytes.
    pub rgb: Vec<u8>,
}

/// `size_pt` is the page size in points (A4 landscape is 842 × 595).
pub fn write(pages: &[Page], size_pt: (f32, f32), title: &str) -> Vec<u8> {
    let mut out: Vec<u8> = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets: Vec<usize> = Vec::new();
    let n = pages.len();
    // Object numbering: 1 catalog, 2 pages, 3 info, then per page: page, content, image.
    let page_obj = |i: usize| 4 + i * 3;

    let obj = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        if offsets.len() < id {
            offsets.resize(id, 0);
        }
        offsets[id - 1] = out.len();
        let _ = writeln!(out, "{id} 0 obj");
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };

    obj(&mut out, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", page_obj(i))).collect();
    obj(&mut out, &mut offsets, 2, format!("<< /Type /Pages /Count {n} /Kids [{}] >>", kids.join(" ")).as_bytes());
    obj(&mut out, &mut offsets, 3, format!("<< /Title ({}) /Producer (shiprage) >>", pdf_text(title)).as_bytes());

    for (i, p) in pages.iter().enumerate() {
        let (pid, cid, iid) = (page_obj(i), page_obj(i) + 1, page_obj(i) + 2);
        obj(
            &mut out,
            &mut offsets,
            pid,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] /Contents {cid} 0 R /Resources << /XObject << /Im0 {iid} 0 R >> >> >>",
                w = size_pt.0,
                h = size_pt.1
            )
            .as_bytes(),
        );
        let content = format!("q {} 0 0 {} 0 0 cm /Im0 Do Q", size_pt.0, size_pt.1);
        obj(
            &mut out,
            &mut offsets,
            cid,
            format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()).as_bytes(),
        );

        let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
        let _ = z.write_all(&p.rgb);
        let data = z.finish().unwrap_or_default();
        let mut body = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            p.width,
            p.height,
            data.len()
        )
        .into_bytes();
        body.extend_from_slice(&data);
        body.extend_from_slice(b"\nendstream");
        obj(&mut out, &mut offsets, iid, &body);
    }

    let xref = out.len();
    let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1);
    for o in &offsets {
        let _ = writeln!(out, "{o:010} 00000 n ");
    }
    let _ =
        write!(out, "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1);
    out
}

/// PDF literal string, ASCII only (titles are informative metadata).
fn pdf_text(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '(' | ')' | '\\' => format!("\\{c}"),
            c if c.is_ascii() && !c.is_ascii_control() => c.to_string(),
            _ => "?".into(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_parseable_skeleton() {
        let p = Page { width: 2, height: 1, rgb: vec![255, 0, 0, 0, 0, 255] };
        let pdf = write(&[p], (842.0, 595.0), "Test (draft)");
        let s = String::from_utf8_lossy(&pdf);
        assert!(s.starts_with("%PDF-1.7"));
        assert!(s.contains("/Count 1") && s.contains("/Width 2") && s.trim_end().ends_with("%%EOF"));
        assert!(s.contains("Test \\(draft\\)"));
    }
}
