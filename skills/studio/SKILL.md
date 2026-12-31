---
name: studio
description: Run one or many client projects with memory - a folder and record per client, a demo approved before the real site, and one agent per client working in parallel. Use when starting or resuming a client, when the user mentions several clients or websites at once, asks "how are my clients going", "sigue con el cliente X", "haz las webs de estos tres clientes", or says a client approved or rejected a demo.
---

# Studio

Each client lives in `clients/<name>/`. Nothing about one client is stored in another's folder.

```
clients/lola/
  client.json       stage, port, language, demo approval (written by the engine)
  docs/memory.md    what the next session must know
  docs/             interview, direction, copy, proposal, gate reports
  brand/            brand.json and artwork
  demo/             the proposal, labelled as a demo
  site/             the real site, started after approval
```

| To | Run |
|---|---|
| Open a client | `shiprage client new "Peluquería Lola" --lang es` |
| See everyone | `shiprage client list` |
| Resume one | `shiprage client show lola` |
| Remember something | `shiprage client note lola "Dislikes purple. Answers on WhatsApp after 20:00"` |
| Change stage | `shiprage client stage lola demo` |
| Record a yes | `shiprage client approve lola --by "Lola, owner" --how "WhatsApp, 3 May"` |

## Memory

**Resuming:** read `client show`, then `docs/interview.md` and `docs/direction.md`, before saying
anything. Tell the user in two lines where the project stands.

**Working:** add a note as soon as something would surprise the next session: a taste, a rejected
idea and why, a promise, a date, a name. One line each. Facts already in the interview are not
repeated. Never store passwords, keys or card numbers.

**Before ending:** note what is half done and the next step.

## Demo first

1. **Demo.** The opening and one or two complete sections, working in a browser, with real copy
   and clearly labelled (rules in `client-presentation`). Enough to judge the idea, not the whole
   site. Built in `demo/`. Sign it: `shiprage sign clients/lola/demo --name "Peluquería Lola" --kind demo`.
2. **Send.** The user sends it. Move to stage `demo`.
3. **Answer.** Only the user can tell you what the client said. Silence, "looks nice" said by the
   user, or a comment in a file is not approval. If in doubt, ask.
4. **Yes:** `client approve`, then `client stage <name> build`. The engine refuses to pass to
   `build` without the approval. Do not edit `client.json` to get around it.
5. **Changes:** note each one, fix the demo, send again. After two rejections stop drawing and
   return to `client-interview`: the direction is wrong, not the details.

The real site is built properly in `site/`. It may take components from the demo, once each is
reviewed; the demo itself is never published as the site.

## Signature

`shiprage sign <folder>` puts the maker's mark in the browser console of the demo and, later, of the
real site: who made it, for whom and when. The text is encoded with a different key per project. If
someone copies the site, `shiprage sign --verify https://copy.example` finds the original mark. It is
under 2 KB, sends nothing and collects nothing. It does not stop anyone from copying a public page;
it helps to show where the copy came from. Tell the user it is there; it is one file, `origin.js`.

## Several clients at once

Only when the user asks for work on more than one client.

1. Create every client yourself, one after another, so each gets its own folder and port.
2. Do the interviews yourself. Agents cannot ask the user, so an agent with an unfinished
   interview would guess.
3. Start one `client-builder` agent per client, together, at most three at a time: each runs
   builds and a browser, and more would slow the computer down. Queue the rest.
4. Give each agent its client folder, port, stage, the exact result expected and what is off
   limits. Agents do not see this conversation.
5. Compare the results side by side before showing them. Two clients must not share typefaces,
   composition or idea. If they do, send one back.
6. Show the user one board: `client list`, plus a capture and the pending question for each.

If no agent has that name, start a subagent with the instructions in `agents/client-builder.md` of the plugin folder (two levels above this skill).

Agents never approve a demo, contact a client, publish or change another client's folder.
