//! Guidelines pages, A4 landscape (842 × 595 pt), laid out on a 12-column editorial
//! grid. The brand's own type, colour and logo do the work: oversized type, full-bleed
//! section openers, colour shown in its proportion of use, real typographic
//! construction lines. No two brands come out looking alike.

use std::fmt::Write;

use super::brand::{Brand, FontSpec, Palette, mix, turn_hue};
use super::color::Rgb;
use super::i18n::{L, t};
use super::logo::{Logo, Variant};
use super::render::{Renderer, esc, family_list};

pub const W: f32 = 842.0;
pub const H: f32 = 595.0;
const M: f32 = 36.0;
const GUTTER: f32 = 12.0;
const COL: f32 = (W - 2.0 * M - 11.0 * GUTTER) / 12.0;
const TOTAL: &str = "\u{1}TOTAL\u{1}";

fn col(i: usize) -> f32 {
    M + i as f32 * (COL + GUTTER)
}
fn span(n: usize) -> f32 {
    n as f32 * COL + (n.max(1) - 1) as f32 * GUTTER
}

pub struct Ctx<'a> {
    pub b: &'a Brand,
    pub p: &'a Palette,
    pub logo: &'a Logo,
    pub r: &'a Renderer,
}

impl Ctx<'_> {
    fn l(&self, l: L) -> &'static str {
        t(&self.b.language, l)
    }
    pub fn label(&self, l: L) -> &'static str {
        self.l(l)
    }
    fn display(&self) -> (&str, u16) {
        (&self.b.display().family, self.b.display().weight)
    }
    fn body(&self) -> &str {
        &self.b.body().family
    }
    fn muted(&self) -> Rgb {
        mix(self.p.ink, self.p.paper, 0.45)
    }
    fn rule(&self) -> Rgb {
        mix(self.p.ink, self.p.paper, 0.78)
    }
    fn surface(&self) -> Rgb {
        mix(self.p.paper, self.p.ink, 0.05)
    }
    /// Third colour for section openers: the most chromatic one that is not primary.
    fn support(&self) -> Rgb {
        self.p
            .swatches
            .iter()
            .map(|s| s.rgb)
            .filter(|c| *c != self.p.primary && *c != self.p.ink && *c != self.p.paper)
            .max_by(|a, b| a.oklch().1.total_cmp(&b.oklch().1))
            .unwrap_or(self.p.ink)
    }

    fn text(&self, x: f32, y: f32, s: &str, family: &str, size: f32, weight: u16, fill: Rgb, extra: &str) -> String {
        format!(
            r#"<text x="{x}" y="{y}" font-family="{f}" font-size="{size}" font-weight="{weight}" fill="{c}" {extra}>{s}</text>"#,
            f = esc(&family_list(family)),
            c = fill.hex(),
            s = esc(s)
        )
    }

    fn para(
        &self,
        x: f32,
        y: f32,
        w: f32,
        s: &str,
        family: &str,
        size: f32,
        weight: u16,
        lh: f32,
        fill: Rgb,
    ) -> (String, f32) {
        let mut out = String::new();
        let mut yy = y;
        for line in self.r.wrap(s, family, size, weight, w) {
            out.push_str(&self.text(x, yy, &line, family, size, weight, fill, ""));
            yy += size * lh;
        }
        (out, yy)
    }

    fn kicker(&self, x: f32, y: f32, s: &str, fill: Rgb) -> String {
        self.text(x, y, &s.to_uppercase(), self.body(), 6.5, 600, fill, r#"letter-spacing="1.2""#)
    }

    fn hairline(&self, x1: f32, y: f32, x2: f32, c: Rgb) -> String {
        format!(r#"<line x1="{x1}" y1="{y}" x2="{x2}" y2="{y}" stroke="{}" stroke-width="0.5"/>"#, c.hex())
    }

    /// Running head on the grid: brand · section · document · folio.
    fn head(&self, n: usize, section: &str, fg: Rgb) -> String {
        let mut s = String::new();
        s += &self.kicker(col(0), 28.0, &self.b.name, fg);
        s += &self.kicker(col(3), 28.0, section, fg);
        s += &self.kicker(col(6), 28.0, &format!("{} {}", self.l(L::Guidelines), self.b.version), fg);
        if self.b.draft {
            s += &self.kicker(col(9), 28.0, self.l(L::Draft), fg);
        }
        s += &self.text(
            W - M,
            28.0,
            &format!("{n:02} / {TOTAL}"),
            self.body(),
            6.5,
            600,
            fg,
            r#"text-anchor="end" letter-spacing="1.2""#,
        );
        s += &self.hairline(M, 36.0, W - M, fg);
        s
    }

    fn page(&self, bg: Rgb, body: &str) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}"><rect width="{W}" height="{H}" fill="{}"/>{body}</svg>"#,
            bg.hex()
        )
    }

    /// Page on paper with the running head.
    fn sheet(&self, n: usize, section: &str, body: &str) -> String {
        self.page(self.p.paper, &(self.head(n, section, self.muted()) + body))
    }

    pub fn pages(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        let next = |v: &Vec<String>| v.len() + 1;
        v.push(self.cover());
        if !self.b.essence.is_empty() {
            v.push(self.essence(next(&v)));
        }
        let logo = self.l(L::Logo);
        v.push(self.opener(next(&v), 1, logo, self.p.ink, &first_sentence(&self.b.logo.rationale)));
        v.push(self.logo_hero(next(&v)));
        v.push(self.rationale(next(&v)));
        if self.logo.metrics.is_some() {
            v.push(self.anatomy(next(&v)));
        }
        v.push(self.clear_space(next(&v)));
        v.push(self.versions());
        v.push(self.misuse(next(&v)));

        let colour = self.l(L::Colour);
        let primary_why =
            self.p.swatches.iter().find(|s| s.rgb == self.p.primary).map(|s| s.why.clone()).unwrap_or_default();
        v.push(self.opener(next(&v), 2, colour, self.p.primary, &first_sentence(&primary_why)));
        v.push(self.bands());
        v.push(self.colour_reasons(next(&v)));
        v.push(self.contrast(next(&v)));

        let typo = self.l(L::Typography);
        v.push(self.opener(next(&v), 3, typo, self.support(), &first_sentence(&self.b.display().why)));
        for f in &self.b.fonts {
            v.push(self.font_page(next(&v), f));
        }
        v.push(self.type_scale(next(&v)));

        let apps = self.l(L::Mockups);
        v.push(self.opener(next(&v), 4, apps, self.p.ink, &self.b.tagline));
        for (_, caption, svg) in self.mockups() {
            v.push(self.mockup_page(next(&v), caption, &svg));
        }
        v.push(self.closing(next(&v)));
        let total = format!("{:02}", v.len());
        v.into_iter().map(|p| p.replace(TOTAL, &total)).collect()
    }

    fn cover(&self) -> String {
        let bg = self.p.primary;
        let fg = self.p.on(bg);
        let mut s = self.head(1, "", fg);
        let (f, wt) = self.display();
        s += &self.text(col(0), 96.0, self.l(L::Guidelines), f, 30.0, wt, fg, "");
        s += &self.kicker(col(9), 84.0, self.l(L::PreparedBy), fg);
        s += &self.text(col(9), 98.0, &self.b.agency.name, self.body(), 9.5, 600, fg, "");
        // The wordmark set far larger than the page, bleeding off the right edge.
        let scale = W * 1.18 / self.logo.full.w;
        let lh = self.logo.full.h * scale;
        let y = (H - 34.0 - lh).max(130.0);
        s += &format!(
            r#"<g transform="translate({} {y}) scale({scale})">{}</g>"#,
            col(0),
            self.logo.paint(&self.logo.full, Some(fg))
        );
        self.page(bg, &s)
    }

    fn essence(&self, n: usize) -> String {
        let (f, wt) = self.display();
        let mut s = self.kicker(col(0), 96.0, self.l(L::Essence), self.muted());
        s += &self.para(col(2), 110.0, span(10), &self.b.essence, f, 40.0, wt, 1.1, self.p.ink).0;
        if !self.b.tagline.is_empty() {
            s += &self.hairline(col(2), H - 70.0, W - M, self.rule());
            s += &self.text(col(2), H - 48.0, &self.b.tagline, self.body(), 11.0, 500, self.p.primary, "");
        }
        self.sheet(n, self.l(L::Essence), &s)
    }

    /// Full-bleed section opener with an oversized number.
    fn opener(&self, n: usize, number: usize, title: &str, bg: Rgb, quote: &str) -> String {
        let fg = self.p.on(bg);
        let (f, wt) = self.display();
        let mut s = self.head(n, title, fg);
        s += &self.text(col(0) - 12.0, H + 70.0, &format!("{number:02}"), f, 520.0, wt, fg, "");
        s += &self.text(col(0), 110.0, title, f, 52.0, wt, fg, "");
        if !quote.is_empty() {
            s += &self.para(col(8), 92.0, span(4), quote, self.body(), 10.5, 400, 1.5, fg).0;
        }
        self.page(bg, &s)
    }

    fn logo_hero(&self, n: usize) -> String {
        let mut s = self.logo.place_full(None, M, 150.0, W - 2.0 * M, 250.0).0;
        let y = H - 64.0;
        s += &self.hairline(M, y, W - M, self.rule());
        s += &self.kicker(col(0), y + 18.0, self.l(L::Primary), self.muted());
        s += &self.kicker(col(3), y + 18.0, &format!("{} {}", self.b.logo_font(), self.b.logo.weight), self.muted());
        s += &self.kicker(col(6), y + 18.0, &self.p.logo.hex(), self.muted());
        self.sheet(n, self.l(L::Logo), &s)
    }

    fn rationale(&self, n: usize) -> String {
        let (f, wt) = self.display();
        let mut s = self.kicker(col(0), 96.0, self.l(L::TheLogo), self.muted());
        let quote = first_sentence(&self.b.logo.rationale);
        s += &self.para(col(0), 128.0, span(6), &quote, f, 24.0, wt, 1.2, self.p.ink).0;
        let rest = self.b.logo.rationale.trim().trim_start_matches(quote.as_str()).trim();
        s += &self.para(col(7), 112.0, span(5), rest, self.body(), 10.5, 400, 1.6, self.p.ink).0;
        // Specimen of the logo typeface.
        let font = self.b.logo_font();
        let y = H - 140.0;
        s += &self.hairline(M, y, W - M, self.rule());
        s += &self.kicker(col(0), y + 18.0, self.l(L::SetIn), self.muted());
        s += &self.kicker(col(3), y + 18.0, &format!("{font} · {}", self.b.logo.weight), self.muted());
        s += &self.text(col(0), H - 40.0, "Aa Bb Cc Ññ 0123", &font, 62.0, self.b.logo.weight, self.p.logo, "");
        self.sheet(n, self.l(L::Logo), &s)
    }

    /// Real typographic lines of the wordmark, measured from the font.
    fn anatomy(&self, n: usize) -> String {
        let Some(m) = self.logo.metrics else { return self.sheet(n, self.l(L::Anatomy), "") };
        let maxw = W - 2.0 * M - span(2) - 40.0;
        let scale = (maxw / self.logo.full.w).min(200.0 / self.logo.full.h);
        let (lw, lh) = (self.logo.full.w * scale, self.logo.full.h * scale);
        let (x, y) = (col(2) + 20.0 + (maxw - lw) / 2.0, 150.0 + (230.0 - lh) / 2.0);
        let accent = self.p.primary;
        let mut s = String::new();
        for (yy, label) in [(m.cap_height, L::CapHeight), (m.x_height, L::XHeight), (m.baseline, L::Baseline)] {
            let ly = y + yy * scale;
            let _ = write!(
                s,
                r#"<line x1="{M}" y1="{ly}" x2="{}" y2="{ly}" stroke="{}" stroke-width="0.6"/>"#,
                W - M,
                accent.hex()
            );
            s += &self.kicker(M, ly - 5.0, self.l(label), accent);
        }
        for xx in [x, x + lw] {
            let _ = write!(
                s,
                r#"<line x1="{xx}" y1="110" x2="{xx}" y2="{}" stroke="{}" stroke-width="0.5" stroke-dasharray="3 3"/>"#,
                H - 110.0,
                self.rule().hex()
            );
        }
        s += &format!(
            r#"<g transform="translate({x} {y}) scale({scale})">{}</g>"#,
            self.logo.paint(&self.logo.full, None)
        );
        let yb = H - 64.0;
        s += &self.hairline(M, yb, W - M, self.rule());
        let ls = self.b.logo.letter_spacing;
        let spec = format!("{} {} · tracking {:+.0}", self.b.logo_font(), self.b.logo.weight, ls * 1000.0);
        s += &self.kicker(col(0), yb + 18.0, &spec, self.muted());
        self.sheet(n, self.l(L::Anatomy), &s)
    }

    fn clear_space(&self, n: usize) -> String {
        let mut s = self.kicker(col(0), 96.0, self.l(L::ClearSpace), self.muted());
        let (logo, [lx, ly, lw, lh]) = self.logo.place_full(None, col(0) + 50.0, 200.0, span(7) - 100.0, 140.0);
        let x = lh * 0.25;
        let line = self.p.primary.hex();
        let _ = write!(
            s,
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="{line}" stroke-width="0.6" stroke-dasharray="3 2"/>"#,
            lx - x,
            ly - x,
            lw + 2.0 * x,
            lh + 2.0 * x
        );
        for (cx, cy) in [(lx - x, ly - x), (lx + lw, ly - x), (lx - x, ly + lh), (lx + lw, ly + lh)] {
            let _ = write!(s, r#"<rect x="{cx}" y="{cy}" width="{x}" height="{x}" fill="{line}" opacity="0.14"/>"#);
            s += &self.text(
                cx + x / 2.0,
                cy + x / 2.0 + 3.0,
                "x",
                self.body(),
                8.0,
                600,
                self.p.primary,
                r#"text-anchor="middle""#,
            );
        }
        s += &logo;
        s +=
            &self.para(col(0), H - 90.0, span(6), self.l(L::ClearSpaceNote), self.body(), 10.0, 400, 1.5, self.p.ink).0;

        let divider = col(8) - 18.0;
        let _ = write!(
            s,
            r#"<line x1="{divider}" y1="80" x2="{divider}" y2="{}" stroke="{}" stroke-width="0.5"/>"#,
            H - 40.0,
            self.rule().hex()
        );
        s += &self.kicker(col(8), 96.0, self.l(L::MinSize), self.muted());
        let mut y = 150.0;
        for (px, mm) in [(150.0, None), (100.0, None), (80.0, Some(20))] {
            let h = self.logo.full.h * px / self.logo.full.w;
            s += &self.logo.place_full(None, col(8), y, px, h).0;
            let label = match mm {
                Some(mm) => format!("{px} px · {mm} mm"),
                None => format!("{px} px"),
            };
            s += &self.kicker(col(8), y + h + 16.0, &label, if mm.is_some() { self.p.primary } else { self.muted() });
            y += h + 70.0;
        }
        self.sheet(n, self.l(L::ClearSpace), &s)
    }

    /// Four versions as full-bleed quadrants.
    fn versions(&self) -> String {
        let mut s = String::new();
        let cells = [
            (Variant::Primary, self.p.paper, L::Primary),
            (Variant::Reversed, self.p.primary, L::Reversed),
            (Variant::Black, Rgb(255, 255, 255), L::MonoBlack),
            (Variant::White, Rgb(17, 17, 17), L::MonoWhite),
        ];
        let (qw, qh) = (W / 2.0, H / 2.0);
        for (i, (v, bg, label)) in cells.into_iter().enumerate() {
            let (x, y) = ((i % 2) as f32 * qw, (i / 2) as f32 * qh);
            let _ = write!(s, r#"<rect x="{x}" y="{y}" width="{qw}" height="{qh}" fill="{}"/>"#, bg.hex());
            s += &self
                .logo
                .place_full(self.logo.variant_fill(v, self.p), x + qw * 0.16, y + qh * 0.3, qw * 0.68, qh * 0.4)
                .0;
            let fg = mix(self.p.on(bg), bg, 0.3);
            s += &self.kicker(x + M, y + qh - 22.0, &format!("{:02}  {}", i + 1, self.l(label)), fg);
        }
        self.page(self.p.paper, &s)
    }

    fn misuse(&self, n: usize) -> String {
        let mut s = String::new();
        let (cw, ch) = (span(4), 168.0);
        let wrong = turn_hue(self.p.logo, 150.0);
        let faint = mix(self.p.paper, self.p.ink, 0.1);
        for (i, label) in
            [L::Stretch, L::Rotate, L::Recolour, L::LowContrast, L::Busy, L::Effects].into_iter().enumerate()
        {
            let (x, y) = (col((i % 3) * 4), 64.0 + (i / 3) as f32 * (ch + 92.0));
            let _ = write!(s, r#"<rect x="{x}" y="{y}" width="{cw}" height="{ch}" fill="{}"/>"#, self.surface().hex());
            let (cx, cy) = (x + cw / 2.0, y + ch / 2.0);
            let bx = (x + cw * 0.15, y + ch * 0.3, cw * 0.7, ch * 0.4);
            let placed = |fill| self.logo.place_full(fill, bx.0, bx.1, bx.2, bx.3).0;
            s += &match label {
                L::Stretch => format!(
                    r#"<g transform="translate({cx} {cy}) scale(1.35 0.7) translate({} {})">{}</g>"#,
                    -cx,
                    -cy,
                    placed(None)
                ),
                L::Rotate => format!(r#"<g transform="rotate(-14 {cx} {cy})">{}</g>"#, placed(None)),
                L::Recolour => placed(Some(wrong)),
                L::LowContrast => placed(Some(faint)),
                L::Busy => {
                    let mut stripes = String::new();
                    for (k, sw) in self.p.swatches.iter().cycle().take(16).enumerate() {
                        let _ = write!(
                            stripes,
                            r#"<rect x="{}" y="{y}" width="{}" height="{ch}" fill="{}" transform="skewX(-20)"/>"#,
                            x + k as f32 * cw / 10.0,
                            cw / 10.0,
                            sw.rgb.hex()
                        );
                    }
                    format!(
                        r#"<clipPath id="busy"><rect x="{x}" y="{y}" width="{cw}" height="{ch}"/></clipPath><g clip-path="url(#busy)">{stripes}</g>{}"#,
                        placed(None)
                    )
                }
                _ => format!(
                    r#"<filter id="fx" x="-20%" y="-40%" width="140%" height="180%"><feDropShadow dx="3" dy="5" stdDeviation="2.5" flood-color="black" flood-opacity="0.55"/></filter><g filter="url(#fx)">{}</g>"#,
                    placed(None)
                ),
            };
            // Strike-through from corner to corner.
            let _ = write!(
                s,
                r#"<line x1="{x}" y1="{}" x2="{}" y2="{y}" stroke="{}" stroke-width="0.8"/>"#,
                y + ch,
                x + cw,
                self.p.ink.hex()
            );
            s += &self.hairline(x, y + ch + 14.0, x + cw, self.rule());
            s += &self.kicker(x, y + ch + 30.0, &format!("{:02}", i + 1), self.muted());
            s += &self.text(x + 24.0, y + ch + 31.0, self.l(label), self.body(), 9.5, 500, self.p.ink, "");
        }
        self.sheet(n, self.l(L::Misuse), &s)
    }

    /// The palette as full-bleed bands, each as wide as its share of use.
    fn bands(&self) -> String {
        let weight = |c: Rgb| {
            if c == self.p.paper {
                3.2
            } else if c == self.p.ink {
                2.4
            } else if c == self.p.primary {
                2.0
            } else {
                1.1
            }
        };
        let list: Vec<_> = self.p.swatches.iter().take(7).collect();
        let total: f32 = list.iter().map(|s| weight(s.rgb)).sum();
        let (f, wt) = self.display();
        let mut s = String::new();
        let mut x = 0.0;
        for sw in &list {
            let w = W * weight(sw.rgb) / total;
            let fg = self.p.on(sw.rgb);
            let _ = write!(s, r#"<rect x="{x}" y="0" width="{}" height="{H}" fill="{}"/>"#, w + 0.5, sw.rgb.hex());
            s += &self.para(x + 14.0, 76.0, w - 28.0, &sw.name, f, 20.0, wt, 1.05, fg).0;
            let c = sw.rgb;
            let (cy, cm, cyl, ck) = c.cmyk();
            let (ol, oc, oh) = c.oklch();
            let mut yy = H - 92.0;
            if !sw.role.is_empty() {
                s += &self.kicker(x + 14.0, yy - 18.0, &sw.role, fg);
            }
            for line in [
                c.hex(),
                format!("RGB {} {} {}", c.0, c.1, c.2),
                format!("CMYK {cy} {cm} {cyl} {ck}"),
                format!("OKLCH {ol:.0} {oc:.2} {oh:.0}"),
            ] {
                s += &self.text(x + 14.0, yy, &line, self.body(), 7.0, 500, fg, "");
                yy += 11.0;
            }
            x += w;
        }
        s += &self.kicker(
            14.0,
            30.0,
            &format!("{}  ·  {}", self.l(L::Colour), self.l(L::Usage)),
            self.p.on(list[0].rgb),
        );
        self.page(self.p.paper, &s)
    }

    fn colour_reasons(&self, n: usize) -> String {
        let list: Vec<_> = self.p.swatches.iter().take(7).collect();
        let (f, wt) = self.display();
        let mut s = self.kicker(col(0), 96.0, self.l(L::WhyColour), self.muted());
        let row = ((H - 150.0) / list.len() as f32).min(80.0);
        for (i, sw) in list.iter().enumerate() {
            let y = 118.0 + i as f32 * row;
            s += &self.hairline(M, y, W - M, self.rule());
            let stroke = if sw.rgb.contrast(self.p.paper) < 1.3 { self.rule().hex() } else { sw.rgb.hex() };
            let _ = write!(
                s,
                r#"<circle cx="{}" cy="{}" r="13" fill="{}" stroke="{stroke}" stroke-width="0.6"/>"#,
                col(0) + 13.0,
                y + 24.0,
                sw.rgb.hex()
            );
            s += &self.text(col(1), y + 22.0, &sw.name, f, 16.0, wt, self.p.ink, "");
            s += &self.kicker(col(1), y + 36.0, &format!("{}  {}", sw.rgb.hex(), sw.role), self.muted());
            s += &self.para(col(5), y + 20.0, span(7), &sw.why, self.body(), 9.5, 400, 1.5, self.p.ink).0;
        }
        s += &self.text(col(5), H - 30.0, self.l(L::CmykNote), self.body(), 7.0, 400, self.muted(), "");
        self.sheet(n, self.l(L::Colour), &s)
    }

    fn contrast(&self, n: usize) -> String {
        let list: Vec<_> = self.p.swatches.iter().take(6).collect();
        let k = list.len() as f32;
        let label_w = span(2);
        let cw = (W - 2.0 * M - label_w - GUTTER) / k;
        let rh = ((H - 190.0) / k).min(64.0);
        let mut s = self.kicker(col(0), 96.0, self.l(L::Contrast), self.muted());
        let (left, top) = (col(2) + GUTTER / 2.0 + 6.0, 130.0);
        let (f, wt) = self.display();
        for (j, bg) in list.iter().enumerate() {
            s += &self.kicker(left + j as f32 * cw, top - 8.0, &bg.name, self.muted());
        }
        for (i, fg) in list.iter().enumerate() {
            let y = top + i as f32 * rh;
            s += &self.text(col(0), y + rh / 2.0 + 3.0, &fg.name, self.body(), 8.5, 600, self.p.ink, "");
            for (j, bg) in list.iter().enumerate() {
                let x = left + j as f32 * cw;
                let _ = write!(
                    s,
                    r#"<rect x="{x}" y="{y}" width="{}" height="{}" fill="{}"/>"#,
                    cw + 0.3,
                    rh + 0.3,
                    bg.rgb.hex()
                );
                if i == j {
                    continue;
                }
                let ratio = fg.rgb.contrast(bg.rgb);
                let (badge, ok) = match ratio {
                    r if r >= 4.5 => (self.l(L::BodyOk), true),
                    r if r >= 3.0 => (self.l(L::LargeOnly), true),
                    _ => (self.l(L::NotText), false),
                };
                let op = if ok { "" } else { r#"opacity="0.3""# };
                s += &self.text(x + 8.0, y + rh * 0.5, "Aa", f, 16.0, wt, fg.rgb, op);
                s += &self.text(
                    x + 8.0,
                    y + rh - 9.0,
                    &format!("{ratio:.1} · {badge}"),
                    self.body(),
                    5.8,
                    600,
                    fg.rgb,
                    op,
                );
            }
        }
        s += &self.hairline(M, H - 50.0, W - M, self.rule());
        s += &self.text(col(0), H - 32.0, self.l(L::ContrastNote), self.body(), 8.0, 400, self.muted(), "");
        self.sheet(n, self.l(L::Contrast), &s)
    }

    fn font_page(&self, n: usize, f: &FontSpec) -> String {
        let mut s = self.text(col(0) - 8.0, H - 40.0, "Aa", &f.family, 330.0, f.weight, self.p.ink, "");
        let x = col(7);
        s += &self.kicker(x, 96.0, &f.role, self.muted());
        s += &self.text(x, 130.0, &f.family, &f.family, 32.0, f.weight, self.p.ink, "");
        let mut y = 150.0;
        if f.family.eq_ignore_ascii_case(&self.b.logo_font()) {
            let label = self.l(L::UsedInLogo).to_uppercase();
            let w = self.r.text_width(&label, self.body(), 6.5, 600) + label.chars().count() as f32 * 1.2 + 16.0;
            let _ =
                write!(s, r#"<rect x="{x}" y="{y}" width="{w}" height="16" rx="8" fill="{}"/>"#, self.p.primary.hex());
            s += &self.kicker(x + 8.0, y + 11.0, &label, self.p.on(self.p.primary));
            y += 30.0;
        }
        if !f.licence.is_empty() {
            s += &self.kicker(x, y + 6.0, &format!("{}: {}", self.l(L::Licence), f.licence), self.muted());
            y += 22.0;
        }
        let (why, y2) = self.para(x, y + 10.0, span(5), &f.why, self.body(), 10.0, 400, 1.55, self.p.ink);
        s += &why;
        s += &self.hairline(x, y2 + 6.0, W - M, self.rule());
        let mut yy = y2 + 32.0;
        for line in ["ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz", "0123456789 ¿?¡!&@€ áéíóúñçü"]
        {
            let (p, ny) = self.para(x, yy, span(5), line, &f.family, 15.0, f.weight, 1.35, self.p.ink);
            s += &p;
            yy = ny + 2.0;
        }
        self.sheet(n, self.l(L::Typography), &s)
    }

    fn type_scale(&self, n: usize) -> String {
        let (df, dw) = self.display();
        let body = self.body();
        let bw = self.b.body().weight;
        let sample = if self.b.tagline.is_empty() { self.b.name.clone() } else { self.b.tagline.clone() };
        let rows: [(&str, &str, u16, f32); 5] = [
            ("Display", df, dw, 46.0),
            ("H1", df, dw, 30.0),
            ("H2", df, dw, 21.0),
            ("Body", body, bw, 12.0),
            ("Caption", body, bw, 9.0),
        ];
        let mut s = self.kicker(col(0), 96.0, self.l(L::TypeScale), self.muted());
        let mut y = 112.0;
        for (name, fam, wt, size) in rows {
            s += &self.hairline(M, y, W - M, self.rule());
            s += &self.kicker(col(0), y + 16.0, name, self.p.ink);
            s += &self.kicker(
                col(0),
                y + 28.0,
                &format!("{fam} {wt} · {} px", (size * 4.0 / 3.0).round()),
                self.muted(),
            );
            let lines = self.r.wrap(&sample, fam, size, wt, span(9));
            // A sample cut mid-sentence looks like a mistake; fall back to the name.
            let line = if lines.len() == 1 { &sample } else { &self.b.name };
            s += &self.text(col(3), y + 16.0 + size * 0.95, line, fam, size, wt, self.p.ink, "");
            y += size * 1.25 + 30.0;
        }
        self.sheet(n, self.l(L::TypeScale), &s)
    }

    fn mockup_page(&self, n: usize, caption: &str, svg: &str) -> String {
        let inner = svg.trim_start_matches(|c| c != '>').trim_start_matches('>').trim_end_matches("</svg>");
        let mut s = format!(
            r#"<svg x="0" y="0" width="{W}" height="{H}" viewBox="0 0 1600 1200" preserveAspectRatio="xMidYMid slice">{inner}</svg>"#
        );
        let label = format!("{n:02}  {}", caption.to_uppercase());
        let w = self.r.text_width(&label, self.body(), 6.5, 600) + label.chars().count() as f32 * 1.2 + 22.0;
        let _ = write!(s, r#"<rect x="{M}" y="{}" width="{w}" height="20" fill="{}"/>"#, H - 50.0, self.p.paper.hex());
        s += &self.kicker(M + 11.0, H - 37.0, &label, self.p.ink);
        self.page(self.p.paper, &s)
    }

    fn closing(&self, n: usize) -> String {
        let bg = self.p.ink;
        let fg = self.p.on(bg);
        let faint = mix(fg, bg, 0.45);
        let (f, wt) = self.display();
        let mut s = self.head(n, "", faint);
        s += &self.para(col(0), 130.0, span(8), self.l(L::Questions), f, 48.0, wt, 1.1, fg).0;
        let mut y = 300.0;
        for line in [&self.b.agency.name, &strip_scheme(&self.b.agency.url), &self.b.agency.email] {
            if !line.is_empty() {
                s += &self.text(col(0), y, line, self.body(), 12.0, 500, fg, "");
                y += 20.0;
            }
        }
        s += &self.logo.place_full(Some(fg), col(8), H - 120.0, span(4), 60.0).0;
        // Tool credit, discreet: keeps the kit free to make.
        let credit = format!("{} · {}", crate::table('p'), strip_scheme(&crate::table('l')));
        s += &self.text(col(0), H - 30.0, &credit, self.body(), 6.5, 400, faint, "");
        self.page(bg, &s)
    }

    /// The mockups: (file name, caption, standalone 1600 × 1200 SVG).
    pub fn mockups(&self) -> Vec<(&'static str, &'static str, String)> {
        super::mockups::all(self)
    }

    // Accessors used by the mockups module.
    pub fn m_text(
        &self,
        x: f32,
        y: f32,
        s: &str,
        family: &str,
        size: f32,
        weight: u16,
        fill: Rgb,
        extra: &str,
    ) -> String {
        self.text(x, y, s, family, size, weight, fill, extra)
    }
    pub fn m_para(
        &self,
        x: f32,
        y: f32,
        w: f32,
        s: &str,
        family: &str,
        size: f32,
        weight: u16,
        lh: f32,
        fill: Rgb,
    ) -> (String, f32) {
        self.para(x, y, w, s, family, size, weight, lh, fill)
    }
    pub fn m_display(&self) -> (&str, u16) {
        self.display()
    }
    pub fn cards(&self) -> anyhow::Result<[String; 2]> {
        super::mockups::card_art(self)
    }
    pub fn m_body(&self) -> &str {
        self.body()
    }
}

/// First sentence of a text, for pull quotes.
fn first_sentence(s: &str) -> String {
    let s = s.trim();
    match s.find(". ") {
        Some(i) => s[..=i].to_string(),
        None => s.to_string(),
    }
}

/// "https://www.example.com/?a=b" -> "example.com"
pub fn strip_scheme(url: &str) -> String {
    let s = url.trim().trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.");
    s.split(['/', '?']).next().unwrap_or("").to_string()
}
