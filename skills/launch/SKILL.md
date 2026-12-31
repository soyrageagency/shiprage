---
name: launch
description: Pre-launch gate and go-live checklist for a client website, then the post-launch follow-up plan
argument-hint: <preview URL> [live domain]
---

Prepare the launch for: what the user wrote with this request.

Follow the `launch-gate` skill step by step:

1. Scan the preview URL with the engine and run `/shiprage:gate` if no PASS report from the
   last 7 days exists in `docs/gate/`.
2. Go through "Before cutover". For each blocking item, report done / not done / needs the
   client, with evidence. Do not mark anything done that you did not verify.
3. If everything blocking passes, print the cutover steps with the real domain and DNS values
   filled in, and the post-launch schedule (day 0, day 1, day 7).
4. If something blocks, list it and stop. Do not suggest launching anyway.

Reply in the user's language.
