# grapa

## What this is

Demo website of grapa, a **fictional** product that joins the apps a small business already uses. It is one
of the examples of shiprage. The visitor runs a clinic, a workshop or a shop and copies the same name
into three programs every day. One action: try a recipe.

<!-- shiprage:map -->
## Stack

| Library | Used for |
|---|---|
| `@fontsource-variable/special-gothic ^6.0.0` | Interface and text typeface, self-hosted |
| `@fontsource/hedvig-letters-serif ^6.0.0` | Headline typeface, self-hosted |
| `astro ^7.5.4` | Builds the page to plain HTML; no framework reaches the browser |
| `@astrojs/check ^0.9.12` | Type check of `.astro` files during the build |
| `@biomejs/biome ^2.6.12` | Lint and format |
| `typescript ^6.0.3` | Types for the two scripts |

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
| `public/film/` | The opening: 100 WebP frames for wide screens (2.2 MB) and 100 for tall ones (1.4 MB) |
| `public/film/d/` | Frames of 1600 × 1000 |
| `public/film/m/` | Frames of 640 × 1388, staged for a phone |
| `public/film/t/` | Frames of 960 × 1280, staged for a tablet held upright |
| `src/` | Everything that is written by hand. `brand.ts` holds the logo and icons as paths |
| `src/components/` | One file per section. The phone menu is in `Header` |
| `src/layouts/` | `Base.astro`: head, metadata, fonts and signature |
| `src/pages/` | One page |
| `src/scripts/` | `stage.ts` drives the opening, `recipe.ts` the sentence. `origin.js` is the signature, made by `shiprage sign` |
| `src/styles/` | `global.css`: tokens, base styles and the button |

Build record: `d3493cc1-3bae28a0-06563a8b-004012c1-6de655d2-4409e1e9-5d8feebb-6e74a8e7-54f2ce1e-5d1bcc0c-74e2812b-e077f875-df9be833-bb942e5c`
<!-- /shiprage:map -->

## How it works

Astro writes one HTML page. Everything can be read without JavaScript: the opening is then a normal
section with three photographs, one after another. The same happens with reduced motion or data saving.

`stage.ts` adds the class `live` to the opening, which makes it 480 svh tall with a pinned canvas. The film
has 100 frames in `public/film/`: `d` for wide screens, `m` for phones and `t` for upright
tablets. Each is another staging, not a crop. The files are kept compressed and only 12 pictures are decoded at a time (43 MB on a phone).
`PACE` says which frame belongs to each point of the scroll.

`recipe.ts` reads the three selects and plays a run with sample data. Nothing is sent: there is no
backend, no cookies and no analytics.

## Design system

- **The idea**: a steel staple joins paper. 3D is used only in the opening; from there on everything is flat
  paper: a sentence marked with a highlighter, three slips that get stapled, a log on perforated roll.
- **Lemon** is the highlighter: the datum that travels and the words that can be changed.
- **Type**: Hedvig Letters Serif for headlines, Special Gothic for the rest.
- **Colour, spacing, easing**: variables at the top of `src/styles/global.css`.

## Decisions

| Date | Decision | Reason | Rejected |
|---|---|---|---|
| 2026-12-29 | Static Astro, no UI framework | Two small scripts do not justify a runtime | React |
| 2026-12-29 | Plain CSS with variables in each component | One page and few repeated parts; the styles sit beside their markup | Tailwind |
| 2026-12-29 | Film rendered in Blender, played as pictures | Real steel and paper, no WebGL context for iOS to kill | Three.js |
| 2026-12-30 | New opening and sections | The first version, text beside interface cards, could belong to any product | Pinned HTML cards |
| 2026-12-30 | English | The examples are for visitors from any country | Spanish |
| 2026-12-30 | The film cuts from the staple to the papers | The frames between them left the screen dark and empty | Letting them play |
| 2026-12-30 | 3D only in the opening | The rest must be quick to read and to change | Rendered footer |

## Rules for changes

- Sample data tells one story: same day, room, price and times in the diary, the invoice, the chat,
  the recipe and the log. Change it everywhere or nowhere.
- The papers in the film are pictures. A change in their text means rendering again: change the sample data
  only with a reason.
- Keep the page without WebGL and under 100 MB of canvas memory: `shiprage phone <url>`.
- Finish with `pnpm lint && pnpm build`, and read the page with reduced motion.

## Common tasks

- **Change a text**: it is in the component of its section.
- **Add a recipe option**: add it to `slots` in `src/components/Recipe.astro`, with the icon and the result
  its run shows.
- **Render the film again**: it is made with `studio/` of the shiprage repository.
- **Publish**: `pnpm build` and upload `dist/`. For a subfolder, set `base` in `astro.config.mjs`.
