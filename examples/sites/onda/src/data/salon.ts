// Everything the salon may want to change: services, prices, people, colours and hours. Sample data.

export type Fall = 'straight' | 'wavy' | 'curly'

export interface Service {
  id: string
  name: string
  minutes: number
  pounds: number
  what: string
}

export interface Hair {
  name: string
  /** Frame of the film that shows it. */
  frame: number
  how: string
  services: Service[]
}

export const hair: Record<Fall, Hair> = {
  straight: {
    name: 'Straight',
    frame: 0,
    how: 'Every line shows. We cut it wet, dry it, and go over the ends again, because straight hair hides nothing.',
    services: [
      {
        id: 'straight-cut',
        name: 'Cut',
        minutes: 45,
        pounds: 42,
        what: 'Wash, cut and a second pass once it is dry.',
      },
      {
        id: 'straight-dry',
        name: 'Cut and blow-dry',
        minutes: 60,
        pounds: 54,
        what: 'The same, finished with a brush.',
      },
      {
        id: 'straight-treat',
        name: 'Smoothing',
        minutes: 90,
        pounds: 85,
        what: 'For hair that lifts when it rains. Lasts about ten weeks.',
      },
      { id: 'straight-fringe', name: 'Fringe', minutes: 15, pounds: 12, what: 'Between cuts, dry.' },
    ],
  },
  wavy: {
    name: 'Wavy',
    frame: 24,
    how: 'A wave needs weight to fall and air to move. We cut layers you cannot see and let it dry on its own.',
    services: [
      {
        id: 'wavy-cut',
        name: 'Cut',
        minutes: 50,
        pounds: 48,
        what: 'Wash and long layers, following the wave.',
      },
      {
        id: 'wavy-air',
        name: 'Cut and air-dry',
        minutes: 75,
        pounds: 60,
        what: 'We set the wave by hand. No heat.',
      },
      {
        id: 'wavy-set',
        name: 'Wave set',
        minutes: 40,
        pounds: 34,
        what: 'For one evening, without cutting.',
      },
      { id: 'wavy-fringe', name: 'Fringe', minutes: 15, pounds: 12, what: 'Between cuts, dry.' },
    ],
  },
  curly: {
    name: 'Curly',
    frame: 48,
    how: 'It looks shorter dry than wet, so we cut it dry, curl by curl. What you see in the mirror is what you take home.',
    services: [
      { id: 'curly-cut', name: 'Dry cut', minutes: 75, pounds: 62, what: 'Curl by curl, then wash.' },
      {
        id: 'curly-define',
        name: 'Cut and definition',
        minutes: 105,
        pounds: 82,
        what: 'The dry cut, and each curl set with cream.',
      },
      {
        id: 'curly-wash',
        name: 'Wash and definition',
        minutes: 60,
        pounds: 45,
        what: 'For the weeks in between.',
      },
      { id: 'curly-fringe', name: 'Fringe', minutes: 20, pounds: 15, what: 'Dry, always.' },
    ],
  },
}

export const colours: Service[] = [
  { id: 'colour-ink', name: 'Ink', minutes: 90, pounds: 64, what: 'Black with a blue light' },
  { id: 'colour-coffee', name: 'Coffee', minutes: 90, pounds: 64, what: 'The darkest brown' },
  { id: 'colour-copper', name: 'Copper', minutes: 105, pounds: 72, what: 'Red that looks born with you' },
  { id: 'colour-honey', name: 'Honey', minutes: 120, pounds: 88, what: 'Warm, two shades lighter' },
  { id: 'colour-sand', name: 'Sand', minutes: 150, pounds: 110, what: 'Cool blonde, no yellow' },
  { id: 'colour-peony', name: 'Peony', minutes: 180, pounds: 135, what: 'For people who are sure' },
]

export const people = ['Ada', 'Nerea', 'Tom'] as const

/** Minutes after midnight. Closed on Sunday and Monday. */
export const hours = { opens: 600, closes: 1230, step: 30, closed: [0, 1] }

export const services = [
  ...Object.values(hair).flatMap((h) => h.services.map((s) => ({ ...s, group: `${h.name} hair` }))),
  ...colours.map((s) => ({ ...s, group: 'Colour' })),
]
