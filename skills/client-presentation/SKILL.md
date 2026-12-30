---
name: client-presentation
description: Present a finished website or a demo to a client in a page worth opening - device frames, a guided tour of the decisions, before/after figures and a clear next step. Use when the user wants to send a site, proposal, mockup or demo to a client, says "enséñaselo al cliente", "presentar la web", "send the demo", or asks how to deliver the work in a more impressive way than a bare link.
---

# Client presentation

A bare preview link makes the client judge alone, on their phone, between two meetings. This
skill builds one page that opens the work the way a studio would present it in person.

## Start from the person who opens it

Read "The reader of this proposal" in `docs/interview.md`: who decides, what they care about, what
they fear, how they will open it. That sets the first sentence, the order and the length. An owner
on a phone gets one screen and one button; a marketing director gets the reasons; an engineer gets
the figures. If it is not known, ask the user before designing the page.

## Two modes

**Delivery**: the client commissioned the site. Show the result, explain the decisions, hand
over the brand kit and say what happens next.

**Demo** (always first, see `studio`): a proposal the client has not approved, or has not asked for. It must be impossible
to mistake for the real site:
- A visible "Demo" label on every page, naming the agency that made it.
- `noindex, nofollow` in the page and in the response headers.
- Forms and bookings disabled, with a note saying so.
- Never on a domain that looks like the business's own.
- For an unrequested demo, use only the public name and your own images. No copied photos,
  no reviews, no invented prices. Take it down if they ask.

## The page

Write `presentation/index.html`, self-contained, using the client's brand (`brand/tokens.json`
when it exists). It is designed for this client; do not reuse the previous client's layout.

1. **Opening.** The client's name and one sentence on what the site now does for them.
2. **The site.** Real screenshots at 1440 px and 390 px in simple device frames, linked to
   the live preview. Take them with `shiprage shot <url> -o presentation/img` (add `--full` for
   the whole page, `--hide "<selector>"` to leave out a cookie notice). It uses the Chrome or Edge already installed. Never draw a fake screen.
3. **Three decisions.** Each with a crop of the site and its reason in plain language.
4. **Proof.** Figures from `shiprage scan`, before and after if there was a previous site.
   Leave this section out if there is nothing measured.
5. **Next step.** One action: approve, comment or book a call. Real contact details only.

Look at the finished page too: `shiprage shot presentation/index.html -o presentation/check`.
It passes `craft-gate`: readable on a phone, keyboard accessible, reduced motion
respected, under 1 MB.

## Sending it

Produce the page, the ZIP from `shiprage pack` if there is a brand kit, and a short message
the user can paste in WhatsApp or email. Do not send anything yourself. Publishing the
preview also needs the user's explicit approval.
