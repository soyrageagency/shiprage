//! Audit rules. Page rules look at one response; site rules look at the origin
//! (robots.txt, sitemap, llms.txt, HTTPS redirect) and at all crawled pages together.
//!
//! Thresholds are deliberately conservative and documented inline, so a report
//! can be defended in front of a client.

use std::collections::{BTreeMap, BTreeSet};

use crate::fetch::Page;
use crate::model::{Area, Finding, Findings, Status};
use crate::robots::Robots;

use Area::*;
use Status::*;

/// Crawlers that feed AI assistants and AI search answers.
pub const AI_CRAWLERS: &[&str] =
    &["GPTBot", "OAI-SearchBot", "ChatGPT-User", "ClaudeBot", "Claude-SearchBot", "PerplexityBot", "Google-Extended"];

pub fn page(p: &Page) -> Vec<Finding> {
    let mut f = Findings::default();
    let h = &p.headers;
    let header = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(str::to_string);

    // --- transport and performance ------------------------------------------
    f.check(
        Performance,
        "status",
        p.status.as_u16() == 200,
        Fail,
        "Status 200.",
        format!("Status {}.", p.status.as_u16()),
    );
    // An error page is a finding by itself; auditing its markup only adds noise.
    if p.status.as_u16() >= 400 {
        return f.0;
    }
    f.check(Security, "https", p.url.scheme() == "https", Fail, "Served over HTTPS.", "Final URL is not HTTPS.");

    // Time to first byte from the machine running the audit; a field metric, not lab data.
    let ttfb = p.ttfb_ms;
    let st = if ttfb < 600 {
        Pass
    } else if ttfb < 1500 {
        Warn
    } else {
        Fail
    };
    f.push(Performance, "ttfb", st, format!("First byte after {ttfb} ms (measured from this machine)."));

    let kb = (p.bytes / 1024) as u64;
    let st = if kb < 150 {
        Pass
    } else if kb < 400 {
        Warn
    } else {
        Fail
    };
    f.push(
        Performance,
        "html-size",
        st,
        format!("HTML document is {kb} KB{}.", if p.truncated { " (truncated)" } else { "" }),
    );

    let enc = header("content-encoding");
    f.check(
        Performance,
        "compression",
        enc.is_some(),
        Warn,
        format!("Compressed ({}).", enc.clone().unwrap_or_default()),
        "HTML is sent uncompressed.",
    );

    let alt = header("alt-svc").unwrap_or_default();
    f.check(
        Performance,
        "http3",
        alt.contains("h3"),
        Info,
        "HTTP/3 advertised (alt-svc).",
        "HTTP/3 not advertised. Most CDNs enable it with one switch.",
    );

    // --- security headers -----------------------------------------------------
    for (key, label) in [
        ("strict-transport-security", "HSTS"),
        ("content-security-policy", "Content-Security-Policy"),
        ("x-content-type-options", "X-Content-Type-Options"),
        ("referrer-policy", "Referrer-Policy"),
        ("permissions-policy", "Permissions-Policy"),
    ] {
        f.check(Security, key, h.contains_key(key), Warn, format!("{label} present."), format!("{label} missing."));
    }
    let framing = h.contains_key("x-frame-options")
        || header("content-security-policy").is_some_and(|c| c.contains("frame-ancestors"));
    f.check(
        Security,
        "clickjacking",
        framing,
        Warn,
        "Framing is restricted.",
        "No X-Frame-Options or CSP frame-ancestors.",
    );
    for k in ["server", "x-powered-by"] {
        if let Some(v) = header(k).filter(|v| v.chars().any(|c| c.is_ascii_digit())) {
            f.push(Security, "version-disclosure", Warn, format!("{k} header discloses a version: \"{v}\"."));
        }
    }

    let Some(x) = &p.facts else {
        f.push(Seo, "html", Fail, "Response is not HTML.");
        return f.0;
    };

    // --- render path ----------------------------------------------------------
    f.check(
        Performance,
        "render-blocking-js",
        x.blocking_scripts == 0,
        Warn,
        format!("{} external scripts, none render-blocking.", x.external_scripts),
        format!(
            "{} of {} external scripts block rendering (no async, defer or type=module).",
            x.blocking_scripts, x.external_scripts
        ),
    );

    let tp = x.third_party_hosts.len();
    let st = if tp <= 3 {
        Pass
    } else if tp <= 8 {
        Warn
    } else {
        Fail
    };
    f.push(
        Performance,
        "third-party-js",
        st,
        if tp == 0 {
            "No third-party scripts.".into()
        } else {
            format!(
                "Scripts from {tp} third-party hosts: {}.",
                x.third_party_hosts.iter().take(6).cloned().collect::<Vec<_>>().join(", ")
            )
        },
    );

    if !x.images.is_empty() {
        let n = x.images.len();
        let modern = x.images.iter().filter(|i| i.modern_format).count();
        let no_size = x.images.iter().filter(|i| !i.sized).count();
        let lazy = x.images.iter().filter(|i| i.lazy).count();
        let st = if modern * 2 >= n { Pass } else { Warn };
        f.push(Performance, "image-formats", st, format!("{modern} of {n} images use AVIF or WebP."));
        f.check(
            Performance,
            "image-dimensions",
            no_size == 0,
            Warn,
            "Every image declares width and height.",
            format!("{no_size} of {n} images lack width/height; they shift the layout while loading (CLS)."),
        );
        if n > 4 {
            f.check(
                Performance,
                "lazy-loading",
                lazy > 0,
                Warn,
                format!("{lazy} of {n} images load lazily."),
                "No image uses loading=\"lazy\".",
            );
        }
        let hero = x.images.first().is_some_and(|i| i.high_priority) || x.images.iter().any(|i| i.high_priority);
        f.check(
            Performance,
            "lcp-priority",
            hero,
            Info,
            "An image is marked fetchpriority=\"high\".",
            "No image has fetchpriority=\"high\". Set it on the hero image to speed up LCP.",
        );
        if x.images.first().is_some_and(|i| i.lazy) {
            f.push(
                Performance,
                "lcp-lazy",
                Warn,
                "The first image is lazy-loaded; if it is the hero, this delays LCP.",
            );
        }
    }
    f.check(
        Performance,
        "speculation-rules",
        x.speculation_rules,
        Info,
        "Speculation Rules present (instant navigations).",
        "No Speculation Rules. Prerendering likely next pages makes navigation feel instant in Chromium browsers.",
    );

    // --- SEO --------------------------------------------------------------------
    let tl = x.title.chars().count();
    let st = if tl == 0 {
        Fail
    } else if !(15..=60).contains(&tl) {
        Warn
    } else {
        Pass
    };
    f.push(
        Seo,
        "title",
        st,
        if tl == 0 { "No <title>.".into() } else { format!("Title ({tl} chars): \"{}\"", x.title) },
    );

    match &x.description {
        None => f.push(Seo, "meta-description", Fail, "No meta description."),
        Some(d) => {
            let n = d.chars().count();
            let st = if (50..=160).contains(&n) { Pass } else { Warn };
            f.push(Seo, "meta-description", st, format!("Meta description ({n} chars)."));
        }
    }

    let st = match x.h1.len() {
        1 => Pass,
        0 => Fail,
        _ => Warn,
    };
    f.push(
        Seo,
        "h1",
        st,
        match x.h1.len() {
            0 => "No <h1> in the server-rendered HTML.".to_string(),
            _ => format!(
                "{} <h1>: {}",
                x.h1.len(),
                x.h1.iter()
                    .take(3)
                    .map(|s| format!("\"{}\"", s.chars().take(70).collect::<String>()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        },
    );

    f.check(
        Seo,
        "canonical",
        x.canonical.is_some(),
        Warn,
        format!("Canonical: {}", x.canonical.clone().unwrap_or_default()),
        "No canonical link.",
    );

    let noindex = x.robots.as_deref().is_some_and(|r| r.contains("noindex"))
        || header("x-robots-tag").is_some_and(|r| r.contains("noindex"));
    f.check(Seo, "indexable", !noindex, Fail, "Page is indexable.", "Page is set to noindex.");

    let missing: Vec<&str> = [("og:title", x.og_title), ("og:description", x.og_description), ("og:image", x.og_image)]
        .into_iter()
        .filter(|(_, ok)| !ok)
        .map(|(k, _)| k)
        .collect();
    f.check(
        Seo,
        "open-graph",
        missing.is_empty(),
        Warn,
        "Open Graph title, description and image present.",
        format!("Missing {}.", missing.join(", ")),
    );

    let mut types = BTreeSet::new();
    let mut broken = 0;
    for block in &x.json_ld {
        match serde_json::from_str::<serde_json::Value>(block) {
            Ok(v) => collect_types(&v, &mut types),
            Err(_) => broken += 1,
        }
    }
    if broken > 0 {
        f.push(
            Seo,
            "json-ld-valid",
            Fail,
            format!("{broken} JSON-LD block(s) do not parse; search engines ignore them."),
        );
    }
    f.check(
        Seo,
        "structured-data",
        !types.is_empty(),
        Warn,
        format!("JSON-LD types: {}.", types.iter().cloned().collect::<Vec<_>>().join(", ")),
        "No JSON-LD structured data.",
    );

    // --- accessibility ------------------------------------------------------------
    f.check(
        Accessibility,
        "lang",
        x.lang.is_some(),
        Fail,
        format!("lang=\"{}\"", x.lang.clone().unwrap_or_default()),
        "No lang attribute on <html>.",
    );
    match &x.viewport {
        None => f.push(Accessibility, "viewport", Fail, "No viewport meta tag."),
        Some(v) => {
            let v = v.replace(' ', "").to_ascii_lowercase();
            let blocks = v.contains("user-scalable=no")
                || v.contains("user-scalable=0")
                || v.contains("maximum-scale=1,")
                || v.ends_with("maximum-scale=1")
                || v.contains("maximum-scale=1.0");
            f.check(
                Accessibility,
                "viewport",
                !blocks,
                Warn,
                "Viewport set; zoom allowed.",
                "Viewport disables pinch zoom (WCAG 1.4.4).",
            );
        }
    }
    if !x.images.is_empty() {
        let no_alt = x.images.iter().filter(|i| !i.has_alt).count();
        f.check(
            Accessibility,
            "img-alt",
            no_alt == 0,
            Warn,
            format!("All {} images have an alt attribute.", x.images.len()),
            format!("{no_alt} of {} images have no alt attribute.", x.images.len()),
        );
    }
    if x.unlabeled_inputs > 0 {
        f.push(
            Accessibility,
            "form-labels",
            Warn,
            format!("{} form fields without a label, aria-label or title.", x.unlabeled_inputs),
        );
    }

    // --- copy ---------------------------------------------------------------------
    crate::slop::check(x, &mut f);

    f.0
}

fn collect_types(v: &serde_json::Value, out: &mut BTreeSet<String>) {
    match v {
        serde_json::Value::Object(m) => {
            match m.get("@type") {
                Some(serde_json::Value::String(t)) => {
                    out.insert(t.clone());
                }
                Some(serde_json::Value::Array(a)) => a.iter().filter_map(|t| t.as_str()).for_each(|t| {
                    out.insert(t.to_string());
                }),
                _ => {}
            }
            m.values().for_each(|c| collect_types(c, out));
        }
        serde_json::Value::Array(a) => a.iter().for_each(|c| collect_types(c, out)),
        _ => {}
    }
}

pub struct Origin {
    pub robots: Option<String>,
    pub sitemap_entries: Option<usize>,
    pub llms_txt: bool,
    pub http_redirect: Option<(u16, Option<String>)>,
}

pub fn site(o: &Origin, pages: &[Page]) -> Vec<Finding> {
    let mut f = Findings::default();

    match &o.http_redirect {
        Some((code, Some(loc))) if (300..400).contains(code) && loc.starts_with("https://") => {
            f.push(Security, "http-redirect", Pass, format!("HTTP redirects to HTTPS ({code})."))
        }
        Some((code, _)) => {
            f.push(Security, "http-redirect", Warn, format!("Plain HTTP does not redirect to HTTPS (status {code})."))
        }
        None => {}
    }

    match &o.robots {
        None => f.push(Seo, "robots-txt", Warn, "No robots.txt."),
        Some(txt) => {
            let r = Robots::parse(txt);
            f.push(Seo, "robots-txt", Pass, "robots.txt found.");
            if r.blocks_root("Googlebot") {
                f.push(Seo, "robots-googlebot", Fail, "robots.txt blocks Googlebot from the whole site.");
            }
            if r.sitemaps.is_empty() {
                f.push(Seo, "robots-sitemap", Info, "robots.txt does not reference a sitemap.");
            }
            let blocked: Vec<&str> = AI_CRAWLERS.iter().copied().filter(|b| r.blocks_root(b)).collect();
            f.check(
                AiSearch,
                "ai-crawlers",
                blocked.is_empty(),
                Warn,
                "No AI crawler is blocked in robots.txt.",
                format!("robots.txt blocks {}. Those assistants will not read or cite the site.", blocked.join(", ")),
            );
        }
    }

    match o.sitemap_entries {
        Some(n) => f.push(Seo, "sitemap", Pass, format!("sitemap.xml found ({n} entries).")),
        None => f.push(Seo, "sitemap", Warn, "No sitemap.xml at the root."),
    }
    f.check(
        AiSearch,
        "llms-txt",
        o.llms_txt,
        Info,
        "llms.txt found.",
        "No llms.txt. Optional, but it gives AI assistants a clean summary of the site.",
    );

    if pages.len() > 1 {
        let mut by_title: BTreeMap<&str, usize> = BTreeMap::new();
        for x in pages.iter().filter_map(|p| p.facts.as_ref()).filter(|x| !x.title.is_empty()) {
            *by_title.entry(x.title.as_str()).or_default() += 1;
        }
        let dups: Vec<_> = by_title.iter().filter(|(_, n)| **n > 1).collect();
        f.check(
            Seo,
            "duplicate-titles",
            dups.is_empty(),
            Warn,
            "Every crawled page has a unique title.",
            format!(
                "{} titles are shared by several pages, e.g. \"{}\" ({}x).",
                dups.len(),
                dups.first().map(|d| *d.0).unwrap_or(""),
                dups.first().map(|d| *d.1).unwrap_or(0)
            ),
        );

        let broken: Vec<_> = pages
            .iter()
            .filter(|p| p.status.as_u16() >= 400)
            .map(|p| format!("{} ({})", p.url, p.status.as_u16()))
            .collect();
        f.check(
            Seo,
            "broken-pages",
            broken.is_empty(),
            Fail,
            format!("All {} crawled pages answered without errors.", pages.len()),
            format!(
                "{} linked pages return errors: {}.",
                broken.len(),
                broken.iter().take(5).cloned().collect::<Vec<_>>().join(", ")
            ),
        );
    }

    f.0
}
