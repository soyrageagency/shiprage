---
name: site-blueprint
description: Plan a client website after the brief is approved - sitemap, page-by-page sections, content model, keyword map and conversion paths - and write it to docs/blueprint.md. Use when the user says "plan the site", "what pages do we need", "information architecture", or right after a brief is approved.
---

# Site blueprint

Output: `docs/blueprint.md`. It is the contract between design, copy and code. Nothing gets
built that is not in it; anything added later goes into it first.

## Procedure

1. Read `docs/interview.md`, `docs/copy.md` and `docs/brief.md`. If the brief does not exist or is not approved, run `client-brief` first.
2. **Sitemap.** Flat beats deep. Every page must earn its place: it ranks for a search
   intent, converts a segment, or is legally required. Merge thin pages.
3. **Keyword map.** One primary intent per page, no two pages competing for the same one.
   Use the client's own words from the brief and the questions customers actually ask.
   If you have no search data, say so and mark the map as "intent-based, unvalidated".
4. **Page outlines.** For each page, the sections in order, each with its job in one line
   and the proof it uses. Example: `Hero — say what we do and for whom; CTA "Book a call"`.
5. **Conversion paths.** For each audience segment: entry page → proof → action. One primary
   CTA per page. Forms ask only what the first reply needs.
6. **Content model.** Repeating things (services, cases, team, posts) become collections
   with typed fields. These map 1:1 to content collections in the build (see `build-standards`).
7. **Redirect map** when replacing a live site: every old URL that has traffic or backlinks
   maps to its new URL with a 301. Pull old URLs from the sitemap and the crawl.

## Blueprint format

```markdown
# <Client> — blueprint
Based on brief v<n> · <date>

## Sitemap
/                     Home — <intent>
/servicios/<slug>     Service pages (collection: services) — "<keyword intent>"
...

## Pages
### /
Primary intent: … · Primary CTA: …
1. Hero — …
2. …

## Collections
services: title, slug, summary (≤160), body (mdx), price_from?, faq[]

## Conversion paths
- <segment>: <entry> → <proof> → <action>

## Redirects
| Old | New | Reason |
```

## Checks before handing over

- Every page in the brief's scope is in the sitemap, and nothing else is.
- No two pages share a primary intent.
- Every page has exactly one primary CTA.
- Legal pages from `eu-compliance` are listed.
