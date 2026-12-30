---
name: seo-ai-search
description: On-page SEO and AI-search readiness for client websites - titles, descriptions, headings, canonical and hreflang, JSON-LD structured data, sitemaps, robots.txt policy for AI crawlers and llms.txt. Use when writing page metadata, adding structured data, launching or migrating a site, adding a language, or when a client asks why they do not show up in Google or in ChatGPT answers.
---

# SEO and AI search

Search engines and AI assistants read the same thing first: server-rendered HTML,
structured data and crawl files. Get those right and most of the work is done.

## Per page

| Element | Rule |
|---|---|
| `<title>` | 15–60 characters, primary intent first, brand last: `Fisioterapia deportiva en Valencia — Clínica X` |
| Meta description | 50–160 characters, a reason to click, not a keyword list |
| `<h1>` | Exactly one, says what the page is about in human words |
| Canonical | Absolute URL of the preferred version, on every page |
| Open Graph | `og:title`, `og:description`, `og:image` (1200×630) |
| Language | `<html lang>`; with several languages, `hreflang` links both ways plus `x-default` |
| Indexing | Only staging and thank-you pages get `noindex` |

## Structured data (JSON-LD)

Put it in the base layout and fill from content collections. Use the most specific type
that is true:

- Every site: `Organization` (or `LocalBusiness` subtype) + `WebSite`.
- Local business: `LocalBusiness` subtype with `address`, `geo`, `openingHoursSpecification`,
  `telephone`, `areaServed`, `sameAs` (Google Business Profile, social).
- Services: `Service` with `provider` and `areaServed`.
- FAQ blocks: `FAQPage` only when the questions are visible on the page.
- Articles: `Article` with `author` and `datePublished`.

Never mark up reviews or ratings the page does not show. Validate with the Rich Results Test.

## Crawl files

- `sitemap.xml` generated at build (`@astrojs/sitemap`), referenced from `robots.txt`.
- `robots.txt`: allow search engines; disallow only private paths.
- **AI crawlers are a business decision.** Blocking GPTBot, ClaudeBot, PerplexityBot or
  Google-Extended removes the site from those assistants' answers. Default for a business that
  wants customers: allow. Write the client's decision in `docs/decisions.md`.
- `llms.txt` at the root: a short Markdown summary of who the business is, what it offers,
  where, and links to the key pages. Low effort, helps assistants describe the business correctly.

```text
# Clínica X
> Sports physiotherapy clinic in Valencia, Spain. Open Mon–Sat.

## Services
- [Sports physiotherapy](https://clinicax.es/servicios/fisioterapia-deportiva): injury rehab for runners and footballers
- [Book an appointment](https://clinicax.es/reservar)
```

## Being cited by AI assistants

Assistants quote pages that answer a question directly and can be attributed:
a clear statement near the top, concrete facts (prices from, areas served, hours), an author
or business behind it, and consistent name, address and phone across the web.

## Migrations

Keep URLs when you can. When you cannot, 301 every old URL with traffic or backlinks
(the redirect map lives in `docs/blueprint.md`), then crawl the old URL list after launch and
fix any 404.

## Verify

`shiprage scan <url> --crawl` reports titles, descriptions, `h1`, canonical, JSON-LD types,
duplicate titles, sitemap, robots policy for AI crawlers and `llms.txt`.
