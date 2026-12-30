// The booking form. The diary is simulated in diary.ts; with a server, only that file changes.

import { hours, people, services } from '../data/salon'
import { at, book, busy, CELLS, cancel, clock, days, starts } from './diary'

const form = document.querySelector<HTMLFormElement>('[data-booking]')
if (form) start(form)

function start(form: HTMLFormElement) {
  const find = <T extends HTMLElement>(name: string) => form.querySelector(`[data-${name}]`) as T
  const service = form.elements.namedItem('service') as HTMLSelectElement
  const strip = find('days')
  const diary = find('diary')
  const status = find('status')
  const send = find<HTMLButtonElement>('send')
  const ticket = document.querySelector('[data-ticket]') as HTMLElement
  const long = new Intl.DateTimeFormat('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })
  const iso = (d: Date) =>
    `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
  const open = days(new Date(), 10)
  let picked: { person: number; cell: number } | undefined
  let id = ''

  const chosen = () => services.find((s) => s.id === service.value) ?? services[0]
  const day = () => (form.elements.namedItem('day') as RadioNodeList).value
  const date = () => open.find((d) => iso(d) === day()) as Date

  function element<K extends keyof HTMLElementTagNameMap>(tag: K, className: string, text = '') {
    const e = document.createElement(tag)
    e.className = className
    e.textContent = text
    return e
  }
  function radio(name: string, value: string) {
    const input = document.createElement('input')
    input.type = 'radio'
    input.name = name
    input.value = value
    return input
  }

  open.forEach((d, i) => {
    const label = element('label', 'day')
    const input = radio('day', iso(d))
    input.checked = i === 0
    const name = element('span', '', d.toLocaleDateString('en-GB', { weekday: 'short' }))
    const number = element('b', '', String(d.getDate()))
    input.setAttribute('aria-label', long.format(d))
    label.append(input, name, number)
    strip.append(label)
  })

  function draw() {
    const { minutes } = chosen()
    picked = undefined
    diary.replaceChildren()
    for (let c = 0; c < CELLS; c++) {
      const hour = element('span', c % 2 ? 'hour half' : 'hour', clock(at(c)))
      hour.style.setProperty('--c', String(c))
      hour.setAttribute('aria-hidden', 'true')
      diary.append(hour)
    }
    people.forEach((person, p) => {
      const name = element('span', 'name', person)
      name.style.setProperty('--p', String(p))
      diary.append(name)
      const free = starts(day(), p, minutes)
      busy(day(), p).forEach((taken, c) => {
        const can = free.includes(c)
        const cell = element(can ? 'label' : 'span', can ? 'cell' : taken ? 'cell taken' : 'cell short')
        cell.style.setProperty('--p', String(p))
        cell.style.setProperty('--c', String(c))
        if (can) {
          const input = radio('start', `${p} ${c}`)
          input.setAttribute('aria-label', `${clock(at(c))} with ${person}`)
          cell.append(input, element('span', '', clock(at(c))))
        }
        diary.append(cell)
      })
    })
    const any = diary.querySelector('input')
    say(
      any
        ? 'Choose a light block. The hairs are chairs already taken.'
        : 'Nothing free that day for this service. Try another one.',
    )
  }

  function pick(person: number, cell: number) {
    const { minutes } = chosen()
    picked = { person, cell }
    let block = diary.querySelector<HTMLElement>('.pick')
    if (!block) {
      block = element('span', 'pick')
      block.setAttribute('aria-hidden', 'true')
      diary.append(block)
    }
    block.textContent = clock(at(cell))
    block.style.setProperty('--p', String(person))
    block.style.setProperty('--c', String(cell))
    block.style.setProperty('--n', String(Math.ceil(minutes / hours.step)))
    say(
      `${long.format(date())} at ${clock(at(cell))} with ${people[person]}, until ${clock(at(cell) + minutes)}.`,
    )
  }

  function say(text: string, near: { person: number; cell: number }[] = []) {
    status.replaceChildren(text)
    if (!near.length) return
    const list = element('div', 'options')
    status.append(list)
    for (const n of near) {
      const button = element('button', 'near', `${clock(at(n.cell))} with ${people[n.person]}`)
      button.type = 'button'
      button.addEventListener('click', () => {
        const input = diary.querySelector<HTMLInputElement>(`input[value="${n.person} ${n.cell}"]`)
        input?.click()
        input?.focus()
      })
      list.append(button)
    }
  }

  function check(name: string, good: (value: string) => boolean, text: string, empty = text) {
    const input = form.elements.namedItem(name) as HTMLInputElement
    const ok = good(input.value.trim())
    input.setAttribute('aria-invalid', String(!ok))
    const fault = form.querySelector(`#${name}-fault`)
    if (fault) fault.textContent = ok ? '' : input.value.trim() ? text : empty
    return ok ? undefined : input
  }

  service.addEventListener('change', draw)
  strip.addEventListener('change', draw)
  diary.addEventListener('change', (event) => {
    const [person, cell] = (event.target as HTMLInputElement).value.split(' ').map(Number)
    pick(person as number, cell as number)
  })

  form.addEventListener('submit', async (event) => {
    event.preventDefault()
    if (!picked) {
      say('First choose a time in the diary.')
      return diary.querySelector('input')?.focus()
    }
    const wrong = [
      check('name', (v) => v.length > 1, 'We need a name to call you.'),
      check(
        'phone',
        (v) => /^\+?\d{9,15}$/.test(v.replace(/[\s().-]/g, '')),
        'That number is too short or has letters.',
        'We need a number to reach you.',
      ),
    ].find(Boolean)
    if (wrong) return wrong.focus()

    const { person, cell } = picked
    const what = chosen()
    send.disabled = true
    const answer = await book(day(), person, cell, what.minutes)
    send.disabled = false
    if (!answer.ok) {
      draw()
      const near = people
        .flatMap((_, p) => starts(day(), p, what.minutes).map((c) => ({ person: p, cell: c })))
        .sort((a, b) => Math.abs(a.cell - cell) - Math.abs(b.cell - cell) || a.person - b.person)
        .slice(0, 3)
      return say(`Somebody took ${clock(at(cell))} with ${people[person]} a moment ago. The nearest:`, near)
    }
    id = answer.id
    const fill = (name: string, text: string) => ticket.querySelector(`[data-${name}]`)?.replaceChildren(text)
    fill('time', clock(at(cell)))
    fill('date', long.format(date()))
    fill('who', (form.elements.namedItem('name') as HTMLInputElement).value.trim())
    fill(
      'what',
      `${what.group === 'Colour' ? `${what.name} colour` : `${what.name}, ${what.group.toLowerCase()}`} with ${people[person]}`,
    )
    fill('price', `£${what.pounds}`)
    fill('until', `${what.minutes} minutes`)
    form.hidden = true
    ticket.hidden = false
    ticket.querySelector('[data-kept]')?.replaceChildren()
    ticket.focus({ preventScroll: true })
    ticket.scrollIntoView({ block: 'start' })
  })

  ticket.querySelector('[data-cancel]')?.addEventListener('click', () => {
    cancel(id)
    ticket.hidden = true
    form.hidden = false
    draw()
    say('Cancelled. The time is free again.')
    status.focus()
  })

  addEventListener('click', (event) => {
    const link = (event.target as Element).closest<HTMLElement>('[data-service]')
    if (!link?.dataset.service) return
    // A booking is never cancelled by looking at another service.
    if (form.hidden)
      return ticket
        .querySelector('[data-kept]')
        ?.replaceChildren('You already have this chair. Cancel it to book another.')
    service.value = link.dataset.service
    draw()
  })

  form.addEventListener('input', (event) => {
    const input = event.target as HTMLInputElement
    if (input.getAttribute('aria-invalid') !== 'true') return
    input.removeAttribute('aria-invalid')
    form.querySelector(`#${input.name}-fault`)?.replaceChildren()
  })

  form.classList.add('live')
  draw()
}
