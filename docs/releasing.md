# Releasing

Releases are rare and deliberate. A version number is a promise to users, not a backup.

## When to release

- **Minor (0.x.0)**: a coherent set of user-visible improvements, for example a new skill
  plus the engine rules that verify it. Roughly when there is something worth announcing.
- **Patch (0.x.y)**: fixes for bugs users hit, or a false positive in a rule. Batch them.
- **Major**: after 1.0, any change that breaks a command, a flag, the JSON report shape or a
  rule ID.

Not a release: a typo, a refactor with no user effect, a dependency bump without a fix.
Those wait for the next real release.

## Checklist

1. `CHANGELOG.md`: move items from Unreleased into the new version with the date. Sections in
   this order, omitting empty ones: Highlights, Added, Changed, Fixed, Removed, Security,
   Breaking. Each line says what the user notices, not which file changed.
2. Bump the version in `crates/shiprage/Cargo.toml` and `.claude-plugin/plugin.json`. They
   always match.
3. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
   `claude plugin validate .` all pass.
4. Run the engine on at least two real sites and the plugin on one plain-language request in
   two languages. Update `docs/tests/` with the results.
5. Commit `Release vX.Y.Z`, tag `vX.Y.Z`, push the tag. The release workflow builds the
   binaries, writes checksums and drafts the GitHub release with the CHANGELOG section as
   the notes.
6. The workflow adds the installation table and the SHA-256 of every file to the notes, and signs the files. Read the draft, check the assets download and run, then publish. From that moment, everyone who has shiprage
   is shown these notes within a day, in the board and in Claude Code or Codex: write them for that reader.

## Release notes shape

```markdown
## shiprage vX.Y.Z

One or two sentences: what this release is about and who should update.

### Highlights
- …

### Added / Changed / Fixed
- …

### Install or update
`shiprage update` · binaries below · `cargo install --git https://github.com/soyrageagency/shiprage shiprage`
```
