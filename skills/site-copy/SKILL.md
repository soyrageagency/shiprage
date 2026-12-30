---
name: site-copy
description: Write the words of a client website from the interview, before design - headlines, sections, buttons, forms, errors and metadata, each line traceable to something the client said. Use when writing or rewriting website copy, when text sounds generic, corporate or AI-written, when the user says "escribe los textos", "write the copy", "rédige les textes", and before building any page.
---

# Site copy

Design carries words. Write them first, in `docs/copy.md`, from `docs/interview.md`. If there is no
interview, run `client-interview` (quick depth is enough for one page).

## Method

1. **Collect their words.** From the interview, real reviews, emails and the current site. A
   sentence a customer said beats one you can invent.
2. **Write the spine.** The headlines of the page alone, top to bottom, must tell the whole story
   and end in the action. Fix this before writing any paragraph.
3. **One job per section.** It answers one question or removes one fear from the interview. Note
   which: `(D3)`, `(objection 2)`. A section with no reference gets cut.
4. **Write the small text too**: buttons, form labels, errors, empty states, confirmation, 404,
   the line under the button, page titles and descriptions. This is where care shows.
5. **Read it aloud** as the owner. Change every line they would not say.

## Headline tests

- **Swap**: put a competitor's name on it. If it still works, it says nothing.
- **Picture**: can the reader see something? "Your colour lasts until August" passes; "Lasting
  results" does not.
- **Friend**: would someone repeat it in a conversation?

Offer three real alternatives for the main headline, each from a different angle: the result, the
fear removed, the way of working. Recommend one.

## Rules

- Specific over impressive. Names, places, times, materials, prices.
- Numbers, reviews and guarantees only when the interview lists them as proof. Otherwise
  `[CLIENT: …]`.
- Say it once. If two sections make the same point, delete one.
- Length follows the decision: a haircut needs a price and an hour; a clinic needs answers.
- Each language is written for its readers, not translated line by line.
- `craft-gate` SG-17 to SG-20 apply.

## Format

```markdown
# / (home)
Title: … · Description: …

## 1. Opening — answers: "is this for me?" (D2)
Headline: …
Text: …
Button: … → <what happens next>
Under the button: …
```

Show the spine first and get a yes. Then the full text. Design starts after that.
