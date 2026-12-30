// The hair of the opening: 49 photographs from straight to curly. The scroll and the control are the same
// thing: moving one moves the other.

import type { Fall } from '../data/salon'

const LAST = 48
const KEEP = 10
const clamp = (v: number) => Math.max(0, Math.min(1, v))

const section = document.querySelector<HTMLElement>('[data-opening]')
const control = document.querySelector<HTMLInputElement>('[data-curl]')
const screen = document.querySelector<HTMLCanvasElement>('[data-hair]')
if (section && control && screen) start(section, control, screen)

function start(section: HTMLElement, control: HTMLInputElement, screen: HTMLCanvasElement) {
  const pen = screen.getContext('2d', { alpha: false })
  const offers = [...section.querySelectorAll<HTMLElement>('[data-offer]')]
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches
  const tall = matchMedia('(max-width: 760px), (max-aspect-ratio: 1/1)')
  let files: (Blob | undefined)[] = []
  let ready = new Map<number, ImageBitmap>()
  let decoding = new Set<number>()
  let reel = 0
  let shown = -1
  let now = Number(control.value)
  let queued = false
  let fall: Fall | undefined

  async function load() {
    const mine = ++reel
    for (const picture of ready.values()) picture.close()
    files = []
    ready = new Map()
    decoding = new Set()
    shown = -1
    const folder = `${section.dataset.film}/${tall.matches ? 'm' : 'd'}`
    // The three kinds of hair first, then every fourth photograph, then the rest.
    const order = new Set([0, 24, LAST])
    for (const step of [4, 2, 1]) for (let n = 0; n <= LAST; n += step) order.add(n)
    const next = order.values()
    const worker = async () => {
      for (const n of next) {
        const reply = await fetch(`${folder}/${String(n).padStart(2, '0')}.webp`).catch(() => null)
        if (mine !== reel) return
        if (reply?.ok) files[n] = await reply.blob()
        ask()
      }
    }
    await Promise.all(Array.from({ length: 6 }, worker))
  }

  function closest(n: number, has: (n: number) => boolean) {
    for (let d = 0; d <= LAST; d++) {
      if (has(n - d)) return n - d
      if (has(n + d)) return n + d
    }
    return -1
  }

  async function decode(n: number) {
    const file = files[n]
    if (!file || ready.has(n) || decoding.has(n) || decoding.size > 3) return
    const mine = reel
    decoding.add(n)
    const picture = await createImageBitmap(file).catch(() => null)
    if (mine !== reel) return picture?.close()
    decoding.delete(n)
    if (!picture) return
    ready.set(n, picture)
    if (ready.size > KEEP) {
      const far = [...ready.keys()].reduce((a, b) => (Math.abs(a - now) > Math.abs(b - now) ? a : b))
      ready.get(far)?.close()
      ready.delete(far)
    }
    ask()
  }

  function draw() {
    queued = false
    const target = Number(control.value)
    now += (target - now) * (still ? 1 : 0.22)
    if (Math.abs(target - now) < 0.05) now = target
    else ask()
    const n = Math.round(now)
    const want = closest(n, (i) => Boolean(files[i]))
    if (want >= 0) decode(want)
    decode(n + Math.sign(target - now || 1))
    const best = closest(n, (i) => ready.has(i))
    const picture = ready.get(best)
    if (!picture || best === shown) return
    if (screen.width !== picture.width) {
      screen.width = picture.width
      screen.height = picture.height
    }
    pen?.drawImage(picture, 0, 0)
    screen.style.opacity = '1'
    shown = best
  }

  function ask() {
    if (queued) return
    queued = true
    requestAnimationFrame(draw)
  }

  /** Says what the control shows, and tells the rest of the page. */
  function tell() {
    const value = Number(control.value)
    const next: Fall = value < 14 ? 'straight' : value < 35 ? 'wavy' : 'curly'
    ask()
    if (next === fall) return
    const first = !fall
    fall = next
    control.setAttribute('aria-valuetext', next)
    for (const offer of offers) offer.hidden = offer.dataset.offer !== next
    if (!first) dispatchEvent(new CustomEvent<Fall>('fall', { detail: next }))
  }

  const range = () => section.offsetHeight - innerHeight
  function follow() {
    const box = section.getBoundingClientRect()
    if (box.bottom < 0 || range() < 80) return
    control.value = String(Math.round(clamp(-box.top / range()) * LAST))
    tell()
  }
  function move(value: number) {
    control.value = String(value)
    if (range() > 80) scrollTo({ top: section.offsetTop + (value / LAST) * range(), behavior: 'instant' })
    tell()
  }

  if (!still) {
    section.classList.add('live')
    addEventListener('scroll', follow, { passive: true })
  }
  control.addEventListener('input', () => move(Number(control.value)))
  section.querySelectorAll<HTMLElement>('[data-to]').forEach((button) => {
    button.addEventListener('click', () => move(Number(button.dataset.to)))
  })
  tall.addEventListener('change', load)
  follow()
  tell()
  load()
}
