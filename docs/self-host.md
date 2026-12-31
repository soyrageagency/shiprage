# Work on a server while you sleep

One container with the engine, Claude Code and Chromium. You sign in once, leave the work decided in
the evening and read one page in the morning.

```bash
git clone https://github.com/soyrageagency/shiprage && cd shiprage
mkdir -p ../shiprage-work && sudo chown 1000:1000 ../shiprage-work
docker compose -f docker/compose.yml build
docker compose -f docker/compose.yml run --rm studio claude     # sign in, then /exit
docker compose -f docker/compose.yml run --rm studio            # clients and interviews
docker compose -f docker/compose.yml run --rm -d night          # good night
```

To start every night at 23:00, add this to `crontab -e`:

```
0 23 * * 1-5 cd /srv/shiprage && docker compose -f docker/compose.yml run --rm -T night >> night.log 2>&1
```

## What it does at night

| Client | Work |
|---|---|
| Interview closed, no demo | Builds the demo |
| Demo approved by the client | Builds the real site |
| Anything else | Nothing. The report says what it waits for |

Each client has its own session, log (`clients/<client>/docs/night/`) and port. `clients/morning.md` puts the
results together. Nothing is approved, sent or published without you.

`JOBS=3 LIMIT=120` before the command changes how many clients run at once and the minutes for each. Every
session uses your Claude plan or API credit: start with one client and look at the cost.

## Safety

- Sessions run in Claude Code's `auto` permission mode, without root, and can write only in `/work`. The container does not include Codex yet.
- `SHIPRAGE_PERMISSION_MODE=bypassPermissions` removes every question. The engine accepts it only inside the
  container. The container still has internet access, so do not put secrets in `/work`.
- The demo ports listen on `127.0.0.1`. Look at them through an SSH tunnel, not by opening the firewall.
  A dev server inside the container must be started with `--host` to be reachable.
- Your sign-in lives in the `claude` volume. `docker compose -f docker/compose.yml down -v` deletes it.

Blender is not included: 3D scenes are slow without a graphics card. Render them on your computer.
