---
description: See every client, resume one, or work on several in parallel with one agent each
argument-hint: [client names and what to do with them]
---

Studio request: $ARGUMENTS

Follow the `studio` skill.

- No arguments: run `shiprage client list` and say, for each client, the next step and who it is
  waiting for.
- One client: load its memory, summarise where it stands in two lines, and continue.
- Several clients with work to do: prepare each one, then start one `client-builder` agent per
  client, at most three at once.

Never move a client to `build` without the client's approval, told to you by the user. Reply in the
user's language.
