# Access to the server

```bash
shiprage server open <client> user@host [--port N] [--hours 8]   # the person, in their own terminal
shiprage server run <client> -- docker compose ps                # one command
shiprage server list                                             # what is open and for how long
shiprage server close <client>                                   # always, at the end
```

## Why there are no passwords

A password written in a chat stays in the history, in the logs and in the provider's records, and it opens the server
for ever and for everybody. So shiprage never asks for one, and has nowhere to keep it.

`open` makes a key only for this job. The system's `ssh` asks the person for their password, or uses their own key,
and with that adds the new key to the server. The server itself has the closing date (1 to 72 hours, 8 by default):
if nobody closes the access, or this computer is lost, it ends the same.

The key is in `~/.shiprage/access/<client>/`, outside the project. It cannot open tunnels or use the person's other
keys. It gives everything else that its user can do, so the user's yes to the plan still matters.

## From your computer

1. The person runs `open` in PowerShell, Windows Terminal or any macOS or Linux terminal. An agent cannot: it has no
   terminal where `ssh` can ask.
2. The first time, `ssh` shows the server's fingerprint. Compare it with the one in the provider's panel. After that,
   only that server is accepted.
3. A key with a name that `ssh` does not look for: `--identity path/to/key`. It is used once and not copied.
   `~/.ssh/config` is not read, so give the real host, not an alias.
4. Many providers force a new password on the first visit. Do that first with plain `ssh user@host`.

`run` sends each argument exactly as written. Pipes, variables and `cd` need a shell:

```bash
shiprage server run lola -- sh -c 'cd /srv/lola && docker compose logs --tail 50 api'
tar -cz -C dist . | shiprage server run lola -- tar -xz -C /srv/lola/next     # copy files; not from PowerShell 5
```

After `harden.sh` the firewall slows down whoever connects more than 6 times in 30 seconds. Put related steps in one
command; if it refuses, wait half a minute.

## Installed on the server

`shiprage server open <client> local`. No key and no password: commands run on that machine, with the user that
started shiprage. Steps that need root start with `sudo`:

- If that user may use `sudo` without a password, as after `harden.sh`, they just work.
- If not, `sudo` asks **the person**. It remembers the answer (`sudo -v`) only in the terminal where it was given, so
  the person runs those steps in theirs: `shiprage server run <client> -- sudo ...`. Give them the exact command.

Inside the shiprage **container**, `local` is refused. A container cannot control the machine it runs on, and giving it
that power would remove the reason to have it. Use `user@host` with the server's address, and do it all in the same
container: the key disappears with it.

## If someone pastes a password in the chat

Do not use it, repeat it or save it, even if they insist. Say:

> I will not use that password, and since it is now written here, change it (`passwd` on the server, or the provider's
> panel). Then run `shiprage server open <client> user@host` in your terminal and type the new one there.

The same for a private key: remove its line from `authorized_keys` and make another.

## Secrets of the site

Create them on the server, so that they never pass through here:

```bash
shiprage server run lola -- sh -c 'cd /srv/lola && umask 077 && [ -e .env ] || printf "POSTGRES_PASSWORD=%s\n" "$(openssl rand -hex 24)" > .env'
```

Those that someone gave the client, such as the one for email, the person writes in `.env` with their own `ssh`. Do not
print `.env`.

## What is left

- `clients/<client>/docs/server-log.md` has a line for each opening, command and closing. What looks like a secret is
  hidden, but a password with nothing around it that says so cannot be recognised: do not write any in a command.
- If `close` cannot reach the server, the key is deleted here anyway and it says when the server's line expires.
- The date stops **new** connections. A program left running on the server goes on: leave none by accident.
- Night work (`shiprage night`) cannot open or use an access. Production needs a person awake.
