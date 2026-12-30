# Working method

How a project goes from a sentence to a site the client owns. shiprage follows these steps, and so can you without
it. The same method is used to change shiprage itself.

```mermaid
flowchart LR
  A[Interview] --> B[Direction] --> C[Demo] --> D{Yes?}
  D -- no --> B
  D -- yes --> E[Build] --> F[Launch] --> G[Live]
```

| Stage | It ends when | What is left in writing |
|---|---|---|
| **Interview** | No question is open | `docs/interview.md` |
| **Direction** | One idea has been chosen, and the reason noted | `docs/direction.md` |
| **Demo** | The client says yes, and who and where is recorded | The approval, in `client.json` |
| **Build** | The review finds nothing serious | `PROJECT.md`, the security plan |
| **Launch** | It answers on the client's domain and a backup has been restored | The operations guide |
| **Live** | It does not end: day 1, day 7, and the calendar | `CHANGELOG.md` |

## The seven rules

**1. Ask before drawing.** Who visits, what they must do, what is sold, who decides. Each question comes with a
recommended answer, so a client in a hurry can say "yes" and still leave a decision made.

**2. One idea, taken from the business.** A staple joins papers; hair goes from straight to curly. If the idea would
work for any other company, it is not the idea yet. It decides layout, images, motion and backgrounds.

**3. Demo first.** One finished screen says more than ten unfinished ones. It is labelled as a demo, and the
engine does not let the real site start without an approval.

**4. True or marked.** What the client has not said is written as `[CLIENT: ...]`. Never a made-up figure, review
or prize.

**5. Whoever builds does not judge.** Another agent, or another person, looks at real captures on desktop and
phone. It asks one thing first: could this be another company's site?

**6. The right tool, not the newest.** 3D only when it explains something. A backend only when the business needs
one: a salon needs bookings, a portfolio does not. It runs on a server the client owns, without monthly fees that
add nothing.

**7. Deliver so that they do not need you.** Accounts in the client's name, documents in their language, copies
that have been restored at least once.

## Several clients at once

Each one has its folder, its memory and its port, and one agent works in each folder. Nothing learned from a
client is used with another. The board orders them by who has to move next: you, the client, or nobody.

At night only what is already decided is done. Nothing is approved, sent or launched without a person.

## How shiprage itself changes

1. An issue says what fails or what is missing, with a real case.
2. The smallest change that solves it, with a test that failed before.
3. The checks, and a look at the result: the page, the PDF, the screen.
4. Someone who did not write it reviews it.
5. It waits in `CHANGELOG.md` until there is a release worth installing.

To take part, start with the [developer manual](developers.md).
