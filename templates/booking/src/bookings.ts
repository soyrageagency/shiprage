import { createHmac, timingSafeEqual } from 'node:crypto'

/** The part of a `pg` Pool this module uses. */
export interface Db {
  query<T>(text: string, values?: unknown[]): Promise<{ rows: T[] }>
}

export interface Slot {
  starts: Date
  staff: number[]
}

export interface Order {
  request: string
  service: number
  starts: string
  /** Leave it out when any person will do. */
  staff?: number | undefined
  name: string
  phone: string
  email?: string | undefined
}

export type Booked = { id: string; starts: Date; staff: string; service: string }

/** Bookings one phone number may have open, so nobody can fill the diary for fun. */
const OPEN_PER_PHONE = 3

export async function slots(db: Db, service: number, day: string): Promise<Slot[]> {
  const { rows } = await db.query<Slot>(
    `SELECT starts, array_agg(staff_id ORDER BY staff_id) AS staff
     FROM free_slots($1, $2) GROUP BY starts ORDER BY starts`,
    [service, day],
  )
  return rows
}

/** Books, or says why not. The database decides: what the page showed a minute ago is only a hint. */
export async function book(db: Db, order: Order): Promise<Booked | 'taken' | 'too-many'> {
  const before = await find(db, 'request', order.request)
  if (before) return before

  const open = await db.query(
    `SELECT id FROM booking WHERE phone = $1 AND state = 'booked' AND starts > now()`,
    [order.phone],
  )
  if (open.rows.length >= OPEN_PER_PHONE) return 'too-many'

  try {
    // With no preference, the person with fewer bookings that week attends.
    const { rows } = await db.query<{ id: string }>(
      `WITH slot AS (
         SELECT f.* FROM shop, free_slots($2, ($3::timestamptz AT TIME ZONE shop.zone)::date) f
         WHERE f.starts = $3 AND ($4::int IS NULL OR f.staff_id = $4)
         ORDER BY (SELECT count(*) FROM booking b WHERE b.staff_id = f.staff_id AND b.state = 'booked'
                   AND b.starts BETWEEN f.starts - interval '3 days' AND f.starts + interval '3 days'), f.staff_id
         LIMIT 1
       ), saved AS (
         INSERT INTO booking (request, service_id, staff_id, starts, busy, name, phone, email)
         SELECT $1, $2, staff_id, starts, busy, $5, $6, $7 FROM slot
         RETURNING id, starts, email
       ), told AS (
         INSERT INTO message (booking_id, kind, due)
         SELECT id, 'confirmed', now() FROM saved WHERE email IS NOT NULL
         UNION ALL
         SELECT id, 'reminder', starts - interval '1 day' FROM saved
         WHERE email IS NOT NULL AND starts > now() + interval '26 hours'
       )
       SELECT id FROM saved`,
      [order.request, order.service, order.starts, order.staff ?? null, order.name, order.phone, order.email ?? null],
    )
    if (!rows[0]) return 'taken'
  } catch (error) {
    // 23P01: someone else took the slot in the same instant. 23505: the same form arrived twice.
    const code = (error as { code?: string }).code
    if (code !== '23P01' && code !== '23505') throw error
  }
  return (await find(db, 'request', order.request)) ?? 'taken'
}

export async function find(db: Db, by: 'id' | 'request', value: string): Promise<Booked | undefined> {
  const { rows } = await db.query<Booked>(
    `SELECT b.id, b.starts, p.name AS staff, s.name AS service
     FROM booking b JOIN staff p ON p.id = b.staff_id JOIN service s ON s.id = b.service_id
     WHERE b.${by} = $1 AND b.state = 'booked'`,
    [value],
  )
  return rows[0]
}

/** Frees the slot. False when it is already cancelled or too late to do it online. */
export async function cancel(db: Db, id: string): Promise<boolean> {
  const { rows } = await db.query(
    `WITH gone AS (
       UPDATE booking SET state = 'cancelled' FROM shop
       WHERE id = $1 AND state = 'booked' AND starts >= now() + shop.notice
       RETURNING id, email
     ), quiet AS (
       DELETE FROM message USING gone WHERE booking_id = gone.id AND kind <> 'cancelled' AND sent IS NULL
     ), told AS (
       INSERT INTO message (booking_id, kind) SELECT id, 'cancelled' FROM gone WHERE email IS NOT NULL
     )
     SELECT id FROM gone`,
    [id],
  )
  return rows.length === 1
}

/** The link in the email: the booking and a signature. Nothing secret is stored in the database. */
export function ticket(id: string, secret: string): string {
  return `${id}.${createHmac('sha256', secret).update(id).digest('base64url')}`
}

export function readTicket(value: string, secret: string): string | undefined {
  const id = value.split('.')[0] ?? ''
  const good = Buffer.from(ticket(id, secret))
  const given = Buffer.from(value)
  return good.length === given.length && timingSafeEqual(good, given) ? id : undefined
}
