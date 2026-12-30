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
- The hooks read the pending tool call from stdin and never use the network.
