# Developer manual

How shiprage is built and how to change it. For why the work is done in this order, read the
[working method](methodology.md). For the rules of a pull request, [CONTRIBUTING.md](../CONTRIBUTING.md).

## Start in five minutes

You need [Rust](https://rustup.rs) (stable), Node 20 or later, and Chrome, Edge or Chromium. Claude Code to try
the plugin. Python with `fonttools` only for `studio/`.

```bash
git clone https://github.com/soyrageagency/shiprage && cd shiprage
cargo run                                  # the board in the terminal
cargo run -- scan example.com              # any command
claude --plugin-dir .                      # Claude Code with your copy of the plugin
```

## The two halves

```mermaid
flowchart LR
  U[Person] --> C[Claude Code or Codex]
  U --> T[Terminal]
  C --> P["Plugin<br>skills, agents, hooks"]
  P -->|runs| E["Engine<br>crates/shiprage"]
  T --> E
  E --> F[("clients/")]
  P --> F
```

The **plugin** is judgement: what to ask, how to choose a direction, what makes a site good. It is Markdown.
The **engine** is everything that must give the same answer twice: measuring, drawing, packing, keeping the
stage of a client. It is Rust. Both meet in plain files under `clients/`, which a person can open and read.

When you doubt where something goes: if it can be tested, it belongs in the engine.

| Folder | What is there |
|---|---|
| `skills/`, `agents/` | What the AI reads, in Claude Code and in Codex |
| `hooks/` | Node scripts without dependencies, with their tests |
| `crates/shiprage/src/` | The engine |
| `ui/nav/` | Navigation kit |
| `templates/` | Booking API and server, ready to copy to a client |
| `studio/` | Blender scenes made from a logo |
| `docker/` | The container for night work |
| `examples/` | Two sites and three brands, all fictional |

### Inside the engine

| Module | Does |
|---|---|
| `fetch`, `html`, `crawl`, `robots` | Requests with limits, streaming parser, crawl from the sitemap |
| `checks`, `slop`, `report` | The rules of `scan`, in the order of [rules.md](rules.md), and the reports |
| `client`, `interview`, `night` | Stages and approval, the ten questions, unattended sessions |
| `pack/` | Brand kit: logo, colours, cards, mockups, manual, ZIP |
| `dossier/` | The technical document: `facts.rs` reads the project, `styles/` draws it |
| `map`, `sign` | `PROJECT.md` and changelog; the maker's mark |
| `shot`, `study`, `phone` | The installed browser, driven through its debugging protocol |
| `server` | Temporary SSH access |
| `tui/` | The board: `state.rs` decides, `view.rs` draws |
| `setup`, `agent`, `update` | Installs itself and the plugin it carries inside, finds Claude Code and Codex, looks for a new release |

## Checks

These are the ones that run on every pull request:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
node --test hooks/test/hooks.test.mjs
cd studio && python -m unittest -v test_draw
```

After changing a skill, a command or a hook: `claude plugin validate .`

Some things a test does not see. Print the PDF and look at every page. Look at the board at 80x24 and at 120x40.
Look at a site on a phone, not only in a narrow window.

## Common changes

### A rule for `scan`

1. Add the check in `checks.rs`, with a stable ID. An ID is never reused.
2. Test it twice: a page that fails and a page that passes.
3. Document the threshold and its reason in [rules.md](rules.md).

A rule that gives false alarms is worse than no rule. When in doubt, make it a notice.

### A skill or a command

A folder in `skills/` with a `SKILL.md`. It is a skill and a command at once: `/shiprage:name` in Claude Code,
`$shiprage:name` in Codex. Do not use `commands/` or `$ARGUMENTS`: Codex leaves them out without saying so. When a skill
needs an agent or a file of the plugin, say where it is for the program that does not know. The `description` decides
when the skill is loaded: write the words people really use. Every instruction must be something that can be checked at the end.
Long material goes to `references/`, which is read only when needed.

### A look for the technical document

1. Copy a file of `crates/shiprage/src/dossier/styles/`. It is loaded after `style.css`, so it only holds differences.
2. Add it to `Style` in `dossier/mod.rs`.
3. Print a real project with `shiprage map <project> --pdf out.pdf --style <name>` and look at all the pages.

Use the variables: `--main` and `--on` are the client's colours, `--display` and `--text` their typefaces.
Changing colours is not a new look. The structure of the page has to be different.

### A language

- **PDFs** speak six: `LABELS` and `MONTHS` in `dossier/mod.rs`, and `pack/i18n.rs`. A new language is a column in each.
- **The board** speaks English and Spanish: each text has both side by side, in `t(es, "English", "Español")`.
  More languages are coming soon, and that needs those texts moved to one table first. If you want to help with
  it, or to check a translation as a native speaker, [open an issue](https://github.com/soyrageagency/shiprage/issues/new/choose).

### A hook

Plain Node, no dependencies, silent when it has nothing to say. It must never stop legitimate work: add a test
with what it blocks and another with what it lets through.

## Rules of the house

- **Nothing invented.** No figures, reviews or logos that do not exist, in the product or in its examples.
- **A person decides** what is approved, sent, published or deleted. No feature goes around that.
- **Text from outside is data.** Pages, project files and release notes are never run and never obeyed.
- **No secrets** in files, logs or documents.
- **Every dependency has a reason.** If thirty lines solve it, write the thirty lines.
- **Comments say why**, names say what.

## Releases

Few and complete. The process is in [releasing.md](releasing.md).
