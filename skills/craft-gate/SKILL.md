---
name: craft-gate
description: Delivery gate that stops generic, template-looking or fabricated work from reaching a client - checks truth, function, access, identity, copy and performance and writes a PASS/FAIL report. Use before showing any page, design or copy to a client, before every launch, and whenever output looks "AI-made", generic, templated or "like every other site".
---

# Craft gate

Clients pay an agency for judgement. This gate is where judgement is written down.
It is a filter, not a style: it never picks colours or fonts for you (that is the brand in
`docs/brief.md`). It refuses things that make a site untrue, broken or interchangeable.

Run it on every deliverable. Write the result to `docs/gate/<yyyy-mm-dd>-<page-or-scope>.md`.
Pages and brand kits also need a `READY` from the `design-reviewer` agent.
Any FAIL blocks delivery until fixed or explicitly waived by the user in writing.

If no agent has that name, start a subagent with the instructions in `agents/design-reviewer.md` of the plugin folder (two levels above this skill).

## The rules

Rule IDs are stable so reports and reviews can cite them.

### Truth: never ship what is not real (FAIL)
- **SG-01** No number, ranking, award, certification or result the client has not provided
  with a source. "500+ happy clients", "#1 in Valencia", "ISO 27001" need proof or go.
- **SG-02** No invented testimonials, reviews, logos, team members or case studies. Missing
  content is marked `[CLIENT: supply 3 reviews]` and listed in the handoff, not faked.
- **SG-03** No stock "people smiling at laptops" presented as the client's team or customers.
- **SG-04** Prices, hours, addresses and legal details come from the brief or the client.

### Function: everything that looks clickable works (FAIL)
- **SG-05** No link to a missing page or section, no `href="#"`, no button without an action.
- **SG-06** Forms submit, validate server-side, show success and error states, and the
  message reaches a real inbox. Test it; do not assume it.
- **SG-07** Interactive parts have loading, empty and error states where data can be slow or absent.
- **SG-08** Works at 360 px wide with no horizontal scroll; tap targets ≥ 44×44 px.

### Access (FAIL)
- **SG-09** Text contrast WCAG AA: 4.5:1 body, 3:1 large text and UI. Check text on images.
- **SG-10** Fully usable by keyboard, with a visible focus style. `outline: none` needs a replacement.
- **SG-11** Native elements (`<a href>`, `<button>`, `<label>`), meaningful `alt`, one `<h1>`,
  ordered headings, `lang` set. Motion respects `prefers-reduced-motion`.

### Identity: it must not survive a logo swap (needs a written reason to keep)
- **SG-12** If you replaced the logo and name with a competitor's, would the page still work
  unchanged? Then it has no identity. Find one motif from the brand (a shape, a photograph
  style, a typographic habit, a colour use) and use it on purpose.
- **SG-13** No template section sequence by reflex: hero → logo bar → three feature cards →
  "How it works" in three steps → three pricing columns → FAQ. Each section exists because the
  blueprint says so.
- **SG-14** Restrained palette: brand colours plus one accent. Gradients, glows, glass and
  shadows only where they mean something, and you can say what.
- **SG-15** Icons and illustrations: from the brand or chosen for the brand. No default icon
  set sprinkled as decoration, no generic 3D blobs or sparkles meaning "AI".
- **SG-16** Every major visual decision has a one-line reason in the gate report.

### Copy (WARN, FAIL when it misleads)
- **SG-17** No stock phrases: seamless, cutting-edge, next level, elevate, empower, world-class;
  soluciones integrales, de vanguardia, siguiente nivel, experiencia única. Say the concrete thing.
- **SG-18** Calls to action say what happens next: "Reserva tu primera sesión", not "Saber más";
  "See pricing", not "Learn more".
- **SG-19** The client's language and voice, from the brief. Spanish copy is written in Spanish,
  not translated from English. Spain Spanish unless the brief says otherwise.
- **SG-20** Few long dashes, no rhetorical triplets everywhere, no "In today's fast-paced world".

### Performance (FAIL above budget)
- **SG-21** Meets the budget in `build-standards` on the slowest important page.

## Automated part

`shiprage scan <url> --crawl` covers SG-05 (broken pages), SG-11 (partly), SG-17, SG-18,
SG-20, placeholders and most of SG-21. Run it first; then review the rest by looking at
the page at 360 px and 1440 px and by using it with the keyboard.

## Report format

```markdown
# Craft gate: <scope> · <date>
Result: PASS | FAIL (<n> blocking)
Scan: shiprage <version>, score <n>/100, report docs/gate/<file>-scan.md

| Rule | Result | Evidence or reason |
|---|---|---|
| SG-01 | PASS | All figures from brief §Proof |
| SG-06 | FAIL | Contact form returns 500 on submit (tested 12:04) |
| SG-12 | PASS | Motif: hand-drawn underline from the logo on key words |

## Fixes required
1. …
```

Evidence means something checked, not something believed: a URL, a screenshot path, a test
result, a source in the brief.
