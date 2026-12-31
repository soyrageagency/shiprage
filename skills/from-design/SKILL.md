---
name: from-design
description: Build the site from a Figma file or a Framer site, then prove it is faster with a before/after scan
argument-hint: <figma.com or Framer URL>
---

Build a website from this design: what the user wrote with this request.

Use the `design-import` skill.

- Figma link: check that a Figma MCP server is connected (look for Figma tools). If not, give
  the user the one-line setup from the skill and wait.
- Framer link: scan it first with `shiprage scan <url> --crawl -o docs/import/before.md`.

If there is no `docs/brief.md`, ask the three questions that matter most for the build
(languages, who supplies content, contact or booking method), each with a default.

Then follow the skill's procedure, show progress page by page, run `/shiprage:gate` at the end,
and for Framer imports show the before/after comparison table. Reply in the user's language.
