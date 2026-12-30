// Installed before the page's own scripts. Counts what makes iOS Safari close a tab: memory held by
// canvases and decoded frames, WebGL contexts, and layout that fights the address bar.
window.shipragePhone = (() => {
  const errors = [], contexts = new Set(), guarded = new WeakSet(), blockers = new Set(), canvases = new Set(), frames = new Set()
  const native = HTMLCanvasElement.prototype.getContext, listen = EventTarget.prototype.addEventListener
  let bitmaps = 0, resizes = 0, peak = 0, largest = 0
  const sizes = new WeakMap()
  addEventListener('error', e => e.message && errors.push(e.message))
  addEventListener('unhandledrejection', e => errors.push(String(e.reason?.message ?? e.reason)))

  HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
    const context = native.call(this, kind, ...rest)
    canvases.add(this)
    if (context && /webgl|webgpu/.test(kind)) contexts.add(this)
    return context
  }
  EventTarget.prototype.addEventListener = function (type, fn, options) {
    if (type === 'webglcontextlost') guarded.add(this)
    if (/^(touchmove|touchstart|wheel)$/.test(type) && options?.passive === false && (this === window || this === document || this === document.body))
      blockers.add(type)
    return listen.call(this, type, fn, options)
  }
  const make = window.createImageBitmap
  if (make) {
    window.createImageBitmap = async (...args) => {
      const bitmap = await make.apply(window, args), size = bitmap.width * bitmap.height * 4, close = bitmap.close.bind(bitmap)
      let open = true
      bitmaps += size
      bitmap.close = () => { if (open) bitmaps -= size; open = false; close() }
      return bitmap
    }
  }
  const draw = CanvasRenderingContext2D.prototype.drawImage
  CanvasRenderingContext2D.prototype.drawImage = function (source, ...rest) {
    // Frames kept in an array of images stay decoded for as long as they are used.
    if (source instanceof HTMLImageElement && !source.isConnected) frames.add(source)
    return draw.call(this, source, ...rest)
  }

  const sample = () => {
    let total = bitmaps
    for (const c of canvases) {
      const area = c.width * c.height, before = sizes.get(c)
      if (before && before !== area) resizes++
      sizes.set(c, area)
      largest = Math.max(largest, area)
      total += area * 4
    }
    for (const f of frames) total += f.naturalWidth * f.naturalHeight * 4
    peak = Math.max(peak, total)
  }

  const report = () => {
    sample()
    const all = [...document.querySelectorAll('body *')].map(e => [e, getComputedStyle(e)])
    const name = e => e.tagName.toLowerCase() + (e.id ? `#${e.id}` : e.classList[0] ? `.${e.classList[0]}` : '')
    const screen = innerWidth * innerHeight
    const rules = []
    const read = list => { for (const r of list) { if (r.cssRules) read(r.cssRules); if (r.style) rules.push(r) } }
    for (const s of document.styleSheets) try { read(s.cssRules) } catch { /* another origin */ }
    const tall = rules.filter(r => /\b100vh\b/.test(r.cssText) && !/\d[sdl]vh\b/.test(r.cssText)).map(r => r.selectorText)
    const width = document.documentElement.scrollWidth
    return {
      errors: [...new Set(errors)].slice(0, 5), peak: Math.round(peak / 1048576), largest, resizes, contexts: contexts.size,
      unguarded: [...contexts].filter(c => !guarded.has(c)).length, blockers: [...blockers],
      overflow: width > innerWidth + 1 ? width - innerWidth : 0,
      wide: width > innerWidth + 1 ? all.filter(([e, s]) => s.position !== 'fixed' && e.getBoundingClientRect().right > innerWidth + 1).slice(0, 3).map(([e]) => name(e)) : [],
      videos: [...document.querySelectorAll('video')].filter(v => v.autoplay && !(v.muted && v.playsInline)).map(name),
      fields: all.filter(([e, s]) => e.matches('input:not([type=checkbox], [type=radio], [type=range], [type=hidden], [type=submit]), select, textarea') && e.offsetWidth && parseFloat(s.fontSize) < 16).map(([e]) => name(e)).slice(0, 4),
      attached: all.filter(([, s]) => s.backgroundAttachment.includes('fixed')).map(([e]) => name(e)).slice(0, 4),
      tall: [...new Set(tall)].slice(0, 4),
      layers: all.filter(([, s]) => /transform|opacity|filter/.test(s.willChange)).length,
      glass: all.filter(([e, s]) => s.backdropFilter && s.backdropFilter !== 'none' && e.offsetWidth).length,
      blurs: all.filter(([e, s]) => /blur\((?!0)/.test(s.filter) && e.offsetWidth * e.offsetHeight > screen).map(([e]) => name(e)).slice(0, 4),
      height: document.documentElement.scrollHeight,
    }
  }
  return { sample, report }
})()
