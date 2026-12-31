//! shiprage: a fast website audit engine (security, performance, SEO, accessibility
//! and AI-search readiness) built for agencies shipping client sites.
//!
//! The binary in `main.rs` is a thin CLI over [`audit`].

pub mod agent;
pub mod checks;
pub mod client;
pub mod crawl;
pub mod dossier;
pub mod fetch;
pub mod html;
pub mod interview;
pub mod map;
pub mod model;
pub mod night;
pub mod pack;
pub mod phone;
pub mod report;
pub mod robots;
pub mod server;
pub mod setup;
pub mod shot;
pub mod sign;
pub mod slop;
pub mod study;
mod tables;
pub mod tui;
pub mod update;

pub use tables::t as table;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use url::Url;

use model::{PageReport, SiteReport, Sponsor, score};

pub struct Config {
    pub url: Url,
    pub crawl: bool,
    pub max_pages: usize,
    pub concurrency: usize,
    pub timeout: Duration,
}

/// Where shiprage keeps what belongs to this computer and not to a client.
pub fn home() -> Result<std::path::PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).filter(|h| !h.is_empty());
    Ok(std::path::Path::new(&home.context("cannot find your home folder")?).join(".shiprage"))
}

/// Accepts `example.com`, `https://example.com/path` and similar.
pub fn parse_target(input: &str) -> Result<Url> {
    let s = input.trim();
    let with_scheme = if s.contains("://") { s.to_string() } else { format!("https://{s}") };
    let u = Url::parse(&with_scheme)?;
    if !matches!(u.scheme(), "http" | "https") || u.host_str().is_none() {
        bail!("expected an http(s) URL, got {input}");
    }
    Ok(u)
}

pub async fn audit(cfg: &Config, progress: impl FnMut(usize, &Url)) -> Result<SiteReport> {
    let client = fetch::client(cfg.timeout)?;
    let origin = cfg.url.join("/")?;
    let at = |p: &str| origin.join(p).expect("static path");

    // Origin resources, fetched concurrently.
    let (robots_url, sitemap_url, llms_url) = (at("/robots.txt"), at("/sitemap.xml"), at("/llms.txt"));
    let (robots, sitemap, llms, redirect) = tokio::join!(
        fetch::text(&client, &robots_url),
        fetch::text(&client, &sitemap_url),
        fetch::text(&client, &llms_url),
        fetch::http_redirect(cfg.timeout, &cfg.url),
    );

    let sitemap_locs = sitemap.as_deref().map(crawl::sitemap_locs);
    let origin_facts = checks::Origin {
        sitemap_entries: sitemap_locs.as_ref().map(Vec::len),
        llms_txt: llms.is_some_and(|t| !t.trim().is_empty()),
        http_redirect: if cfg.url.scheme() == "https" { redirect.map(|(c, l)| (c.as_u16(), l)) } else { None },
        robots,
    };

    let pages = if cfg.crawl {
        let seeds = sitemap_locs.unwrap_or_default().iter().filter_map(|s| Url::parse(s).ok()).collect();
        let opt = crawl::Options { max_pages: cfg.max_pages, concurrency: cfg.concurrency };
        crawl::crawl(&client, &cfg.url, seeds, &opt, progress).await
    } else {
        vec![fetch::page(&client, &cfg.url).await?]
    };
    if pages.is_empty() {
        bail!("no page could be fetched from {}", cfg.url);
    }

    let site = checks::site(&origin_facts, &pages);
    let page_reports: Vec<PageReport> = pages
        .iter()
        .map(|p| {
            let findings = checks::page(p);
            PageReport {
                url: p.url.to_string(),
                status: p.status.as_u16(),
                response_ms: p.ttfb_ms,
                html_kb: (p.bytes / 1024) as u64,
                score: score(&findings),
                findings,
            }
        })
        .collect();

    let pages_avg = page_reports.iter().map(|p| p.score as f64).sum::<f64>() / page_reports.len() as f64;
    let total = ((pages_avg + score(&site) as f64) / 2.0).round() as u8;

    Ok(SiteReport {
        tool: "shiprage",
        version: env!("CARGO_PKG_VERSION"),
        url: cfg.url.to_string(),
        generated_at: utc_now(),
        score: total,
        pages_audited: page_reports.len(),
        site,
        pages: page_reports,
        sponsor: Sponsor::new(),
    })
}

/// `2026-05-03`, in UTC.
pub(crate) fn today() -> String {
    utc_now()[..10].to_string()
}

/// RFC 3339 timestamp in UTC without pulling a date crate.
fn utc_now() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Howard Hinnant's days-from-civil, inverted.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets() {
        assert_eq!(parse_target("example.com").unwrap().as_str(), "https://example.com/");
        assert_eq!(parse_target("http://a.b/c").unwrap().as_str(), "http://a.b/c");
        assert!(parse_target("ftp://a.b").is_err());
    }

    #[test]
    fn timestamp_shape() {
        let t = utc_now();
        assert_eq!(t.len(), 20);
        assert!(t.ends_with('Z') && t.as_bytes()[10] == b'T');
    }
}
