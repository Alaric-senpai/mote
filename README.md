# Mote

**Every repository. Every account. One quiet place.**

Mote is a fast, lightweight, native desktop Git client for Windows and Linux.
It brings repositories, worktrees, accounts and provider collaboration into a
single keyboard-first application. Mote is free and open source, with no
paywalls and no telemetry.

## Status

Mote is in active development. Version `0.1.0`, the first release, will include
every capability described below. No release is available yet.

## Capabilities planned for the first release

- A commit graph, staging at file, hunk and line level, commit and amend,
  unified and split diffs, blame, file history, and a file tree browser at any
  revision.
- Branch management and comparison, tags and releases, stash and patch
  management, reflog and recovery, bisect, submodules, Git LFS and hooks.
- Merge, interactive rebase, a conflict resolver, cherry-pick, revert and reset,
  each with an explicit confirmation.
- Worktrees with creation, switching, locking and pruning, plus a single
  overview across repositories.
- Multi-repository workspaces, cross-repository search and bulk operations with
  a result report for every repository.
- Unlimited accounts for every provider, repository-to-account mapping rules,
  SSH configuration support, and credentials stored in the operating system
  keychain.
- GitHub, Codeberg, Forgejo, Gitea and GitLab, including self-hosted instances,
  with pull requests, reviews, issues, checks, notifications and a unified
  inbox.
- A built-in terminal with per-repository and per-worktree sessions.
- A command palette, quick switcher, keyboard shortcut reference, task panel,
  onboarding flow, complete settings, signed in-app updates and crash recovery.
- Light and dark themes.

Mote does not include artificial intelligence features, analytics or
third-party trackers.

## Platforms

The first release targets Windows 10 version 1809 or later on x86_64, and Linux
on x86_64 with glibc 2.28 or later under X11 or Wayland. A macOS build is not
planned for the first release.

## Build from source

Install a Rust toolchain through [rustup](https://rustup.rs). The repository
pins the stable channel in `rust-toolchain.toml`.

```sh
cargo build -p mote
```

The website is a separate application in `sites/`:

```sh
cd sites
pnpm install
pnpm dev
```

The application is under construction; the first release is not yet available.

## Documentation

User documentation is published with the website in `sites/`. Repository
governance documents are at the root of the repository.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before
opening a pull request. All contributions require a Developer Certificate of
Origin sign-off. Participation is governed by the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Security

Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).
Please do not open a public issue for a security problem.

## License

Mote is licensed under the GNU General Public License, version 3 or (at your
option) any later version (`GPL-3.0-or-later`). See [LICENSE](LICENSE) for the
full text and [NOTICE](NOTICE) for third-party components.

Copyright (C) 2026 Charles Kagenou.
