# A server that looks after itself

## Size

| Work | Memory | Notes |
|---|---|---|
| Static sites | 1 to 2 GB | Dozens fit |
| Site, backend and PostgreSQL | 4 GB | The settings in the booking template |
| Shop, search, several backends | 8 GB | Database on its own disk |
| mailcow | 6 to 8 GB | On its own server |

NVMe disk, IPv4 and IPv6, a data centre near the visitors, snapshots included. Compare the yearly price.

## First hour

1. On your computer: `ssh-keygen -t ed25519`. The private key never leaves it. Protect it with a passphrase.
2. `scp harden.sh root@server:` and `bash harden.sh deploy "<public key>"`.
3. **Leave that window open.** Enter as the new user in another one. Only then close the first.
4. `sudo sshd -T | grep -E 'permitrootlogin|passwordauthentication'` says `no` twice. `sudo ufw status` shows 22, 80, 443.

`harden.sh` lets this user become root without a password, because it has none and enters with a key. Whoever
has the key has the server: one key for each person, removed the day they leave.

Docker opens ports around the firewall. The script makes them listen only on the machine itself, so a database
published by mistake stays private. What must be public says `0.0.0.0:` in its compose file.

## Fast

- Caddy serves the site from disk with HTTP/3 and compression. Build Brotli and Zstandard files in advance for
  large assets.
- PostgreSQL: `shared_buffers` 25 % of the memory it may use, `effective_cache_size` about 75 %,
  `random_page_cost` 1.1 on NVMe. Then **measure**: `pg_stat_statements` says which query to fix, and an index
  usually wins more than any setting.
- A pool of about 10 connections. More connections make a small server slower.

## Stable

- `restart: unless-stopped`, a health check, a memory limit and rotated logs in every service.
- Fixed versions of images. Update on a chosen day, after a copy, and look at the site afterwards.
- Beszel sends an email when something is down or filling up. Also watch the site **from outside**, from another
  machine: a server that is off cannot tell you.

## Copies

Three copies, two places, one that the server cannot erase.

1. `pg_dump` every night to `backups/` (in the template).
2. `restic` sends that folder, encrypted, to another machine running restic's `rest-server` in **append-only**
   mode. If someone takes this server, the copies stay.
3. Old copies are removed from the other machine: `restic forget --keep-daily 7 --keep-weekly 5 --keep-monthly 12 --prune`.
4. The restic password is also on paper with the owner. Without it there is no copy.
5. Restore into an empty database before launch and every three months. Write the date in `docs/security.md`.

## Publish

`pnpm build`, then `rsync -a --delete dist/ deploy@server:/srv/<client>/next/`, then swap the folder
name. Keep the previous one: going back is swapping again. For backends, build the image with the commit as
its tag, and migrate the database with changes that the old version also understands.
