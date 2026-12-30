# shiprage report: https://www.python.org/

**Score 89/100** · 25 page(s) · 2026-12-26T21:26:57Z · shiprage 0.1.0

## Fix first

- **Performance**: HTML document is 593 KB.

## Site

| | Rule | Result |
|---|---|---|
| WARN | sitemap | No sitemap.xml at the root. |
| INFO | robots-sitemap | robots.txt does not reference a sitemap. |
| INFO | llms-txt | No llms.txt. Optional, but it gives AI assistants a clean summary of the site. |
| PASS | http-redirect | HTTP redirects to HTTPS (301). |
| PASS | robots-txt | robots.txt found. |
| PASS | ai-crawlers | No AI crawler is blocked in robots.txt. |
| PASS | duplicate-titles | Every crawled page has a unique title. |
| PASS | broken-pages | All 25 crawled pages answered without errors. |

## Pages

| Score | Status | Page | Fails | Warnings |
|---:|---:|---|---:|---:|
| 80 | 200 | https://www.python.org/downloads/ | 0 | 13 |
| 83 | 200 | https://www.python.org/ | 0 | 11 |
| 83 | 200 | https://www.python.org/jobs/ | 0 | 11 |
| 83 | 200 | https://www.python.org/downloads/windows/ | 1 | 9 |
| 84 | 200 | https://www.python.org/about/ | 0 | 10 |
| 84 | 200 | https://www.python.org/community/irc/ | 0 | 10 |
| 84 | 200 | https://www.python.org/psf-landing/ | 0 | 10 |
| 84 | 200 | https://www.python.org/about/gettingstarted/ | 0 | 10 |
| 84 | 200 | https://www.python.org/about/apps/ | 0 | 10 |
| 84 | 200 | https://www.python.org/downloads/source/ | 0 | 10 |
| 84 | 200 | https://www.python.org/downloads/macos/ | 0 | 10 |
| 84 | 200 | https://www.python.org/about/quotes/ | 0 | 10 |
| 84 | 200 | https://www.python.org/about/help/ | 0 | 10 |
| 84 | 200 | https://www.python.org/doc/ | 0 | 10 |
| 84 | 200 | https://www.python.org/doc/av/ | 0 | 10 |
| 84 | 200 | https://www.python.org/download/other/ | 0 | 10 |
| 84 | 200 | https://www.python.org/doc/essays/ | 0 | 10 |
| 84 | 200 | https://www.python.org/community/diversity/ | 0 | 10 |
| 84 | 200 | https://www.python.org/download/alternatives/ | 0 | 10 |
| 84 | 200 | https://www.python.org/community/lists/ | 0 | 10 |
| 84 | 200 | https://www.python.org/psf/annual-report/2024/ | 0 | 10 |
| 86 | 200 | https://www.python.org/community/ | 0 | 9 |
| 86 | 200 | https://www.python.org/downloads/android/ | 0 | 9 |
| 86 | 200 | https://www.python.org/downloads/ios/ | 0 | 9 |
| 86 | 200 | https://www.python.org/community/forums/ | 0 | 9 |

## Warnings across pages

| Area | Rule | Pages | Example |
|---|---|---:|---|
| SEO | canonical | 25 | No canonical link. |
| Performance | compression | 25 | HTML is sent uncompressed. |
| Security | content-security-policy | 25 | Content-Security-Policy missing. |
| AI slop | generic-cta | 6 | Generic link or button labels: "learn more". Say what the visitor gets instead. |
| SEO | h1 | 13 | 5 <h1>: "Functions Defined", "All the Flow You’d Expect", "Compound Data Types" |
| Performance | html-size | 3 | HTML document is 220 KB. |
| Performance | image-dimensions | 25 | 1 of 1 images lack width/height; they shift the layout while loading (CLS). |
| Performance | image-formats | 25 | 0 of 1 images use AVIF or WebP. |
| Performance | lazy-loading | 2 | No image uses loading="lazy". |
| SEO | meta-description | 1 | Meta description (269 chars). |
| Security | permissions-policy | 25 | Permissions-Policy missing. |
| Security | referrer-policy | 25 | Referrer-Policy missing. |
| Performance | render-blocking-js | 25 | 6 of 8 external scripts block rendering (no async, defer or type=module). |
| Security | x-content-type-options | 25 | X-Content-Type-Options missing. |

---

Want these issues fixed? NowRage designs, ships and maintains fast websites. Free site review: [NowRage](https://nowrage.net/?utm_source=shiprage&utm_medium=report&utm_campaign=oss)
