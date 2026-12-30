# The manual

A client opens it once with emotion and fifty times in a hurry. The first pages sell the idea,
the rest answer questions fast. `shiprage pack` prints the HTML with the local Chrome or Edge:
vector artwork, text that can be selected and copied.

## Page setup

```html
<!doctype html>
<html lang="es">
<meta charset="utf-8">
<title>Onda, manual de marca</title>
<style>
  @page { size: 1920px 1080px; margin: 0 }
  * { margin: 0 }
  section { width: 1920px; height: 1080px; overflow: hidden; break-after: page }
  section:last-child { break-after: auto }
</style>
<section><svg viewBox="0 0 1920 1080">…</svg></section>
```

One `<svg>` per page makes exact layouts easy to generate from a script. Keep images as JPEG at
2560 × 1440 or less, about 6 MB for the whole PDF.

## Give it a form of its own

Do not reuse the layout of the last client. Let the idea decide how the document moves:

- Onda opens with a lock of hair and lets it curl from page to page.

Avoid the template look: a small title top left, a rule under it, a grid of rounded cards and
a page number in every corner. Vary the scale, and let some pages hold one thing only.

## What it must answer

| Question | Page |
|---|---|
| What is this brand about? | The idea in one sentence, large |
| Where does the logo come from? | The device, then the logo letter by letter, with reasons |
| Which logo do I use here? | Versions, clear space, smallest size, the letter icon |
| Which colour, and how much? | Swatches in their real proportion; hex, RGB, CMYK; the reason |
| Can I put this text on that colour? | Pairs with their measured contrast |
| Which font do I type with? | Specimens with real content of the business, never "Aa Bb Cc" alone |
| How do I make something new? | The rules of the pattern and the illustrations, step by step |
| How does it look for real? | Full-page scenes |
| What ruins it? | Four or five misuses the client is likely to commit |

Write in the client's language, in short sentences, without jargon. No page that only says
"Colour" or "Typography".

## Review

Export page previews and look at every one: text over the edge, words on top of artwork, type
under 22 px at this size, contrast below the ratio the manual itself demands.
