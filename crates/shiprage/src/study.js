// Runs inside the page being studied. It reads, and moves consent notices out of the picture.
window.shiprageStudy = (() => {
  // Some sites scroll an inner box and leave the document still.
  const scroller = () =>
    [...document.querySelectorAll('body *')]
      .filter(e => e.scrollHeight > e.clientHeight + innerHeight && e.clientHeight > innerHeight * 0.6 && /auto|scroll/.test(getComputedStyle(e).overflowY))
      .sort((a, b) => b.scrollHeight - a.scrollHeight)[0]
  const length = () => Math.max(document.documentElement.scrollHeight, scroller()?.scrollHeight ?? 0)
  // Consent notices cover the design. They are hidden for the picture only: nothing is accepted.
  const uncover = () => {
    const notice = /cookie|consent|privacy|privacidad|confidentialit|datenschutz/i
    let found = 0
    for (const e of document.querySelectorAll('body *')) {
      const s = getComputedStyle(e)
      const floats = s.position === 'fixed' || s.position === 'sticky' || e.matches('dialog[open], [role=dialog], [aria-modal=true]')
      if (!floats || s.display === 'none' || !notice.test(e.textContent.slice(0, 4000))) continue
      if (e.matches('header, nav, main') || e.querySelector('main, h1, header nav')) continue
      e.style.setProperty('display', 'none', 'important')
      found++
    }
    if (!found) return 0
    // An open notice usually locks the scroll and dims the page behind it.
    for (const e of document.querySelectorAll('body > div, body > div > div')) {
      const s = getComputedStyle(e)
      if (s.position === 'fixed' && !e.textContent.trim() && !e.querySelector('canvas, img, video, svg') && e.offsetHeight >= innerHeight)
        e.style.setProperty('display', 'none', 'important')
    }
    for (const e of [document.documentElement, document.body]) {
      if (getComputedStyle(e).overflowY === 'hidden') e.style.setProperty('overflow-y', 'auto', 'important')
      if (getComputedStyle(e).position === 'fixed') e.style.setProperty('position', 'static', 'important')
    }
    return found
  }
  const canvas = document.createElement('canvas').getContext('2d', { willReadFrequently: true })
  // Any CSS colour, including oklch, as hex. Mostly transparent paint does not count.
  const hex = colour => {
    canvas.clearRect(0, 0, 1, 1)
    canvas.fillStyle = colour
    canvas.fillRect(0, 0, 1, 1)
    const [r, g, b, a] = canvas.getImageData(0, 0, 1, 1).data
    if (a < 128) return null
    const solid = c => Math.min(255, Math.round((c * 255) / a) || c)
    return '#' + [r, g, b].map(c => (a === 255 ? c : solid(c)).toString(16).padStart(2, '0')).join('')
  }
  const add = (map, key, n) => key && n > 0 && map.set(key, (map.get(key) ?? 0) + n)
  const rank = (map, n = 6) => {
    const total = [...map.values()].reduce((a, b) => a + b, 0) || 1
    return [...map].sort((a, b) => b[1] - a[1]).slice(0, n)
      .map(([value, count]) => ({ value, share: Math.round((count / total) * 100) })).filter(c => c.share > 0)
  }
  const splitList = text => text.split(/,(?![^(]*\))/).map(t => t.trim())

  const measure = () => {
    const families = new Map(), backgrounds = new Map(), inks = new Map(), accents = new Map()
    const radii = new Map(), easings = new Map(), durations = new Map(), gutters = new Map(), sizes = new Map()
    let words = 0, sticky = 0
    for (const e of document.querySelectorAll('body, body *')) {
      const s = getComputedStyle(e), box = e.getBoundingClientRect()
      if (!box.width || !box.height || s.visibility === 'hidden') continue
      if (s.position === 'sticky' || (e.parentElement?.classList.contains('pin-spacer') ?? false)) sticky++
      const area = Math.min(box.width, innerWidth) * box.height, paint = hex(s.backgroundColor)
      add(backgrounds, paint, area / 1e4)
      const control = e.matches('button, a, [role=button], input[type=submit]')
      if (control && paint && box.height < 120 && box.width < 480) add(accents, paint, 1)
      if (s.borderTopLeftRadius !== '0px' && box.width > 40) add(radii, s.borderTopLeftRadius, 1)
      splitList(s.transitionDuration).forEach((d, i) => {
        if (parseFloat(d) < 0.05) return
        const curves = splitList(s.transitionTimingFunction)
        add(durations, d, 1)
        add(easings, curves[i % curves.length], 1)
      })
      const text = [...e.childNodes].filter(n => n.nodeType === 3).map(n => n.textContent).join(' ').replace(/\s+/g, ' ').trim()
      if (text.length < 2 || e.closest('script, style, noscript')) continue
      const family = s.fontFamily.split(',')[0].replace(/["']/g, ''), px = Math.round(parseFloat(s.fontSize) * 10) / 10
      words += text.split(' ').length
      add(families, family, text.length)
      add(inks, hex(s.color), text.length)
      if (px >= 28 && box.left > 0 && box.left < innerWidth / 3) add(gutters, Math.round(box.left), 1)
      const key = [family, px, s.fontWeight, s.textTransform === 'uppercase'].join('|'), seen = sizes.get(key)
      if (seen) seen.count += text.length
      else sizes.set(key, {
        family, px, weight: s.fontWeight, upper: s.textTransform === 'uppercase', count: text.length, sample: text.slice(0, 48),
        leading: (parseFloat(s.lineHeight) || px * 1.2) / px, tracking: (parseFloat(s.letterSpacing) || 0) / px,
      })
    }
    // The three largest voices and the four that do most of the talking.
    const all = [...sizes.values()].filter(t => t.px >= 6), largest = [...all].sort((a, b) => b.px - a.px).slice(0, 3)
    const common = [...all].sort((a, b) => b.count - a.count).slice(0, 4)
    return {
      title: document.title.trim().slice(0, 90), height: length(), words, sticky,
      images: [...document.images].filter(i => i.offsetWidth > 60).length,
      videos: document.querySelectorAll('video').length, canvases: document.querySelectorAll('canvas').length,
      gutter: Number(rank(gutters, 1)[0]?.value ?? 0),
      sizes: [...new Set([...largest, ...common])].sort((a, b) => b.px - a.px).map(({ count, ...t }) => t),
      families: rank(families), backgrounds: rank(backgrounds), inks: rank(inks), accents: rank(accents),
      radii: rank(radii), easings: rank(easings), durations: rank(durations),
    }
  }
  return { length, measure, uncover }
})()
