# Booking

Online bookings for a business where a person attends a person. A starting point tested by
[shiprage](https://nowrage.net): change the words and the rules, keep the guarantees.

```bash
pnpm install && pnpm test                                   # no database needed
cp .env.example .env                                        # fill it in
docker compose --env-file .env -f deploy/compose.yml up -d --build
```

| File | What it decides |
|---|---|
| `schema.sql` | Opening hours, services, who does what, and that nobody is booked twice |
| `src/bookings.ts` | Book, read and cancel |
| `src/app.ts` | The API and what it refuses |
| `src/limit.ts` | Requests allowed for each visitor |
| `src/messages.ts` | Confirmation and reminder, saved first and sent afterwards |
| `deploy/` | Container, HTTPS, database, roles and daily copy |

The API answers `{ "error": "taken" }` and similar codes. The page turns them into words.

Not included: the page where the staff see their day. It needs sign-in and is built for each client.
