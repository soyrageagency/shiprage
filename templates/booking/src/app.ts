import { type Context, Hono } from 'hono'
import { bodyLimit } from 'hono/body-limit'
import { csrf } from 'hono/csrf'
import { HTTPException } from 'hono/http-exception'
import { secureHeaders } from 'hono/secure-headers'
import { z } from 'zod'
import { book, cancel, type Db, find, readTicket, slots, ticket } from './bookings.ts'
import { limit, network } from './limit.ts'

const Query = z.object({ service: z.coerce.number().int().positive(), day: z.iso.date() })
const Ticket = z.object({ ticket: z.string().max(200) })
const Order = z.object({
  request: z.uuid(),
  service: z.number().int().positive(),
  starts: z.iso.datetime({ offset: true }),
  staff: z.number().int().positive().optional(),
  name: z.string().trim().min(2).max(80),
  phone: z
    .string()
    .transform((value) => value.replace(/[\s().-]/g, ''))
    .pipe(z.string().regex(/^\+?\d{9,15}$/)),
  email: z.email().max(200).optional(),
})

/** Answers carry a code, not a sentence: the page says it in the visitor's language. */
export function createApp(db: Db, options: { secret: string; origin: string }) {
  const app = new Hono()
  // The proxy writes this header and nobody else can reach the API: see deploy/compose.yml.
  const visitor = (c: Context) => network(c.req.header('X-Forwarded-For')?.split(',').at(-1)?.trim() ?? 'direct')
  app.use(secureHeaders())
  app.use(csrf({ origin: options.origin }))
  app.use(bodyLimit({ maxSize: 8 * 1024 }))
  app.get('/api/*', limit(120, 60, visitor))
  app.post('/api/*', limit(20, 600, visitor))

  // Answers only if the database answers too. The monitor asks every minute.
  app.get('/api/health', async (c) => {
    await db.query('SELECT 1')
    return c.json({ ok: true })
  })

  // Services that can be booked, with their length and price.
  app.get('/api/services', async (c) => {
    const { rows } = await db.query('SELECT id, name, minutes, cents FROM service WHERE active ORDER BY id')
    return c.json(rows)
  })

  // Free times of one day for one service.
  app.get('/api/slots', async (c) => {
    const query = Query.safeParse(c.req.query())
    if (!query.success) return c.json({ error: 'invalid' }, 400)
    c.header('Cache-Control', 'no-store')
    return c.json(await slots(db, query.data.service, query.data.day))
  })

  // Saves a booking. If somebody was faster it answers `taken`, and the page offers other times.
  app.post('/api/bookings', async (c) => {
    const order = Order.safeParse(await c.req.json().catch(() => null))
    if (!order.success) return c.json({ error: 'invalid', fields: order.error.issues.map((i) => i.path[0]) }, 400)
    const result = await book(db, order.data)
    if (result === 'taken') return c.json({ error: result }, 409)
    if (result === 'too-many') return c.json({ error: result }, 429)
    return c.json({ ...result, ticket: ticket(result.id, options.secret) }, 201)
  })

  // Shows or cancels one booking, with its signed ticket. Never by GET: mail scanners open every link.
  app.post('/api/bookings/:action{view|cancel}', async (c) => {
    const body = Ticket.safeParse(await c.req.json().catch(() => null))
    const id = body.success ? readTicket(body.data.ticket, options.secret) : undefined
    if (!id) return c.json({ error: 'not-found' }, 404)
    if (c.req.param('action') === 'cancel') {
      return (await cancel(db, id)) ? c.json({ ok: true }) : c.json({ error: 'too-late' }, 409)
    }
    const booking = await find(db, 'id', id)
    return booking ? c.json(booking) : c.json({ error: 'not-found' }, 404)
  })

  app.onError((error, c) => {
    if (error instanceof HTTPException) return c.json({ error: 'refused' }, error.status)
    // Only the kind of error: messages can carry names and phone numbers.
    console.error('request failed', c.req.method, c.req.path, error.name, (error as { code?: string }).code ?? '')
    return c.json({ error: 'server' }, 500)
  })
  return app
}
