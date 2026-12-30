// Shared behaviour of the navigation kit, 1 KB. Everything else is HTML and CSS.
//
//   <button data-nav-open="menu">Menu</button>
//   <dialog id="menu"> ... <button data-nav-close>Close</button> </dialog>
//
// The native dialog keeps the focus inside, closes with Escape and gives the focus back.

const calm = matchMedia('(prefers-reduced-motion: reduce)')

/** Plays the closing animation (class `closing`) before the dialog leaves. */
export function close(dialog) {
  if (!dialog.open || dialog.classList.contains('closing')) return
  const end = () => {
    dialog.classList.remove('closing')
    dialog.close()
  }
  dialog.classList.add('closing')
  const running = calm.matches ? [] : dialog.getAnimations({ subtree: true }).filter((a) => a.playState !== 'finished')
  Promise.allSettled(running.map((a) => a.finished)).then(end)
}

for (const button of document.querySelectorAll('[data-nav-open]')) {
  const dialog = document.getElementById(button.dataset.navOpen)
  if (!(dialog instanceof HTMLDialogElement)) continue
  button.setAttribute('aria-haspopup', 'dialog')
  button.addEventListener('click', () => {
    dialog.showModal()
    document.documentElement.dataset.navOpen = dialog.id
  })
  dialog.addEventListener('close', () => delete document.documentElement.dataset.navOpen)
  dialog.addEventListener('cancel', (event) => {
    event.preventDefault()
    close(dialog)
  })
  dialog.addEventListener('click', (event) => {
    if (event.target === dialog || event.target.closest('a[href], [data-nav-close]')) close(dialog)
  })
}

/** Marks the link of the section on screen with aria-current. */
export function follow(links, changed = () => {}) {
  const targets = new Map([...links].map((link) => [document.querySelector(link.hash), link]))
  const watcher = new IntersectionObserver(
    (entries) => {
      for (const { isIntersecting, target } of entries) {
        if (!isIntersecting) continue
        for (const link of links) link.removeAttribute('aria-current')
        targets.get(target)?.setAttribute('aria-current', 'true')
        changed(targets.get(target))
      }
    },
    { rootMargin: '-50% 0px -50% 0px' },
  )
  for (const target of targets.keys()) if (target) watcher.observe(target)
}
