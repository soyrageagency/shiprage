---
name: scroll-experience
description: Design and build creative scroll-driven sections that stay smooth and do not crash iOS Safari - pinned stories, objects that travel, image sequences, WebGL scenes, horizontal chapters, colour changes. Use when a site needs scroll animation, "wow", 3D or parallax, when the user asks for "animaciones de scroll" or "efectos creativos", and when a page crashes, reloads, jumps or stutters on an iPhone.
---

# Scroll experience

Scroll is the one gesture every visitor makes. Use it to tell the client's idea, then get out of
the way. Timing and reduced motion are in `motion-direction`; the idea comes from `art-direction`.

## 1. Choose moments, not effects

Write the page as a score before coding: section, what the visitor learns, what moves, why. A good
page has **one signature moment**, two or three supporting ones, and quiet reading between them.

| Moment | Tells | Lightest way |
|---|---|---|
| An object travels between sections | One thing links everything you offer | Sticky element + scroll timeline |
| Something assembles or opens | How it works, what is inside | SVG or image sequence |
| A pinned scene changes step by step | A process | `position: sticky` + scroll timeline |
| A picture grows to fill the screen | Look closer | `scale` or `clip-path` on a sticky box |
| The background changes by chapter | New subject | Colour custom property on a scroll timeline |
| Cards stack over each other | A list worth reading one by one | `position: sticky` with offsets |
| Lines are drawn | Path, signature, connection | `stroke-dashoffset` |
| Text fills with ink as it is read | A statement | Background clip on a view timeline |
| Horizontal chapter | A sequence in time | Sticky + `translateX`; swipe carousel on phones |

If the same moment would suit any other client, return to the idea.

## 2. Choose the engine

1. **CSS scroll-driven animations** first: no JavaScript, off the main thread for transform and
   opacity. Safari supports them from version 26. Always inside `@supports (animation-timeline: view())`,
   with the finished state as the default for everyone else.
2. **GSAP ScrollTrigger** when the sequence is complex or must be identical in every browser.
3. **WebGL** when the object must be lit or turned freely. One renderer for the whole page.
4. **Image sequence** when it was rendered in advance. Read the memory rules first.

One source of truth for the scroll. Never two smooth-scroll libraries, and native scrolling on touch.

## 3. iPhone rules

iOS closes a tab that uses too much memory, often with no error your code can catch. Prevent it;
do not try to recover. The full list, with code, is in `references/ios-safari.md`. The ones that
matter most:

- Never hold every frame of a sequence decoded. A 1920 × 1080 frame takes 8 MB however small the
  file is: 90 of them take 712 MB.
- One canvas, one WebGL context, pixel ratio capped at 2, sized to the screen.
- `svh` instead of `vh`; ignore resizes that only change the height.
- Pause everything that is off screen or in a hidden tab.
- Phones get their own version of the moment: shorter, lighter, fewer layers. Not a smaller copy.

## 4. Check

```bash
shiprage phone localhost:4401      # scrolls it as a phone; reports memory and iOS problems
shiprage shot localhost:4401 --full
```

- `shiprage phone` has no FAIL. It runs in Chromium: it finds causes, not the crash itself.
- Slow, fast and backwards scrolling; reload halfway down; rotate the phone; go back from another page.
- With JavaScript off and with reduced motion, all the content is there and readable.
- On a real iPhone, in Safari and inside Instagram's browser, scroll it twice. If you have no
  iPhone, say in the report that this was not done and ask the user to do it.
