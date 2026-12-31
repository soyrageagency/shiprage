---
name: handoff
description: Hand a finished website over to the client - access inventory, how to edit content, what is monitored, open items, and a maintenance offer - written to docs/handoff.md. Use when a project is launched, when the user says "handoff", "deliver to the client", "write the documentation for the client", or when a client relationship ends.
---

# Handoff

The client should be able to run their site without calling you, and want to call you anyway.
Write `docs/handoff.md` in the client's language, for a non-technical reader.

## Before writing

Read `docs/brief.md`, `docs/blueprint.md`, `docs/decisions.md` and the latest reports in `docs/gate/`. Collect every
`[CLIENT: …]` and `[REVIEW: …]` marker left in the code into "Open items". Scan the live site again and attach the
result. At the end, show the user the sections that need them: prices, maintenance offer, who owns each access.

## Contents

1. **What you have.** One paragraph: the site, the main pages, what it is built to do (from
   the brief's goal), launch scores from the last scan.
2. **Who owns what.** Domain registrar, DNS, hosting, email, analytics, repository, form
   inbox. For each: account owner, where it is, renewal date. The client must own the domain
   and the analytics property. **Never write passwords in this document**; list where access
   lives (the client's password manager) and who has it.
3. **Edit content.** Step by step for the things they will actually change: a service, a
   price, a photo, opening hours, a blog post. Screenshots or a short screen recording.
4. **What not to touch.** Files, settings or integrations that break things, and why.
5. **What is monitored.** Uptime checks, form endpoint, certificate renewal, who gets alerts.
6. **Open items.** Everything marked `[CLIENT: …]` during the build, missing content,
   deferred features, known issues, with an owner for each.
7. **Legal reminder.** Legal texts were provided as templates or by their adviser; the agency
   does not give legal advice (see `eu-compliance`).
8. **Next 90 days.** What to measure (from the brief's success section), when to review.
9. **Maintenance.** If the agency offers a plan, describe it plainly: what is included
   (updates, monitoring, monthly scan report, small changes), response time, price, how to start.

## Before sending

- Run `shiprage map --check` on the site: the developer documentation in `PROJECT.md` must be complete.
- Run `shiprage scan <live-url> --crawl -o docs/handoff-scan.md` and attach it.
- Re-read as the client: every acronym explained or removed, every step testable.
- Confirm the client can log in to everything listed under "Who owns what".
