---
name: eu-compliance
description: Practical compliance checklist for websites of businesses in the EU and Spain - cookie consent that actually blocks trackers, privacy and legal notice pages, accessibility obligations, forms and data processing. Use when a site collects data, adds analytics or ads pixels, needs legal pages, targets EU users, or when a client asks "is my site legal?".
---

# EU compliance

**This is an engineering checklist, not legal advice.** It covers what the build must do.
Wording of legal texts, and edge cases, belong to the client's lawyer or a specialised service.
Say this to the client in the handoff.

## Cookies and tracking (GDPR + ePrivacy; in Spain, LSSI-CE and AEPD guidance)

- Nothing non-essential loads before consent: analytics, ad pixels, embedded video players,
  maps, chat widgets, fonts from third-party CDNs. Check in a clean browser profile with the
  network panel open; the consent banner itself must not phone home first.
- The banner offers **Accept** and **Reject** with equal weight on the first layer, and a
  settings layer per purpose. No pre-ticked boxes, no "by continuing to browse you accept".
- Consent is stored, can be withdrawn from a link in the footer, and expires (re-ask after
  a reasonable period, commonly up to 24 months).
- Prefer tools that need no consent: privacy-friendly analytics without cookies or personal
  data (self-hosted or EU-hosted), static maps images linking out, video facades that load the
  player on click.

## Pages

| Page | When | Notes |
|---|---|---|
| Legal notice (Aviso legal) | Always for businesses in Spain (LSSI art. 10) | Owner, tax ID (NIF/CIF), address, registry data, contact email. |
| Privacy policy | Any personal data (forms, analytics, newsletters) | Controller, purposes, legal basis, retention, recipients, rights, DPO if any. |
| Cookie policy | Any non-essential cookies | List of cookies, purpose, duration, provider; link to settings. |
| Accessibility statement | Required for public sector; recommended for all, and expected for many businesses under the European Accessibility Act | Conformance level, known issues, contact for problems. |
| Terms / conditions of sale | Online sales or bookings with payment | Right of withdrawal, delivery, complaints. |

## Forms

- Ask only what the first reply needs. Phone optional unless the service needs a call.
- An unticked consent checkbox linked to the privacy policy when the data is used beyond
  answering the request (newsletter, marketing).
- Spam protection that does not track: honeypot + server-side rate limit, or a privacy-first
  challenge. Avoid loading heavy third-party captchas before consent.
- Emails go to the client's own domain inbox, over TLS. Do not store submissions you do not need.

## Accessibility

The European Accessibility Act applies to many consumer services (e-commerce, banking,
transport, e-books, communications) from June 2025. Build to WCAG 2.2 AA regardless; it is
cheaper than retrofitting. The `craft-gate` access rules (SG-09 to SG-11) are the minimum.

## Verify

1. Clean browser profile, network panel open, load the home page: only first-party and
   strictly necessary requests until you click Accept.
2. Reject: still nothing non-essential, site fully usable.
3. Every legal page linked in the footer and reachable in one click.
4. `shiprage scan <url> --crawl`: third-party script hosts per page are listed under
   Performance; anything there that tracks must be consent-gated.
