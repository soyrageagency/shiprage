//! The logo as reusable SVG art: a supplied file or a wordmark set in the brand font,
//! with an optional symbol, plus recoloured versions and the app icon.

use std::cell::Cell;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use resvg::usvg::roxmltree;

use super::brand::{Brand, Palette};
use super::color::Rgb;
use super::render::{Renderer, esc, family_list};

/// Drawing in its own coordinate box (0, 0, w, h). `art` may contain the text colour
/// placeholder `{INK}`.
pub struct Art {
    pub art: String,
    pub w: f32,
    pub h: f32,
}

/// Typographic lines of a wordmark, as y positions in the logo's own box.
#[derive(Clone, Copy)]
pub struct Metrics {
    pub baseline: f32,
    pub x_height: f32,
    pub cap_height: f32,
}

pub struct Logo {
    pub full: Art,
    pub metrics: Option<Metrics>,
    pub icon: Art,
    pub color: Rgb,
    ids: Cell<u32>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Variant {
    Primary,
    Reversed,
    Black,
    White,
}

impl Variant {
    pub const ALL: [Variant; 4] = [Variant::Primary, Variant::Reversed, Variant::Black, Variant::White];
    pub fn slug(self) -> &'static str {
        match self {
            Variant::Primary => "primary",
            Variant::Reversed => "reversed",
            Variant::Black => "black",
            Variant::White => "white",
        }
    }
}

impl Logo {
    pub fn build(b: &Brand, p: &Palette, r: &Renderer) -> Result<Self> {
        let symbol = match &b.logo.symbol {
            Some(path) => Some(import(path, r)?),
            None => None,
        };
        let (full, metrics) = match &b.logo.svg {
            Some(path) => (import(path, r)?, None),
            None => {
                let (word, m) = wordmark(b, r)?;
                match &symbol {
                    Some(s) => (lockup(s, &word), None),
                    None => (word, Some(m)),
                }
            }
        };
        let icon = match &symbol {
            Some(s) => Art { art: s.art.clone(), w: s.w, h: s.h },
            None => monogram(b, r)?,
        };
        Ok(Logo { full, metrics, icon, color: p.logo, ids: Cell::new(0) })
    }

    fn id(&self) -> String {
        let n = self.ids.get() + 1;
        self.ids.set(n);
        format!("lg{n}")
    }

    /// The art filled with one colour, or in its own colours when `fill` is None.
    pub fn paint(&self, art: &Art, fill: Option<Rgb>) -> String {
        match fill {
            None => art.art.replace("{INK}", &self.color.hex()),
            Some(c) => {
                let id = self.id();
                format!(
                    r#"<filter id="{id}" x="-5%" y="-5%" width="110%" height="110%" color-interpolation-filters="sRGB"><feFlood flood-color="{c}"/><feComposite in2="SourceAlpha" operator="in"/></filter><g filter="url(#{id})">{a}</g>"#,
                    c = c.hex(),
                    a = art.art.replace("{INK}", &c.hex())
                )
            }
        }
    }

    pub fn variant_fill(&self, v: Variant, p: &Palette) -> Option<Rgb> {
        match v {
            Variant::Primary => None,
            Variant::Reversed => Some(p.on(p.primary)),
            Variant::Black => Some(Rgb(0, 0, 0)),
            Variant::White => Some(Rgb(255, 255, 255)),
        }
    }

    /// Standalone SVG of the full logo, transparent background.
    pub fn svg(&self, fill: Option<Rgb>) -> String {
        let pad = self.full.h * 0.04;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {x} {w} {h}">{a}</svg>"#,
            x = -pad,
            w = self.full.w + pad * 2.0,
            h = self.full.h + pad * 2.0,
            a = self.paint(&self.full, fill)
        )
    }

    /// Square icon: the symbol (or monogram) centred on `bg`.
    pub fn icon_svg(&self, bg: Rgb, fg: Rgb, size: f32, padding: f32) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}"><rect width="{size}" height="{size}" fill="{bg}"/>{a}</svg>"#,
            bg = bg.hex(),
            a = self.place(&self.icon, Some(fg), padding, padding, size - padding * 2.0, size - padding * 2.0)
        )
    }

    /// Art fitted and centred inside the box.
    pub fn place(&self, art: &Art, fill: Option<Rgb>, x: f32, y: f32, w: f32, h: f32) -> String {
        let s = (w / art.w).min(h / art.h);
        let (dx, dy) = (x + (w - art.w * s) / 2.0, y + (h - art.h * s) / 2.0);
        format!(r#"<g transform="translate({dx} {dy}) scale({s})">{}</g>"#, self.paint(art, fill))
    }

    /// Full logo fitted in a box, returning the drawn rectangle too.
    pub fn place_full(&self, fill: Option<Rgb>, x: f32, y: f32, w: f32, h: f32) -> (String, [f32; 4]) {
        let s = (w / self.full.w).min(h / self.full.h);
        let (lw, lh) = (self.full.w * s, self.full.h * s);
        let (dx, dy) = (x + (w - lw) / 2.0, y + (h - lh) / 2.0);
        (
            format!(r#"<g transform="translate({dx} {dy}) scale({s})">{}</g>"#, self.paint(&self.full, fill)),
            [dx, dy, lw, lh],
        )
    }
}

/// Wordmark set in the logo font, trimmed to its ink bounds.
fn wordmark(b: &Brand, r: &Renderer) -> Result<(Art, Metrics)> {
    let word = b.logo.wordmark.clone().unwrap_or_else(|| b.name.clone());
    let size = 200.0;
    let text = |x: f32, y: f32| {
        format!(
            r#"<text x="{x}" y="{y}" font-family="{f}" font-size="{size}" font-weight="{w}" letter-spacing="{ls}" fill="{{INK}}">{t}</text>"#,
            f = esc(&family_list(&b.logo_font())),
            w = b.logo.weight,
            ls = b.logo.letter_spacing * size,
            t = esc(&word)
        )
    };
    let probe = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="12000" height="600">{}</svg>"#,
        text(100.0, 400.0).replace("{INK}", "#000")
    );
    let (bx, by, bw, bh) = r.ink_bounds(&probe)?;
    if bw <= 0.0 {
        return Err(anyhow!(
            "could not set the wordmark; is the font '{}' installed or listed in fonts[].files?",
            b.logo_font()
        ));
    }
    // Glyph tops measured with the same font, size and weight.
    let top = |glyph: &str| -> f32 {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="600"><text x="100" y="400" font-family="{f}" font-size="{size}" font-weight="{w}">{glyph}</text></svg>"#,
            f = esc(&family_list(&b.logo_font())),
            w = b.logo.weight
        );
        r.ink_bounds(&svg).map(|b| b.1).unwrap_or(400.0)
    };
    let m = Metrics { baseline: 400.0 - by, x_height: top("x") - by, cap_height: top("H") - by };
    Ok((Art { art: text(100.0 - bx, 400.0 - by), w: bw, h: bh }, m))
}

/// First letter of the wordmark, optically centred, for the app icon.
fn monogram(b: &Brand, r: &Renderer) -> Result<Art> {
    let letter: String =
        b.logo.wordmark.as_deref().unwrap_or(&b.name).chars().find(|c| c.is_alphanumeric()).unwrap_or('B').to_string();
    let t = |x: f32, y: f32| {
        format!(
            r#"<text x="{x}" y="{y}" font-family="{f}" font-size="400" font-weight="{w}" fill="{{INK}}">{l}</text>"#,
            f = esc(&family_list(&b.logo_font())),
            w = b.logo.weight,
            l = esc(&letter)
        )
    };
    let probe = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="1000">{}</svg>"#,
        t(200.0, 700.0).replace("{INK}", "#000")
    );
    let (bx, by, bw, bh) = r.ink_bounds(&probe)?;
    let side = bw.max(bh);
    Ok(Art { art: t(200.0 - bx + (side - bw) / 2.0, 700.0 - by + (side - bh) / 2.0), w: side, h: side })
}

/// Symbol on the left, wordmark on the right, vertically centred.
fn lockup(symbol: &Art, word: &Art) -> Art {
    let h = word.h * 1.6;
    let sw = symbol.w * h / symbol.h;
    let gap = word.h * 0.5;
    let art = format!(
        r#"<g transform="scale({s})">{sym}</g><g transform="translate({tx} {ty})">{word}</g>"#,
        s = h / symbol.h,
        sym = symbol.art,
        tx = sw + gap,
        ty = (h - word.h) / 2.0,
        word = word.art
    );
    Art { art, w: sw + gap + word.w, h }
}

/// An SVG file as nested art. Text inside it keeps using the brand fonts.
fn import(path: &Path, r: &Renderer) -> Result<Art> {
    let src = std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    let size = r.tree(&src)?.size();
    let doc = roxmltree::Document::parse(&src).map_err(|e| anyhow!("{}: {e}", path.display()))?;
    let root = doc.root_element();
    let mut attrs = String::new();
    for ns in root.namespaces() {
        match ns.name() {
            Some(p) => attrs.push_str(&format!(r#" xmlns:{p}="{}""#, esc(ns.uri()))),
            None => attrs.push_str(&format!(r#" xmlns="{}""#, esc(ns.uri()))),
        }
    }
    let mut has_vb = false;
    for a in root.attributes() {
        let name = a.name();
        if matches!(name, "width" | "height" | "x" | "y") {
            continue;
        }
        has_vb |= name == "viewBox";
        let qualified = match a.namespace() {
            Some("http://www.w3.org/1999/xlink") => format!("xlink:{name}"),
            Some("http://www.w3.org/XML/1998/namespace") => format!("xml:{name}"),
            _ => name.to_string(),
        };
        attrs.push_str(&format!(r#" {qualified}="{}""#, esc(a.value())));
    }
    if !has_vb {
        attrs.push_str(&format!(r#" viewBox="0 0 {} {}""#, size.width(), size.height()));
    }
    let inner = match (root.first_child(), root.last_child()) {
        (Some(a), Some(b)) => &src[a.range().start..b.range().end],
        _ => "",
    };
    Ok(Art {
        art: format!(r#"<svg{attrs} width="{w}" height="{h}">{inner}</svg>"#, w = size.width(), h = size.height()),
        w: size.width(),
        h: size.height(),
    })
}
