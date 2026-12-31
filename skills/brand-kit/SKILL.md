---
name: brand-kit
description: Create a client's brand and pack it for delivery - one ownable idea, logo, letter icon, patterns, 3D scenes, a designed guidelines PDF with the reason behind each choice, and a ZIP with every file. Use when the user asks for a "brand kit", "kit de marca", "brand book", "manual de marca", "charte graphique", a logo, a letter icon or monogram, mockups, or something branded to send to a client.
---

# Brand kit

The agency makes the decisions with you. You draw them; `shiprage pack` turns them into the
folder and ZIP the client receives.

## The method: one idea, one device, everywhere

Weak kits are a logo plus unrelated decoration. Strong ones repeat one shape until it belongs
to the client. Work in this order and do not skip ahead:

1. **Idea.** One sentence that could only be about this business. Look at what it handles all
   day: its tools, its material, the gesture of the trade, the moment customers pay for.
2. **Device.** One shape that carries the idea, simple enough to describe on the phone.
3. **Rules.** How the device bends, repeats, changes size and takes colour.
4. **Everything else** is the device again: logo, letter icon, pattern, illustration, sign,
   packaging, the pages of the manual.

| Example | Idea | Device | Where it goes |
|---|---|---|---|
| Onda, hairdresser | Every hair falls its own way | A lock of five parallel strands | Straight, waved or curled, it draws the letters, the tiles and people's hair |
| grapa, software | Joins the apps you already use | One bent wire | The name, six icons, the staple that holds two cards together |
| nácar, clinic | Skin is built in layers | Nacre and its pearl | The accent of the á, the counters, the shells on the wall |

**Test before going on.** Cover the name: can you still tell whose piece it is? Swap in a
competitor's name: does it still work? If the second answer is yes, the idea is generic.

## Procedure

1. **Understand the business.** Use `docs/brief.md` if it exists. Otherwise ask at most five
   short questions, each with a default: what they do and for whom, three adjectives, brands
   they like, existing logo or colours, languages.
2. **Offer three ideas**, not three styles. For each: the sentence, the device in words, two
   colours with their reason, the typeface. Recommend one and wait for the choice.
3. **Draw the device, the logo and the letter icon** as SVG. Look at them large, at 32 px and
   in black only. See `references/letter-icon.md`.
4. **Design the pieces** the client will really use. A salon needs bottles and a shop front; a
   software firm needs an app and a screen. With Blender installed, build the scenes with the
   studio (`references/studio.md`). Without it, omit `mockups` and the engine draws flat ones.
5. **Design the manual** as an HTML file with the brand's own layout (`references/manual.md`).
   For a quick proposal, omit `manual` and the engine uses its standard layout.
6. **Write `brand/brand.json`** and run `shiprage pack brand/brand.json -o delivery`.
7. **Look at everything** you made, every page and every scene, and fix what you see. Then have the
   `design-reviewer` agent look at the PDF and the scenes, and fix what it finds. Then tell
   the user where the ZIP is, what it contains and what is still missing.

If no agent has that name, start a subagent with the instructions in `agents/design-reviewer.md` of the plugin folder (two levels above this skill).

Show the user a first image early. A direction rejected after one scene costs little.

## What makes it look cheap

- A backdrop with a gradient, a podium and a floating card that could hold any brand. The set
  must be made of the device: its tiles, its lights, its wire.
- Pieces that only share a colour. They must share a shape.
- Beige, sage and a thin serif because the client said "premium".
- A pattern made of the logo repeated at 20 % opacity.
- More than one idea per piece. Take things away until one is left.
- Swatches as a row of circles. Show colours in the proportion they are used.

## Reasons are part of the product

Every `why` and the logo `rationale` must name something specific to this business.

- Weak: "Blue conveys trust and professionalism."
- Strong: "The navy of the porters' aprons at the market, dark enough to print on kraft paper."

If the same sentence would fit another client, rewrite it. Do not invent history: if you do
not know why the shop has its name, ask.

## brand.json

| Field | Notes |
|---|---|
| `name`, `tagline`, `essence` | Essence is one or two sentences: what they do and for whom |
| `language` | `en`, `es`, `fr`, `de`, `it` or `pt`; labels of the built-in manual |
| `draft` | `true` until the client approves; marks the built-in pages as a proposal |
| `agency` | `name`, `url`, `email` of the studio delivering the kit |
| `logo.svg` | Finished logo with letters as outlines. Or `wordmark` + `font` + `weight` + `letter_spacing` (em) |
| `logo.reversed` | Version for dark or coloured backgrounds. Without it, the logo becomes one flat colour |
| `logo.mark` | Letter icon: square SVG with its own background. Makes the favicon and app icons |
| `logo.symbol`, `logo.color`, `logo.rationale` | Optional symbol beside the wordmark, its colour, and the explanation |
| `colors[]` | `name`, `hex`, `role`, `why`. Name the main one "Primary" in its role |
| `fonts[]` | `family`, `role`, `weight`, `files` (.ttf or .otf), `licence`, `source`, `why`, `redistribute`. First is display; give the text one a "Text" role |
| `manual` | HTML document printed to PDF with the local Chrome or Edge |
| `mockups[]`, `patterns[]`, `social[]` | Files or folders. Each replaces the built-in version |
| `contact` | Real data only. Empty fields appear as neutral bars in the mockups |

Paths are relative to `brand.json`. Complete examples: `examples/brands/` in the plugin folder.

## Rules

- Text needs 4.5:1 on its background, large words 3:1. Measure and print the ratio, and check
  that your own pages obey it.
- Check the font licence. Set `redistribute` to `true` only for licences that allow sharing
  the files, such as SIL OFL. Otherwise the kit includes the download link.
- "Trademark" is a legal status, not a style. A drawn letter icon is a good candidate, but the
  client must run a search and register it. Never print ® on something unregistered.
- Do not imitate another company's logo, even if the client asks for "something like" it.
- Never fill in phone numbers, addresses, people or reviews that nobody gave you. Label
  invented brands as fictional.
