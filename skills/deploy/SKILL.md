---
name: deploy
description: Hosting and deployment for client websites - a hardened VPS with Docker and Caddy for production, SSH keys, monitoring, encrypted backups, security headers, cache policy, temporary previews for demos and rollbacks. Use when choosing hosting, writing deploy config, setting security or cache headers, or when a site needs to move servers.
---

# Deploy

## Choose

| Situation | Host |
|---|---|
| **Production, always** | A VPS in the client's name, with Docker Compose and Caddy |
| Several small sites of one agency | One VPS, one Compose project for each client |
| Showing a **demo** to a client | Any free preview host (Vercel, Netlify, Cloudflare) or a tunnel. `noindex`, invented data, deleted after the answer |

Vercel, Netlify and similar are never proposed for production: the price grows with the visits and leaving is
expensive. A VPS costs the same every month, keeps the data in one known place and runs the site, the
backend, the copies and the monitoring together. The price is that someone must look after it: say who
in `docs/decisions.md`.

## The server

`${CLAUDE_PLUGIN_ROOT}/templates/server` has the files. The steps, sizes and checks are in `references/vps.md`.
If `${CLAUDE_PLUGIN_ROOT}` is not a real path here, the plugin folder is two levels above this skill's folder.

1. `harden.sh`: user with SSH key, no root, no passwords, firewall, automatic updates, Docker.
2. The site behind Caddy; with a backend, `templates/booking/deploy` as the model (`backend` skill).
3. `monitor.compose.yml`: processor, memory, disk and every container, with alerts by email.
4. Encrypted copies on another machine. Restore one before launch.
5. Email on a separate server with mailcow, only if they need mailboxes (`backend/references/email.md`).

Commands on the client's server run only after the user says yes to that server and that step. The
user creates the server, pays it and keeps the keys.

## Access

Never ask for a password or a private key, and do not use one that appears in the chat. The user runs
`shiprage server open <client> user@host` in their own terminal; it gives a key that expires by itself. Work with
`shiprage server run <client> -- <command>` and finish with `shiprage server close <client>`. On the server itself the
target is `local`, and `sudo` asks the user. Read `references/access.md` first. To put an approved site in
production, follow `references/route.md` step by step: it says where to stop and wait for the user.

## Security headers

Same set everywhere; tighten CSP per site. In production Caddy sends them (below). Preview hosts usually
read `public/_headers`:

```text
/*
  Strict-Transport-Security: max-age=63072000; includeSubDomains; preload
  Content-Security-Policy: default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; script-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=(), interest-cohort=()

/_astro/*
  Cache-Control: public, max-age=31536000, immutable
```

Add third-party origins to the CSP only after consent tooling is in place (see `eu-compliance`).
Only add `preload` to HSTS once every subdomain serves HTTPS.

## VPS with Caddy

```caddyfile
example.com, www.example.com {
	@www host www.example.com
	redir @www https://example.com{uri} permanent

	root * /srv/site
	encode zstd br gzip
	file_server
	try_files {path} {path}/ /404.html

	header {
		Strict-Transport-Security "max-age=63072000; includeSubDomains"
		X-Content-Type-Options nosniff
		Referrer-Policy strict-origin-when-cross-origin
		-Server
	}
	@assets path /_astro/*
	header @assets Cache-Control "public, max-age=31536000, immutable"
}
```

Caddy obtains and renews certificates itself and serves HTTP/3. Run it in Docker with the
built site mounted read-only; deploy by syncing `dist/` and reloading.

## Workflow

- Every branch gets a preview URL; the `launch-gate` scan runs against it in CI.
- `main` deploys production. The `guard` hook blocks force-pushes to it.
- Rollback = redeploy the previous build. Keep the last few builds available.
- Environment variables live in the host's secret store, never in the repository.

## Verify

`shiprage scan <url>` reports HSTS, CSP, X-Content-Type-Options, Referrer-Policy,
Permissions-Policy, framing protection, version disclosure, compression and HTTP/3.
