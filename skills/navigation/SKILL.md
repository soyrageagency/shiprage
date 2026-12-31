---
name: navigation
description: Choose and build the navigation of a website for computer and phone from a tested kit of eight patterns - marker, dock, corners, rail, catalogue, under the page, chapters and object - dressed with the client's brand. Use when building or changing a navbar, header, menu, mobile menu, mega menu or tab bar, and when the user asks for "navbar", "menú", "barra de navegación" or a creative menu.
---

# Navigation

The menu is on every page, so it carries the brand more than the opening does. It must also be the least
surprising thing on the site: found at once, read at once, closed at once.

The kit is in `${CLAUDE_PLUGIN_ROOT}/ui/nav`. Open `index.html` through any local server to see all of it.

If `${CLAUDE_PLUGIN_ROOT}` is not a real path here, the plugin folder is two levels above this skill's folder.

## 1. Choose by need

| Need | Pattern | On a computer | On a phone |
|---|---|---|---|
| Two to five pages, calm brand | `marker` | Links with a line that follows you | Full screen, large type |
| One action matters: book, order, tickets | `dock` | Small bar at the bottom that grows | The same, under the thumb |
| Portfolio, up to three links | `corners` | Links in the corners of the screen | The same |
| People come back often | `rail` | Vertical spine, always visible | Tab bar |
| Shop, many services | `catalogue` | Panel with pictures | Sections that open in place |
| Image-led: hotel, culture, fashion | `under` | The page slides away | The same |
| One long page | `chapters` | Marks at the side | Bar with position and progress |
| The central idea has an object | `object` | The menu is that object | The same |

Two needs at once: the first decides the pattern, the second becomes one visible button. Never
combine two patterns.

`object` is the most memorable and the easiest to get wrong. Use it when the object already exists in
the direction (a stapled slip for grapa, a ticket for a cinema), never as an ornament.

## 2. Dress it

1. Copy the markup between the `component` comments, its CSS and `nav.js` into the project as components.
2. Fill the `--nav-*` variables of `theme.css` from the project's tokens. Add no other values.
3. Change **one** thing so it belongs to this client: the mark of the active link, the way the panel
   arrives, the shape of the bar. Take it from the central idea in `docs/direction.md`.
4. Use the real names of the pages. Plain words: "Prices", not "Discover".

## 3. Rules

- Up to five links in sight. More means grouping, not smaller type.
- The main action stays visible on a phone, outside the menu.
- Say "Menu". Three lines without a word are found by fewer people.
- Touch areas of 48 px. Text of 16 px or more. The safe area of the phone at the bottom.
- Links are links and work without JavaScript; if the menu needs it, repeat the links in the footer.
- `aria-current` on the active link, `aria-expanded` on what opens. The dialog keeps the focus, closes with
  Escape and gives the focus back.
- Hover only inside `@media (hover: hover)`. Everything opens with a click and with the keyboard.
- Over photographs, check the contrast at several scroll positions.
- A bar that hides while scrolling down must return with the first movement up.

## 4. Check

At 360, 390, 820 and 1440 px: closed, open, scrolled, with the longest name in every language of the site.
Then with the keyboard only, and with reduced motion. `design-reviewer` looks at it open and closed.

If no agent has that name, start a subagent with the instructions in `agents/design-reviewer.md` of the plugin folder (two levels above this skill).
