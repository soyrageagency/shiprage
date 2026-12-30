import type { Db } from './bookings.ts'

export interface Message {
  id: string
  kind: 'confirmed' | 'reminder' | 'cancelled'
  booking_id: string
  starts: Date
  name: string
  email: string
  service: string
  staff: string
}

/**
 * Sends what is due. A message is taken by moving it ten minutes ahead, so two servers never send the
 * same one and a failure is tried again later, five times at most.
 */
export async function sendDue(db: Db, send: (message: Message) => Promise<void>): Promise<number> {
  const { rows } = await db.query<Message>(
    `WITH next AS (
       SELECT id FROM message WHERE sent IS NULL AND due <= now() AND tries < 5
       ORDER BY due LIMIT 20 FOR UPDATE SKIP LOCKED
     ), taken AS (
       UPDATE message m SET tries = tries + 1, due = now() + interval '10 minutes'
       FROM next WHERE m.id = next.id RETURNING m.id, m.kind, m.booking_id
     )
     SELECT t.id, t.kind, t.booking_id, b.starts, b.name, b.email, s.name AS service, p.name AS staff
     FROM taken t JOIN booking b ON b.id = t.booking_id
     JOIN service s ON s.id = b.service_id JOIN staff p ON p.id = b.staff_id`,
  )
  let sent = 0
  for (const message of rows) {
    try {
      await send(message)
      await db.query('UPDATE message SET sent = now() WHERE id = $1', [message.id])
      sent++
    } catch (error) {
      console.error(`message ${message.id} (${message.kind}) not sent: ${(error as { code?: string }).code ?? 'unknown'}`)
    }
  }
  return sent
}
