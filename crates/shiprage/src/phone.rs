//! Opens a page as a phone, scrolls all of it and looks for what makes iOS Safari close a tab or
//! break a layout. It runs in Chromium, so it finds the causes; only an iPhone shows the crash.

use std::fmt::Write as _;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::json;
use url::Url;

use crate::pack::print::browser;
use crate::shot::Browser;

const PROBE: &str = include_str!("phone.js");
/// WebKit refuses a canvas with more pixels than this.
const CANVAS_AREA: u64 = 16_777_216;
/// Canvas memory has been reported to run out between 224 and 384 MB depending on the device, and
/// the page needs some for itself.
const MEMORY_FAIL: u32 = 200;
const MEMORY_WARN: u32 = 100;
const STEPS: u32 = 40;

#[derive(Deserialize, Default)]
#[serde(default)]
struct Facts {
    errors: Vec<String>,
    /// Most memory held by canvases and frames at any point of the scroll, in MB.
    peak: u32,
    largest: u64,
    resizes: u32,
    contexts: u32,
    unguarded: u32,
    blockers: Vec<String>,
    overflow: u32,
    wide: Vec<String>,
    videos: Vec<String>,
    fields: Vec<String>,
    attached: Vec<String>,
    tall: Vec<String>,
    layers: u32,
    glass: u32,
    blurs: Vec<String>,
    height: u32,
}

#[derive(Debug, PartialEq)]
pub struct Problem {
    pub serious: bool,
    pub what: String,
    pub fix: &'static str,
}

pub struct Outcome {
    pub report: String,
    pub serious: usize,
}

pub fn run(url: &Url) -> Result<Outcome> {
    let Some(exe) = browser() else {
        bail!("this check needs Chrome, Edge or Chromium. Install one, or set SHIPRAGE_BROWSER to its path");
    };
    let mut b = Browser::start(&exe)?;
    let page = b.open()?;
    let s = Some(page.session.as_str());
    b.call(s, "Page.enable", json!({}))?;
    b.call(s, "Page.addScriptToEvaluateOnNewDocument", json!({ "source": PROBE }))?;
    let phone = json!({ "width": 393, "height": 852, "deviceScaleFactor": 3, "mobile": true });
    b.call(s, "Emulation.setDeviceMetricsOverride", phone)?;
    b.call(s, "Emulation.setTouchEmulationEnabled", json!({ "enabled": true, "maxTouchPoints": 5 }))?;
    b.go(&page, url)?;
    std::thread::sleep(Duration::from_secs(2));
    // Down and back: memory that is never given back shows on the way up.
    for n in (0..=STEPS).chain((0..STEPS).rev().step_by(4)) {
        let go = format!(
            "scrollTo({{ top: (document.documentElement.scrollHeight - innerHeight) * {n} / {STEPS}, behavior: 'instant' }}); \
             new Promise(r => setTimeout(() => r(shipragePhone.sample()), 120))"
        );
        b.eval(&page, &go)?;
    }
    let facts = b.eval(&page, "shipragePhone.report()")?;
    let facts: Facts = serde_json::from_value(facts).context("the page could not be measured")?;
    let problems = judge(&facts);
    Ok(Outcome { serious: problems.iter().filter(|p| p.serious).count(), report: markdown(url, &facts, &problems) })
}

fn judge(f: &Facts) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut add = |bad: bool, serious: bool, what: String, fix: &'static str| {
        if bad {
            out.push(Problem { serious, what, fix });
        }
    };
    let list = |v: &[String]| v.join(", ");
    add(
        !f.errors.is_empty(),
        true,
        format!("Script errors: {}", list(&f.errors)),
        "Fix them; a broken script can leave content hidden",
    );
    add(
        f.largest > CANVAS_AREA,
        true,
        format!("A canvas has {} pixels; iOS allows {CANVAS_AREA}", f.largest),
        "Cap the pixel ratio and size the canvas to the screen, not to the page",
    );
    add(
        f.peak >= MEMORY_WARN,
        f.peak >= MEMORY_FAIL,
        format!("Canvases and frames hold {} MB", f.peak),
        "Keep a window of frames and close the rest; serve smaller frames to phones",
    );
    add(
        f.contexts > 1,
        f.contexts > 3,
        format!("{} WebGL contexts", f.contexts),
        "Draw every scene with one renderer, and dispose of what leaves the page",
    );
    add(
        f.unguarded > 0,
        false,
        "No handler for a lost WebGL context".into(),
        "Listen to `webglcontextlost`, prevent the default and show a still image",
    );
    add(
        f.resizes > 3,
        false,
        format!("Canvases resized {} times while scrolling", f.resizes),
        "Ignore resizes that only change the height: that is the address bar",
    );
    add(
        f.overflow > 0,
        true,
        format!("The page is {} px wider than the phone ({})", f.overflow, list(&f.wide)),
        "Fix the element; use `overflow-x: clip` only for deliberate overflow",
    );
    add(
        !f.videos.is_empty(),
        true,
        format!("Autoplay without `muted playsinline`: {}", list(&f.videos)),
        "Add both, and a poster: Low Power Mode stops autoplay",
    );
    add(
        !f.fields.is_empty(),
        false,
        format!("Fields under 16 px: {}", list(&f.fields)),
        "Use 16 px or more, or Safari zooms in when they are tapped",
    );
    add(
        !f.tall.is_empty(),
        false,
        format!("`100vh` in {}", list(&f.tall)),
        "Use `100svh`, or `100dvh` where the change is harmless",
    );
    add(
        !f.attached.is_empty(),
        false,
        format!("`background-attachment: fixed` in {}", list(&f.attached)),
        "Use a sticky or fixed element behind the content",
    );
    add(
        !f.blockers.is_empty(),
        false,
        format!("Blocking {} listeners on the page", list(&f.blockers)),
        "Leave touch scrolling to the browser",
    );
    add(f.layers > 20, false, format!("{} elements with `will-change`", f.layers), "Set it only while something moves");
    add(
        f.glass > 4,
        false,
        format!("{} elements with `backdrop-filter`", f.glass),
        "Keep one or two; use a solid colour on phones",
    );
    add(
        !f.blurs.is_empty(),
        false,
        format!("Blur larger than the screen: {}", list(&f.blurs)),
        "Use an image that is already blurred",
    );
    out.sort_by_key(|p| !p.serious);
    out
}

fn markdown(url: &Url, f: &Facts, problems: &[Problem]) -> String {
    let mut o = format!(
        "# Phone check\n\n{url}\n\nScrolled {} px at 393 × 852. Canvas and frame memory at its highest: {} MB. WebGL contexts: {}.\n\n",
        f.height, f.peak, f.contexts
    );
    if problems.is_empty() {
        o.push_str("Nothing found.\n");
    } else {
        o.push_str("| Level | Found | Fix |\n|---|---|---|\n");
        for p in problems {
            let _ = writeln!(
                o,
                "| {} | {} | {} |",
                if p.serious { "FAIL" } else { "WARN" },
                p.what.replace('|', "/"),
                p.fix
            );
        }
    }
    o.push_str("\nMeasured in Chromium acting as a phone. Before launch, open the page on a real iPhone and scroll it twice.\n");
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calm_page_passes_and_a_heavy_one_does_not() {
        assert!(judge(&Facts { peak: 30, contexts: 1, ..Facts::default() }).is_empty());
        // 90 frames of 1920 × 1080 kept in an array.
        let heavy = judge(&Facts { peak: 712, contexts: 1, unguarded: 1, ..Facts::default() });
        assert!(heavy[0].serious && heavy[0].what.contains("712 MB"));
        assert_eq!(heavy.len(), 2);
    }

    #[test]
    fn serious_problems_come_first() {
        let found = judge(&Facts {
            tall: vec![".hero".into()],
            overflow: 12,
            wide: vec!["div.track".into()],
            ..Facts::default()
        });
        assert_eq!(found.iter().map(|p| p.serious).collect::<Vec<_>>(), [true, false]);
    }
}
