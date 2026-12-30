---
name: design-direction
description: Turn a vague request ("a modern website for my salon", "algo bonito y profesional", "un site élégant") into a concrete visual direction - typefaces, icon set, palette, imagery and layout character - chosen for that business, in any language. Use whenever someone asks for a website or redesign with only adjectives or a business type, before choosing fonts, icons or colours, and whenever a design looks default (Inter, one generic icon set, blue buttons).
---

# Design direction

People describe websites in one line and a few adjectives. "Moderna", "bonita", "profesional"
mean different things for a barber and a law firm. This skill decodes the request, offers
three real directions, and writes the chosen one to `docs/direction.md`.

Respond in the language the user wrote in. Never ask them to fill a form. If `docs/interview.md` exists,
start from it. For an editorial or award-level result, or when the user shares reference sites, continue
with `art-direction`.

## 1. Read the request

Extract: business type, location and languages of its customers, adjectives used, any site
they mentioned, anything they said they dislike. If there is a current site, look at it.

## 2. Decode the adjectives

| They say (examples, any language) | Usually means | Watch out |
|---|---|---|
| modern, moderna, moderne, moderno, modern, nowoczesna | Clean, current, fast, not the 2015 template they have now | Not automatically dark mode or gradients |
| professional, profesional, sérieux, professionale, seriös | Trustworthy, organised, clear prices and contact | Not grey and boring |
| beautiful, bonita, belle, bella, schön | Strong photography, generous space, care in details | |
| elegant, elegante, élégant, elegante, edel | Serif or refined grotesk, restraint, fewer elements | |
| minimalist, minimalista, épuré | Few colours, big type, lots of space | Must still have identity |
| young, juvenil, fun, divertida, jeune | Bolder colour, playful type, movement | Keep it readable |
| premium, lujo, luxe, lusso | High contrast, slow motion, editorial layout | No gold gradients by reflex |
| simple, sencilla, einfach | Few pages, obvious navigation, fast | |

## 3. Offer three directions

Name each, describe it in two lines, list typeface pair, icon set and palette idea. Make the
three genuinely different (e.g. one editorial, one clean grotesk, one expressive). Recommend
one and say why for this business. Ask the user to pick or mix. Then write `docs/direction.md`.

## 4. Typefaces

Pick for the business, not from habit, and not what you used in the last project. Inter, Roboto, Open Sans and Arial are allowed only as
a deliberate choice with a reason. Self-host everything (Fontsource packages or the
foundry's download), WOFF2, subset to the languages needed (Latin Extended for Polish, Czech,
Turkish; Cyrillic, Greek or Arabic when required).

| Character | Display | Text | Source / licence |
|---|---|---|---|
| Clean contemporary | General Sans, Satoshi, Switzer | same family | Fontshare, free commercial use |
| Expressive, bold | Clash Display, Cabinet Grotesk, Unbounded, Syne | Satoshi, Manrope | Fontshare; Google Fonts (OFL) |
| Editorial, warm | Fraunces, Instrument Serif, Gloock, Young Serif | Hanken Grotesk, Instrument Sans | Google Fonts (OFL) |
| Luxury, refined | Cormorant Garamond, Gambetta, Zodiak, Erode | Switzer, Karla | Google Fonts; Fontshare |
| Friendly, local | Bricolage Grotesque, Plus Jakarta Sans, Outfit | same family | Google Fonts (OFL) |
| Technical, precise | Space Grotesk, Geist, Familjen Grotesk | Geist, IBM Plex Sans; mono: JetBrains Mono | Google Fonts (OFL) |
| Condensed, sporty | Big Shoulders Display, Archivo (condensed widths), Tanker | Archivo | Google Fonts; Fontshare |

Check the licence and language coverage of the exact family before using it. Two families
maximum; one is often enough.

## 5. Icons

One set per site, matched to the type: stroke weight close to the text weight, corner style
matching the letterforms. Render as inline SVG at build time (for Astro: `astro-icon` with
`@iconify-json/<set>`), so no icon font and no runtime JavaScript.

| Set | Style | Fits | Licence |
|---|---|---|---|
| Phosphor | 6 weights from thin to duotone | Most brands; duotone for friendly, thin for luxury | MIT |
| Tabler | Consistent 2 px stroke, huge range | Services, dashboards, technical | MIT |
| Iconoir | Light, rounded stroke | Calm, editorial, wellness | MIT |
| Heroicons | Outline and solid, neutral | Clean contemporary | MIT |
| Material Symbols | Variable weight, fill and grade | Apps, multilingual products | Apache 2.0 |
| Solar | Soft, rounded, bold and broken styles | Young, friendly, consumer | CC BY 4.0 (credit) |
| Lucide | Neutral stroke | Fine, but it is everyone's default; use with a reason | ISC |

Use icons where they help scanning (features, contact methods, steps), not as decoration on
every heading. Custom-drawn icons or a brand motif beat any library for the hero.

## 6. Palette and imagery

- Start from the logo. Two brand colours plus one accent, plus neutrals with a slight tint of
  the brand. Check contrast before falling in love.
- Photography of the real business beats any illustration. Brief the client on what to
  shoot (team, place, hands at work, product in use). Stock only as a placeholder, marked.
- One identity motif, used consistently (see `craft-gate` SG-12).

## 7. Languages

Ask which languages the customers speak if it is not obvious from the location. Plan the
design for the longest language (German and Finnish words run long; Arabic and Hebrew need
right-to-left layouts with logical CSS properties: `margin-inline-start`, not `margin-left`).
