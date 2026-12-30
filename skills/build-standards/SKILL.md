---
name: build-standards
description: Stack, project layout and performance budget for building a client marketing website - Astro static-first, zero JS by default, Tailwind CSS v4, TypeScript strict, Biome, pnpm, AVIF images, native view transitions and Speculation Rules. Use when scaffolding a client site, choosing a stack, reviewing a pull request on a client site, or when a page is slow or heavy.
---

# Build standards

Marketing sites are documents with a few interactive parts. Ship HTML and CSS; add
JavaScript only where an interaction needs it. Every rule below exists because it moves
Core Web Vitals or maintenance cost.

## Stack

| Concern | Default | Why |
|---|---|---|
| Framework | Astro, static output | Zero JS unless a component opts in (`client:visible`, `client:idle`). |
| Content | Content collections with a Zod schema (`src/content.config.ts`, `glob()` loader) | Typed content, build fails on missing fields instead of the live site. |
| Styling | Tailwind CSS v4 with tokens in `@theme` | One CSS file, no runtime, design tokens in CSS variables. |
| Language | TypeScript, `strict: true` | |
| Lint + format | Biome | One fast tool instead of ESLint + Prettier. |
| Packages | pnpm | Strict, fast, disk-efficient. Never mix lockfiles. |
| Images | `astro:assets` `<Picture formats={['avif','webp']}>` | Right size and format per device. |
| Fonts | Self-hosted variable WOFF2, subset to used scripts, `font-display: swap`, preload the one used above the fold | No third-party font requests. |
| Interactivity | Islands only where needed; prefer CSS and native elements (`<dialog>`, `<details>`, popover) | |
| Navigation | Native cross-document view transitions (`@view-transition { navigation: auto; }`) + Speculation Rules | Instant-feeling navigation with no client router. |
| Hosting | The client's VPS with Docker and Caddy (see `deploy`). Preview hosts only for demos | Fixed price, their data. |
| Backend | Only if the business needs it: PostgreSQL and Hono on the same server (see `backend`) | |

Pick something else only when the brief needs it (a web app, a shop with live stock, a
client-editable CMS) and write the reason in `docs/decisions.md`.

## Layout

```
src/
  components/      UI pieces; one component per file
  content/         collections (md/mdx/json)
  content.config.ts
  layouts/         Base.astro sets <html lang>, meta, canonical, OG, JSON-LD, speculation rules
  pages/
  styles/global.css  @import "tailwindcss"; @theme { … brand tokens … }
public/            robots.txt, llms.txt, favicons, _headers
docs/              brief.md, blueprint.md, decisions.md, handoff.md
```

Document it with `project-docs`: `shiprage map` writes `PROJECT.md` for developers and AI agents.

## Current, not remembered

Versions in your memory are old. Before adding a library, look up its current stable version and
documentation. Prefer what the browser already does (scroll-driven animations, view transitions,
`popover`, `:has()`, container queries) and check support for the visitors of this site. Every
dependency needs a reason in `PROJECT.md`.

## Performance budget

Measured on the slowest important page, mobile, 4G throttling. A pull request that breaks
the budget needs a written reason.

| Metric | Budget |
|---|---|
| LCP | ≤ 2.0 s |
| INP | ≤ 150 ms |
| CLS | ≤ 0.05 |
| JS shipped on a landing page | ≤ 50 KB gzip (0 is normal) |
| CSS | ≤ 30 KB gzip |
| Hero image | ≤ 120 KB, `fetchpriority="high"`, never `loading="lazy"` |
| Third-party script hosts | ≤ 3, all loaded after consent where they track (see `eu-compliance`) |

## Rules that catch most regressions

- Every `<img>` has `width`, `height` and `alt` (empty `alt=""` for decoration).
- Animate `transform` and `opacity` only. Respect `prefers-reduced-motion` (see `motion-direction`).
- No layout shift from fonts: match fallback metrics (`size-adjust`) or preload the face.
- One `<h1>` per page, headings in order, landmarks (`header`, `nav`, `main`, `footer`).
- Forms post to an endpoint that validates server-side and rate-limits; never trust the client.
- Secrets live in environment variables. The `guard` hook blocks keys written into files.

## Several languages

Most small businesses serve customers in more than one language. Plan it from day one:

- Astro i18n routing with a prefix per locale (`/es/`, `/en/`, `/fr/`) or the default locale
  unprefixed. One content collection entry per locale, linked by a shared `translationKey`.
- Every page outputs `hreflang` alternates for all locales plus `x-default`, and `<html lang>`.
- Translations are written or reviewed by a fluent speaker; machine output is a draft and is
  marked `[REVIEW: language]` until approved.
- A language switcher that keeps the visitor on the same page in the other language, labelled
  with the language's own name ("Español", "Français"), never flags.
- Right-to-left languages: `dir="rtl"` and logical CSS properties everywhere.
- Dates, prices and phone numbers formatted with `Intl` for the locale.

## Speculation Rules snippet

Put it in the base layout. It prerenders same-origin links on hover in Chromium browsers and
is ignored elsewhere.

```html
<script type="speculationrules">
{ "prerender": [{ "where": { "href_matches": "/*" }, "eagerness": "moderate" }] }
</script>
```

Exclude logout, cart and anything with side effects using a `"not"` condition.

## Verify

Run `shiprage scan <preview-url> --crawl` on every preview deploy. The `launch-gate`
skill defines the pass threshold.
