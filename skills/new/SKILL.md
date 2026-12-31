---
name: new
description: Start a client website - interview, words, direction and a demo; the real site after the client approves
argument-hint: [client name, notes, or current site URL]
---

Start a client website. Input from the user: what the user wrote with this request.

Work in this order. Stop for the user's answer where it says **stop**.

1. **Open.** `shiprage client new "<name>" --lang <language>` (`studio` skill). Every file below goes
   in that client's folder. If the client exists, resume it instead.
2. **Interview.** `client-interview`, starting from the notes or the current site. **Stop** for the
   answers. Include the functions this trade needs (`references/trades.md`): bookings, orders, client area.
3. **Brief.** `client-brief` from the interview, with `client-proposal` if they need a quote. **Stop.**
4. **Words and direction.** The headline spine from `site-copy`, and three directions from
   `design-direction`. For an editorial or award-level result, study references with
   `art-direction`. **Stop** for the choice.
5. **Demo.** The opening and one or two complete sections, working and labelled. Check it with
   `craft-gate`, wrap it with `client-presentation`, move to stage `demo`. **Stop**: the user sends it.
6. **After the client's yes**, recorded with `shiprage client approve`: `site-blueprint`, then the
   real site with `build-standards`, `seo-ai-search`, `eu-compliance` and `motion-direction`, using
   pnpm. If they approved bookings, a shop or a panel, `backend`. Production goes to a VPS (`deploy`).
   Document it with `project-docs`, security plan included.
7. **Finish.** `/shiprage:gate`, `/shiprage:launch`, `/shiprage:handoff`.

Do not invent content: unknown copy and assets get `[CLIENT: …]` markers. Save what the next
session must know with `shiprage client note`. Reply in the user's language.
