//! `brand.json`: the brand decisions the plugin's brand-kit skill writes, and the
//! palette and font roles derived from them.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use super::color::Rgb;

#[derive(Deserialize)]
pub struct Brand {
    pub name: String,
    #[serde(default)]
    pub tagline: String,
    /// One or two sentences on what the business does for whom.
    #[serde(default)]
    pub essence: String,
    /// Label on the main button of the website mockup. Left empty, the button shows an arrow.
    #[serde(default)]
    pub cta: String,
    /// Language of the document labels: en, es, fr, de, it, pt.
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default = "default_version")]
    pub version: String,
    /// Marks every page as a draft proposal.
    #[serde(default)]
    pub draft: bool,
    /// Look of the technical document: poster, magazine, blueprint, index or folder. Without it, one is
    /// chosen from the name of the project.
    #[serde(default)]
    pub document: Option<crate::dossier::Style>,
    pub agency: Agency,
    pub logo: LogoSpec,
    pub colors: Vec<ColorSpec>,
    pub fonts: Vec<FontSpec>,
    #[serde(default)]
    pub contact: Contact,
    /// Designed guidelines as HTML, printed to PDF. Replaces the built-in layout.
    #[serde(default)]
    pub manual: Option<PathBuf>,
    /// Finished scenes (PNG, JPEG, WebP or SVG), files or folders. Replace the built-in mockups.
    #[serde(default)]
    pub mockups: Vec<PathBuf>,
    /// Real photos with blank cards that receive this brand's artwork.
    #[serde(default)]
    pub photos: Vec<super::photo::Photo>,
    /// Business card, front and back, as SVG at 85 × 55 with 3 of bleed on each side (91 × 61).
    /// Without them, the engine sets the cards from the logo and the contact data.
    #[serde(default)]
    pub cards: Vec<PathBuf>,
    /// Pattern tiles or sheets as SVG, files or folders.
    #[serde(default)]
    pub patterns: Vec<PathBuf>,
    /// Finished covers and posts (SVG, PNG or JPEG), files or folders. Replace the built-in cover.
    #[serde(default)]
    pub social: Vec<PathBuf>,
}

#[derive(Deserialize, Default)]
pub struct Agency {
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub email: String,
}

#[derive(Deserialize)]
pub struct LogoSpec {
    /// Finished logo file. When absent, a wordmark is set from `wordmark` and `font`.
    #[serde(default)]
    pub svg: Option<PathBuf>,
    /// Symbol shown next to the wordmark and used for icons.
    #[serde(default)]
    pub symbol: Option<PathBuf>,
    /// Finished square icon with its own background and colours, usually one letter.
    #[serde(default)]
    pub mark: Option<PathBuf>,
    /// The logo for dark or coloured backgrounds, when one flat colour would lose something.
    #[serde(default)]
    pub reversed: Option<PathBuf>,
    #[serde(default)]
    pub wordmark: Option<String>,
    #[serde(default)]
    pub font: Option<String>,
    #[serde(default = "default_logo_weight")]
    pub weight: u16,
    /// Tracking in em, e.g. -0.02.
    #[serde(default)]
    pub letter_spacing: f32,
    /// Colour name from `colors` or a hex value.
    #[serde(default)]
    pub color: Option<String>,
    /// Why the logo looks the way it does, in the client's language.
    #[serde(default)]
    pub rationale: String,
}

#[derive(Deserialize, Clone)]
pub struct ColorSpec {
    pub name: String,
    pub hex: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub why: String,
}

#[derive(Deserialize, Clone)]
pub struct FontSpec {
    pub family: String,
    #[serde(default)]
    pub role: String,
    #[serde(default = "default_font_weight")]
    pub weight: u16,
    #[serde(default)]
    pub files: Vec<PathBuf>,
    #[serde(default)]
    pub licence: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub why: String,
    /// The licence allows sharing the font files with the client (SIL OFL, Apache).
    #[serde(default)]
    pub redistribute: bool,
}

#[derive(Deserialize, Default)]
pub struct Contact {
    #[serde(default)]
    pub person: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub website: String,
}

fn default_lang() -> String {
    "en".into()
}
fn default_version() -> String {
    "1.0".into()
}
fn default_logo_weight() -> u16 {
    600
}
fn default_font_weight() -> u16 {
    400
}

impl Brand {
    /// Reads brand.json and makes every file path absolute relative to it.
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
        let mut b: Brand =
            serde_json::from_str(&raw).with_context(|| format!("{} is not valid brand JSON", path.display()))?;
        let base = path.parent().unwrap_or(Path::new("."));
        let fix = |p: &mut PathBuf| {
            if p.is_relative() {
                *p = base.join(&*p);
            }
        };
        b.logo.svg.iter_mut().for_each(fix);
        b.logo.symbol.iter_mut().for_each(fix);
        b.logo.mark.iter_mut().chain(b.logo.reversed.iter_mut()).for_each(fix);
        b.manual.iter_mut().for_each(fix);
        b.cards.iter_mut().for_each(fix);
        for photo in &mut b.photos {
            fix(&mut photo.image);
            for place in &mut photo.places {
                place.mask.iter_mut().for_each(fix);
                if !place.art.starts_with("card-") {
                    let mut art = PathBuf::from(&place.art);
                    fix(&mut art);
                    place.art = art.to_string_lossy().into_owned();
                }
            }
        }
        b.mockups.iter_mut().chain(b.patterns.iter_mut()).chain(b.social.iter_mut()).for_each(fix);
        b.fonts.iter_mut().flat_map(|f| f.files.iter_mut()).for_each(fix);

        if b.colors.len() < 2 {
            bail!("brand.json needs at least two colours");
        }
        if b.fonts.is_empty() {
            bail!("brand.json needs at least one font");
        }
        if b.logo.svg.is_none() && b.logo.wordmark.as_deref().unwrap_or("").trim().is_empty() {
            bail!("brand.json needs logo.svg or logo.wordmark");
        }
        Ok(b)
    }

    /// Files behind a list of files and folders, sorted, keeping only `exts`.
    pub fn collect(paths: &[PathBuf], exts: &[&str]) -> Result<Vec<PathBuf>> {
        let wanted = |p: &Path| {
            p.extension().and_then(|e| e.to_str()).is_some_and(|e| exts.iter().any(|x| x.eq_ignore_ascii_case(e)))
        };
        let mut out = Vec::new();
        for p in paths {
            if p.is_dir() {
                let mut found: Vec<PathBuf> = std::fs::read_dir(p)
                    .with_context(|| format!("cannot read {}", p.display()))?
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.is_file() && wanted(p))
                    .collect();
                found.sort();
                out.append(&mut found);
            } else if !p.is_file() {
                bail!("{} does not exist", p.display());
            } else if wanted(p) {
                out.push(p.clone());
            } else {
                bail!("{} is not one of: {}", p.display(), exts.join(", "));
            }
        }
        Ok(out)
    }

    pub fn slug(&self) -> String {
        let s: String = self
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        if s.is_empty() { "brand".into() } else { s }
    }

    pub fn display(&self) -> &FontSpec {
        &self.fonts[0]
    }

    pub fn body(&self) -> &FontSpec {
        let body = ["body", "text", "texto", "cuerpo", "corps", "fließ", "testo", "corpo"];
        self.fonts
            .iter()
            .find(|f| body.iter().any(|k| f.role.to_lowercase().contains(k)))
            .unwrap_or(self.fonts.last().unwrap())
    }

    pub fn logo_font(&self) -> String {
        self.logo.font.clone().unwrap_or_else(|| self.display().family.clone())
    }
}

pub struct Swatch {
    pub name: String,
    pub rgb: Rgb,
    pub role: String,
    pub why: String,
}

/// Colours with the roles the layouts need.
pub struct Palette {
    pub swatches: Vec<Swatch>,
    pub ink: Rgb,
    pub paper: Rgb,
    pub primary: Rgb,
    pub accent: Rgb,
    pub logo: Rgb,
}

impl Palette {
    pub fn new(b: &Brand) -> Result<Self> {
        let swatches = b
            .colors
            .iter()
            .map(|c| {
                Ok(Swatch { name: c.name.clone(), rgb: Rgb::parse(&c.hex)?, role: c.role.clone(), why: c.why.clone() })
            })
            .collect::<Result<Vec<_>>>()?;
        let by_lum = |dark: bool| {
            swatches
                .iter()
                .map(|s| s.rgb)
                .reduce(|a, c| if (c.luminance() < a.luminance()) == dark { c } else { a })
                .unwrap()
        };
        let (ink, paper) = (by_lum(true), by_lum(false));
        let role = |keys: &[&str]| {
            swatches.iter().find(|s| keys.iter().any(|k| s.role.to_lowercase().contains(k))).map(|s| s.rgb)
        };
        let mut chromatic: Vec<Rgb> = swatches.iter().map(|s| s.rgb).filter(|c| *c != ink && *c != paper).collect();
        chromatic.sort_by(|a, b| b.oklch().1.total_cmp(&a.oklch().1));
        let primary = role(&["primar", "princip", "haupt", "main"]).or(chromatic.first().copied()).unwrap_or(ink);
        let accent = role(&["accent", "acento", "akzent", "accento", "destaque"])
            .or(chromatic.iter().copied().find(|c| *c != primary))
            .unwrap_or(primary);
        let named = b.logo.color.as_deref().and_then(|v| {
            swatches.iter().find(|s| s.name.eq_ignore_ascii_case(v)).map(|s| s.rgb).or_else(|| Rgb::parse(v).ok())
        });
        let logo = named.unwrap_or(if primary.contrast(paper) >= 3.0 { primary } else { ink });
        Ok(Palette { swatches, ink, paper, primary, accent, logo })
    }

    /// Best of ink or paper for text on `bg`.
    pub fn on(&self, bg: Rgb) -> Rgb {
        if self.paper.contrast(bg) >= self.ink.contrast(bg) { self.paper } else { self.ink }
    }
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Rgb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// Same lightness and saturation, hue turned by `deg`. Used to show a wrong recolour.
pub fn turn_hue(c: Rgb, deg: f32) -> Rgb {
    let (h, s, l) = c.hsl();
    let (h, s, l) =
        (((h as f32 + deg) % 360.0) / 360.0, (s as f32 / 100.0).max(0.45), (l as f32 / 100.0).clamp(0.35, 0.6));
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f32| {
        t = t.rem_euclid(1.0);
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0).round() as u8
    };
    Rgb(f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brand(colors: &[(&str, &str, &str)]) -> Brand {
        let colors = colors
            .iter()
            .map(|(n, h, r)| format!(r#"{{"name":"{n}","hex":"{h}","role":"{r}"}}"#))
            .collect::<Vec<_>>()
            .join(",");
        serde_json::from_str(&format!(
            r#"{{"name":"Luz & Co.","agency":{{"name":"A"}},"logo":{{"wordmark":"Luz"}},"colors":[{colors}],"fonts":[{{"family":"Serif"}},{{"family":"Sans","role":"Body"}}]}}"#
        ))
        .unwrap()
    }

    #[test]
    fn palette_roles() {
        let b =
            brand(&[("Cal", "#F6F1E8", "Background"), ("Tinta", "#14213D", "Text"), ("Naranja", "#C8553D", "Accent")]);
        let p = Palette::new(&b).unwrap();
        assert_eq!(p.paper.hex(), "#F6F1E8");
        assert_eq!(p.ink.hex(), "#14213D");
        assert_eq!(p.primary.hex(), "#C8553D");
        assert_eq!(p.on(p.primary), p.paper);
        assert_eq!(b.body().family, "Sans");
        assert_eq!(b.slug(), "luz-co");
    }

    #[test]
    fn hue_turn_changes_colour() {
        let c = Rgb::parse("#1A86E0").unwrap();
        assert_ne!(turn_hue(c, 150.0), c);
    }
}
