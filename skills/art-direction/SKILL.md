---
name: art-direction
description: Direct an editorial, award-level website - study real reference sites with the engine, extract their proportions, set one ownable idea, typographic contrast, composition and motion, prove it in a working opening, and reject poster-like or template-like results. Use when the user wants something "Awwwards", "editorial", "premium", "wow", "de impacto", "like Stripe or Prada", shares reference sites, or says a design looks unprofessional, generic, flat or AI-made.
---

# Art direction

`design-direction` chooses a direction for an ordinary project. This skill goes further: the
result has to stand beside work people save.

## 1. Study before drawing

Ask for two or three sites the client envies. Add one from a different trade. Then:

```bash
shiprage study stripe.com/en-es landonorris.com -o docs/references
```

It opens each site, scrolls it, and writes `docs/references/study.md` with the type scale, colour
shares, corners, easing, page weight and a contact sheet per site. **Open the contact sheets and
look at them.** The numbers explain the picture; they do not replace it.

For each reference write three lines in `docs/direction.md`: what makes it work, the rule you
take, and what you leave out. Take rules, never layouts, artwork, text or logos. If a site refuses
automated browsers, ask the user for screenshots.

Measurements from well-known sites are in `references/measured.md`.
Before choosing composition, transitions, hover or a loader, read `references/award-patterns.md`.

## 2. One idea

One sentence, from the interview, that only this client could use, and that can move the page
forward: something that opens, joins, fills, travels or changes as the visitor advances. A driver's
helmets. A can that opens. A ribbon that leads from one section to the next.

If it is only a background, it is decoration. Find another.

## 3. Content is the design

The common failure is a **poster**: a giant headline, one effect and three sentences. It looks
good in one frame and unprofessional in use. Before drawing, list the real material for each
section: product screens, photographs, objects, tables, prices, names, dates.

- Every screen shows something the client owns.
- Product screens are built in HTML with believable data and complete states, labelled as an
  example. No grey boxes.
- With no material, reduce the number of sections or brief a photo session. Do not fill with effects.

## 4. Type

- **Two voices.** One with character for headlines, one quiet for reading. A monospace only when
  there is data.
- **Contrast of size**: text at 14 to 18 px beside headlines of 48 to 110 px. Software sits at the
  low end, culture and sport at the high end.
- Headlines: leading 0.85 to 1.1, tracking 0 to −0.03 em, measured per typeface.
- **Do not repeat yourself.** Check the typefaces of the last projects and choose others. Compare
  five candidates by setting the real headline in each; look, then pick. Options in
  `references/type.md`.

## 5. Composition

- A 12-column grid with one side margin, and a reason each time something breaks it.
- Alternate dense and quiet. Two consecutive sections never share a layout.
- Three or four colours. The accent covers very little: actions and one detail.
- Backgrounds change between chapters gradually, tied to the scroll. A section can also be a **set**: a
  large solid shape rising from its lower edge, a cropped object, brand marks along the margins. Not every
  one, and never a flat colour by default. Options and code in `references/section-sets.md`.
- Finish the edges: captions, dates, counters, corner marks, hover and focus states, the footer,
  the 404 page. Each must be true and useful.

### Leave the template

These layouts are finished before they start, because everybody has seen them: text left and
interface cards right; three columns of icons; a dark section with one large sentence; alternating
image and text; a bento grid. Use one only with a reason you can write down.

Start from the image instead. What does this client have that can fill the whole screen: a material, a
tool, a place, a gesture? Photograph it or build it (`studio`), from closer than anyone expects, and
let the text live inside the picture: under the arch, on the empty paper, in the shadow. A product
interface can be a real object too, printed, projected or worn by use.

**Stage the phone separately.** Its frame is tall, so it needs another camera, another arrangement of the
same objects and its own line breaks. Never the desktop picture cropped or made smaller.

## 6. Motion

One easing curve for the whole site, declared once. Controls 0.15 to 0.5 s, entrances 0.6 to 0.9 s.
The idea moves with the scroll; the rest stays still. Build it with `scroll-experience`,
which keeps it from crashing iPhones, and `motion-direction` for reduced motion.

## 7. Components

Borrow behaviour, redraw the look with the site's tokens. Check the licence of each source, listed
in `references/components.md`. A component that keeps its original style is a foreign body.

## 8. Prove it, then build

1. **Opening, working in the browser**, with real copy and motion, at 1440 and 390 px. Not a mockup.
2. Run `shiprage shot`, look at it, and compare it with the reference contact sheets side by side.
3. Fix it until you would show it next to them.
4. Send it to the `design-reviewer` agent, which did not build it. Fix every blocker and visible
   problem, and ask it to look again. Two rounds at least; it ends when the verdict is `READY`.
5. Show the user and wait.
6. Build the remaining sections, with a review after each one. Run `shiprage study localhost:4321 -o docs/self-study` and check
   that the site follows its own rules: families, sizes, one easing, colour shares, weight.

If no agent has that name, start a subagent with the instructions in `agents/design-reviewer.md` of the plugin folder (two levels above this skill).

## Stop signs

Start the section again if you see: a centred headline over a gradient; three equal cards with
icons; an effect with no content; text over a busy image; one layout repeated; type above 120 px
with nothing beside it; more than one accent; a loader longer than the content needs.

Awarded sites also make mistakes a client pays for: 90 MB pages, entry gates, blocked browsers.
Keep the budget in `build-standards`.
