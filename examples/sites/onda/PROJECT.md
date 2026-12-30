# Onda

## What this is

Demo website of Onda, a **fictional** hair salon. It is one of the examples of shiprage. The visitor wants to
know whether this salon understands their kind of hair and what it costs. One action: book a chair.

<!-- shiprage:map -->
## Stack

| Library | Used for |
|---|---|
| `@fontsource-variable/ysabeau ^6.0.1` | The only typeface, self-hosted |
| `astro ^7.5.3` | Builds the page to plain HTML; no framework reaches the browser |
| `@astrojs/check ^0.9.12` | Type check of `.astro` files during the build |
| `@biomejs/biome ^2.6.12` | Lint and format |
| `typescript ^6.0.3` | Types for the three scripts |

## Commands

| Command | What it does |
|---|---|
| `pnpm build` | Checks types and writes the site to `dist/` |
| `pnpm dev` | Local server with live reload |
| `pnpm lint` | Biome over `src/` |
| `pnpm preview` | Serves `dist/` |

## Structure

| Folder | Contents |
|---|---|
| `public/` | Files copied as they are: favicon |
| `public/hair/` | The hair of the opening: 49 WebP frames from straight to curly |
| `public/hair/d/` | Frames of 1600 × 1000 for wide screens (4.1 MB) |
| `public/hair/m/` | Frames of 780 × 900, staged for a phone (2.8 MB) |
| `src/` | Everything that is written by hand |
| `src/assets/` | Logo and the photograph of the colour chart |
| `src/components/` | One file per section. `Header` sits inside `Opening` |
| `src/data/` | `salon.ts`: services, prices, people, colours and hours |
| `src/layouts/` | `Base.astro`: head, metadata and signature |
| `src/pages/` | One page |
| `src/scripts/` | `hair.ts` moves the hair, `booking.ts` the form, `diary.ts` simulates the server. `origin.js` is the signature, made by `shiprage sign` |
| `src/styles/` | `global.css`: tokens, base styles and the button |

Build record: `d3493cc1-3bae28a0-06563a8b-004012c1-6de655d2-4409e1e9-5d8feebb-6e74a8e7-54f2ce1e-5507c91d-69ac8329-e46ce476-c085ebd8-4ef2cc`
<!-- /shiprage:map -->

## How it works

Astro writes one HTML page from `src/data/salon.ts`. Without JavaScript the page shows the straight hair, every
price and the colours; only booking needs it.

`hair.ts` ties the scroll and the range control together: moving one moves the other. Files stay
compressed and ten pictures at most are decoded. When the kind of hair changes it sends the event `fall`, and
the price list shows that hair. With reduced motion nothing is pinned and the control still works.

`booking.ts` draws the diary and `diary.ts` answers like the API in `templates/booking`. Nothing is sent or
stored. On purpose, Ada's first free time from 15:00 is always taken by somebody else once, to show that case.
For a real salon, replace `diary.ts` with calls to that API.

## Design system

- **The idea**: hair falls its own way. The visitor finds theirs with a control whose rail is one hair, and the
  rest of the page answers for that hair.
- **Five hairs** of the logo return as the rings beside the prices and as the chairs already taken.
- **Copper** is for what the visitor chose or is about to do. The footer is the only surface painted with it.
- **Type**: Ysabeau alone, light at large sizes.
- **Colour, spacing, easing**: variables at the top of `src/styles/global.css`.

## Decisions

| Date | Decision | Reason | Rejected |
|---|---|---|---|
| 2026-12-30 | Hair rendered in Blender and played as pictures | Real strands and light, no WebGL context for iOS to kill | Three.js |
| 2026-12-30 | A simulated diary with the answers of the real API | The example has no server, and every state can be tried | A contact form |
| 2026-12-30 | People are columns on a phone and rows on a wide screen | A day is read downwards on a narrow screen | Shrinking the wide diary |

## Rules for changes

- Prices, times and names live only in `src/data/salon.ts`.
- `frame` in that file must match the film: 0 straight, 24 wavy, 48 curly.
- Keep the page without WebGL and under 100 MB of canvas memory: `shiprage phone <url>`.
- Finish with `pnpm lint && pnpm build`, and try the page with the keyboard and with reduced motion.

## Common tasks

- **Change a price, a service or the hours**: `src/data/salon.ts`. The list, the form and the footer follow.
- **Add a colour**: the photograph has six; a seventh needs a new render.
- **Publish**: `pnpm build` and upload `dist/`. For a subfolder, set `BASE_PATH`.
