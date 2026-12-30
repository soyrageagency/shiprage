//! Looks at reference sites the way a designer does: opens them, scrolls through them, and
//! writes down what can be measured. The result is rules to learn from, not a page to copy.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::json;
use url::Url;

use crate::pack::print::{browser, plain};
use crate::shot::{Browser, slug};

const WIDTH: u32 = 1440;
const HEIGHT: u32 = 900;
const MEASURE: &str = include_str!("study.js");

pub struct Options {
    /// Captures along the page, besides the opening one.
    pub screens: u32,
    pub hide: Option<String>,
    pub out: PathBuf,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Study {
    pub url: String,
    pub title: String,
    pub height: u32,
    pub words: u32,
    pub images: u32,
    pub videos: u32,
    pub canvases: u32,
    pub sticky: u32,
    pub gutter: u32,
    pub families: Vec<Count>,
    pub sizes: Vec<Type>,
    pub backgrounds: Vec<Count>,
    pub inks: Vec<Count>,
    pub accents: Vec<Count>,
    pub radii: Vec<Count>,
    pub easings: Vec<Count>,
    pub durations: Vec<Count>,
    pub megabytes: f64,
    pub requests: u32,
}

/// A value and its share of the page, in per cent.
#[derive(Serialize, Deserialize)]
pub struct Count {
    pub value: String,
    pub share: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Type {
    pub family: String,
    pub px: f64,
    pub weight: String,
    pub leading: f64,
    /// Letter spacing in em.
    pub tracking: f64,
    pub upper: bool,
    pub sample: String,
}

pub struct Outcome {
    pub report: PathBuf,
    pub seen: usize,
    pub failed: Vec<(Url, String)>,
}

pub fn run(urls: &[Url], opt: &Options) -> Result<Outcome> {
    let Some(exe) = browser() else {
        bail!("studying a site needs Chrome, Edge or Chromium. Install one, or set SHIPRAGE_BROWSER to its path");
    };
    std::fs::create_dir_all(&opt.out)?;
    let (mut studies, mut failed) = (Vec::new(), Vec::new());
    for url in urls {
        // A heavy 3D page can take the browser down with it, so each site gets its own.
        let seen = Browser::start(&exe).and_then(|mut b| look(&mut b, url, opt));
        match seen {
            Ok(study) => studies.push((slug(url), study)),
            Err(e) => failed.push((url.clone(), format!("{e:#}"))),
        }
    }
    let report = opt.out.join("study.md");
    std::fs::write(&report, markdown(&studies, &failed))?;
    let data: Vec<&Study> = studies.iter().map(|(_, s)| s).collect();
    std::fs::write(opt.out.join("study.json"), serde_json::to_string_pretty(&data)?)?;
    Ok(Outcome { report, seen: studies.len(), failed })
}

fn look(b: &mut Browser, url: &Url, opt: &Options) -> Result<Study> {
    let folder = opt.out.join(slug(url));
    std::fs::create_dir_all(&folder)?;
    let page = b.open()?;
    let s = Some(page.session.as_str());
    b.call(s, "Network.enable", json!({}))?;
    b.call(s, "Page.enable", json!({}))?;
    let metrics = json!({ "width": WIDTH, "height": HEIGHT, "deviceScaleFactor": 1, "mobile": false });
    b.call(s, "Emulation.setDeviceMetricsOverride", metrics)?;
    b.go(&page, url)?;

    let mut names = Vec::new();
    let mut capture = |b: &mut Browser, name: String| -> Result<()> {
        std::fs::write(folder.join(&name), b.capture(&page, json!({ "format": "webp", "quality": 80 }))?)?;
        names.push(name);
        Ok(())
    };
    // The opening is part of the design: one frame while it plays, one when it has settled.
    pause(1200);
    capture(b, "00-opening.webp".into())?;
    pause(4500);
    b.eval(&page, MEASURE)?;
    if let Some(selector) = &opt.hide {
        b.hide(&page, selector)?;
    }
    b.eval(&page, "shiprageStudy.uncover()")?;
    let length = b.eval(&page, "shiprageStudy.length()")?.as_f64().unwrap_or(0.0);
    let step = ((length - f64::from(HEIGHT)) / f64::from(opt.screens.max(2) - 1)).clamp(0.0, 1800.0);
    for n in 1..=opt.screens {
        b.eval(&page, "shiprageStudy.uncover()")?;
        capture(b, format!("{n:02}.webp"))?;
        if n == opt.screens {
            break;
        }
        // Real wheel events: pages that take over the scroll ignore scrollTo.
        let ticks = 6;
        // Pages that do not scroll at all may still answer to the wheel.
        let notch = if step > 0.0 { step } else { 700.0 } / f64::from(ticks);
        for _ in 0..ticks {
            let wheel = json!({ "type": "mouseWheel", "x": WIDTH / 2, "y": HEIGHT / 2, "deltaX": 0, "deltaY": notch });
            b.call(s, "Input.dispatchMouseEvent", wheel)?;
            pause(45);
        }
        pause(900);
    }
    let measured = b.eval(&page, "shiprageStudy.measure()")?;
    let mut study: Study = serde_json::from_value(measured).context("the page could not be measured")?;
    study.url = url.to_string();
    study.megabytes = (b.bytes / 104_857.6).round() / 10.0;
    study.requests = b.requests;
    if study.words < 5 && study.canvases == 0 && study.images == 0 {
        bail!("nothing to see: the site may refuse automated browsers. Look at it yourself");
    }
    sheet(b, &folder, &names)?;
    Ok(study)
}

/// All captures on one image, so a whole page can be judged at a glance.
fn sheet(b: &mut Browser, folder: &Path, names: &[String]) -> Result<()> {
    let html = folder.join("sheet.html");
    let images: String = names.iter().map(|n| format!("<img src=\"{n}\">")).collect();
    std::fs::write(
        &html,
        format!(
            "<!doctype html><style>body{{margin:0;padding:8px;background:#777;display:grid;\
             grid-template-columns:repeat(3,1fr);gap:8px}}img{{width:100%;display:block}}</style>{images}"
        ),
    )?;
    let url = Url::from_file_path(plain(&std::fs::canonicalize(&html)?)).ok().context("cannot open the sheet")?;
    let page = b.open()?;
    let s = Some(page.session.as_str());
    b.call(s, "Page.enable", json!({}))?;
    let rows = names.len().div_ceil(3) as u32;
    let metrics = json!({ "width": 1920, "height": rows * 402 + 8, "deviceScaleFactor": 1, "mobile": false });
    b.call(s, "Emulation.setDeviceMetricsOverride", metrics)?;
    b.go(&page, &url)?;
    b.eval(&page, "Promise.all([...document.images].map(i => i.decode())).then(() => 1)")?;
    std::fs::write(folder.join("sheet.webp"), b.capture(&page, json!({ "format": "webp", "quality": 82 }))?)?;
    std::fs::remove_file(html)?;
    Ok(())
}

fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn list(items: &[Count], n: usize) -> String {
    if items.is_empty() {
        return "none".into();
    }
    items.iter().take(n).map(|c| format!("`{}` {}%", c.value, c.share)).collect::<Vec<_>>().join(", ")
}

fn markdown(studies: &[(String, Study)], failed: &[(Url, String)]) -> String {
    let mut o = String::from(
        "# Reference study\n\nMeasured at 1440 × 900. Percentages are shares of visible text for typefaces and ink, of \
         painted area for backgrounds, of buttons and links for accents, and of animated elements for motion.\n\n\
         Use this to learn proportions and habits. Do not copy layouts, artwork, text or logos, and do not \
         reuse a typeface without its licence.\n",
    );
    for (name, s) in studies {
        let _ = write!(
            o,
            "\n## {}\n\n{}\n\n![Captures]({name}/sheet.webp)\n\n",
            if s.title.is_empty() { name } else { &s.title },
            s.url
        );
        let _ = writeln!(o, "| Size | Typeface | Weight | Leading | Tracking | Sample |\n|---|---|---|---|---|---|");
        for t in &s.sizes {
            let case = if t.upper { ", capitals" } else { "" };
            let sample = t.sample.replace('|', "/");
            let _ = writeln!(
                o,
                "| {} px | {}{case} | {} | {:.2} | {:.3} em | {sample} |",
                t.px, t.family, t.weight, t.leading, t.tracking
            );
        }
        let _ = write!(
            o,
            "\n- **Typefaces:** {}\n- **Backgrounds:** {}\n- **Ink:** {}\n- **Accents:** {}\n- **Corners:** {}\n\
             - **Easing:** {}\n- **Durations:** {}\n- **Page:** {} px long, {} words, {} images, {} videos, {} canvases, \
             {} pinned elements, {} px side margin\n- **Cost:** {} MB in {} requests\n",
            list(&s.families, 4),
            list(&s.backgrounds, 5),
            list(&s.inks, 4),
            list(&s.accents, 4),
            list(&s.radii, 4),
            list(&s.easings, 3),
            list(&s.durations, 4),
            s.height,
            s.words,
            s.images,
            s.videos,
            s.canvases,
            s.sticky,
            s.gutter,
            s.megabytes,
            s.requests
        );
    }
    if !failed.is_empty() {
        o.push_str("\n## Not studied\n\n");
        for (url, why) in failed {
            let _ = writeln!(o, "- {url}: {why}");
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_page_script_reports() {
        let raw = json!({ "title": "A", "words": 120, "families": [{ "value": "Söhne", "share": 92 }],
            "sizes": [{ "family": "Söhne", "px": 56.0, "weight": "300", "leading": 1.05, "tracking": -0.02,
                        "upper": false, "sample": "Pay | get paid" }] });
        let study: Study = serde_json::from_value(raw).unwrap();
        let text = markdown(&[("a".into(), study)], &[]);
        assert!(text.contains("| 56 px | Söhne | 300 | 1.05 | -0.020 em | Pay / get paid |"));
        assert!(text.contains("**Typefaces:** `Söhne` 92%") && text.contains("**Accents:** none"));
    }

    #[test]
    fn names_the_sites_it_could_not_see() {
        let url = Url::parse("https://example.com/").unwrap();
        assert!(markdown(&[], &[(url, "refused".into())]).contains("- https://example.com/: refused"));
    }
}
