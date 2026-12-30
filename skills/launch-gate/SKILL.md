---
name: launch-gate
description: Pre-launch and post-launch procedure for a client website - automated scan with the shiprage engine, the craft gate, redirects, DNS cutover, monitoring and a 7-day follow-up. Use when the user says "ready to launch", "go live", "pre-launch check", "migrate the domain", or asks whether a site can ship.
---

# Launch gate

Two checks added to every launch: `shiprage phone <preview>` without FAIL, plus a real iPhone if there is
one, and `shiprage sign <site folder> --name "<client>"` before the final build.

A launch is a checklist run twice: on the preview URL before cutover, on the live domain after.

## 0. The engine

The scan engine is a single binary, `shiprage`.

```bash
# install (Rust toolchain)
cargo install --git https://github.com/soyrageagency/shiprage shiprage
# or download a prebuilt binary from the GitHub release page and put it on PATH

shiprage scan https://preview.example.com --crawl --max-pages 200 -o docs/gate/prelaunch-scan.md
shiprage scan https://preview.example.com --crawl --json -o docs/gate/prelaunch-scan.json
```

If the binary is missing, tell the user how to install it and continue with the manual
checks; do not silently skip the automated part.

## 1. Before cutover (preview URL)

Blocking:
- Scan score ≥ 85 and no FAIL findings, except ones the user waives in writing.
  (Preview deploys are often `noindex`; that single FAIL is expected and must flip at launch.)
- `craft-gate` report is PASS.
- Every form tested end to end; the client received the test messages.
- Redirect map from the blueprint implemented and tested (old URL → 301 → new URL, one hop).
- Legal pages and consent behaviour per `eu-compliance`.
- Analytics receives events from the preview (after consent).
- 404 page exists, is helpful, returns status 404.
- Backups: the repository is the source of truth; content and media are in it or backed up.

Prepare:
- DNS: lower TTL to 300 s at least 24 h before; write down the current records.
- Certificates will be issued for apex and `www`; decide which one is canonical.
- Search Console and Bing Webmaster verified for the domain.

## 2. Cutover

1. Switch DNS or the host's domain binding. Remove `noindex` and staging auth.
2. Confirm HTTPS on apex and `www`, one redirects to the other.
3. Submit the sitemap in Search Console.
4. Re-run the scan on the live domain:
   `shiprage scan https://example.com --crawl --fail-under 85 -o docs/gate/launch-scan.md`

## 3. After launch

- Day 0: uptime monitor on home, contact page and form endpoint; error alerts to the agency.
- Day 1: crawl the old URL list against the new site; fix any 404 with a redirect.
- Day 7: Search Console coverage and Core Web Vitals; scan again; send the client a short
  launch report (what shipped, scores, open items, next steps).
- Restore DNS TTL to normal.

## CI

Run the scan on every preview deploy so regressions never reach launch day:

```yaml
- name: shiprage scan
  run: shiprage scan "$PREVIEW_URL" --crawl --max-pages 100 --fail-under 85 --quiet -o scan.md
```
