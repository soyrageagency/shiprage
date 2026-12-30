---
name: project-docs
description: Write and maintain PROJECT.md, the technical explanation of a client project for developers and AI agents - what it is, stack, folders, data flow, design system, decisions and rules. Use after scaffolding a site, before a handoff, when a project has no documentation, when the user asks to "document the project", "explica la estructura", or after changing folders, scripts or dependencies.
---

# Project documentation

One document lets a developer who has never seen the project, or an AI in a new session, change
it safely in ten minutes.

```bash
shiprage map            # creates or refreshes PROJECT.md, AGENTS.md and CLAUDE.md
shiprage map --check    # fails if it is stale or unfinished; use it in CI
shiprage map --log "New price list"            # notes a change in CHANGELOG.md, with today's date
shiprage map --pdf technical.pdf --lang es     # the technical document the client keeps
```

The engine writes the stack, commands and folders, and keeps every description already written.
You write what a machine cannot read from the files.

## What to write

- **What this is**: the business, the visitor, the one action. Three sentences.
- **Each library, command and folder**: what it is *for here*, not what it is. "Moves the staple
  with the scroll, only on the home page" helps; "animation library" does not.
- **How it works**: follow one page from content file to HTML, and one form from click to inbox.
- **Design system**: where the tokens are, the typefaces and their licence, the easing curve, the
  one idea and how it must behave.
- **Decisions**: date, decision, reason, what was rejected. Add a row whenever someone could ask
  "why is this like this?".
- **Rules for changes**: what needs permission, the budget, the checks to run.
- **Common tasks**: exact steps and paths for the five things people will really do.

## The technical document

`--pdf` joins `PROJECT.md`, `docs/security.md` and `docs/operations.md` in a designed PDF, in the colours and
with the logo of `brand/brand.json`. The engine draws what it can read from the project: the servers from the
compose file, the tables and the personal data from the `.sql` files, the routes with the comment above each
one, the names of the settings, the tests, and the history from `CHANGELOG.md`. The cover shows the
date it began, the last edit and the version.

You provide the rest, in the client's language (`--lang`: en, es, fr, de, it, pt):

- **`CHANGELOG.md`**: `## 1.2.0 - 2026-12-30` and a list. Write what changed for the client, not the names of the
  files. Real dates: the first entry is the day the project began. After each change, `--log`.
- **`docs/security.md`**: `skills/backend/references/security.md`. The last column of the table says how each
  measure was checked, or starts with "Pending". The PDF counts both. Never write a check that was not made.
- **`docs/operations.md`**: calendar of tasks and who does each, copies and how to restore one, who owns every
  access, what it costs, licences, and the words a client may not know.
- **An icon per section**, in a comment that GitHub hides, below the title: `<!-- icon: backup -->`. Names:
  about, alarm, backup, book, calendar, check, code, cost, database, decision, design, flow, folder, globe,
  history, key, licence, link, mail, monitor, open, page, person, phone, route, rules, server, settings,
  shield, stack, tasks, terminal, test, update.

Five looks, with the client's logo, colours and typefaces. Choose the one that fits the client and save it as
`"document"` in `brand.json`: `poster` (large colour), `magazine` (big headlines), `blueprint` (technical
drawing), `index` (titles in the margin), `folder` (tabs and cards). Do not give two clients in a row the same one.
A typeface that is not installed needs its `files` in `brand.json`.

Open the PDF and look at every page before sending it. Every page carries the NowRage mark and the last one says
how to contact NowRage: tell the user.

## In the code

Names explain what; comments explain why. One component per file, no dead code, no commented-out
code, no comment that repeats the line below it. A folder with a rule of its own gets a short
`README.md`.

## Checks

- Follow your own steps once, literally. Fix what fails.
- `shiprage map --check` passes.
- No passwords, keys, private addresses or personal data.

## The build record

The generated block ends with a `Build record`: a short code with the tool and its author
(shiprage by NowRage), version, project name and date. `shiprage map --verify` reads it. It holds
nothing else and sends nothing. The console signature of the site is separate: see `studio`. Tell the
user both are there, above all if the client requires unbranded work.
