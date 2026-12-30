# Patterns from awarded sites

Observed in December 2026 on eleven awarded sites, at 1440 × 900 and in a Chromium browser posing
as a 390 × 844 iPhone. No real iPhone was used: the iOS notes are build advice, not test results.
Understand the pattern and redraw it with the client's material. Never take a layout, asset or code.

Sites: [Oryzo](https://oryzo.ai/), [VONDER](https://www.vonder.ai/), [Monet 100](https://100yearsmonet.com/),
[Delta Cafés](https://deltacafes.com/en), [ERA Residence](https://www.era-residence.com/),
[Lama Lama](https://lamalama.com/), [Terminal](https://terminal-industries.com/),
[Floema](https://www.floema.com/en), [PDA](https://pda.archi/en),
[Agrumea Farm](https://www.agrumeafarm.it/en), [Why Zero](https://why.zero.university/).

Pick two or three that serve the idea. Scroll effects go inside
`@media (prefers-reduced-motion: no-preference)` and `@supports (animation-timeline: view())`:
shortening durations does not stop a scroll timeline. The markup is the finished state.

## Composition and type

**1. Subject in front of the name** (VONDER). The wordmark spans the screen and the model's head
overlaps it. Depth and brand in one frame, with no effect.
Build: three grid layers in one cell (background, wordmark as SVG, cut-out subject in AVIF).
Cost: one transparent image; keep the hidden letters guessable. iOS and reduced motion: static.
Give the phone its own crop, as VONDER does.

**2. Small joining words** (Delta). In a heavy condensed headline, "that", "of" and "de" are set
at about half size. The nouns read first and one family sounds like two voices.
Build: `<h2>The journey <small>of</small> coffee</h2>` with `small { font-size: .5em }`.
Cost: none. Keep real spaces so screen readers hear one sentence. iOS and reduced motion: same.

**3. Lettering on the brand's curve** (ERA on an arch, Agrumea on a shoulder shape under the jars).
The words belong to the shape instead of floating over it.
Build: inline SVG, `<textPath href="#arc">` inside a heading with the same text visually hidden.
Turning it with scroll is a `rotate` on the whole SVG. Cost: short lines only; glyphs blur if
animated one by one. iOS: scale with `viewBox`, check size at 390 px. Reduced motion: still.

**4. Project index joined by a rule** (PDA). Images of different widths step down the page; between
two, one hairline carries name, type and city. It reads as a drawing register, not a card grid.
Build: 12-column grid, `grid-column` per item from the content, `figcaption` with a top border.
Cost: long for more than eight items. iOS and reduced motion: one column, caption under image.

**5. Index of giant words** (Floema). Each collection is one large line: icon, name, a product
thumbnail set inside the line and the count, such as "(51)". A whole catalogue fits one screen.
Build: a list of links; the thumbnail is an inline image with `height: 1em`, widening on hover
inside `@media (hover: hover)`. Counts come from content collections at build time.
Cost: the words reflow when it widens; reserve the room or scale it. Phone: show it at rest.

## Transitions and scroll

**6. A window in the brand's shape** (ERA's arch, which opens the loader and later rises as the
next section; Terminal's notched panel edges). Chapters change through a form the visitor has
already learnt. Build: the incoming block has `border-radius: 999px 999px 0 0; overflow: clip` or
an SVG mask, and moves with `translate`. Cost: animating `clip-path` repaints; prefer moving the
box. iOS: check the radius on a narrow screen. Reduced motion: the shape stays, already in place.

**7. Chapters that cover each other under fixed captions** (Floema). Full-screen photographs
slide over one another while number, rule and headline keep the same position. The eye stays put
and only the subject changes. Build: each chapter `position: sticky; top: 0; height: 100svh`.
Cost: one screen of scroll per chapter; five is plenty. iOS: works natively with `svh`; no script.
Reduced motion: it is scrolling, so it can stay.

**8. Type passes behind the object** (Oryzo). One product stays centred while a very large line
travels sideways behind it. Scale comes from the collision, and the object keeps the attention.
Build: sticky scene, `translate` on the text with a view timeline, object above by `z-index`;
video or a short image sequence before WebGL. Cost: the sentence is never seen whole, so repeat
it as normal text. Phone: break it into two still lines. Reduced motion: the same still lines.

**9. One lit item** (PDA's services; ERA's amenities over a render). All items are listed, one is
at full ink and its picture sits beside it. Shows how many there are and where you are.
Build: links plus `:hover` and `:focus-visible`, or an IntersectionObserver on touch.
Cost: PDA's dimmed items measure 1.2 to 1.5:1 on near-black. Dim no lower than 4.5:1.
iOS: tapping must open the link, not only light it. Reduced motion: swap with no fade.

**10. A tool in the middle of the story** (Terminal's savings calculator; VONDER's frame, colour
and lens picker under the product). The visitor works with their own case before the contact form.
Build: a real `<form>` with `<output>`, a few lines of script, result computed in the browser.
State the assumptions beside the result. Cost: every figure must be the client's and defensible.
iOS: inputs at 16 px, `inputmode="decimal"`. Reduced motion: unaffected.

## Hover, loading and small details

**11. Buttons with one brand movement.** VONDER: the fill sweeps out and leaves an outline with a
dot; its "Shop all" pill rises behind the word. Floema: an icon tile and a label pill joined by a
neck that stretches. Terminal: an underline draws and the letters scramble briefly. ERA: the
letters of a menu link roll over. Choose one for the whole site.
Build: a pseudo-element with `translate` or `scale`; for split letters, hide the copies with
`aria-hidden` and keep one readable string. Cost: ERA held 1,716 split nodes; split only controls.
iOS: inside `@media (hover: hover)`, never needed to read the label. Reduced motion: colour change.

```css
.btn { position: relative; isolation: isolate; overflow: clip; }
.btn::before { content: ""; position: absolute; inset: 0; z-index: -1; background: var(--accent);
  translate: 0 101%; transition: translate .35s var(--ease-out-soft); }
@media (hover: hover) { .btn:hover::before { translate: none; } }
.btn:focus-visible::before { translate: none; }
```

**12. The row is the hover target** (Lama Lama's work list). Name, tags and a strip of pictures on
one line; hovering lights the whole row and a dithered patch follows the pointer.
Build: one link stretched over the row; the follower is one `div` moved with `translate` from
`pointermove`, `pointer-events: none`. Keep the system cursor. Cost: a frame of script per move.
iOS: no follower; the strip scrolls sideways. Reduced motion: row colour only.

**13. The navigation speaks** (Lama Lama). A short line in the bar changes with the section, from
a greeting to "Where the magic happens" and "Bring snacks"; the footer shows a live clock.
Build: `data-line` on each section, an IntersectionObserver with `rootMargin: "-50% 0px"` that
writes it to the bar. Mark it `aria-hidden`; it is colour, not navigation. Write it in the client's
voice and every language. Cost: none. Reduced motion: change the text with no slide.

**14. The mark shapes the chrome** (Delta: the bar parts around the red triangle of the logo;
ERA: the name circles its emblem in the corner). The brand is present on every screen without a
larger logo. Build: inline SVG for the notch between two bar halves, a circular `textPath` for the
badge. Cost: long menus do not fit around a centre. Phone: keep the mark, fold the links.

**15. The loader turns into the opening** (Monet 100: a counter reaching 100 becomes "100 Years"
of the headline; ERA: the title card opens into the arch and the photograph). The wait is part of
the story. Build: only if something truly loads. Put the headline in the HTML, animate from it, and
end the intro on a timer (1.5 s) even if assets are late; show it once per session
(`sessionStorage`). Cost: delays everything and hurts LCP when it covers the page.
iOS: no scroll lock that can stick. Reduced motion: no loader at all.

**16. Archive around a statement** (Delta). Old photographs and posters scattered round a short
headline prove its "since 1961". Build: absolutely placed images with captions in the DOM, a small
`translate` difference per layer. Cost: needs a real archive. Phone: a swipe row under the text.
Reduced motion: still.

## What not to copy

Measured with an empty cache. Figures vary with the network and the site's next release.

- **Weight.** Transferred by the phone view, intro plus about six screens of scrolling (sites with
  their own scroller may have moved less): PDA 56.9 MB, Lama Lama 35.8, Floema 18.5, Delta 14,
  Oryzo 10.3, Monet 8.5, ERA 7.4, VONDER 7, Why Zero 6.1. Terminal (2.4) and Agrumea (1.4) show
  that an awarded page need not be heavy.
- **Long intros.** Six seconds after opening, Oryzo still showed its loader, Monet its counter at
  73, ERA its title card. On the computer runs with reduced motion on, several still played an
  intro (Oryzo, Monet, ERA, Why Zero); VONDER went straight to the picture.
- **Gates.** Monet asks for a click to enter and Why Zero asks you to draw a zero. A visitor who
  came for an address or a price leaves. If there is a game, put a visible way past it.
- **Very long pages with little to read.** Oryzo: 56,691 px, about 63 screens, for 73 words of
  page text.
- **The document does not scroll.** On PDA, Lama Lama and two one-screen sites (Agrumea, Why Zero)
  the page height equalled the window on the phone. Expect the Safari bar to stay open and
  tap-to-top and find-in-page to suffer. Scroll the document.
- **Blocked zoom or scroll.** Oryzo sets `touch-action: none` on the body, which also stops
  pinch zoom. Never do this.
- **Tiny type.** ERA sets body copy at 9.9 to 11.7 px; on the phone view Lama Lama had 150 text
  elements under 11 px and ERA 81.
- **Layer hoarding.** `will-change` was set on 1,859 elements on Oryzo and 1,641 on ERA. Each
  layer can cost phone memory; see `scroll-experience`.
- **Bars over content.** Translucent floating bars on Terminal and Lama Lama covered headings
  while scrolling. Test at several positions.
- **Browser walls.** Another candidate, Santioni Spirits, answered our capture browser with "Your
  browser is not supported" and nothing else. Always serve the content.
