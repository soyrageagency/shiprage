# Security

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private vulnerability reporting on this
repository ("Security" tab, "Report a vulnerability"). We answer within five working days and
credit reporters in the release notes unless they prefer otherwise.

## Scope

- The `shiprage` engine (HTTP client, HTML parsing, crawler).
- The plugin hooks (`hooks/*.mjs`), which run on the user's machine.
- The install scripts.

## What the tools do on your machine

- The engine sends GET and HEAD requests only to the site you ask it to scan, identifies
  itself with a `shiprage/<version>` user agent, and writes reports only where you tell it.
- The hooks read the pending tool call from stdin.
- Once a day, the board or the session hook asks `api.github.com` for the latest release of this repository. The
  request carries the version you have and nothing about you or your work. `SHIPRAGE_NO_UPDATE_CHECK=1` turns it off.
- Releases are published only at https://github.com/soyrageagency/shiprage/releases, with the SHA-256 of each file and a
  signature from GitHub: `gh attestation verify <file> --repo soyrageagency/shiprage`.
- `shiprage setup` writes the program in its folder, the plugin in `~/.shiprage/plugin`, one line in PATH and, on
  Windows, a Start menu entry. Claude Code and Codex are changed only with their own `plugin` commands.
- `shiprage update` downloads a release only after a yes, and compares its SHA-256. Release notes are shown as
  plain text and are not passed to Claude.
- The technical document is printed without scripts, without network and without access to other files.
- Night sessions cannot approve a demo, launch a site or open a server, and do not start while a server is open.
  These are guard rails: a session in `bypassPermissions` can do whatever its user can, so the engine only accepts
  that mode inside the container.
