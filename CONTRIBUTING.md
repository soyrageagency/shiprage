# Contributing

Thanks for helping. A few rules keep the project useful and the history readable.

The [developer manual](docs/developers.md) explains how it is built and how to make the usual changes. The
[working method](docs/methodology.md) explains why the work goes in this order.

## Before you open a pull request

- Open an issue first for anything larger than a fix, so we agree on the approach.
- One topic per pull request. Small is reviewed fast.
- Engine changes: `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test`
  must pass. New rules need a unit test and an entry in `docs/rules.md` with the threshold
  and the reason for it.
- Skill changes: keep them concrete and checkable. A rule that cannot be verified does not
  belong in a skill. Run `claude plugin validate .`.
- Hooks must never block a legitimate action. Add a test case to the PR description showing
  the input and the expected exit code.

## Style

- Plain English, short sentences. No marketing language in docs, comments or output.
- Comments explain why, not what.
- Commit messages: imperative mood, a short summary line, a body when the reason is not obvious.

## Licence

By contributing you agree that your contribution is licensed under AGPL-3.0, like the rest of
the project.
