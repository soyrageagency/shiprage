// The sentence is the editor: each underlined part is a native select, and the run below follows it.

export {}

const STEP = 700

function start(form: HTMLFormElement) {
  const icons: Record<string, string> = JSON.parse(form.dataset.icons ?? '{}')
  const selects = [...form.querySelectorAll('select')]
  const rows = [...form.querySelectorAll<HTMLElement>('[data-row]')]
  const status = form.querySelector('[data-status]') as HTMLElement
  let run = 0
  let touched = false

  const say = (row: HTMLElement, text: string) => {
    const state = row.querySelector('em')
    if (state) state.textContent = text
  }

  function show(i: number) {
    const row = rows[i]
    const option = selects[i]?.selectedOptions[0]
    if (!row || !option) return
    const { icon = '', app = '', result = '' } = option.dataset
    row.querySelector('path')?.setAttribute('d', icons[icon] ?? '')
    row.querySelector('strong')?.replaceChildren(app)
    row.querySelector('span')?.replaceChildren(result)
  }

  function reset() {
    run++
    for (const row of rows) {
      row.classList.remove('done')
      say(row, 'Ready')
    }
  }

  selects.forEach((select, i) => {
    // Browsers keep the choice after going back.
    show(i)
    select.addEventListener('change', () => {
      touched = true
      reset()
      show(i)
      status.textContent = 'Recipe changed. Try it.'
    })
  })

  // The first time the slips come into view they are stapled alone, so the idea is seen without a click.
  const watcher = new IntersectionObserver(
    ([entry]) => {
      if (!entry?.isIntersecting) return
      watcher.disconnect()
      if (!touched) form.requestSubmit()
    },
    { threshold: 0.6 },
  )
  const slips = form.querySelector('ol')
  if (slips) watcher.observe(slips)

  form.addEventListener('submit', async (event) => {
    event.preventDefault()
    // Whoever pressed the button wants to see the slips. The first run is started by the page, already in view.
    if (event.submitter) {
      const still = matchMedia('(prefers-reduced-motion: reduce)').matches
      slips?.scrollIntoView({ block: 'center', behavior: still ? 'auto' : 'smooth' })
    }
    touched = true
    reset()
    const mine = run
    status.textContent = 'Running with sample data.'
    for (const row of rows) {
      say(row, 'Running')
      await new Promise((done) => setTimeout(done, STEP))
      if (mine !== run) return
      row.classList.add('done')
      say(row, 'Done')
    }
    status.textContent = 'All three steps are done. Nothing was sent: this is a sample.'
  })
}

const form = document.querySelector<HTMLFormElement>('[data-recipe]')
if (form) start(form)
