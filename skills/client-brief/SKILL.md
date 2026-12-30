---
name: client-brief
description: Turn a client conversation, email thread or rough notes into a written project brief before any design or code. Use when starting a new client website, when the user pastes call notes or a client email, or when scope is unclear ("the client wants a new website", "here are my notes from the call").
---

# Client brief

A website project fails at the brief more often than at the code. This skill produces
`docs/brief.md`: one page the client can sign off and every later step can point to.

If `docs/interview.md` exists, the brief is its one-page summary: take the decisions from there and ask
nothing twice. If the goal, the visitor or the proof are still vague, run `client-interview` first.

## Inputs

Whatever the user has: call notes, an email thread, the current site URL, a competitor list,
a voice memo transcript. Do not ask for a form to be filled in. Extract first, ask second.

## Procedure

1. **Extract** everything already answered from the input into the template below.
2. **Look before asking.** If there is a current site, run `shiprage scan <url> --crawl --max-pages 30`
   (see the `launch-gate` skill for install) and read the existing pages. Pages, services,
   tone, legal pages and analytics are usually all there.
3. **List the gaps** that change scope or price. Ask them in one message, at most seven,
   each with a sensible default the client can accept with "yes". Typical gaps: number of
   languages, who writes the copy, online bookings, payments or staff panel (`backend`), content migration, deadline driver.
4. **Write `docs/brief.md`** with the template. Mark assumptions with `Assumption:` so the
   client sees them.
5. **Stop.** Show the brief and wait for approval before `site-blueprint`.

## Template

```markdown
# <Client> — website brief
Status: draft for approval · <date>

## Goal
One sentence: what changes for the business when this site is live. Measurable if possible
("40 booking requests a month from organic search", not "more visibility").

## Audience
Who visits, what they are trying to do, what makes them leave. Two or three segments max.

## Offer and proof
Services or products in priority order. Proof available: reviews, cases, numbers, logos.
Only real proof; never invent figures or testimonials.

## Scope
- Pages: <list with one line each>
- Languages: <es, en…> (hreflang required if more than one)
- Features: contact form / bookings / payments / blog / client area
- Content: who writes copy, who supplies photos, what migrates from the old site
- Out of scope: <explicit list>

## Brand
Logo files, colours (hex), typefaces, tone in three adjectives, sites they like and why.

## Technical
Domain and DNS owner, hosting preference, email provider, analytics, integrations (CRM,
calendar, payments), legal pages required (see `eu-compliance`).

## Success and timeline
Launch date and what drives it. Who approves. How we measure after 30 and 90 days.

## Assumptions
- Assumption: …
```

## Quality bar

- Plain sentences. No marketing filler ("cutting-edge", "seamless", "elevate").
- Every scope line is something you could estimate in hours.
- If the goal cannot be measured, say so in the brief rather than inventing a metric.
