---
name: design-import
description: Build a client website from a design made in Figma or Framer - read frames, tokens and components, map them to the build standards, rebuild pixel-faithful and faster, and prove it with a before/after scan. Use when the user shares a figma.com or Framer link, says "I designed it in Figma/Framer", "convert my Framer site", "turn this Figma into code", or wants to design visually and have Claude build it.
---

# Design import

Some people want to design visually and have the site built properly. This skill takes a
Figma file or a Framer site and produces a site that follows `build-standards`: same design,
real HTML, near-zero JavaScript, multilingual-ready, and checked by the scan engine.

The design is the source of truth for look and layout. The brief and the craft gate still
apply to content: a beautiful frame with "John Doe, CEO" in it still fails SG-02.

## From Figma

**Setup (once).** Connect Figma's MCP server so Claude can read designs. Figma documents the
current options (remote server or the desktop app's Dev Mode server); the remote one is added
with:

```bash
claude mcp add --transport http figma https://mcp.figma.com/mcp
```

Then authenticate when Claude Code prompts. Ask the designer to share the file with view access.

**Procedure.**
1. Get the page list and the frames for each breakpoint (desktop, tablet, mobile). If only
   desktop exists, say so and propose the mobile behaviour before building.
2. **Tokens first.** Read variables and styles: colours, type scale, spacing, radii, shadows.
   Write them to `src/styles/global.css` under `@theme`. Name tokens by role
   (`--color-ink`, `--color-accent`), keeping the Figma name in a comment.
3. **Fonts and icons.** Identify the families and the icon set used. Self-host the fonts per
   `build-standards`; render the same icons as inline SVG. Flag fonts whose licence does not
   allow web use.
4. **Components.** Map each Figma component (and its variants) to one Astro component with
   props matching the variants. Auto layout maps to flex or grid with the same gaps.
5. **Pages.** Build each frame from components. Compare against a screenshot of the frame at
   the same width; fix differences larger than a few pixels in position or size.
6. **Content.** Replace lorem ipsum and sample people with content from the brief or
   `[CLIENT: …]` markers. Never ship design placeholder content.
7. Hand off to `craft-gate`.

## From Framer

Framer publishes sites but its code is not meant to be exported, so the site is rebuilt.

1. **Scan the original first** so you can show the improvement later:
   `shiprage scan <framer-url> --crawl -o docs/import/before.md`
2. Read each page's published HTML and take screenshots at 390 px and 1440 px. Extract colours,
   type, spacing and section structure. Download only assets the client owns (their images and
   logo) and re-export them as AVIF/WebP.
3. Rebuild section by section with Astro components. Replace Framer interactions with CSS
   (scroll-driven animations, view transitions) following `motion-direction`; use an island
   only when an interaction truly needs JavaScript.
4. Recreate the URL structure, or add 301 redirects for every changed URL.
5. **Scan the rebuild** on its preview URL with the same options and write a comparison table
   (score, page weight, number of scripts, third-party hosts) to `docs/import/comparison.md`.
   This table is often what convinces the client.

## Rules

- Only import designs the user or their client owns or has the right to use. Do not rebuild
  someone else's site.
- Keep the design. Improve only what the craft gate or the budget requires (contrast, tap
  targets, missing states, heavy media), and list every such change with its reason.
- Multilingual: if the design has one language and the brief needs more, check that layouts
  survive longer text before building every page.
