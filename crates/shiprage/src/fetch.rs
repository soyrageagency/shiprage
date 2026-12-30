//! HTTP layer. One shared client (connection pool, HTTP/2 multiplexing, rustls),
//! bodies streamed straight into the HTML extractor.

use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use futures::StreamExt;
use reqwest::header::{CONTENT_TYPE, HeaderMap};
use reqwest::{Client, StatusCode, redirect};
use url::Url;

use crate::html::{Extractor, PageFacts};

pub fn user_agent() -> String {
    format!("shiprage/{} {}", env!("CARGO_PKG_VERSION"), crate::tables::t('u'))
}

/// Pages larger than this are cut off. Real pages are far below it; it protects
/// against endless streams and misconfigured servers.
const MAX_HTML_BYTES: usize = 8 * 1024 * 1024;

pub fn client(timeout: Duration) -> Result<Client> {
    Client::builder()
        .user_agent(user_agent())
        .timeout(timeout)
        .connect_timeout(Duration::from_secs(10))
        .redirect(redirect::Policy::limited(10))
        .pool_max_idle_per_host(16)
        .build()
        .context("building HTTP client")
}

pub struct Page {
    pub url: Url,
    pub status: StatusCode,
    pub headers: HeaderMap,
    /// Time until response headers arrived.
    pub ttfb_ms: u64,
    pub bytes: usize,
    pub truncated: bool,
    /// `None` when the response is not HTML.
    pub facts: Option<PageFacts>,
}

pub async fn page(client: &Client, url: &Url) -> Result<Page> {
    let started = Instant::now();
    let res = client.get(url.clone()).send().await.with_context(|| format!("GET {url}"))?;
    let ttfb_ms = started.elapsed().as_millis() as u64;

    let final_url = res.url().clone();
    let status = res.status();
    let headers = res.headers().clone();
    let is_html = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("text/html") || v.contains("application/xhtml"));

    let mut bytes = 0usize;
    let mut truncated = false;
    let mut facts = None;

    if is_html {
        let mut x = Extractor::new(&final_url);
        let mut body = res.bytes_stream();
        while let Some(chunk) = body.next().await {
            let chunk = chunk.with_context(|| format!("reading body of {final_url}"))?;
            bytes += chunk.len();
            x.write(&chunk)?;
            if bytes > MAX_HTML_BYTES {
                truncated = true;
                break;
            }
        }
        facts = Some(x.finish()?);
    }

    Ok(Page { url: final_url, status, headers, ttfb_ms, bytes, truncated, facts })
}

/// The text of an answer, up to a limit counted after decompression.
pub async fn body(res: reqwest::Response) -> Result<String> {
    let mut bytes = Vec::new();
    let mut stream = res.bytes_stream();
    while let Some(chunk) = stream.next().await {
        bytes.extend_from_slice(&chunk?);
        if bytes.len() > MAX_HTML_BYTES {
            bytes.truncate(MAX_HTML_BYTES);
            break;
        }
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Small text resources (robots.txt, sitemap.xml, llms.txt). Returns `None` on any
/// non-200 answer, or when a server answers every path with its HTML homepage.
pub async fn text(client: &Client, url: &Url) -> Option<String> {
    let res = client.get(url.clone()).send().await.ok()?;
    if res.status() != StatusCode::OK {
        return None;
    }
    let html = res.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.contains("text/html"));
    let body = body(res).await.ok()?;
    let looks_html = body.trim_start().get(..15).is_some_and(|s| s.to_ascii_lowercase().starts_with("<!doctype html"));
    if (html && !url.path().ends_with(".html")) || looks_html { None } else { Some(body) }
}

/// Where does the plain-HTTP version of the site send us? Returns the status and
/// `Location` without following the redirect.
pub async fn http_redirect(timeout: Duration, url: &Url) -> Option<(StatusCode, Option<String>)> {
    let mut plain = url.clone();
    plain.set_scheme("http").ok()?;
    let c =
        Client::builder().user_agent(user_agent()).timeout(timeout).redirect(redirect::Policy::none()).build().ok()?;
    let res = c.head(plain).send().await.ok()?;
    let loc = res.headers().get(reqwest::header::LOCATION).and_then(|v| v.to_str().ok()).map(str::to_string);
    Some((res.status(), loc))
}
