//! Same-origin crawler. Seeds from the start URL and the sitemap, follows links,
//! keeps `concurrency` requests in flight over one pooled HTTP/2 client.

use std::collections::{HashSet, VecDeque};

use futures::StreamExt;
use futures::stream::FuturesUnordered;
use reqwest::Client;
use url::Url;

use crate::fetch::{self, Page};

pub struct Options {
    pub max_pages: usize,
    pub concurrency: usize,
}

/// Skips URLs that are obviously not HTML pages.
fn crawlable(u: &Url) -> bool {
    const SKIP: &[&str] = &[
        ".jpg", ".jpeg", ".png", ".gif", ".webp", ".avif", ".svg", ".pdf", ".zip", ".mp4", ".webm", ".mp3", ".css",
        ".js", ".xml", ".json", ".ico", ".woff", ".woff2",
    ];
    let p = u.path().to_ascii_lowercase();
    // /cdn-cgi/ is Cloudflare's own namespace (email obfuscation, challenges), never site content.
    !p.starts_with("/cdn-cgi/") && !SKIP.iter().any(|ext| p.ends_with(ext))
}

fn normalize(mut u: Url) -> Url {
    u.set_fragment(None);
    // Tracking parameters create endless duplicates.
    if u.query().is_some_and(|q| q.contains("utm_") || q.contains("fbclid") || q.contains("gclid")) {
        u.set_query(None);
    }
    u
}

/// Extracts `<loc>` values from a sitemap or sitemap index.
pub fn sitemap_locs(xml: &str) -> Vec<String> {
    xml.split("<loc>")
        .skip(1)
        .filter_map(|s| s.split("</loc>").next())
        .map(|s| s.trim().replace("&amp;", "&"))
        .collect()
}

pub async fn crawl(
    client: &Client,
    start: &Url,
    seeds: Vec<Url>,
    opt: &Options,
    mut progress: impl FnMut(usize, &Url),
) -> Vec<Page> {
    let host = start.host_str().unwrap_or_default().trim_start_matches("www.").to_string();
    let same_site = |u: &Url| u.host_str().is_some_and(|h| h.trim_start_matches("www.") == host);

    let mut seen: HashSet<Url> = HashSet::new();
    let mut queue: VecDeque<Url> = VecDeque::new();
    for u in std::iter::once(start.clone()).chain(seeds) {
        let u = normalize(u);
        if same_site(&u) && crawlable(&u) && seen.insert(u.clone()) {
            queue.push_back(u);
        }
    }

    let mut pages = Vec::new();
    let mut in_flight = FuturesUnordered::new();
    let mut launched = 0usize;

    loop {
        while in_flight.len() < opt.concurrency.max(1) && launched < opt.max_pages {
            let Some(u) = queue.pop_front() else { break };
            launched += 1;
            in_flight.push(async move {
                let r = fetch::page(client, &u).await;
                (u, r)
            });
        }
        let Some((u, result)) = in_flight.next().await else {
            break;
        };
        match result {
            Ok(page) => {
                progress(pages.len() + 1, &page.url);
                if let Some(facts) = &page.facts {
                    for link in &facts.links {
                        let l = normalize(link.clone());
                        if same_site(&l) && crawlable(&l) && seen.insert(l.clone()) {
                            queue.push_back(l);
                        }
                    }
                }
                // Redirects can land on a page we already queued under its final URL.
                seen.insert(page.url.clone());
                pages.push(page);
            }
            Err(e) => eprintln!("  skipped {u}: {e:#}"),
        }
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sitemap_locs() {
        let xml =
            "<urlset><url><loc> https://a.com/ </loc></url><url><loc>https://a.com/b?x=1&amp;y=2</loc></url></urlset>";
        assert_eq!(sitemap_locs(xml), vec!["https://a.com/", "https://a.com/b?x=1&y=2"]);
    }

    #[test]
    fn filters_assets_and_tracking() {
        assert!(!crawlable(&Url::parse("https://a.com/img/hero.AVIF").unwrap()));
        assert!(crawlable(&Url::parse("https://a.com/blog/post").unwrap()));
        assert!(!crawlable(&Url::parse("https://a.com/cdn-cgi/l/email-protection").unwrap()));
        let u = normalize(Url::parse("https://a.com/p?utm_source=x#top").unwrap());
        assert_eq!(u.as_str(), "https://a.com/p");
    }
}
