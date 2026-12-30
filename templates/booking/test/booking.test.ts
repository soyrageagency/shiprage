import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { before, beforeEach, test } from 'node:test'
import { PGlite } from '@electric-sql/pglite'
import { btree_gist } from '@electric-sql/pglite/contrib/btree_gist'
import { createApp } from '../src/app.ts'
import type { Db, Slot } from '../src/bookings.ts'
import { network } from '../src/limit.ts'
import { sendDue } from '../src/messages.ts'

const ORIGIN = 'https://salon.test'
const lite = new PGlite({ extensions: { btree_gist } })
const db: Db = { query: (text, values) => lite.query(text, values) as never }
let app = createApp(db, { secret: 'a secret only for these tests, 32+', origin: ORIGIN })

/** The next Tuesday that is at least a week away, as YYYY-MM-DD. */
const tuesday = (() => {
  const day = new Date(Date.now() + 7 * 864e5)
  while (day.getUTCDay() !== 2) day.setUTCDate(day.getUTCDate() + 1)
  return day.toISOString().slice(0, 10)
})()

const slots = async (day = tuesday, service = 1) =>
  (await (await app.request(`/api/slots?service=${service}&day=${day}`)).json()) as (Omit<Slot, 'starts'> & { starts: string })[]
const post = (path: string, body: unknown, origin = ORIGIN) =>
  app.request(path, { method: 'POST', headers: { 'Content-Type': 'application/json', Origin: origin }, body: JSON.stringify(body) })
const order = (starts: string, more = {}) => ({
  request: crypto.randomUUID(), service: 1, starts, name: 'Marta Ruiz', phone: '+34 600 00 00 01', email: 'marta@example.com', ...more,
})

before(async () => {
  await lite.exec(await readFile(new URL('../schema.sql', import.meta.url), 'utf8'))
})

beforeEach(async () => {
  app = createApp(db, { secret: 'a secret only for these tests, 32+', origin: ORIGIN })
  await lite.exec(`
    RESET ROLE;
    TRUNCATE shop, service, staff, staff_service, hours, time_off, booking, message RESTART IDENTITY CASCADE;
    INSERT INTO shop (name) VALUES ('Test salon');
    INSERT INTO service (name, minutes, tidy) VALUES ('Cut', 45, 0), ('Colour', 120, 15);
    INSERT INTO staff (name) VALUES ('Ana'), ('Luis');
    INSERT INTO staff_service VALUES (1, 1), (1, 2), (2, 1);
    INSERT INTO hours SELECT s, d, '10:00', '14:00' FROM generate_series(1, 2) s, generate_series(1, 7) d;
    SET ROLE booking_api;`)
})

test('offers only starts that fit before closing, in local time', async () => {
  const free = await slots()
  const local = (iso: string) => new Date(iso).toLocaleTimeString('es-ES', { timeZone: 'Europe/Madrid', hour: '2-digit', minute: '2-digit' })
  assert.equal(local(free[0]!.starts), '10:00')
  assert.equal(local(free.at(-1)!.starts), '13:15')
  assert.deepEqual(free[0]!.staff, [1, 2])
})

test('hours stay right on the day the clocks change', async () => {
  await lite.exec(`RESET ROLE; UPDATE shop SET horizon = '9 years'`)
  // 28 March 2032: Spain moves from UTC+1 to UTC+2 that night.
  assert.equal((await slots('2032-03-27'))[0]!.starts, '2032-03-27T09:00:00.000Z')
  assert.equal((await slots('2032-03-28'))[0]!.starts, '2032-03-28T08:00:00.000Z')
})

test('ten people want the same chair at once and one gets it', async () => {
  const [first] = await slots()
  const answers = await Promise.all(
    Array.from({ length: 10 }, (_, i) => post('/api/bookings', order(first!.starts, { staff: 1, phone: `60000001${i}` }))),
  )
  assert.equal(answers.filter((a) => a.status === 201).length, 1)
  assert.equal(answers.filter((a) => a.status === 409).length, 9)
})

test('the database itself refuses an overlap', async () => {
  await lite.exec('RESET ROLE')
  const insert = `INSERT INTO booking (request, service_id, staff_id, starts, busy, name, phone)
    VALUES (gen_random_uuid(), 1, 1, now(), tstzrange(now(), now() + interval '45 min'), 'x', 'y')`
  await lite.exec(insert)
  await assert.rejects(lite.exec(insert), /one_client_at_a_time/)
})

test('without a preference the second client goes to the other person', async () => {
  const [first] = await slots()
  const a = (await (await post('/api/bookings', order(first!.starts))).json()) as { staff: string }
  const b = (await (await post('/api/bookings', order(first!.starts))).json()) as { staff: string }
  assert.deepEqual([a.staff, b.staff].sort(), ['Ana', 'Luis'])
  assert.equal((await slots())[0]!.starts > first!.starts, true)
})

test('a double tap books once', async () => {
  const same = order((await slots())[0]!.starts)
  const ids = await Promise.all([post('/api/bookings', same), post('/api/bookings', same)].map(async (r) => ((await (await r).json()) as { id: string }).id))
  assert.equal(ids[0], ids[1])
  assert.equal((await lite.query('SELECT FROM booking')).rows.length, 1)
})

test('refuses times that were never offered, holidays and bad data', async () => {
  const [first] = await slots()
  const odd = new Date(new Date(first!.starts).getTime() + 7 * 60e3).toISOString()
  assert.equal((await post('/api/bookings', order(odd))).status, 409)
  await lite.exec('RESET ROLE')
  await lite.query(`INSERT INTO time_off SELECT id, tstzrange($1::timestamptz, $1::timestamptz + interval '1 hour') FROM staff`, [first!.starts])
  assert.equal((await post('/api/bookings', order(first!.starts))).status, 409)
  assert.equal((await post('/api/bookings', order(first!.starts, { phone: 'call me' }))).status, 400)
  assert.equal((await app.request('/api/slots?service=1&day=tomorrow')).status, 400)
})

test('one phone cannot fill the diary', async () => {
  const free = await slots()
  const codes: number[] = []
  for (const i of [0, 3, 6, 9]) codes.push((await post('/api/bookings', order(free[i]!.starts))).status)
  assert.deepEqual(codes, [201, 201, 201, 429])
})

test('cancelling needs the signed ticket, frees the slot and stops the reminder', async () => {
  const [first] = await slots()
  const { ticket } = (await (await post('/api/bookings', order(first!.starts, { staff: 1 }))).json()) as { ticket: string }
  assert.equal((await post('/api/bookings/cancel', { ticket: `${ticket.slice(0, -2)}xx` })).status, 404)
  assert.equal((await post('/api/bookings/view', { ticket })).status, 200)
  assert.equal((await post('/api/bookings/cancel', { ticket })).status, 200)
  assert.equal((await post('/api/bookings/cancel', { ticket })).status, 409)
  assert.deepEqual((await slots())[0]!.staff, [1, 2])
  const { rows } = await lite.query<{ kind: string }>('SELECT kind FROM message')
  assert.deepEqual(rows.map((r) => r.kind), ['cancelled'])
})

test('a page on another site cannot book', async () => {
  const response = await app.request('/api/bookings', {
    method: 'POST', headers: { 'Content-Type': 'text/plain', Origin: 'https://evil.test' }, body: JSON.stringify(order((await slots())[0]!.starts)),
  })
  assert.equal(response.status, 403)
})

test('messages are sent once and tried again after a failure', async () => {
  await post('/api/bookings', order((await slots())[0]!.starts))
  assert.equal(await sendDue(db, async () => { throw new Error('mail server down') }), 0)
  assert.equal(await sendDue(db, async () => {}), 0, 'waits before trying again')
  await lite.exec(`UPDATE message SET due = now() WHERE kind = 'confirmed'`)
  const kinds: string[] = []
  assert.equal(await sendDue(db, async (m) => { kinds.push(m.kind) }), 1)
  assert.deepEqual(kinds, ['confirmed'])
  assert.equal(await sendDue(db, async () => {}), 0)
})

test('one visitor cannot flood the API, and the others do not notice', async () => {
  const from = async (ip: string) =>
    app.request('/api/bookings', { method: 'POST', body: '{}', headers: { 'Content-Type': 'application/json', Origin: ORIGIN, 'X-Forwarded-For': ip } })
  // A forged first address does not help: only the one the proxy adds at the end counts.
  const codes = await Promise.all(Array.from({ length: 21 }, (_, i) => from(`10.0.0.${i}, 203.0.113.7`).then((r: Response) => r.status)))
  assert.deepEqual([codes.filter((c) => c === 400).length, codes.filter((c) => c === 429).length], [20, 1])
  assert.equal((await from('203.0.113.8')).status, 400)
  assert.equal(network('2001:db8:1:2:aaaa::1'), network('2001:0db8:1:2::9'))
  assert.notEqual(network('2001:db8:1:2::1'), network('2001:db8:1:3::1'))
})

test('nobody reads or cancels the booking of another person', async () => {
  const free = await slots()
  const mine = (await (await post('/api/bookings', order(free[0]!.starts))).json()) as { id: string; ticket: string }
  const other = (await (await post('/api/bookings', order(free[5]!.starts, { phone: '600000002' }))).json()) as { id: string }
  const signature = mine.ticket.split('.')[1]
  for (const ticket of [other.id, `${other.id}.`, `${other.id}.${signature}`, "' OR 1=1 --"]) {
    assert.equal((await post('/api/bookings/view', { ticket })).status, 404)
    assert.equal((await post('/api/bookings/cancel', { ticket })).status, 404)
  }
})

test('the role of the API can only do its work', async () => {
  for (const sql of [
    'DELETE FROM booking',
    "UPDATE booking SET name = 'x'",
    'UPDATE service SET cents = 0',
    'INSERT INTO staff (name) VALUES (1)',
    'DROP TABLE message',
  ]) {
    await assert.rejects(lite.exec(sql), /permission denied|must be owner/, sql)
  }
})

test('personal data is erased when its time is over', async () => {
  await post('/api/bookings', order((await slots())[0]!.starts))
  await lite.exec("RESET ROLE; UPDATE booking SET starts = now() - interval '3 years'; SET ROLE booking_api")
  await lite.query('SELECT forget_old()')
  const { rows } = await lite.query('SELECT name, phone, email FROM booking')
  assert.deepEqual(rows, [{ name: '', phone: '', email: null }])
})
