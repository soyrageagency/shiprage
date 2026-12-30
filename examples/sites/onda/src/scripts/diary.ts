// A diary with sample bookings, so the form can be tried without a server. It answers like the API in
// templates/booking of shiprage: free times, `taken` when somebody was faster, and a way to cancel.

import { hours, people } from '../data/salon'

export type Answer = { ok: true; id: string } | { ok: false; error: 'taken' }

export const CELLS = (hours.closes - hours.opens) / hours.step
export const clock = (minutes: number) =>
  `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, '0')}`
export const at = (cell: number) => hours.opens + cell * hours.step

const mine = new Set<string>()
const raced = new Set<string>()

/** The same day always has the same bookings. */
function random(seed: string) {
  let h = 2166136261
  for (const c of seed) h = Math.imul(h ^ c.charCodeAt(0), 16777619)
  return () => {
    h = Math.imul(h ^ (h >>> 15), 2246822507) ^ Math.imul(h ^ (h >>> 13), 3266489909)
    h ^= h >>> 16
    return (h >>> 0) / 4294967296
  }
}

export function busy(day: string, person: number): boolean[] {
  const next = random(`${day} ${people[person]}`)
  const cells = Array<boolean>(CELLS).fill(false)
  for (let c = Math.floor(next() * 3); c < CELLS; ) {
    const long = 2 + Math.floor(next() * 3)
    if (next() < 0.52) cells.fill(true, c, c + long)
    c += long + Math.floor(next() * 2)
  }
  return cells.map(
    (taken, c) => taken || mine.has(`${day} ${person} ${c}`) || raced.has(`${day} ${person} ${c}`),
  )
}

const length = (minutes: number) => Math.ceil(minutes / hours.step)

/** Cells where a service of this length can begin. */
export function starts(day: string, person: number, minutes: number): number[] {
  const cells = busy(day, person)
  const long = length(minutes)
  return cells.flatMap((_, c) => (c + long <= CELLS && !cells.slice(c, c + long).includes(true) ? [c] : []))
}

export function days(from: Date, count: number): Date[] {
  const out: Date[] = []
  for (
    const day = new Date(from.getFullYear(), from.getMonth(), from.getDate() + 1, 12);
    out.length < count;
    day.setDate(day.getDate() + 1)
  ) {
    if (!hours.closed.includes(day.getDay())) out.push(new Date(day))
  }
  return out
}

/** The first one who tries Ada's first free time of the afternoon finds out that somebody was faster. */
export async function book(day: string, person: number, cell: number, minutes: number): Promise<Answer> {
  await new Promise((done) => setTimeout(done, 500))
  const first = starts(day, 0, minutes).find((c) => at(c) >= 900)
  if (person === 0 && cell === first && raced.size === 0) {
    raced.add(`${day} ${person} ${cell}`)
    return { ok: false, error: 'taken' }
  }
  if (!starts(day, person, minutes).includes(cell)) return { ok: false, error: 'taken' }
  for (let c = cell; c < cell + length(minutes); c++) mine.add(`${day} ${person} ${c}`)
  return { ok: true, id: `${day} ${person} ${cell} ${length(minutes)}` }
}

export function cancel(id: string) {
  const [day, person, cell, long] = id.split(' ')
  for (let c = Number(cell); c < Number(cell) + Number(long); c++) mine.delete(`${day} ${person} ${c}`)
}
