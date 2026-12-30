# Section sets

A background is the place where the content stands. Choose it from the client's world: a sun for a
beach bar, a plate for a restaurant, a curve of track for a circuit, a staple for software that joins.
If the shape could belong to any client, it is wallpaper.

## Ways to build one

| Set | How | Good for |
|---|---|---|
| **Rising body** | One huge solid shape, two thirds hidden under the lower edge; it rises with the scroll and becomes the next section's background | Changing chapter |
| **Cropped object** | A real or 3D object larger than the section, cut by one side | Product, food, tools |
| **Horizon** | Two flat areas meet in a line or curve that matches the brand's geometry; content sits across it | Calm sections |
| **Margins** | Small brand icons, ticks, coordinates or measurements along the edges, aligned to the grid | Technical, editorial |
| **Pattern field** | The brand's pattern at real size, in two close tones, uncovered by the scroll | Short statements, footers |
| **Material** | A photographed or rendered surface: paper, enamel, linen, asphalt | Craft, fashion, motorsport |
| **Shadow** | The shadow of something outside the frame: blinds, leaves, a fence | Hospitality, wellness |
| **Cut-out** | The section is a hole with the brand's shape; photography shows through it | Portfolio, culture |
| **Giant glyph** | One letter or number of the brand typeface, cropped, in a close tone | Lists, chapters |

## Rules

- **One actor per set.** One large shape, or one family of small ones. Never both at full strength.
- **At most half of the sections.** A plain section makes the next set visible.
- **Solid beats blurred.** Clean edges and flat or real material. No soft gradient blobs, no glow, no
  confetti of random icons.
- **It touches the content for a reason**: the headline stands on the horizon, the price sits inside the
  circle, the photo is cut by the shape.
- **Scale with nerve**: a shape between 60 and 160 % of the width, cropped. Medium-sized floating
  decorations look like stickers.
- **Text stays readable** on every tone it crosses while scrolling. Check the contrast at each stop.
- Decoration is hidden from screen readers and never catches clicks.
- Phones get their own crop, not the same shape made smaller.

## Rising body

```html
<section class="set">
  <div class="body" aria-hidden="true"></div>
  <!-- content -->
</section>
```

```css
.set { position: relative; isolation: isolate; overflow: clip; }
.body {
  position: absolute; z-index: -1; pointer-events: none;
  left: 50%; bottom: 0; width: max(120vw, 900px); aspect-ratio: 1;
  translate: -50% 72%;
  border-radius: 50%; background: var(--accent);
}
@media (prefers-reduced-motion: no-preference) {
  @supports (animation-timeline: view()) {
    .body { animation: rise linear both; animation-timeline: view(); animation-range: entry 20% exit 60%; }
  }
}
@keyframes rise { from { translate: -50% 96%; } to { translate: -50% 48%; } }
```

Replace the circle with the brand's own form: the outline of the bottle, a letter, a wave from the
logo. As an inline SVG path it costs nothing and stays sharp.

## Margins

Place marks on the grid lines, at the height of what they name: the section number, a measurement of
the object beside them, the icon of the current step. If a mark says nothing, remove it.
