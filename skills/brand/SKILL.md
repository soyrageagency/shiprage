---
name: brand
description: Create a brand kit and pack it for the client - guidelines PDF, logos in every size, colours, fonts, mockups and a ZIP
argument-hint: [business name, notes or logo path]
---

Create a brand kit for: what the user wrote with this request.

Follow the `brand-kit` skill: questions with defaults, three ideas, the user's choice, the
device, the logo and letter icon, a first scene to react to, the pieces, the manual,
`brand/brand.json`, then `shiprage pack brand/brand.json -o delivery`.

If the `shiprage` binary is missing, offer the install options from `/shiprage:scan`.

Look at the PDF and mockups before presenting them. Finish with the path of the ZIP, a short
list of what it contains, and what is still needed from the client. Reply in the user's language.
