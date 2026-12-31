# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/). See [docs/releasing.md](docs/releasing.md) for
what goes into a release.

## [Unreleased]

### Security
- A client that appears during a night of work has no approval, and the morning page says so.

## [0.2.0] - 2026-12-31

Installing it no longer needs commands, and it works in Codex as well as in Claude Code.

### Highlights
- Windows: download one file, double-click it and press Enter. macOS and Linux: one line.
- shiprage works in Codex, with the same skills.

### Added
- `shiprage setup` installs shiprage, finds Claude Code and Codex and connects itself to the ones you have. It needs
  no git, and running it again repairs the installation.
- The board and `shiprage night` can work with Codex: `SHIPRAGE_AGENT=codex`, or `shiprage night --agent codex`.
- Every release lists the SHA-256 of its files and GitHub signs them, so you can tell the original from a copy.

### Changed
- The commands are now skills. In Claude Code they are called as before; in Codex, `$shiprage:new`.

### Fixed
- Installing on Windows keeps the variables in your PATH as they were.

### Security
- If a night session writes an approval or a launch in a client's record, it is undone and the morning page says so.
- On Windows the installer and the updater use only the PowerShell that comes with the system.

## [0.1.1] - 2026-12-30

A security fix for two features. Update if you use `shiprage night` or `shiprage server`.

### Security
- `shiprage night` leaves nothing running: when a night is stopped, or a session ends, every program it
  started ends too. The morning page says which clients were cut short.
- The log of `shiprage server` hides passwords in more kinds of commands, such as `mysql -psecret`. If you
  have used it, look at your older logs before you share them.

## [0.1.0] - 2026-12-30

First public release.

### Highlights
- Claude Code plugin that runs a client website project from a one-line request to handoff.
- `shiprage scan`, a Rust audit engine: 60 pages in under a second on a home connection.

### Added
- Skills: design-direction, client-brief, site-blueprint, build-standards, motion-direction,
  seo-ai-search, eu-compliance, craft-gate, launch-gate, deploy, handoff, design-import,
  brand-kit, client-presentation, client-interview, studio, art-direction, navigation, scroll-experience,
  site-copy, backend, client-proposal, project-docs.
- Commands: `/shiprage:new`, `/shiprage:scan`, `/shiprage:from-design`, `/shiprage:brand`,
  `/shiprage:present`, `/shiprage:gate`, `/shiprage:launch`, `/shiprage:handoff`, `/shiprage:interview`,
  `/shiprage:study`, `/shiprage:propose`, `/shiprage:clients`, `/shiprage:deploy`.
- `shiprage pack`: brand kit from `brand.json` (guidelines PDF, logos, icons, swatches, mockups, ZIP).
  Accepts your own HTML manual, scenes, patterns and social images.
- `shiprage raster`: SVG to PNG with your fonts.
- `shiprage shot`: desktop and phone screenshots with the installed browser.
- `studio/`: Blender scenes built from the same geometry as the logo.
- Two example websites, Onda (hair salon) and grapa (software), and three example brands. All fictional.
- `shiprage client`, `study`, `phone`, `map`, `sign`, `server` and `night`, and a board in the terminal.
- Technical document as a PDF: diagrams, API, database, security, operations and changelog. Five looks, with the
  client's logo, colours and typefaces.
- `shiprage update`, and a notice with the changelog in the board and in Claude Code when there is a new version.
- Developer manual and working method.
- `templates/booking`: tested booking API. `templates/server`: hardening and monitoring for a VPS.
- `docker/`: a container that works on approved clients at night.
- Agents: client-builder, design-reviewer, craft-reviewer, seo-strategist, performance-engineer.
- Hooks: plain-language intent detection in a dozen languages, secret guard, branch guard.
- Engine areas: security, performance, SEO, accessibility, AI search, AI slop (six languages).
- Markdown and JSON reports, `--fail-under` for CI.
