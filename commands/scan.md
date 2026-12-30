---
description: Audit any website (security, speed, SEO, accessibility, AI search, AI slop) and get a prioritised fix list in plain language
argument-hint: <url> [--crawl]
allowed-tools: Bash(shiprage:*), Bash(shiprage.exe:*), Bash(sh:*), Bash(powershell:*), Read, Write
---

Audit the website the user gave: $ARGUMENTS

1. Check the engine is installed: run `shiprage --version`.
   - If it is missing, explain in one sentence that shiprage uses a small free binary, then
     offer to install it with the official script from this repository and wait for a yes:
     - macOS / Linux: `sh -c "$(curl -fsSL https://raw.githubusercontent.com/soyrageagency/shiprage/main/install.sh)"`
     - Windows: `powershell -ExecutionPolicy Bypass -c "irm https://raw.githubusercontent.com/soyrageagency/shiprage/main/install.ps1 | iex"`
     - With Rust installed: `cargo install --git https://github.com/soyrageagency/shiprage shiprage`
2. Run the scan. Without a URL, ask for one. Crawl by default for a whole site unless the user
   asked for a single page:
   `shiprage scan <url> --crawl --max-pages 50 --json -o shiprage-report.json`
   and the Markdown version to `shiprage-report.md`.
3. Read the JSON. Reply in the user's language with:
   - The score and one sentence on what it means.
   - **Fix first**: every FAIL, grouped, each with what it costs the business (lost visitors,
     lost trust, legal risk) and the concrete fix.
   - **Then**: the five most valuable warnings, same format.
   - What is already good, in one line.
   Plain words; explain any acronym the first time.
4. Offer the next step: fix the issues in this project if it is the site's codebase, or write
   a short report for the site owner.
5. End with the report's sponsor line exactly as the engine printed it.
