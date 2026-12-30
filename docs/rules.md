# Engine rules

Every finding in a `shiprage scan` report has a stable rule ID, listed here with its threshold
and the reason for it. Thresholds are conservative on purpose: a report should hold up when a
client or another developer questions it.

Statuses: **FAIL** costs the full rule, **WARN** half, **INFO** nothing (advice). A page score
is the share of points kept; the site score averages the page scores and the site rules.

Error pages (status 400 and above) only report `status`; auditing an error page's markup adds noise.

## Security

| ID | Pass when | Otherwise | Why |
|---|---|---|---|
| `https` | Final URL is HTTPS | FAIL | Browsers mark HTTP pages as not secure; forms leak. |
| `http-redirect` | `http://` answers 3xx to `https://` | WARN | Old links and typed URLs must land on the secure site. |
| `strict-transport-security` | HSTS header present | WARN | Stops downgrade to HTTP after the first visit. |
| `content-security-policy` | CSP header present | WARN | Limits the damage of injected scripts. |
| `x-content-type-options` | `nosniff` present | WARN | Prevents MIME confusion attacks. |
| `referrer-policy` | Present | WARN | Avoids leaking full URLs to third parties. |
| `permissions-policy` | Present | WARN | Turns off powerful APIs the site does not use. |
| `clickjacking` | `X-Frame-Options` or CSP `frame-ancestors` | WARN | Stops the site being framed to trick clicks. |
| `version-disclosure` | No version numbers in `Server` / `X-Powered-By` | WARN | Version strings make targeted attacks easier. |

## Performance

| ID | Threshold | Why |
|---|---|---|
| `status` | 200, else FAIL | |
| `ttfb` | < 600 ms pass, < 1500 ms warn, else fail | Measured from the scanning machine; a field signal, not lab data. |
| `html-size` | < 150 KB pass, < 400 KB warn, else fail | Large HTML delays first render, especially on mobile. |
| `compression` | `Content-Encoding` present, else WARN | Uncompressed HTML is typically 4–8× larger. |
| `http3` | `Alt-Svc` advertises h3, else INFO | Faster connections on lossy mobile networks. |
| `render-blocking-js` | No external script without `async`, `defer` or `type=module`, else WARN | Blocking scripts stop the page from painting. |
| `third-party-js` | ≤ 3 hosts pass, ≤ 8 warn, else fail | Each host adds DNS, TLS and main-thread work, and often tracking. |
| `image-formats` | ≥ 50 % of images AVIF/WebP, else WARN | Usually 30–50 % smaller than JPEG/PNG. |
| `image-dimensions` | Every `<img>` has `width` and `height`, else WARN | Prevents layout shift (CLS). |
| `lazy-loading` | Pages with > 4 images use `loading="lazy"` somewhere, else WARN | Off-screen images should not compete with the hero. |
| `lcp-priority` | An image has `fetchpriority="high"`, else INFO | Helps the browser fetch the hero first. |
| `lcp-lazy` | First image is not lazy, else WARN | Lazy-loading the hero delays LCP. |
| `speculation-rules` | `<script type="speculationrules">` present, else INFO | Prerendered navigations feel instant in Chromium browsers. |

## SEO

| ID | Threshold | Why |
|---|---|---|
| `html` | Response is HTML, else FAIL | |
| `title` | 15–60 characters pass, else WARN; missing FAIL | Longer titles get cut in results. |
| `meta-description` | 50–160 characters pass, else WARN; missing FAIL | The snippet that earns the click. |
| `h1` | Exactly one; none FAIL, several WARN | The clearest statement of what the page is about. |
| `canonical` | Present, else WARN | Consolidates duplicate URLs. |
| `indexable` | No `noindex` in meta or `X-Robots-Tag`, else FAIL | A live page that asks not to be indexed. Expected on previews. |
| `open-graph` | `og:title`, `og:description`, `og:image`, else WARN | How the page looks when shared. |
| `json-ld-valid` | Every JSON-LD block parses, else FAIL | Invalid blocks are ignored by search engines. |
| `structured-data` | At least one JSON-LD type, else WARN | Rich results and entity understanding. |
| `robots-txt` | `/robots.txt` exists, else WARN | |
| `robots-googlebot` | Googlebot not blocked from `/`, else FAIL | |
| `robots-sitemap` | robots.txt references a sitemap, else INFO | |
| `sitemap` | `/sitemap.xml` exists, else WARN | |
| `duplicate-titles` | All crawled titles unique, else WARN | Pages competing with each other. |
| `broken-pages` | No crawled page returns ≥ 400, else FAIL | Broken links lose visitors and crawl budget. |

## Accessibility

| ID | Threshold | Why |
|---|---|---|
| `lang` | `<html lang>` set, else FAIL | Screen readers pick the voice from it; WCAG 3.1.1. |
| `viewport` | Present and does not disable zoom; missing FAIL, zoom blocked WARN | WCAG 1.4.4. |
| `img-alt` | Every `<img>` has an `alt` attribute (may be empty), else WARN | WCAG 1.1.1. |
| `form-labels` | Every field has a label, `aria-label` or `title`, else WARN | WCAG 1.3.1 / 4.1.2. |

## AI search

| ID | Threshold | Why |
|---|---|---|
| `ai-crawlers` | None of GPTBot, OAI-SearchBot, ChatGPT-User, ClaudeBot, Claude-SearchBot, PerplexityBot, Google-Extended blocked from `/`, else WARN | A blocked assistant cannot read or cite the site. Blocking can be a valid business decision; the warning makes it visible. |
| `llms-txt` | `/llms.txt` exists, else INFO | A clean summary for assistants. Optional. |

## AI slop

Visible text only (headings, paragraphs, list items, links, buttons), in English, Spanish,
Portuguese, French, German and Italian. Lists are in `crates/shiprage/src/slop.rs`.

| ID | Threshold | Why |
|---|---|---|
| `placeholders` | No lorem ipsum, sample names, sample emails or placeholder markers, else FAIL | Placeholder content on a live site destroys trust. |
| `generic-cta` | No link or button labelled only "Learn more", "Saber más", "En savoir plus"…, else WARN | Labels should say what the visitor gets. |
| `buzzwords` | 0 stock phrases pass, 1 INFO, 2+ WARN | "Seamless", "de vanguardia", "nouvelle génération" say nothing about the business. |
| `em-dash-density` | ≤ 3 em dashes per 1,000 words (pages with ≥ 150 words), else WARN | Dense dashes are a common tell of generated copy. |
