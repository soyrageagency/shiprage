---
description: Put an approved website in production on a VPS, with temporary access that closes at the end
argument-hint: <client> [user@host | local]
---

Deploy to production: $ARGUMENTS

Follow the `deploy` skill, with `references/access.md` for the access and `references/vps.md` for the server.
Never ask for a password, a private key or a sudo password. Stop where it says **stop**.

1. **Ready?** `shiprage client show <client>`: the demo is approved and the stage is `launch`. `docs/gate/` has a
   PASS from the last 7 days and nothing in `launch-gate` blocks. If something is missing, say what and **stop**.
2. **Server.** If there is none, help to choose size and place (`references/vps.md`). The user creates it in the
   client's name and pays for it. Ask for user, host and port, and whether it already runs other things.
3. **Plan and yes.** Show the list of steps that will change the server, in order, with what each one changes and how
   to undo it. Ask for a yes to that plan on **that** server, by its name. **Stop** for the answer. One yes covers the
   listed steps and nothing else: a new step, or a different server, needs another.
4. **Open.** The user runs this in their own terminal; you cannot do it for them:
   `shiprage server open <client> user@host`. Installed on that server: `shiprage server open <client> local`.
   From here every command goes through `shiprage server run <client> -- ...`. Look before changing anything: system,
   disk, memory, open ports, containers already there.
5. **Harden, only a new server.** Ask for the user's **public** key (the `.pub` file), then:

   ```bash
   shiprage server run <client> -- sh -c 'cat > harden.sh' < "${CLAUDE_PLUGIN_ROOT}/templates/server/harden.sh"
   shiprage server run <client> -- bash harden.sh deploy "<public key>"
   ```

   It installs that key for `deploy`, forbids root and passwords, and so ends this access as well. The user keeps a
   root session of their own open until `ssh deploy@host` works in another window. Then
   `shiprage server close <client>` (it will say it cannot reach the server as root, which is right) and the user opens
   again with `deploy@host`. The script opens only port 22: with SSH on another port, **stop** and adapt it first.
6. **Deploy.** Copy the build and the compose files, create the secrets on the server, start the Docker stack, wait
   until every service is healthy. Keep the previous version to go back.
7. **Monitoring and copies.** `monitor.compose.yml` with a test alert, and encrypted copies on another machine. Restore
   one into an empty database before saying that there are copies.
8. **Check from outside**, not from the server: `shiprage scan https://<domain>`, `shiprage phone`, a real form or
   booking, the redirect to HTTPS, and that only 22, 80 and 443 answer. If it fails, go back to the previous version.
9. **Close.** `shiprage server close <client>`, also when the work stops halfway or fails. `shiprage server list` must
   not show it.
10. **Report.** What was installed and where, results of the checks, how to go back, who looks after the server, and
    what is pending. Update `docs/operations.md`; `docs/server-log.md` has every command. Then `/shiprage:handoff`.

Reply in the user's language.
