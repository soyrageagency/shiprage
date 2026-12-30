---
name: motion-direction
description: Motion and interaction rules for premium client websites - when to animate, easing and duration tokens, scroll-driven effects, reduced motion and 60 fps constraints. Use when adding animations, scroll effects, page transitions or hover states, or when a site feels "cheap", "template-like", busy or janky.
---

# Motion direction

For scroll-driven sections, sequences and 3D, continue with `scroll-experience`.
For hover, loader and transition patterns seen on awarded sites, read
`../art-direction/references/award-patterns.md`.

Motion is there to explain (where did this come from, what changed) and to give weight.
Premium reads as calm: fewer movements, longer and softer, never several things competing.

## Principles

1. **One focal movement per viewport.** If two things move at once, one of them should not.
2. **Slow and soft beats fast and bouncy.** Entrances 500–900 ms, micro-interactions
   150–250 ms. One easing curve for the whole site. No elastic overshoot on content; a slight spring only on small UI (toggles).
3. **No zoom punches, flashes or shakes.** They tire people and read as a template.
4. **Content first.** Text is readable at every frame; never animate a headline letter by
   letter if it delays reading.
5. **Reduced motion is a design state, not an afterthought.** Same layout, fades instead of
   movement, no parallax.

## Tokens

```css
@theme {
  --ease-out-soft: cubic-bezier(.22, 1, .36, 1);
  --ease-in-out-soft: cubic-bezier(.65, 0, .35, 1);
  --dur-micro: 180ms;
  --dur-enter: 700ms;
}
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation-duration: 1ms !important; transition-duration: 1ms !important; scroll-behavior: auto !important; }
}
```

## Tool choice, lightest first

| Need | Use |
|---|---|
| Fade/rise on enter | CSS scroll-driven animations (`animation-timeline: view()`) |
| Page-to-page continuity | Native view transitions with `view-transition-name` on shared elements |
| Pinned sections, scrubbed sequences | GSAP + ScrollTrigger, loaded as an island only on that page |
| Smooth scrolling | Lenis, only if the design depends on it, and never on mobile Safari input |
| 3D | A pre-rendered video or image sequence before a live WebGL scene |

## Performance constraints

- Animate `transform`, `opacity`, `filter` (sparingly). Never `top/left/width/height`.
- `will-change` only during the animation, removed after.
- No scroll listeners doing layout reads; use scroll timelines or IntersectionObserver.
- Test on a mid-range Android phone. If it drops frames there, remove effects, do not "optimise".

## Review checklist

- Can you name the purpose of every animation in one word (orient, emphasise, confirm)?
- With reduced motion on, is anything missing or broken?
- Does any animation delay reading the main message or reaching the CTA?
