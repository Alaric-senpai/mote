# Contributing to Mote

Thank you for helping improve Mote. This document describes how to set up a
development environment, how changes are proposed, and the standards every
contribution follows.

## Development environment

Install the following tools:

- [Rust](https://rustup.rs). The repository pins the stable channel in
  `rust-toolchain.toml`.
- Git.
- [Node.js](https://nodejs.org) LTS and [pnpm](https://pnpm.io) for the website.
- `cargo-deny` for dependency policy checks: `cargo install cargo-deny --locked`.

Build and test the Rust workspace:

```sh
cargo build --workspace
cargo xtask test --all
cargo xtask ci
```

Run the website locally:

```sh
cd sites
pnpm install
pnpm dev
```

`cargo xtask ci` runs the same checks as continuous integration: formatting,
linting, tests, documentation, dependency policy, the website build and commit
validation. It stops at the first failure.

## Branches

`dev` is the default branch and the integration branch. Open every pull request
against `dev`. Do not open pull requests against `main`; changes reach `main`
only through the release and promotion process.

Keep changes small and focused. One pull request should solve one problem.

## Commits

Mote uses [Conventional Commits](https://www.conventionalcommits.org). Write
the subject in the imperative mood, at most 72 characters, with no trailing
period. Describe the user-visible capability or fix, not the process of
producing it.

```
feat(graph): render the commit graph with virtualized lanes

Signed-off-by: Your Name <your.email@example.com>
```

Permitted types: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`,
`ci`, `chore`, `revert`. Use a scope from the project's component list where
one applies.

Do not mention internal development stages, planning documents or tools in
commit messages, pull request titles, issue titles or release notes.

## Developer Certificate of Origin

Every commit must carry a `Signed-off-by` line certifying the
[Developer Certificate of Origin](DCO) version 1.1. Add it with:

```sh
git commit -s
```

If a commit is missing the sign-off, amend or rebase before pushing:

```sh
git commit --amend -s
git rebase --signoff <base>
```

Contributions are accepted under the GNU General Public License, version 3 or
later.

## Coding standards

- Every source file begins with the SPDX identifier
  `// SPDX-License-Identifier: GPL-3.0-or-later` (use the comment syntax of the
  language).
- Rust code must pass `cargo fmt --all --check` and
  `cargo clippy --workspace --all-targets -- -D warnings`.
- Unsafe Rust is forbidden outside the terminal FFI boundary. Every `unsafe`
  block there requires a `// SAFETY:` comment explaining why it is sound.
- Add tests for new logic. Git engine behavior is tested against temporary
  repositories.
- Keep the user interface responsive. Git, file, network and keychain work runs
  on worker threads and must never block a frame.
- Do not add a dependency unless it is necessary and passes `cargo deny check`.

## Benchmarks

Performance budgets live in `benches/budgets.toml`. Run the quick suite before
proposing a change that can affect startup, memory or rendering:

```sh
cargo xtask bench --quick
```

The full suite runs nightly in continuous integration. A regression against a
budget blocks the change.

## Pull requests

Use the pull request template. Include a summary, the type of change, how the
change was tested, and screenshots for interface changes. Confirm that every
commit is signed off and that the check suite passes.

Reviewers may ask for changes. Keep the discussion in the pull request and
avoid unrelated edits once review has started.

## Reporting bugs and requesting features

Use the issue forms. For security vulnerabilities, follow
[SECURITY.md](SECURITY.md) and do not open a public issue.

## Code of Conduct

All participants must follow the [Code of Conduct](CODE_OF_CONDUCT.md).
