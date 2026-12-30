// Plays the opening with the scroll. The film is 100 photographs; only a few are decoded at any
// time, because a phone cannot hold them all and iOS closes the tab without warning.

export {}

const FRAMES = 100
/** Decoded pictures kept: about 77 MB on a computer, 43 MB on a phone. */
const KEEP = 12
/** Scroll progress and the frame it shows. The dark cut between scenes passes quickly. */
const PACE: [number, number][] = [
  [0, 0],
  [0.12, 12],
  // A cut, as in cinema: nobody can stop between the staple and the papers.
  [0.1201, 39],
  [0.4, 57],
  [0.58, 67],
  [0.9, 99],
  [1, 99],
]

const clamp = (v: number) => Math.min(1, Math.max(0, v))
const part = (p: number, from: number, to: number) => clamp((p - from) / (to - from))

function frameAt(p: number) {
  for (let i = 1; i < PACE.length; i++) {
    const [from, a] = PACE[i - 1] as [number, number]
    const [to, b] = PACE[i] as [number, number]
    if (p <= to) return a + (b - a) * part(p, from, to)
  }
  return FRAMES - 1
}

function start(stage: HTMLElement) {
  const screen = stage.querySelector('[data-screen]') as HTMLCanvasElement
  const pen = screen.getContext('2d', { alpha: false })
  if (!pen) return
  const acts = [...stage.querySelectorAll<HTMLElement>('[data-act]')]
  const phone = matchMedia('(max-aspect-ratio: 3/5)')
  const tablet = matchMedia('(max-aspect-ratio: 4/5)')

  let files: (Blob | undefined)[] = []
  let ready = new Map<number, ImageBitmap>()
  let decoding = new Set<number>()
  /** Changes with the film, so late replies of the other one are ignored. */
  let reel = 0
  let shown = -1
  let now = 0
  let queued = false

  async function load() {
    const mine = ++reel
    for (const picture of ready.values()) picture.close()
    files = []
    ready = new Map()
    decoding = new Set()
    shown = -1
    const folder = `${stage.dataset.film}/${phone.matches ? 'm' : tablet.matches ? 't' : 'd'}`
    // Every eighth frame first: the whole film can be scrolled early, then it becomes smooth.
    const order = [8, 4, 2, 1].flatMap((step, pass) =>
      Array.from({ length: FRAMES }, (_, n) => n).filter(
        (n) => n % step === 0 && (pass === 0 || n % (step * 2) !== 0),
      ),
    )
    order.splice(1, 0, FRAMES - 1)
    const next = order.values()
    const worker = async () => {
      for (const n of next) {
        try {
          const reply = await fetch(`${folder}/${String(n).padStart(2, '0')}.webp`)
          if (mine !== reel) return
          if (reply.ok) files[n] = await reply.blob()
          ask()
        } catch {
          // A missing frame is covered by its neighbour.
        }
      }
    }
    await Promise.all(Array.from({ length: 6 }, worker))
  }

  /** The closest frame that has arrived. */
  function closest(n: number, has: (n: number) => boolean) {
    for (let d = 0; d < FRAMES; d++) {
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

  function show(act: number, amount: number) {
    const el = acts[act]
    if (!el) return
    el.style.visibility = amount > 0.01 ? 'visible' : 'hidden'
    el.style.opacity = String(amount)
  }

  function draw() {
    queued = false
    const box = stage.getBoundingClientRect()
    if (box.bottom < -200) return
    const p = clamp(-box.top / (box.height - innerHeight))
    const target = frameAt(p)
    // A wheel moves in jumps; the picture follows it with a little weight.
    now += (target - now) * 0.24
    if (Math.abs(target - now) < 0.05) now = target
    else ask()

    const n = Math.round(now)
    const want = closest(n, (i) => Boolean(files[i]))
    if (want >= 0) decode(want)
    for (const ahead of [1, 2, -1]) decode(n + ahead * Math.sign(target - now || 1))
    const best = closest(n, (i) => ready.has(i))
    const picture = ready.get(best)
    if (picture && best !== shown) {
      if (screen.width !== picture.width) {
        screen.width = picture.width
        screen.height = picture.height
      }
      pen?.drawImage(picture, 0, 0)
      shown = best
      stage.style.setProperty('--poster', '0')
    }

    show(0, 1 - part(p, 0.05, 0.1))
    show(1, part(p, 0.35, 0.4) - part(p, 0.53, 0.57))
    show(2, part(p, 0.84, 0.9))
  }

  function ask() {
    if (queued) return
    queued = true
    requestAnimationFrame(draw)
  }

  stage.classList.add('live')
  now = frameAt(clamp(-stage.getBoundingClientRect().top / (stage.offsetHeight - innerHeight)))
  addEventListener('scroll', ask, { passive: true })
  addEventListener('resize', ask)
  phone.addEventListener('change', load)
  tablet.addEventListener('change', load)
  load()
}

const stage = document.querySelector<HTMLElement>('[data-stage]')
const still = matchMedia('(prefers-reduced-motion: reduce)').matches
const saving = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData
if (stage && !still && !saving) start(stage)
