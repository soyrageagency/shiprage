//! `shiprage pack`: turns brand.json into the delivery a studio hands to its client:
//! guidelines PDF, logo files in every size and version, icons, palettes, fonts,
//! social assets and mockups, in a folder and a ZIP.

// Drawing helpers take coordinates, sizes and colours; grouping them would not read better.
#![allow(clippy::too_many_arguments)]

pub(crate) mod brand;
pub(crate) mod color;
mod i18n;
mod logo;
mod mockups;
mod pages;
mod pdf;
pub mod photo;
pub mod print;
pub(crate) mod render;

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use brand::{Brand, Palette};
use color::Rgb;
use logo::{Logo, Variant};
use pages::Ctx;
use render::Renderer;

pub struct Summary {
    pub folder: PathBuf,
    pub zip: PathBuf,
    pub files: usize,
    pub pages: usize,
    pub bytes: u64,
    pub warnings: Vec<String>,
}

const PRINT_NOTE: &str = "Business card, 85 x 55 mm, with 3 mm of bleed on every side (file size 91 x 61 mm).\n\
Page 1 is the front, page 2 the back. Nothing important sits closer than 4 mm to the cut.\n\
Colours are RGB. Ask the printer to convert them to CMYK or to match the brand colours with a\n\
spot ink, and approve a printed proof before the full run.\n";

/// Pixel scale of the guidelines pages: 842 pt × 2.5 ≈ 180 dpi on A4.
const PAGE_SCALE: f32 = 2.5;

pub fn run(brand_json: &Path, out: &Path) -> Result<Summary> {
    let b = Brand::load(brand_json)?;
    let p = Palette::new(&b)?;
    let font_files: Vec<&Path> = b.fonts.iter().flat_map(|f| f.files.iter().map(PathBuf::as_path)).collect();
    let (r, loaded) = Renderer::new(&font_files)?;

    let mut warnings = Vec::new();
    for f in &b.fonts {
        if !loaded.iter().any(|l| l.eq_ignore_ascii_case(&f.family)) {
            warnings.push(format!(
                "font '{}' not found in fonts[].files; layouts fall back to a system font. Add the .ttf or .otf files.",
                f.family
            ));
        }
    }

    let logo = Logo::build(&b, &p, &r)?;
    let ctx = Ctx { b: &b, p: &p, logo: &logo, r: &r };
    let slug = b.slug();
    let root = format!("{slug}-brand-kit");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut add = |path: String, data: Vec<u8>| files.push((format!("{root}/{path}"), data));

    // 01 Logo: SVG with text outlined, PNG in several widths, per version.
    for v in Variant::ALL {
        let svg = match &b.logo.reversed {
            Some(path) if v == Variant::Reversed => read(path)?,
            _ => logo.svg(logo.variant_fill(v, &p)),
        };
        add(format!("01-logo/svg/{slug}-logo-{}.svg", v.slug()), r.outlined(&svg)?.into_bytes());
        for w in [512, 1024, 2048, 4096] {
            add(format!("01-logo/png/{}/{slug}-logo-{}-{w}.png", v.slug(), v.slug()), r.png(&svg, w)?);
        }
    }

    // 02 Icons: favicon set and app icons from the mark, the symbol or a monogram.
    let on = p.on(p.primary);
    let mark = match &b.logo.mark {
        Some(path) => Some(read(path)?),
        None => None,
    };
    let icon = mark.clone().unwrap_or_else(|| logo.icon_svg(p.primary, on, 512.0, 96.0));
    if mark.is_some() {
        let t = r.tree(&icon)?.size();
        if (t.width() / t.height() - 1.0).abs() > 0.02 {
            warnings.push("logo.mark is not square; app icons will look stretched or cropped.".into());
        }
    }
    add("02-icons/icon.svg".into(), r.outlined(&icon)?.into_bytes());
    let mut ico = Vec::new();
    for s in [16u32, 32, 48, 180, 192, 512] {
        let png = r.png(&icon, s)?;
        if s <= 48 {
            ico.push((s, png.clone()));
        }
        let name = if s == 180 { "apple-touch-icon.png".to_string() } else { format!("icon-{s}.png") };
        add(format!("02-icons/{name}"), png);
    }
    add("02-icons/favicon.ico".into(), render::ico(&ico));

    // 03 Colour: Adobe swatches, CSS, design tokens, plain text.
    let named: Vec<(String, Rgb)> = p.swatches.iter().map(|s| (s.name.clone(), s.rgb)).collect();
    add(format!("03-colour/{slug}-palette.ase"), color::ase(&named));
    add("03-colour/palette.css".into(), css(&p).into_bytes());
    add("03-colour/tokens.json".into(), tokens(&b, &p)?.into_bytes());
    add("03-colour/palette.txt".into(), palette_txt(&p).into_bytes());

    // 04 Fonts: files when the licence allows it, always a note with sources.
    let mut note = String::new();
    for f in &b.fonts {
        note += &format!("{}\n  {}\n", f.family, f.role);
        if !f.licence.is_empty() {
            note += &format!("  Licence: {}\n", f.licence);
        }
        if !f.source.is_empty() {
            note += &format!("  Download: {}\n", f.source);
        }
        if f.family.eq_ignore_ascii_case(&b.logo_font()) {
            note += &format!("  Used in the logo (weight {}).\n", b.logo.weight);
        }
        note.push('\n');
        if f.redistribute {
            for file in &f.files {
                let name = file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                add(
                    format!("04-fonts/{name}"),
                    std::fs::read(file).with_context(|| format!("cannot read {}", file.display()))?,
                );
            }
        }
    }
    add("04-fonts/fonts.txt".into(), note.into_bytes());

    // 05 Social: profile picture, cover and a post layout.
    add(
        "05-social/profile-1080.png".into(),
        r.png(&mark.unwrap_or_else(|| logo.icon_svg(p.primary, on, 1080.0, 250.0)), 1080)?,
    );
    let social = Brand::collect(&b.social, &["svg", "png", "jpg", "jpeg"])?;
    for file in &social {
        let name = file.file_name().unwrap_or_default().to_string_lossy().to_string();
        match name.strip_suffix(".svg") {
            Some(stem) => add(format!("05-social/{stem}.png"), r.png(&read(file)?, 3000)?),
            None => add(format!("05-social/{name}"), std::fs::read(file)?),
        }
    }
    let cover = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="1500" height="500"><rect width="1500" height="500" fill="{}"/>{}</svg>"#,
        p.primary.hex(),
        logo.place_full(Some(on), 450.0, 170.0, 600.0, 160.0).0
    );
    if social.is_empty() {
        add("05-social/cover-1500x500.png".into(), r.png(&cover, 1500)?);
    }

    // 06 Mockups: the studio's own scenes, or the built-in ones.
    let scenes = Brand::collect(&b.mockups, &["png", "jpg", "jpeg", "webp", "svg"])?;
    for file in &scenes {
        let name = file.file_name().unwrap_or_default().to_string_lossy().to_string();
        add(format!("06-mockups/{name}"), std::fs::read(file)?);
    }
    if scenes.is_empty() {
        for (name, _, svg) in ctx.mockups() {
            add(format!("06-mockups/{name}.png"), r.png(&svg, 2400)?);
        }
    }

    let cards = ctx.cards()?;
    for photo in &b.photos {
        let png = photo::compose(&r, photo, |art| match art {
            "card-front" => Ok(mockups::trimmed(&cards[0])),
            "card-back" => Ok(mockups::trimmed(&cards[1])),
            path => read(Path::new(path)),
        })?;
        add(format!("06-mockups/{}.png", file_name(&photo.name)), png);
    }

    // 08 Print: business cards at real size with bleed, ready for a printer.
    for (side, svg) in ["front", "back"].iter().zip(&cards) {
        add(format!("08-print/business-card-{side}.svg"), r.outlined(svg)?.into_bytes());
    }
    let mm = 72.0 / 25.4;
    let sheets = cards
        .iter()
        // 600 dpi
        .map(|svg| {
            r.raster(svg, 2150).map(|pm| pdf::Page { width: pm.width(), height: pm.height(), rgb: render::rgb(&pm) })
        })
        .collect::<Result<Vec<_>>>()?;
    let size = (mockups::CARD.0 * mm, mockups::CARD.1 * mm);
    add("08-print/business-card.pdf".into(), pdf::write(&sheets, size, &format!("{} business card", b.name)));
    add("08-print/README.txt".into(), PRINT_NOTE.as_bytes().to_vec());

    // 07 Patterns: vector for print, PNG for everything else.
    let patterns = Brand::collect(&b.patterns, &["svg"])?;
    for file in &patterns {
        let name = file.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let svg = read(file)?;
        add(format!("07-patterns/{name}.svg"), r.outlined(&svg)?.into_bytes());
        add(format!("07-patterns/{name}.png"), r.png(&svg, 2400)?);
    }

    // 00 Guidelines PDF: the designed manual, or the built-in layout.
    let (pdf, page_total) = match &b.manual {
        Some(html) => {
            let pdf = print::html_to_pdf(html, true)?;
            let n = print::page_count(&pdf);
            (pdf, n)
        }
        None => {
            let svgs = ctx.pages();
            let pages = render_pages(&r, &svgs)?;
            let title = format!("{} brand guidelines", b.name);
            (pdf::write(&pages, (pages::W, pages::H), &title), svgs.len())
        }
    };
    add(format!("00-guidelines/{slug}-brand-guidelines.pdf"), pdf);
    add("README.txt".into(), readme(&b, !patterns.is_empty()).into_bytes());

    // Write folder and ZIP.
    std::fs::create_dir_all(out)?;
    let folder = out.join(&root);
    for (path, data) in &files {
        let target = out.join(path);
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&target, data)?;
    }
    let zip_path = out.join(format!("{root}.zip"));
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&zip_path)?);
    let deflate = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (path, data) in &files {
        // Images and PDF are already compressed.
        let packed = [".png", ".jpg", ".jpeg", ".webp", ".pdf"].iter().any(|x| path.ends_with(x));
        let opts = if packed { stored } else { deflate };
        zip.start_file(path.as_str(), opts)?;
        zip.write_all(data)?;
    }
    zip.finish()?;

    Ok(Summary {
        bytes: std::fs::metadata(&zip_path)?.len(),
        folder,
        zip: zip_path,
        files: files.len(),
        pages: page_total,
        warnings,
    })
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))
}

/// `shiprage raster`: SVG artwork to PNG, with the project's own font files.
pub fn raster(inputs: &[PathBuf], fonts: &[PathBuf], width: u32, out: Option<&Path>) -> Result<Vec<PathBuf>> {
    let files = Brand::collect(inputs, &["svg"])?;
    let fonts = Brand::collect(fonts, &["ttf", "otf", "ttc"])?;
    let (r, _) = Renderer::new(&fonts.iter().map(PathBuf::as_path).collect::<Vec<_>>())?;
    if let Some(dir) = out {
        std::fs::create_dir_all(dir)?;
    }
    files
        .iter()
        .map(|file| {
            let svg = read(file)?;
            let png = file.with_extension("png");
            let target = match (out, png.file_name()) {
                (Some(dir), Some(name)) => dir.join(name),
                _ => png,
            };
            let data = r.png(&svg, width).with_context(|| format!("cannot draw {}", file.display()))?;
            std::fs::write(&target, data)?;
            Ok(target)
        })
        .collect()
}

fn render_pages(r: &Renderer, svgs: &[String]) -> Result<Vec<pdf::Page>> {
    let width = (pages::W * PAGE_SCALE) as u32;
    svgs.iter()
        .map(|svg| {
            let pm = r.raster(svg, width)?;
            if let Ok(dir) = std::env::var("SHIPRAGE_PAGE_PREVIEW") {
                let n = svgs.iter().position(|s| std::ptr::eq(s, svg)).unwrap_or(0) + 1;
                let _ = std::fs::create_dir_all(&dir);
                let _ = pm.save_png(Path::new(&dir).join(format!("page-{n:02}.png")));
            }
            Ok(pdf::Page { width: pm.width(), height: pm.height(), rgb: render::rgb(&pm) })
        })
        .collect()
}

fn token_name(s: &str) -> String {
    let n: String = s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    n.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-")
}

fn css(p: &Palette) -> String {
    let mut s = String::from(":root {\n");
    for sw in &p.swatches {
        s += &format!("  --color-{}: {};\n", token_name(&sw.name), sw.rgb.hex());
    }
    s + "}\n"
}

/// W3C Design Tokens format (Community Group draft).
fn tokens(b: &Brand, p: &Palette) -> Result<String> {
    let mut color = serde_json::Map::new();
    for sw in &p.swatches {
        color.insert(
            token_name(&sw.name),
            serde_json::json!({ "$type": "color", "$value": sw.rgb.hex(), "$description": sw.role }),
        );
    }
    let mut font = serde_json::Map::new();
    for f in &b.fonts {
        font.insert(
            token_name(if f.role.is_empty() { &f.family } else { &f.role }),
            serde_json::json!({ "$type": "fontFamily", "$value": [f.family, "sans-serif"] }),
        );
    }
    Ok(serde_json::to_string_pretty(&serde_json::json!({ "color": color, "font": font }))?)
}

fn palette_txt(p: &Palette) -> String {
    let mut s = String::new();
    for sw in &p.swatches {
        let c = sw.rgb;
        let (cy, m, y, k) = c.cmyk();
        let (h, sa, l) = c.hsl();
        s += &format!(
            "{}{}\n  HEX {}  RGB {} {} {}  HSL {h} {sa}% {l}%  CMYK {cy} {m} {y} {k}\n",
            sw.name,
            if sw.role.is_empty() { String::new() } else { format!(" ({})", sw.role) },
            c.hex(),
            c.0,
            c.1,
            c.2
        );
        if !sw.why.is_empty() {
            s += &format!("  {}\n", sw.why);
        }
        s.push('\n');
    }
    s
}

fn readme(b: &Brand, patterns: bool) -> String {
    format!(
        "{name} brand kit {v}\n\n\
         00-guidelines  How to use the brand. Start here.\n\
         01-logo        Logo in four versions. SVG for print and web, PNG in four widths.\n\
         02-icons       Favicon and app icons.\n\
         03-colour      Swatches for Adobe apps (.ase), CSS, design tokens, values.\n\
         04-fonts       Typefaces, licences and where to get them.\n\
         05-social      Profile picture and cover.\n\
         06-mockups     The brand in use.\n{pat}\n\
         {by}{url}\n",
        name = b.name,
        v = b.version,
        pat = if patterns { "07-patterns    Patterns as SVG and PNG.\n" } else { "" },
        by = b.agency.name,
        url = if b.agency.url.is_empty() { String::new() } else { format!(" · {}", b.agency.url) }
    )
}

/// A name from brand.json as one plain file name: it can never choose a folder.
fn file_name(name: &str) -> String {
    let words = name.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).filter(|w| !w.is_empty());
    let name = words.collect::<Vec<_>>().join("-");
    if name.is_empty() { "photo".into() } else { name }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_cannot_leave_the_kit() {
        for (name, file) in
            [("hand", "hand"), ("../../x", "x"), ("C:\\a/b", "C-a-b"), ("..", "photo"), ("Mano é", "Mano-é")]
        {
            assert_eq!(file_name(name), file);
        }
    }

    /// A designed kit: the studio's files must win over every built-in layout.
    #[test]
    fn supplied_artwork_replaces_the_built_in_pieces() {
        let dir = std::env::temp_dir().join(format!("shiprage-pack-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("patterns")).unwrap();
        let square = |c: &str| {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="{c}"/></svg>"#
            )
        };
        for (name, c) in
            [("logo", "#000"), ("mark", "#f00"), ("scene", "#0f0"), ("cover", "#00f"), ("patterns/dots", "#ff0")]
        {
            std::fs::write(dir.join(format!("{name}.svg")), square(c)).unwrap();
        }
        let json = r##"{"name":"Test","agency":{"name":"A"},"logo":{"svg":"logo.svg","mark":"mark.svg"},
            "colors":[{"name":"Ink","hex":"#111111"},{"name":"Paper","hex":"#ffffff"}],"fonts":[{"family":"None"}],
            "mockups":["scene.svg"],"patterns":["patterns"],"social":["cover.svg"]}"##;
        std::fs::write(dir.join("brand.json"), json).unwrap();

        run(&dir.join("brand.json"), &dir.join("out")).unwrap();
        let kit = dir.join("out/test-brand-kit");
        let names = |sub: &str| {
            let mut v: Vec<String> = std::fs::read_dir(kit.join(sub))
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
                .collect();
            v.sort();
            v
        };
        assert_eq!(names("06-mockups"), ["scene.svg"]);
        assert_eq!(names("07-patterns"), ["dots.png", "dots.svg"]);
        assert_eq!(names("05-social"), ["cover.png", "profile-1080.png"]);
        assert_eq!(
            names("08-print"),
            ["README.txt", "business-card-back.svg", "business-card-front.svg", "business-card.pdf"]
        );
        let icon = std::fs::read(kit.join("02-icons/icon-16.png")).unwrap();
        let red = resvg::tiny_skia::Pixmap::decode_png(&icon).unwrap().pixel(8, 8).unwrap();
        assert_eq!((red.red(), red.green(), red.blue()), (255, 0, 0));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_artwork_is_an_error_with_the_path() {
        let e = Brand::collect(&[PathBuf::from("nope/scene.png")], &["png"]).unwrap_err();
        assert!(e.to_string().contains("nope"));
    }
}
