# Security plan

Copy the table to `docs/security.md`, in the client's language. For each line: how it is done **here**, the
file, and how it was checked. "Not needed" with a reason is a valid answer. "Done" without a check is not.

## Before writing code

Five lines: what is worth stealing or breaking, who would want to, how they would get in, what happens if they
do, and what we do that day.

## What every project covers

| Risk | What we do | How it is checked |
|---|---|---|
| **Seeing another person's data** (IDOR) | Every read and change checks the owner. Public links carry a signature, not only an id | A test with another person's id and a borrowed signature |
| **Too many requests**, forms used as a weapon | Limit by visitor in the API, limit by phone in the rules, size of body, `Retry-After` | A test sends one more than allowed |
| **Guessed passwords** | Staff with passkeys, sign-up closed, sessions that expire and can be ended | Try the closed sign-up |
| **SQL injection** | Parameters only. No text joined into a query | Search the code; a test with a quote |
| **Script injection** (XSS) | Everything escaped, `Content-Security-Policy` without `unsafe-inline` in scripts | `shiprage scan` |
| **Another site acting for the visitor** (CSRF) | Origin checked, cookies `HttpOnly`, `Secure`, `SameSite` | A test from another origin gets 403 |
| **A hole in the API** | Its database role can only do its work. No deleting, no altering | A test tries and is refused |
| **Data where it should not be** | Zod drops unknown fields. Answers list their columns, never `SELECT *` | Read the answers |
| **Exposed database** | Internal network, no published port | `docker compose ps`, a scan from outside |
| **Stolen secrets** | `.env` with permission 600, a different value for each use, never in the repository | The secret guard, `git log -p` |
| **Break-in through a library** | Few of them, locked versions, `pnpm audit` in CI, weekly updates | CI |
| **Container escape** | No root, no capabilities, read-only disk, memory and process limits | `docker inspect` |
| **The server** | SSH key only, no root, firewall, automatic updates, fail2ban | `sshd -T`, `ufw status` |
| **Lost data** | Daily copy, encrypted, on another machine that the server cannot erase | **Restore one.** Write the date |
| **Nobody notices** | Alerts for down, disk, memory and errors | Stop a container and wait for the email |
| **Too much personal data** | Ask for less, erase it on a date, keep it out of the logs | The date in the database, read the logs |

## Payments, files, health

- **Payments**: the provider's page. The order is paid when the signed notification arrives, not when the
  visitor comes back. Amounts are calculated on the server.
- **Uploads**: type by content, size limit, new name, outside the public folder, served from another origin.
- **Health data** (clinics, therapy): do not ask for the reason of the visit in a web form. If it is needed, the
  client's adviser decides first. See `eu-compliance`.

## If something happens

One page in the plan: who decides, how to close the door (`docker compose stop api`), what to keep before
touching anything, how to change every secret, how to restore. In the EU a leak of personal data may
have to be reported within 72 hours: the adviser's phone number goes here.

## Be honest

No system is unbreakable; never write that it is. Say what was tested, what was not, and what remains open. A
review by someone who did not write the code is worth asking for when there is money or health involved.
