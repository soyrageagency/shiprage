<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <img alt="shiprage: brands and websites for clients, from one sentence to launch" src="assets/banner-light.png" width="100%">
  </picture>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#websites">Websites</a> ·
  <a href="#brands">Brands</a> ·
  <a href="#engine">Engine</a> ·
  <a href="#studio">Studio</a> ·
  <a href="#build-it">Developers</a> ·
  <a href="#support-the-project">Donate</a> ·
  <a href="https://nowrage.net/?utm_source=github&utm_medium=readme&utm_campaign=shiprage">Built by NowRage</a>
</p>

**shiprage** is a plugin for Claude Code and Codex that does the work of a studio: the interview, the brand, the website and
everything the client receives at the end. You write one line, in your language. It asks what a studio would
ask, shows a demo first, and builds the real thing once the client says yes.

[![Onda, a hair salon: the hair goes from straight to curly as you scroll](assets/gallery/onda-site.webp)](examples/sites/onda)

<h2 id="install">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/head-install-dark.png">
    <img alt="Install" src="assets/head-install-light.png" width="100%">
  </picture>
</h2>

shiprage works inside **Claude Code** or **Codex**. Have one of them installed, then:

| | |
|---|---|
| **Windows** | **[Download shiprage](https://github.com/soyrageagency/shiprage/releases/latest/download/shiprage-windows.exe)**, double-click it and press Enter |
| **macOS, Linux** | Paste this in the terminal: `curl -fsSL https://raw.githubusercontent.com/soyrageagency/shiprage/main/install.sh \| sh` |

It finds Claude Code and Codex and connects itself to the ones you have. Then open either and write what you need,
in your own words and language:

```text
a website for a hair salon called Lola
```

> **Windows says "Windows protected your PC"?** It does that with programs that have no paid certificate, and this one
> has none yet. Choose *More info*, then *Run anyway*. If you prefer to check the file first, see
> [is this the original?](#is-this-the-original)

<details>
<summary><b>Other ways to install</b></summary>
<br>

| | |
|---|---|
| Windows, from PowerShell | `irm https://raw.githubusercontent.com/soyrageagency/shiprage/main/install.ps1 \| iex` |
| With Rust | `cargo install --git https://github.com/soyrageagency/shiprage shiprage`, then `shiprage setup` |
| Only the plugin, Claude Code | `/plugin marketplace add soyrageagency/shiprage`, then `/plugin install shiprage@nowrage` |
| Only the plugin, Codex | `codex plugin marketplace add soyrageagency/shiprage`, then `codex plugin add shiprage@nowrage` |

`shiprage setup` can be run again at any time: it repairs the installation, or connects a program you installed later.

</details>

### Is this the original?

shiprage is published only at **github.com/soyrageagency/shiprage**. Every
[release](https://github.com/soyrageagency/shiprage/releases) lists the SHA-256 of its files, and GitHub signs them.
If you got shiprage somewhere else, compare it before you open it:

| | |
|---|---|
| SHA-256, Windows | `Get-FileHash shiprage-windows.exe` |
| SHA-256, macOS and Linux | `shasum -a 256 <file>` |
| GitHub's signature | `gh attestation verify <file> --repo soyrageagency/shiprage` |

A copy can publish its own SHA-256, so compare with the list **on this page's releases**. The signature cannot be
copied: it only passes if the file was built here. Files are signed from 0.2.0.

### Four ways to use it

| | For |
|---|---|
| **Talk** | Say what you need in Claude Code or Codex, in any language. No command to remember |
| **Commands** | `/shiprage:new`, `/shiprage:clients`, `/shiprage:deploy` and [ten more](#commands). In Codex they start with `$`: `$shiprage:new` |
| **Terminal** | `shiprage` with nothing else opens a board with every client, its stage and what comes next |
| **Server** | A Docker container that works through approved jobs at night and leaves a [report for the morning](docs/self-host.md) |

![The board in the terminal: a greeting, the clients and the next step of each one](assets/gallery/tui.png)

| ![Help: the six stages, who has to move, the keys](assets/gallery/tui-help.png) | ![Support: donate, report a bug, suggest an idea, work with NowRage](assets/gallery/tui-support.png) |
|---|---|

The board speaks English and Spanish, on Windows, macOS and Linux. **More languages are coming soon.** In Claude Code
and Codex you can already write in yours.

When there is a new version, the board opens its changelog and Claude Code or Codex mentions it. `shiprage update` installs it.

<h2 id="websites">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/head-websites-dark.png">
    <img alt="Websites" src="assets/head-websites-light.png" width="100%">
  </picture>
</h2>

Two websites made with shiprage. The businesses are fictional and the bookings are simulated; the code is in
[`examples/sites`](examples/sites).

### Onda, hair salon

The visitor finds how their hair falls, and the prices answer for that hair. Then they try the diary: people
in rows and the day from left to right (columns, on a phone), and what happens when somebody takes the time first.

| ![Prices for curly hair](assets/gallery/onda-prices.jpg) | ![The booking diary](assets/gallery/onda-diary.jpg) |
|---|---|

### grapa, software

A steel staple joins a booking, its invoice and a message to the team, moved by the scroll. The product is
then one sentence the visitor can change and run.

[![grapa: a staple joins the papers as you scroll](assets/gallery/grapa-site.webp)](examples/sites/grapa)

### The same sites on a phone

<p align="center"><img alt="Onda and grapa scrolling on a phone, from the first screen to the last" src="assets/gallery/phones.webp" width="560"></p>

Neither uses a 3D library in the browser. The scenes are rendered in Blender and played as pictures, so there is
no WebGL context for iOS to close. `shiprage phone` measured at most 29 MB of canvas memory in Onda and 44 MB in grapa.

### What happens when you type one sentence

```text
> make me a modern website for my hair salon
```

1. **Interview.** Goal, audience, services, prices, references, what already exists. Every question has a
   default, so "go with yours" is a valid answer. It never invents reviews or figures.
2. **Direction.** Three ways to do it, each with its own typefaces, icons and colours, taken from the business.
3. **Demo.** A labelled website to show the client. You record their answer: `shiprage client approve`.
4. **The real one.** With a backend if the business needs it. A salon gets bookings, not a contact form.
5. **Review.** A designer agent that did not build it looks at real captures and sends back what is wrong.
6. **Launch and handoff.** Your client's own server, security, a technical document and an editing guide.

A real answer to a one-line request in Spanish is in [`docs/tests`](docs/tests/test2-plain-request-es.md).

### Bookings, accounts and email without subscriptions

When a website needs a server, shiprage proposes one the client owns: Docker Compose on a VPS with Caddy,
PostgreSQL, a small TypeScript API, monitoring, encrypted backups and [mailcow](https://mailcow.email) for email.
[`templates/booking`](templates/booking) is a tested booking API to start from, with rate limits, access checks
on every record and protection against two people taking the same time.

`shiprage server open` gives access with a temporary key that expires by itself. Your password goes to `ssh`,
never to Claude.

### A technical document the client can keep

`shiprage map --pdf` prints how the project works: server diagram, database, API, security measures, operations
and every change with its date, in the client's language.

Two clients should not receive the same document. There are five looks, and each uses the client's logo, colours and
typefaces: `poster`, `magazine`, `blueprint`, `index` and `folder`. Choose one with `--style`, or let the project's name decide.

![Five covers: poster, magazine, blueprint, index and folder](assets/gallery/documents.jpg)

![Inside three of them: magazine, blueprint and folder](assets/gallery/document-pages.jpg)

<sub>Samples for fictional clients, made from the booking API in [`templates/booking`](templates/booking).</sub>

### Design it in Figma or Framer, ship it with shiprage

Prefer designing visually? Paste the link:

```text
/shiprage:from-design https://www.figma.com/design/…
/shiprage:from-design https://yourstudio.framer.website
```

From Figma, shiprage reads variables, components and frames through Figma's MCP server and
turns them into design tokens and components. From Framer, it rebuilds the published site as
static HTML with almost no JavaScript, then scans the original and the rebuild and shows you
the difference in a table.

### The workflow

```mermaid
flowchart LR
  A[One line] --> B[Interview]
  B --> C[Direction]
  C --> D[Demo]
  D --> E{Client says yes}
  E -- changes --> D
  E -- yes --> F[Real site<br>and backend]
  F --> G{Review}
  G -- fixes --> F
  G -- pass --> H[Launch]
  H --> I[Handoff]
```

Each client has a folder with its decisions and memory, so you can stop and come back, or run
several at once with one agent each. The engine refuses to start the real site before the demo is approved.

#### Commands

| Command | What it does |
|---|---|
| `/shiprage:new [notes or URL]` | Starts a client website from a sentence, notes or an old site |
| `/shiprage:interview` | The full interview: goal, audience, products, references |
| `/shiprage:study <urls>` | Studies reference sites: captures along the scroll, type, colour, motion |
| `/shiprage:propose` | A proposal for the client with scope and stages |
| `/shiprage:clients` | Every client; resume one or work on several at once |
| `/shiprage:deploy` | Puts an approved site on a VPS with temporary access |
| `/shiprage:scan <url>` | Audits any site and explains the fixes in plain language |
| `/shiprage:from-design <url>` | Builds the site from a Figma file or a Framer site, with a before/after scan |
| `/shiprage:brand [notes]` | Brand strategy and kit, packed as a guidelines PDF plus a ZIP ready to send |
| `/shiprage:present <url>` | Client-facing presentation page for a finished site or a demo |
| `/shiprage:gate [url]` | Runs the craft gate (SG-01 to SG-21) and writes a PASS/FAIL report |
| `/shiprage:launch <preview> [domain]` | Pre-launch gate, cutover steps, post-launch schedule |
| `/shiprage:handoff [url]` | Client handoff: ownership, editing guide, open items, maintenance |

#### Skills

Claude loads these on its own when the task matches.

| Skill | Covers |
|---|---|
| `client-interview` | What to ask, in what order, with a default for each answer |
| `studio` | One folder and memory per client, demo before the real site, one agent per client |
| `art-direction` | One idea from the business that decides layout, images and section backgrounds |
| `navigation` | Navigation patterns for desktop and phone, from the kit in [`ui/nav`](ui/nav) |
| `scroll-experience` | Scroll scenes that do not crash iOS |
| `site-copy` | Words that come from what the client said |
| `backend` | Bookings, accounts, forms and email on the client's own server |
| `client-proposal` | The document that wins the project |
| `project-docs` | Technical map, security plan, operations and changelog, as Markdown and PDF |
| `design-direction` | Decodes "modern", "elegant", "professional" for the business; three directions with typefaces, icon set and palette |
| `client-brief` | Notes, emails or a URL into a one-page brief with explicit assumptions |
| `site-blueprint` | Sitemap, page outlines, intent map, content model, redirects |
| `build-standards` | Astro static, Tailwind CSS v4, TypeScript strict, Biome, pnpm, AVIF, native view transitions, Speculation Rules, multilingual routing, performance budget |
| `motion-direction` | Calm, purposeful motion; tokens; reduced motion; 60 fps rules |
| `seo-ai-search` | Metadata, JSON-LD, hreflang, sitemap, AI crawler policy, llms.txt |
| `eu-compliance` | Consent that really blocks trackers, legal pages for Spain and the EU, accessibility |
| `craft-gate` | 21 rules against fabricated, broken, inaccessible or interchangeable work |
| `launch-gate` | Scan thresholds, cutover, monitoring, day 1 and day 7 follow-up |
| `deploy` | A hardened VPS with Docker and Caddy, SSH keys, monitoring, backups, security headers and demo previews |
| `design-import` | Figma (via Figma's MCP server) or Framer into a fast Astro build that keeps the design |
| `brand-kit` | Logo, colour and type decisions with their reasons, written to `brand.json` and packed by the engine |
| `client-presentation` | Shows a site or a labelled demo in device frames, with the decisions explained |
| `handoff` | The document that lets the client run the site without you |

#### Agents

`client-builder` (one per client, in parallel), `design-reviewer` (judges real captures of work it did not
make), `craft-reviewer` (gate review with evidence), `seo-strategist`, `performance-engineer`.

#### Hooks

| Hook | Effect |
|---|---|
| Plain-language intent | Notices "make me a website…" in a dozen languages and starts the workflow instead of jumping to code |
| Secret guard | Blocks writing live API keys or private keys into source files; `.env` stays allowed |
| Branch guard | Blocks force-pushes to `main`, `production` and similar branches |
| New version | Says once when there is a newer shiprage, and what changed |

<h2 id="brands">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/head-brands-dark.png">
    <img alt="Brands" src="assets/head-brands-light.png" width="100%">
  </picture>
</h2>

Each brand starts from one idea about the business and one shape that carries it. That shape
draws the logo, the letter icon, the patterns, the 3D scenes and the pages of the manual.

### Onda, hairdresser

A lock of five strands writes the name and covers the walls.
[Read the manual](examples/brands/onda/guidelines.pdf). shiprage proposes several directions for each business:
this is the illustrated one, and the website above follows the photographic one.

| ![Onda shop front](assets/gallery/onda-shop.jpg) | ![Onda bottles](assets/gallery/onda-bottles.jpg) |
|---|---|

### grapa, software

One bent wire is the name, the icons and the staple that joins two apps.

| ![App icons joined by staples](assets/gallery/grapa-apps.jpg) | ![grapa on a laptop](assets/gallery/grapa-product.jpg) |
|---|---|

### nácar, aesthetic clinic

Skin is built in layers, like nacre. The accent on the á is the pearl.

| ![nácar jars](assets/gallery/nacar-jars.jpg) | ![nácar stationery](assets/gallery/nacar-print.jpg) |
|---|---|

These businesses are fictional. Their files are in [`examples/brands`](examples/brands).

### What your client receives

```text
$ shiprage pack examples/brands/onda/brand.json
shiprage pack: 57 files · guidelines 26 pages · onda-brand-kit.zip (8.0 MB) in 5.7s
```

| Folder | Contents |
|---|---|
| `00-guidelines` | PDF with the reason for the logo, each colour and each typeface |
| `01-logo` | Four versions, SVG with outlined text and PNG up to 4096 px |
| `02-icons` | Favicon, touch icon and app sizes |
| `03-colour` | Adobe swatches, CSS variables, design tokens, HEX, RGB and CMYK |
| `04-fonts` | The fonts used, their licence and where to get them |
| `05-social` | Profile, cover and post images |
| `06-mockups` | Your scenes, or flat mockups if you have none |
| `07-patterns` | The patterns, as SVG and PNG |
| `08-print` | Files for the printer |

Design the manual as an HTML page, or let `pack` lay it out with measured contrast for every
colour pair, in English, Spanish, French, German, Italian or Portuguese.

<h2 id="engine">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/head-engine-dark.png">
    <img alt="Engine" src="assets/head-engine-light.png" width="100%">
  </picture>
</h2>

`shiprage scan` is a single Rust binary: async HTTP/2 over a pooled client, a streaming HTML
parser (Cloudflare's `lol_html`) that never builds a DOM, and same-origin crawling seeded from
the sitemap.

```text
$ shiprage scan nowrage.net --crawl --max-pages 60 -o report.md
shiprage scan: 93/100 · 60 page(s) in 0.9s · saved to report.md
```

Measured on a home connection; numbers in [`docs/tests`](docs/tests).

| Area | Examples of what it checks |
|---|---|
| Security | HTTPS and redirect, HSTS, CSP, framing, nosniff, referrer and permissions policy, version leaks |
| Performance | Time to first byte, HTML weight, compression, HTTP/3, render-blocking and third-party scripts, AVIF/WebP share, image dimensions, lazy loading, LCP priority, Speculation Rules |
| SEO | Title, description, `h1`, canonical, indexability, Open Graph, JSON-LD validity and types, robots.txt, sitemap, duplicate titles, broken pages |
| Accessibility | `lang`, zoom not blocked, `alt`, form labels |
| AI search | AI crawlers blocked or allowed, `llms.txt` |
| AI slop | Placeholder text left live, generic calls to action, stock marketing phrases, dense em dashes, in six languages |

Every rule is documented with its threshold and rationale in [`docs/rules.md`](docs/rules.md).

```text
shiprage scan <url> [--crawl] [--max-pages N] [--concurrency N] [--timeout SECS]
                    [--json] [-o FILE] [--fail-under N] [--quiet]
```

Use `--fail-under 85` in CI to stop a regression before it reaches a client:

```yaml
- run: shiprage scan "$PREVIEW_URL" --crawl --fail-under 85 --quiet -o scan.md
```

### The other commands

| Command | What it does |
|---|---|
| `shiprage client` | Clients, stages, memory and demo approval |
| `shiprage study` | Captures and measures reference sites |
| `shiprage phone` | Scrolls a page as a phone and finds what makes iOS Safari crash |
| `shiprage map` | Technical map of a project; `--log` writes the changelog, `--pdf` prints the document |
| `shiprage pack` | Brand kit: manual, logos, colours, mockups and ZIP |
| `shiprage server` | Temporary access to a server, with a key that expires |
| `shiprage night` | Works through approved clients, one Claude Code or Codex session each |
| `shiprage sign` | Signs a site in the browser console, or finds the signature in a copy |
| `shiprage setup` | Installs shiprage and connects it to Claude Code and Codex. Run it again to repair it |
| `shiprage update` | Shows what is new in the latest version and installs it |

### Real screenshots

```text
$ shiprage shot yourclient.com --full
```

Desktop and phone captures with true device emulation, using the Chrome or Edge you already
have. `/shiprage:present` builds the client page with them.

Sample report: [`docs/examples/nowrage-net-scan.md`](docs/examples/nowrage-net-scan.md).

<h2 id="studio">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/head-studio-dark.png">
    <img alt="Studio" src="assets/head-studio-light.png" width="100%">
  </picture>
</h2>

The scenes above were rendered with [`studio/`](studio), a small photography studio for
[Blender](https://www.blender.org) that takes the logo's own geometry and gives you light,
materials and a camera.

```bash
python studio/render.py studio/examples/letter-tile/scenes.py:tile
```

![A rope bent into an S on an enamel tile](studio/examples/letter-tile/tile.jpg)

Blender is optional. Without it, `pack` draws flat mockups. `shiprage raster` turns any folder of
SVG files into PNG with your fonts.

## How it relates to design-taste skills

Skills such as taste-skill, impeccable and anti-slop shape how a single interface looks.
shiprage runs the whole client project around it: brief, direction, content truth, legal
pages, launch and handoff, and it verifies the result with a scanner. They work well together.

<h2 id="answers">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/head-answers-dark.png">
    <img alt="Answers" src="assets/head-answers-light.png" width="100%">
  </picture>
</h2>

<details open>
<summary><b>Is it really free, also for paid client work?</b></summary>
<br>

Yes. There is no paid version and no limit of clients. What you make with it is yours and your client's. See the [licence](#licence) if you want to redistribute shiprage itself.

</details>

<details>
<summary><b>Do I need to know how to code?</b></summary>
<br>

No. You write what you need in Claude Code or Codex, in your language, and answer questions. The engine is a prebuilt program.

</details>

<details>
<summary><b>Does it work the same in Claude Code and in Codex?</b></summary>
<br>

The skills are the same files. Two differences in Codex: commands start with `$` instead of `/`, and the first time it
asks you to approve the plugin's checks (they stop secrets and dangerous pushes; read them with `/hooks`). The board
and `shiprage night` use Claude Code if you have both; `SHIPRAGE_AGENT=codex` changes it. Night work with Codex is new:
start with one client. There, a session writes only in that client's folder and has no network unless you add `--network`.

</details>

<details>
<summary><b>Does it send my data anywhere?</b></summary>
<br>

No. Reports, clients and documents stay on your computer. The engine requests the sites you point it at. Once a day, shiprage asks GitHub whether there is a new version, and sends nothing about you or your work. `SHIPRAGE_NO_UPDATE_CHECK=1` turns that off.

</details>

<details>
<summary><b>Does it leave a mark on my client's work?</b></summary>
<br>

Yes, and you should know where. Sites are signed with a line in the browser console that says they were made with shiprage by NowRage. The technical document carries the NowRage logo and a build record, and backends carry the same credit in Docker labels and the database. The text is encoded, so a copied site can be traced to the original. Nothing is visible on the page, nothing is tracked and nothing connects to us.

</details>

<details>
<summary><b>How do I update it?</b></summary>
<br>

You will be told: the board in the terminal opens the changelog of a new version, and Claude Code or Codex mentions it when you start a session. Then run `shiprage update`. It installs only when you say yes, and compares the SHA-256 of the file first.

</details>

<details>
<summary><b>Will every client get the same design?</b></summary>
<br>

No. Direction starts from the business, typefaces change with each brand, and the technical document has five different looks.

</details>

<details>
<summary><b>Is the compliance skill legal advice?</b></summary>
<br>

No. It is an engineering checklist; legal texts belong to the client's adviser.

</details>

[![Rather have a studio do it? NowRage: design, audit and care](assets/cta-nowrage.png)](https://nowrage.net/?utm_source=github&utm_medium=readme&utm_campaign=shiprage-cta)

shiprage is made by [NowRage](https://nowrage.net/?utm_source=github&utm_medium=readme&utm_campaign=shiprage), a web studio in Spain. We can design the brand or the site for you, audit one you already have, or
look after it. **[Ask for a free review](https://nowrage.net/?utm_source=github&utm_medium=readme&utm_campaign=shiprage-cta)** or write to [contact@soyrage.es](mailto:contact@soyrage.es).

<h2 id="support-the-project">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/head-support-dark.png">
    <img alt="Support the project" src="assets/head-support-light.png" width="100%">
  </picture>
</h2>

<p>
  <a href="https://www.paypal.com/paypalme/soyrageagency"><img alt="Donate with PayPal: keeps it free, with no paid version" src="assets/tile-donate.png" width="49%"></a>
  <a href="https://github.com/soyrageagency/shiprage"><img alt="Star: helps other people find it" src="assets/tile-star.png" width="49%"></a>
  <a href="https://github.com/soyrageagency/shiprage/issues/new?template=bug.yml"><img alt="Report a bug" src="assets/tile-bug.png" width="49%"></a>
  <a href="https://github.com/soyrageagency/shiprage/issues/new?template=idea.yml"><img alt="Share an idea" src="assets/tile-idea.png" width="49%"></a>
</p>

Donations pay for the time it takes to maintain it. To sponsor it as a company, write to
[contact@soyrage.es](mailto:contact@soyrage.es?subject=Sponsor%20shiprage).

<h2 id="build-it">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/head-build-it-dark.png">
    <img alt="Build it with us" src="assets/head-build-it-light.png" width="100%">
  </picture>
</h2>

Code, skills, translations and mistakes found are all welcome.

| Read | To |
|---|---|
| [Developer manual](docs/developers.md) | Run your own copy, know where everything is, and add a rule, a skill, a document style or a language |
| [Working method](docs/methodology.md) | See how a project goes from a sentence to a live site, and the seven rules behind it |
| [Contributing](CONTRIBUTING.md) | Send a pull request |

```bash
git clone https://github.com/soyrageagency/shiprage && cd shiprage
cargo run                   # the board
claude --plugin-dir .       # Claude Code with your copy
```

**Good places to start:** more languages for the board, looks for the technical document, rules for `scan`.

## Licence

[AGPL-3.0](LICENSE). You may use, study, change and share shiprage. If you distribute it, or
run a modified version as a service, you must publish your changes under the same licence and
keep the attribution described in [NOTICE](NOTICE). "NowRage" and "shiprage" are trademarks of
NowRage; forks must use a different name.
