import { serve } from '@hono/node-server'
import { createTransport } from 'nodemailer'
import { Pool } from 'pg'
import { createApp } from './app.ts'
import { ticket } from './bookings.ts'
import { type Message, sendDue } from './messages.ts'

function need(name: string): string {
  const value = process.env[name]
  if (!value) throw new Error(`Missing environment variable ${name}. See .env.example`)
  return value
}

const secret = need('TICKET_SECRET')
if (secret.length < 32) throw new Error('TICKET_SECRET needs 32 characters or more: openssl rand -hex 32')
const origin = need('ORIGIN')
const locale = process.env.LOCALE ?? 'es-ES'
const zone = process.env.ZONE ?? 'Europe/Madrid'

const db = new Pool({ connectionString: need('DATABASE_URL'), max: 10 })
const mail = createTransport(need('SMTP_URL'))

// Placeholder words: write them with the client's voice (`site-copy`) and in every language of the site.
const SUBJECT = { confirmed: 'Tu cita está reservada', reminder: 'Tu cita es mañana', cancelled: 'Cita anulada' }

async function send(message: Message): Promise<void> {
  const when = new Intl.DateTimeFormat(locale, { dateStyle: 'full', timeStyle: 'short', timeZone: zone }).format(message.starts)
  const lines = [`Hola, ${message.name}:`, '', `${message.service} con ${message.staff}`, when]
  if (message.kind !== 'cancelled') {
    lines.push('', `Cambiar o anular: ${origin}/cita#${ticket(message.booking_id, secret)}`)
  }
  await mail.sendMail({ from: need('MAIL_FROM'), to: message.email, subject: SUBJECT[message.kind], text: lines.join('\n') })
}

const server = serve({ fetch: createApp(db, { secret, origin }).fetch, port: Number(process.env.PORT ?? 3000) })
const timer = setInterval(() => sendDue(db, send).catch(() => console.error('messages: database not available')), 30_000)
const cleaner = setInterval(() => db.query('SELECT forget_old()').catch(() => console.error('forget_old failed')), 86_400_000)

for (const signal of ['SIGINT', 'SIGTERM'] as const) {
  process.once(signal, () => {
    clearInterval(timer)
    clearInterval(cleaner)
    server.close(() => db.end().then(() => process.exit(0)))
  })
}
