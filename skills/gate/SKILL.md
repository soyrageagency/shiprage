---
name: gate
description: Run the craft gate on a page or the whole site before showing it to a client - truth, function, access, identity, copy, performance
argument-hint: [preview URL or page path]
---

Run the delivery gate on: what the user named (if nothing, the whole project and its preview URL from
`docs/decisions.md` or the dev server).

1. Run `shiprage scan <url> --crawl --json -o docs/gate/<date>-scan.json` (see `/shiprage:scan`
   if the engine is missing).
2. Delegate the review to the `craft-reviewer` agent with the scan file, `docs/brief.md` and
   `docs/blueprint.md`. Ask it for the full SG-01 to SG-21 table with evidence.
3. Write the report to `docs/gate/<date>-<scope>.md` using the format in the `craft-gate` skill.
4. Reply with PASS or FAIL, the blocking items, and offer to fix them now.

If no agent has that name, start a subagent with the instructions in `agents/craft-reviewer.md` of the plugin folder (two levels above this skill).
