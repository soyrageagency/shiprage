//! Single-pass extraction of audit facts from an HTML document.
//!
//! Uses Cloudflare's `lol_html` streaming parser, so a page is inspected as its bytes
//! arrive and never held as a DOM. Memory stays flat even on very large pages.
//!
//! Limits worth knowing: this sees the server-rendered HTML only. Content injected by
//! client-side JavaScript is invisible here, which for SEO purposes is usually the
//! same thing search engines and AI crawlers see on their first pass.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use lol_html::{HtmlRewriter, Settings, element, end_tag, text};
use url::Url;

#[derive(Debug, Default, Clone)]
pub struct Image {
    pub has_alt: bool,
    pub lazy: bool,
    pub sized: bool,
    pub modern_format: bool,
    pub high_priority: bool,
}

#[derive(Debug, Default, Clone)]
pub struct PageFacts {
    pub lang: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub robots: Option<String>,
    pub viewport: Option<String>,
    pub canonical: Option<String>,
    pub og_title: bool,
    pub og_description: bool,
    pub og_image: bool,
    pub h1: Vec<String>,
    pub images: Vec<Image>,
    pub external_scripts: usize,
    pub blocking_scripts: usize,
    pub third_party_hosts: BTreeSet<String>,
    pub json_ld: Vec<String>,
    pub speculation_rules: bool,
    pub preconnects: usize,
    pub unlabeled_inputs: usize,
    pub links: Vec<Url>,
    /// Visible text of links and buttons, one entry per element.
    pub cta_texts: Vec<String>,
    /// Readable body text (headings, paragraphs, list items), capped at `TEXT_CAP`.
    pub text: String,
    /// `<source type="image/avif|webp">` seen inside the current `<picture>`.
    in_modern_picture: bool,
    label_depth: usize,
    labelled_ids: BTreeSet<String>,
    pending_inputs: Vec<String>,
}

impl PageFacts {
    /// Called once the document is fully parsed.
    fn finish(&mut self) {
        // Inputs referenced by <label for="..."> anywhere in the page count as labelled.
        let unresolved = self.pending_inputs.iter().filter(|id| !self.labelled_ids.contains(*id)).count();
        self.unlabeled_inputs += unresolved;
        self.title = collapse(&self.title);
        self.h1 = self.h1.iter().map(|h| collapse(h)).filter(|h| !h.is_empty()).collect();
        self.cta_texts = self.cta_texts.iter().map(|c| collapse(c)).filter(|c| !c.is_empty()).collect();
        self.text = decode_entities(&self.text);
    }
}

/// Collapses whitespace and decodes the character references that show up in
/// titles and headings. Text chunks from the parser are raw source text.
fn collapse(s: &str) -> String {
    decode_entities(&s.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.find(';').filter(|&e| e <= 10);
        let decoded = end.and_then(|e| {
            let name = &rest[1..e];
            let ch = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                n if n.starts_with("#x") || n.starts_with("#X") => {
                    u32::from_str_radix(&n[2..], 16).ok().and_then(char::from_u32)
                }
                n if n.starts_with('#') => n[1..].parse().ok().and_then(char::from_u32),
                _ => None,
            };
            ch.map(|c| (c, e))
        });
        match decoded {
            Some((c, e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Enough text to judge copy without buffering huge pages.
const TEXT_CAP: usize = 200_000;

fn has_modern_ext(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    s.contains(".avif") || s.contains(".webp") || s.contains("format=avif") || s.contains("format=webp")
}

/// Streaming parser. Feed chunks with [`Extractor::write`] and call [`Extractor::finish`].
pub struct Extractor<'h> {
    rewriter: HtmlRewriter<'h, fn(&[u8])>,
    facts: Rc<RefCell<PageFacts>>,
}

impl Extractor<'_> {
    pub fn new(page_url: &Url) -> Self {
        let facts = Rc::new(RefCell::new(PageFacts::default()));
        let base = page_url.clone();
        let origin_host = page_url.host_str().unwrap_or_default().to_string();

        let f = facts.clone();
        let html = element!("html", move |el| {
            f.borrow_mut().lang = el.get_attribute("lang").filter(|l| !l.trim().is_empty());
            Ok(())
        });

        let f = facts.clone();
        let title = text!("head > title", move |t| {
            f.borrow_mut().title.push_str(t.as_str());
            Ok(())
        });

        let f = facts.clone();
        let meta = element!("meta", move |el| {
            let key = el
                .get_attribute("name")
                .or_else(|| el.get_attribute("property"))
                .unwrap_or_default()
                .to_ascii_lowercase();
            let content = el.get_attribute("content");
            let mut p = f.borrow_mut();
            match key.as_str() {
                "description" => p.description = content,
                "robots" => p.robots = content,
                "viewport" => p.viewport = content,
                "og:title" => p.og_title = true,
                "og:description" => p.og_description = true,
                "og:image" => p.og_image = true,
                _ => {}
            }
            Ok(())
        });

        let f = facts.clone();
        let link = element!("link[rel]", move |el| {
            let rel = el.get_attribute("rel").unwrap_or_default().to_ascii_lowercase();
            let mut p = f.borrow_mut();
            if rel.split_whitespace().any(|r| r == "canonical") {
                p.canonical = el.get_attribute("href");
            }
            if rel.split_whitespace().any(|r| r == "preconnect") {
                p.preconnects += 1;
            }
            Ok(())
        });

        let f = facts.clone();
        let h1_open = element!("h1", move |_| {
            f.borrow_mut().h1.push(String::new());
            Ok(())
        });
        let f = facts.clone();
        let h1_text = text!("h1", move |t| {
            if let Some(last) = f.borrow_mut().h1.last_mut() {
                last.push_str(t.as_str());
            }
            Ok(())
        });

        let f = facts.clone();
        let picture = element!("picture", move |el| {
            f.borrow_mut().in_modern_picture = false;
            let f2 = f.clone();
            el.on_end_tag(end_tag!(move |_| {
                f2.borrow_mut().in_modern_picture = false;
                Ok(())
            }))?;
            Ok(())
        });
        let f = facts.clone();
        let source = element!("picture > source", move |el| {
            let ty = el.get_attribute("type").unwrap_or_default();
            if ty.contains("avif")
                || ty.contains("webp")
                || el.get_attribute("srcset").is_some_and(|s| has_modern_ext(&s))
            {
                f.borrow_mut().in_modern_picture = true;
            }
            Ok(())
        });

        let f = facts.clone();
        let img = element!("img", move |el| {
            let src = el.get_attribute("src").unwrap_or_default();
            let srcset = el.get_attribute("srcset").unwrap_or_default();
            let mut p = f.borrow_mut();
            let modern = p.in_modern_picture || has_modern_ext(&src) || has_modern_ext(&srcset);
            p.images.push(Image {
                has_alt: el.get_attribute("alt").is_some(),
                lazy: el.get_attribute("loading").is_some_and(|v| v.eq_ignore_ascii_case("lazy")),
                sized: el.get_attribute("width").is_some() && el.get_attribute("height").is_some(),
                modern_format: modern,
                high_priority: el.get_attribute("fetchpriority").is_some_and(|v| v.eq_ignore_ascii_case("high")),
            });
            Ok(())
        });

        let f = facts.clone();
        let host = origin_host.clone();
        let base_s = base.clone();
        let script = element!("script", move |el| {
            let ty = el.get_attribute("type").unwrap_or_default().to_ascii_lowercase();
            let mut p = f.borrow_mut();
            if ty == "speculationrules" {
                p.speculation_rules = true;
            }
            if ty == "application/ld+json" {
                p.json_ld.push(String::new());
            }
            if let Some(src) = el.get_attribute("src") {
                p.external_scripts += 1;
                let deferred = el.has_attribute("async") || el.has_attribute("defer") || ty == "module";
                if !deferred {
                    p.blocking_scripts += 1;
                }
                if let Ok(u) = base_s.join(&src)
                    && let Some(h) = u.host_str()
                    && !same_site(h, &host)
                {
                    p.third_party_hosts.insert(h.to_string());
                }
            }
            Ok(())
        });
        let f = facts.clone();
        let ld_text = text!(r#"script[type="application/ld+json"]"#, move |t| {
            if let Some(last) = f.borrow_mut().json_ld.last_mut() {
                last.push_str(t.as_str());
            }
            Ok(())
        });

        let f = facts.clone();
        let label = element!("label", move |el| {
            let mut p = f.borrow_mut();
            if let Some(id) = el.get_attribute("for") {
                p.labelled_ids.insert(id);
            }
            p.label_depth += 1;
            drop(p);
            let f2 = f.clone();
            el.on_end_tag(end_tag!(move |_| {
                let mut p = f2.borrow_mut();
                p.label_depth = p.label_depth.saturating_sub(1);
                Ok(())
            }))?;
            Ok(())
        });

        let f = facts.clone();
        let input = element!("input, select, textarea", move |el| {
            let ty = el.get_attribute("type").unwrap_or_default().to_ascii_lowercase();
            if matches!(ty.as_str(), "hidden" | "submit" | "button" | "reset" | "image") {
                return Ok(());
            }
            let mut p = f.borrow_mut();
            let named =
                el.has_attribute("aria-label") || el.has_attribute("aria-labelledby") || el.has_attribute("title");
            if named || p.label_depth > 0 {
                return Ok(());
            }
            match el.get_attribute("id") {
                Some(id) => p.pending_inputs.push(id),
                None => p.unlabeled_inputs += 1,
            }
            Ok(())
        });

        let f = facts.clone();
        let cta_open = element!("a[href], button", move |_| {
            f.borrow_mut().cta_texts.push(String::new());
            Ok(())
        });
        let f = facts.clone();
        let cta_text = text!("a[href], button", move |t| {
            if let Some(last) = f.borrow_mut().cta_texts.last_mut() {
                last.push_str(t.as_str());
            }
            Ok(())
        });
        let f = facts.clone();
        let body_text = text!("h1, h2, h3, p, li", move |t| {
            let mut p = f.borrow_mut();
            if p.text.len() < TEXT_CAP {
                p.text.push_str(t.as_str());
                if t.last_in_text_node() {
                    p.text.push(' ');
                }
            }
            Ok(())
        });

        let f = facts.clone();
        let anchor = element!("a[href]", move |el| {
            if let Some(href) = el.get_attribute("href")
                && let Ok(mut u) = base.join(href.trim())
                && matches!(u.scheme(), "http" | "https")
            {
                u.set_fragment(None);
                f.borrow_mut().links.push(u);
            }
            Ok(())
        });

        let settings = Settings::new()
            .append_element_content_handler(html)
            .append_element_content_handler(title)
            .append_element_content_handler(meta)
            .append_element_content_handler(link)
            .append_element_content_handler(h1_open)
            .append_element_content_handler(h1_text)
            .append_element_content_handler(picture)
            .append_element_content_handler(source)
            .append_element_content_handler(img)
            .append_element_content_handler(script)
            .append_element_content_handler(ld_text)
            .append_element_content_handler(label)
            .append_element_content_handler(input)
            .append_element_content_handler(anchor)
            .append_element_content_handler(cta_open)
            .append_element_content_handler(cta_text)
            .append_element_content_handler(body_text);

        let sink: fn(&[u8]) = |_| {};
        Extractor { rewriter: HtmlRewriter::new(settings, sink), facts }
    }

    pub fn write(&mut self, chunk: &[u8]) -> anyhow::Result<()> {
        self.rewriter.write(chunk).map_err(|e| anyhow::anyhow!("html parse: {e}"))
    }

    pub fn finish(self) -> anyhow::Result<PageFacts> {
        self.rewriter.end().map_err(|e| anyhow::anyhow!("html parse: {e}"))?;
        let mut facts = Rc::try_unwrap(self.facts).map(RefCell::into_inner).unwrap_or_else(|rc| rc.borrow().clone());
        facts.finish();
        Ok(facts)
    }
}

/// `cdn.example.com` and `example.com` are the same site for our purposes.
fn same_site(a: &str, b: &str) -> bool {
    let reg = |h: &str| h.rsplit('.').take(2).collect::<Vec<_>>().join(".");
    reg(a) == reg(b)
}

/// Convenience for tests and small documents.
pub fn extract(page_url: &Url, html: &str) -> anyhow::Result<PageFacts> {
    let mut x = Extractor::new(page_url);
    x.write(html.as_bytes())?;
    x.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url() -> Url {
        Url::parse("https://shop.example.com/products/").unwrap()
    }

    #[test]
    fn reads_head_metadata() {
        let f = extract(
            &url(),
            r#"<html lang="es"><head><title>  Hola
            mundo </title><meta name="description" content="d"><meta property="og:image" content="x.png">
            <link rel="canonical" href="https://shop.example.com/"></head></html>"#,
        )
        .unwrap();
        assert_eq!(f.lang.as_deref(), Some("es"));
        assert_eq!(f.title, "Hola mundo");
        assert_eq!(f.description.as_deref(), Some("d"));
        assert!(f.og_image && !f.og_title);
        assert_eq!(f.canonical.as_deref(), Some("https://shop.example.com/"));
    }

    #[test]
    fn collects_cta_and_body_text() {
        let f = extract(
            &url(),
            "<h2>Hola</h2><p>Texto <b>fuerte</b>.</p><a href=\"/x\">Learn <span>more</span></a><button>Enviar</button>",
        )
        .unwrap();
        assert_eq!(f.cta_texts, vec!["Learn more", "Enviar"]);
        assert!(f.text.contains("Hola") && f.text.contains("fuerte"));
    }

    #[test]
    fn decodes_character_references() {
        assert_eq!(
            decode_entities("AI &amp; infra &#8212; Studio &#x27;x&#39; &bogus; & done"),
            "AI & infra — Studio 'x' &bogus; & done"
        );
    }

    #[test]
    fn h1_text_includes_nested_elements() {
        let f = extract(&url(), "<h1>Webs <em>con</em> rabia</h1><h1> </h1>").unwrap();
        assert_eq!(f.h1, vec!["Webs con rabia"]);
    }

    #[test]
    fn images_and_picture_sources() {
        let f = extract(&url(), r#"<img src="a.jpg"><picture><source type="image/avif" srcset="b.avif">
            <img src="b.jpg" alt="" width="10" height="10" loading="lazy"></picture><img src="c.webp" alt="c" fetchpriority="high">"#).unwrap();
        assert_eq!(f.images.len(), 3);
        assert!(!f.images[0].has_alt && !f.images[0].modern_format);
        assert!(f.images[1].modern_format && f.images[1].lazy && f.images[1].sized);
        assert!(f.images[2].modern_format && f.images[2].high_priority);
    }

    #[test]
    fn scripts_blocking_and_third_party() {
        let f = extract(&url(), r#"<script src="/app.js"></script><script src="https://cdn.example.com/x.js" defer></script>
            <script type="module" src="m.js"></script><script async src="https://www.googletagmanager.com/gtm.js"></script>
            <script type="speculationrules">{}</script>"#).unwrap();
        assert_eq!(f.external_scripts, 4);
        assert_eq!(f.blocking_scripts, 1);
        assert_eq!(f.third_party_hosts.iter().collect::<Vec<_>>(), vec!["www.googletagmanager.com"]);
        assert!(f.speculation_rules);
    }

    #[test]
    fn json_ld_blocks_are_separate() {
        let f = extract(
            &url(),
            r#"<script type="application/ld+json">{"@type":"Organization"}</script>
            <script type="application/ld+json">{"@type":"WebSite"}</script>"#,
        )
        .unwrap();
        assert_eq!(f.json_ld.len(), 2);
        assert!(f.json_ld[1].contains("WebSite"));
    }

    #[test]
    fn form_labels() {
        let f = extract(
            &url(),
            r#"<label for="e">Email</label><input id="e"><label>Name <input></label>
            <input aria-label="q"><input type="hidden"><input id="orphan"><textarea></textarea>"#,
        )
        .unwrap();
        assert_eq!(f.unlabeled_inputs, 2); // #orphan and the textarea
    }

    #[test]
    fn links_are_absolute_without_fragments() {
        let f = extract(&url(), r##"<a href="../about#team">a</a><a href="mailto:x@y.z">m</a><a href="#top">t</a>"##)
            .unwrap();
        let l: Vec<_> = f.links.iter().map(Url::as_str).collect();
        assert_eq!(l, vec!["https://shop.example.com/about", "https://shop.example.com/products/"]);
    }
}
