import type { Context, MiddlewareHandler } from 'hono'

/** One home or office. An IPv6 customer owns a whole /64, so the last half does not count. */
export function network(address: string): string {
  if (!address.includes(':')) return address
  if (address.startsWith('::ffff:') && address.includes('.')) return address.slice(7)
  const [head = '', tail] = address.split('::')
  const start = head ? head.split(':') : []
  const end = tail ? tail.split(':') : []
  const gap = tail === undefined ? 0 : Math.max(0, 8 - start.length - end.length)
  return [...start, ...Array<string>(gap).fill('0'), ...end].slice(0, 4).map((part) => part.replace(/^0+(?=.)/, '')).join(':')
}

/**
 * Requests allowed per visitor and window. Counted in memory: this API runs as one container. With
 * several, move the count to PostgreSQL.
 */
export function limit(max: number, seconds: number, who: (c: Context) => string): MiddlewareHandler {
  const seen = new Map<string, { count: number; until: number }>()
  return async (c, next) => {
    const now = Date.now()
    if (seen.size > 20_000) for (const [key, entry] of seen) if (entry.until < now) seen.delete(key)
    const key = who(c)
    let entry = seen.get(key)
    if (!entry || entry.until < now) seen.set(key, (entry = { count: 0, until: now + seconds * 1000 }))
    if (++entry.count > max) {
      c.header('Retry-After', String(Math.ceil((entry.until - now) / 1000)))
      return c.json({ error: 'slow-down' }, 429)
    }
    return next()
  }
}
