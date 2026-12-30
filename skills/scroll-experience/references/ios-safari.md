# iOS Safari

What closes tabs or breaks layouts on iPhone, and how to avoid it. Limits vary by device and
version: stay well under them.

## Memory

| Limit | Value | Source |
|---|---|---|
| Pixels in one canvas | 16,777,216 (4096 × 4096) | [pqina](https://pqina.nl/blog/canvas-area-exceeds-the-maximum-limit/) |
| All canvases together | Reported between 224 and 384 MB on iPhone | [Apple forums](https://developer.apple.com/forums/thread/112218), [pqina](https://www.pqina.nl/blog/total-canvas-memory-use-exceeds-the-maximum-limit/) |
| WebGL under memory pressure | The tab may reload without `webglcontextlost` | [WebKit bugs](https://bugs.webkit.org/show_bug.cgi?id=300782) |

Budget for a phone: **100 MB** for canvases and decoded frames together.
Memory of an image = width × height × 4, whatever the file weighs.

### Image sequence with a moving window

```ts
const KEEP = 6 // frames decoded on each side of the current one
const frames = new Map<number, ImageBitmap>()
const loading = new Set<number>()
let current = 0

async function load(n: number) {
  if (n < 0 || n >= total || frames.has(n) || loading.has(n)) return
  loading.add(n)
  try {
    const bitmap = await createImageBitmap(await (await fetch(url(n))).blob())
    // The visitor may have scrolled away while it was decoding.
    if (Math.abs(n - current) > KEEP) bitmap.close()
    else frames.set(n, bitmap)
  } finally {
    loading.delete(n)
  }
  if (n === current) draw()
}

function show(n: number) {
  current = n
  for (const [i, bitmap] of frames) if (Math.abs(i - n) > KEEP) { bitmap.close(); frames.delete(i) }
  for (let d = 0; d <= KEEP; d++) { load(n + d); load(n - d) }
  draw() // the nearest frame that is ready
}
```

Serve phones a portrait set at their own size, with fewer frames. The files stay in the HTTP cache,
so decoding again is cheap.

### WebGL

- One renderer. Move the camera or swap scenes instead of creating another canvas.
- `renderer.setPixelRatio(Math.min(devicePixelRatio, 2))`; 1.5 if the scene is heavy.
- Compressed textures (KTX2) and at most 1024 px on phones. `dispose()` geometry, material and texture.
- On `webglcontextlost`: `event.preventDefault()`, hide the canvas, show a still image.
- Release a canvas you no longer need: `canvas.width = canvas.height = 0`.

## Address bar

```css
.scene { min-height: 100vh; min-height: 100svh; }
```

```ts
let width = innerWidth
addEventListener('resize', () => {
  if (innerWidth === width) return // only the bar moved
  width = innerWidth
  layout()
})
```

With GSAP: `ScrollTrigger.config({ ignoreMobileResize: true })`.

## Scroll

- Clamp progress to 0–1: rubber-banding gives negative positions.
- Listeners on `scroll`, `touchmove` and `wheel` are passive. Do not call `preventDefault`.
- `overflow: hidden` on an ancestor breaks `position: sticky`. Use `overflow-x: clip`.
- A `transform`, `filter` or `will-change` on an ancestor changes what `position: fixed` refers to.
- `background-attachment: fixed` does not work as on a computer. Use a sticky layer.
- Use `<dialog>` for menus and modals rather than freezing `body`.

## Paint

- Animate `transform` and `opacity`. Large animated `blur()` and stacked `backdrop-filter` are the
  usual cause of heat and dropped frames: use an image that is already blurred.
- `will-change` only while something moves. Each layer costs memory at three pixels per point.
- Base animation on time, not on frames: Low Power Mode lowers the frame rate.

## Video

- `muted playsinline` and a `poster`. Low Power Mode blocks autoplay, so the poster must be enough.
- Do not scrub `currentTime` with the scroll: it stutters. Use a sequence.

## Touch and forms

- Fields at 16 px or more, or Safari zooms in.
- Hover effects inside `@media (hover: hover)`.
- `viewport-fit=cover` with `env(safe-area-inset-bottom)` for bars fixed at the bottom.

## Pause what nobody sees

```ts
const seen = new IntersectionObserver(([e]) => { visible = e.isIntersecting; if (visible) start() }, { rootMargin: '20%' })
document.addEventListener('visibilitychange', () => (document.hidden ? stop() : visible && start()))
```
