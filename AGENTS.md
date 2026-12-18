# AGENTS.md — Mote

Instructions for coding agents (and humans) working on **Mote**, a free and open-source desktop Git client written in Rust on CPUI. This file is the single source of truth for how the project is built, tested, packaged and released. Read it fully before doing anything. Re-read the relevant sections before each task.

> **Precedence when sources disagree:** `designs/` (the screens) → this file → other docs → your own judgement. Designs are law (see Section 6). If a design cannot be implemented as drawn, stop and ask the owner. Never silently deviate.

---

## 0. How to use this file

1. Read Sections 1–3 once, fully.
2. Before each task: re-read the matching phase (Section 7), the matching design screens (Section 6), and the rules in Section 2.
3. After each task: update progress (Section 11) and verify the Definition of Done (Section 18).
4. When you finish a phase: run the phase gate (Section 7), then follow the `dev` → `main` flow (Section 9).
5. When something is ambiguous and not covered here: stop and ask the owner. Do not guess on anything in Section 2.

Terminology used in this file:

| Term | Meaning |
| --- | --- |
| **Owner** | The repository owner (Charles, brand DevCharles). Final authority. Reviews and merges `dev` → `main` PRs. |
| **Agent** | Any automated coding agent acting on this repo through the owner's authenticated `gh` CLI session and git identity (Section 9.7). |
| **Designs** | The tracked screen images in `designs/` and their manifest. |
| **Harness** | CPUI's testing harness that renders the app (or a screen) headlessly and saves a screenshot. |
| **First release** | `v0.1.0`, the first public release. Contains every designed capability. |
| **Gate** | A set of checks that must pass before moving on. |

---

## 1. Product brief

**Name:** Mote (a speck of light). **Tagline:** *Every repo. Every account. One quiet place.*

**What it is.** A fast, lightweight, native desktop Git client for Windows and Linux that replaces paid Git GUIs without paywalls. It connects to the user's own Git accounts (any number, any provider), shows every repository and worktree in one place, handles pull requests and issues across providers, and includes a built-in terminal.

**Who it is for.** Developers who use several Git accounts (personal, work, Codeberg, self-hosted), work with many repositories and worktrees, and want a quick, private, keyboard-first tool.

**Core capabilities (all ship in `v0.1.0`; each has design screens):**

- Commit graph, staging (file, hunk and line level), commit/amend, diff (unified and split), blame, file history, file tree browser at any ref.
- Branches (manager, compare), tags and releases, stash and patch manager, reflog and recovery, bisect, submodules and LFS, hooks.
- Merge, interactive rebase, conflict resolver, cherry-pick, revert, reset (with the designed confirmation dialogs).
- Worktrees (create, switch, lock, prune, cross-repo overview).
- Multi-repo workspaces, cross-repo search, bulk operations with result reporting.
- Unlimited accounts per provider, repo-to-account mapping rules, SSH config support, credentials in the OS keychain.
- Providers: GitHub, Codeberg/Forgejo/Gitea, GitLab (including self-hosted), and any Git host over HTTPS/SSH.
- Pull requests (list, detail, create, review), issues (list, detail, create/edit), checks/CI detail, unified inbox, notifications, provider connection health.
- Built-in terminal (via `cpui-ghostty`): dock, full-screen, per-repo and per-worktree sessions, settings.
- Command palette, quick switcher, shortcuts overlay, tasks panel, context menus, empty/loading/error states, onboarding, full settings, signed in-app updates, crash recovery.
- Light and dark themes (the design system contains both; theme switching is implemented in code).

**What it is not.** No AI features. No telemetry. No macOS build in `v0.1.0` (no Apple developer account). No Gitflow tools, plugin API or anything else that has no design screen.

**Scope rule (important).** If a design screen exists in `designs/`, the capability ships in `v0.1.0`. If no design screen exists, the capability is out of scope until a design is added. Do not invent screens or features.

**Product facts**

| Item | Value |
| --- | --- |
| License | GPL-3.0-or-later (SPDX: `GPL-3.0-or-later`) |
| Platforms (v0.1.0) | Windows 10 1809+ x86_64; Linux x86_64, glibc 2.28+, X11 and Wayland |
| UI framework | CPUI 0.3.x (CPU-rendered, immediate mode), pinned to an exact version |
| Git engine | `git2` (libgit2) for reads and most writes; the system `git` CLI for interactive rebase, hooks, LFS, submodules |
| Terminal | `cpui-ghostty` (libghostty-vt), pinned |
| Website | `sites/`: Vite + React + React Router, pnpm, deployed on Vercel |
| Repository | Private personal repo until after the first successful release, then public |

---

## 2. Non-negotiable rules

These override convenience. Violating them is a defect.

**N1. Designs are law.** Every screen is built to match its design exactly: layout, spacing, colors, type, copy, icons, states. No improvisation. Verify with the Harness (Section 6) until the screenshot matches.

**N2. Scaffold first.** Phase 0 (all project scaffolding: repository, GitHub setup, workspace, website app, designs import, CI, tooling) is finished and gated before any feature code is written.

**N3. Everything with a design ships in `v0.1.0`.** No partial first release. Later releases are minor updates on top of the base release.

**N4. License and sign-off.** All code is GPL-3.0-or-later with an SPDX header in every source file. All commits carry a DCO sign-off (`git commit -s`). No CLA.

**N5. Two branches.** `dev` is the default branch and where all development happens. `main` holds production code only. Nothing reaches `main` except through a PR from `dev` that passes CI and is merged by the owner. Never push to `main`. Never force-push either branch.

**N6. Official commit messages.** Conventional Commits, formal wording, no internal development lingo (Section 9.4). Never mention phases, designs, screens, Stitch, agents, tools, or work-in-progress in a commit, PR title, release note or changelog.

**N7. Phase details live only in code comments.** If a capability belongs to a later phase, leave a code comment with the phase details (format in Section 9.5). Phase references are forbidden everywhere else that is public: commits, PRs, issues, changelog, release notes, website, UI text.

**N8. Never record the Stitch project ID.** Not in files, commits, issues, PRs, logs, comments or `AGENTS.md`. Track only the exported screens (PNG images) and the manifest. Find the Stitch project by searching for the one with "mote" in its name.

**N9. Dependabot is quiet.** Version updates are off. Security updates only. A vulnerability with a fix gets a PR; everything else (advisories without a fix, unmaintained crates) gets an issue. Never update dependencies just because a newer version exists. If the base dependencies work and the owner has not asked to update them, leave them alone.

**N10. Performance budgets are enforced.** Section 5 budgets are measured by `cargo xtask bench` and checked in CI. Regressions fail the gate.

**N11. Privacy and secrets.** No telemetry, ever. Tokens, keys and passwords are stored only in the OS keychain (or the designed encrypted fallback), never in config files, logs, test fixtures or commits. Redact secrets in diagnostics.

**N12. Data safety.** Mote must never lose user work silently. Destructive operations (discard, hard reset, force push, branch/worktree delete, account removal) require the designed confirmation. Force pushes use `--force-with-lease` only.

**N13. `unsafe` Rust is restricted.** `#![forbid(unsafe_code)]` in every crate except those explicitly listed in Section 5.2 as FFI boundaries; every `unsafe` block there carries a `// SAFETY:` comment.

**N14. No dependency drift.** Pin `cpui`, `cpui-ghostty` and `git2` to exact versions. Commit `Cargo.lock` and `pnpm-lock.yaml`. Add a dependency only if it earns its place against the budgets (binary size, memory, startup) and passes `cargo deny`.

**N15. Releases follow the release flow only.** Section 12. No manual uploads. No tags on commits that are not on `dev`. Release notes and the changelog are different documents (Section 12.4).

**N16. Evidence before "done".** A task is done only with proof: tests passing, harness screenshot matching the design, benchmark within budget where relevant. Say what you ran and show the result.

**N17. Local dev docs stay local.** `docs/` and `doclinks.txt` at the repo root are untracked (in `.gitignore`). Never commit them. Product documentation for users lives in `sites/`.

**N18. Public wording is formal and user-facing.** UI strings, website copy, docs and release notes are written for end users: no internal terms, no TODOs, no placeholders.

**N19. Ask before deviating.** If a rule, a design, a budget or a dependency decision cannot be satisfied, stop and ask the owner with the specifics. Do not relax a rule to make progress.

**N20. Real, functioning screens only.** Never hardcode fixture or placeholder rows, headers, filters, statuses, counts, account names or actions in a product screen. Every value shown must come from live engine or application state (`mote-core`, `mote-gitcli`, `mote-workspace`, `mote-config`, `mote-accounts`, `mote-providers`, `mote-terminal`, `MoteApp`), computed from that state, or be a visual-only design token such as a label, colour or layout value. Every control must either perform its real operation end to end or be visibly disabled with a `Phase n` code comment per N7 when the backing capability is not implemented yet. Do not invent connected providers, credentials, repository lists or operation results to make a screen look complete.

---

## 3. Assumptions to confirm

Each assumption has a default that the agent uses until the owner says otherwise. When an assumption is overturned, update this table.

| # | Assumption | Default |
| --- | --- | --- |
| A1 | License identifier | `GPL-3.0-or-later` (the owner said GPL-3.0; "or later" matches the CPUI ecosystem's Winc). Alternative: `GPL-3.0-only`. |
| A2 | Memory budgets vs. the CPUI floor | Decided: where a Mote target (15 MB with one repo, under 100 MB with many repos, under 10 MB idle) sits below CPUI's published floor (about 27–28 MB for an 800×600 window), **CPUI's parameters are the enforced gate** and the owner's numbers remain the `target`. No budget-conflict issue is filed. `benches/budgets.toml` keeps `[enforced]`, `[target]` and the measured `[baseline]` apart. "Idle" is interpreted as the window minimized or hidden with caches released. |
| A3 | Benchmark tooling | Use `cargo xtask bench` (the pattern Winc uses). Phase 0 checks whether CPUI ships its own benchmark tooling and prefers it if present; otherwise xtask plus `divan` (or `criterion`) for micro-benchmarks. |
| A4 | Design assets | Track each screen's PNG plus a manifest. If the Stitch MCP also provides an HTML/CSS export, track it under `designs/**/source/` as reference only. |
| A5 | Website forms (early access, contact, newsletter, "send me the link") | Vercel Functions posting to a mail/form provider, with the endpoint and keys in environment variables. Until configured, forms show the designed success state only in preview builds, never in production. |
| A6 | Linux architectures | x86_64 only for `v0.1.0`. ARM64 later. |
| A7 | Package managers | winget, Scoop, Flatpak and an Arch repository come after the first release. |
| A8 | Agent identity | The agent operates as the owner: it uses the owner's GitHub account through the authenticated `gh` CLI and the owner's git identity. There is no GitHub App and no bot account. GitHub does not let an author approve their own PR, so `main` requires a PR and passing checks with 0 required approvals, and the owner's deliberate merge is the human approval (Section 9.7). |
| A9 | Merge methods | `dev` → `main`: merge commit (keeps both branches in sync). Contributor PRs into `dev`: squash. |
| A10 | Version number | `0.1.0` for the first release, tracked in the `VERSION` file. |
| A11 | Update signing | In-app updates are verified with an ed25519 key pair generated in Phase 0 (public key embedded in the app, private key in a GitHub Actions secret). |
| A12 | Windows code signing | Unsigned for `v0.1.0`, with checksums and a signed checksum file. Apply for free open-source signing after the first public release (Section 15). |
| A13 | Vercel hostname | A `*.vercel.app` subdomain until the owner supplies a domain. |
| A14 | Repo owner and name | Owner's personal account, repository `mote`, private until Section 16. |
| A15 | Git binary | Settings offers "bundled git" or "system git" per the design. If bundled git ships, its GPLv2 license text and a source offer ship with it (Section 15.5). |

---

## 4. Repository layout

```
mote/
├── AGENTS.md                  # this file (tracked)
├── README.md  LICENSE  NOTICE  CHANGELOG.md  VERSION
├── CONTRIBUTING.md  CODE_OF_CONDUCT.md  SECURITY.md  DCO  CODEOWNERS (in .github/)
├── Cargo.toml  Cargo.lock  rust-toolchain.toml  rustfmt.toml  clippy.toml
├── deny.toml  about.toml  .editorconfig  .gitattributes  .gitignore
├── .cargo/config.toml         # defines the `xtask` alias
├── .github/                   # workflows, templates, rulesets, dependabot.yml
├── crates/
│   ├── mote/                  # binary entry point; only calls into mote-app
│   ├── mote-app/              # windows, events, views, theme, strings (CPUI UI layer)
│   ├── mote-core/             # Git engine: repos, graph, diff, status, ops (no UI)
│   ├── mote-gitcli/           # wrapper for the system git CLI (rebase, hooks, LFS, submodules)
│   ├── mote-accounts/         # accounts, credentials, keychain, SSH config, mapping rules
│   ├── mote-providers/        # Provider trait + github, forgejo, gitlab adapters
│   ├── mote-workspace/        # workspaces, multi-repo state, cross-repo search, bulk ops
│   ├── mote-terminal/         # cpui-ghostty integration, PTY sessions (FFI boundary)
│   ├── mote-config/           # settings and state files, portable mode
│   ├── mote-update/           # signed update check and install
│   └── mote-version/          # reads VERSION
├── xtask/                     # automation: test, bench, ci, design, package, release
├── release/README.md          # how releases are cut (mirrors Section 12)
├── release-notes/             # one file per release: vX.Y.Z.md
├── designs/                   # tracked screens (PNG) + MANIFEST.md (Section 6)
│   ├── app/  website/  tokens/
├── sites/                     # website (Vite + React + React Router, pnpm)
├── benches/budgets.toml       # performance budgets read by `cargo xtask bench`
├── docs/                      # UNTRACKED local dev docs (progress, notes)
└── doclinks.txt               # UNTRACKED reference links
```

`.gitignore` must include `docs/`, `doclinks.txt`, `target/`, `sites/node_modules/`, `sites/dist/`, `.env*`, `*.pem`, `*.key`, `.mote-agent/`.

---

## 5. Architecture and budgets

### 5.1 Principles

1. **Engine/UI separation.** `mote-core` and the other non-UI crates know nothing about CPUI. They are testable without a window.
2. **The UI thread never blocks.** All Git, file, network and keychain work runs on worker threads and reports back over channels. A frame must never wait on I/O.
3. **No async runtime.** Use `std::thread` workers, channels and blocking HTTP (`ureq` with rustls) to keep memory and startup low. Introduce an async runtime only if a measured need arises and budgets still pass.
4. **`git2::Repository` is not `Sync`.** One handle per worker thread. Never share one across threads.
5. **Lazy everything.** Open repos lazily, load graph rows on demand, virtualize every long list, cache aggressively but bound every cache.
6. **Draw only what changed.** CPUI redraws changed regions; do not defeat it with constant repaints, animations or timers when idle.
7. **Provider-neutral core.** UI talks to the `Provider` trait, never to GitHub/GitLab/Forgejo types directly.

### 5.2 Crates and boundaries

| Crate | Responsibility | `unsafe` allowed |
| --- | --- | --- |
| `mote-core` | Open/clone/init, status, commit graph, diff, blame, branches, tags, stash, reflog, merge, cherry-pick, revert, reset, worktrees, bisect support, patch export/apply | No |
| `mote-gitcli` | Spawn and supervise `git` for interactive rebase, hooks, LFS, submodules; parse output; detect/bundle git | No |
| `mote-accounts` | Account store, OS keychain, SSH config parsing, key management, repo-to-account rules, credential callbacks | No (keychain via a safe crate) |
| `mote-providers` | `Provider` trait and adapters: repos, PRs, issues, reviews, checks, notifications, rate limits, health | No |
| `mote-workspace` | Workspaces, cross-repo status, search index, bulk operations and results | No |
| `mote-terminal` | `cpui-ghostty` terminal, PTY, sessions per repo/worktree, Ghostty config import | **Yes** (FFI boundary only) |
| `mote-config` | Settings/state files, schema versioning, portable mode (`data` folder beside the executable) | No |
| `mote-update` | Update check, ed25519 signature verification, installer hand-off | No |
| `mote-app` | CPUI windows, views for every screen, theme tokens, command palette, shortcuts, strings | No |

**Data locations.** Use the platform config/data/cache dirs (via the `dirs` crate). If a `data` folder exists beside the executable, run in portable mode and keep everything there.

**Provider trait (shape).** Methods cover: `list_repos`, `list_orgs`, `list_prs`, `get_pr`, `create_pr`, `review_pr`, `merge_pr`, `list_issues`, `get_issue`, `create_issue`, `update_issue`, `list_checks`, `get_check_logs`, `list_notifications`, `rate_limit`, `health`. Capabilities are discoverable (`supports(Capability)`) so the UI can show designed "not available for this provider" states. Adapters: `github`, `forgejo` (covers Codeberg and Gitea), `gitlab`, plus a `generic` adapter that supports only Git over HTTPS/SSH.

**Credentials.** The credential callback selects the account by the mapping rules (first matching rule wins; remote URL pattern → account). Never fall back to another account silently. Show the designed credential prompt instead.

**Git strategy.** `git2` for reads and standard writes. The `git` CLI for interactive rebase, hooks, LFS, submodules and anything `git2` does not support. Do not parse porcelain output when a `git2` call exists. Surface the exact Git error text in the designed error states.

### 5.3 Performance budgets

Measured with `cargo xtask bench` on the reference machines defined in `benches/budgets.toml` (Linux and Windows). `benches/budgets.toml` keeps the two sets apart: `[enforced]` is what CI gates on, `[target]` is what Mote aims for. Where a target sits below CPUI's published floor, the enforced gate is CPUI's floor and the owner's number is recorded as the target (see 5.4).

| Metric | Target | Enforced gate | Notes |
| --- | --- | --- | --- |
| Cold start to first frame | ≤ 200 ms | ≤ 200 ms | CPUI's showcase editor (Winc) reports 95 ms; Mote's target is deliberately looser. |
| Memory, one repository open | ≤ 15 MB | Baseline + 10% over an empty shell | Below CPUI's floor; see 5.4. |
| Memory, many repositories (20) | < 100 MB | < 100 MB | Repos opened lazily; graphs virtualized. |
| Memory, idle (window minimized/hidden) | < 10 MB | CPUI floor: ≤ 30 MB at 800×600 visible | Release frame buffers and caches on minimize; reload on restore. |
| Scroll frame time, 100,000-commit graph | ≤ 2 ms | ≤ 2 ms | CPUI scrolls a 100k-row list in about 0.2 ms; the graph adds lane drawing. |
| Keystroke-to-frame (search, commit message) | ≤ 8 ms | ≤ 8 ms | |
| `status` on a 50,000-file repo | ≤ 1 s | ≤ 1 s | Off the UI thread. |
| Open a repo and show the first 200 commits | ≤ 150 ms | ≤ 150 ms | |
| Executable size (release, stripped) | Tracked | Tracked, regression-gated at +10% | No numeric cap in v0.1.0; record the baseline. |
| Run to window, empty shell | — | ≤ 100 ms | CPUI default. |
| Empty-shell executable size | — | ≤ 3.0 MB | CPUI default; the `hello` example measures 2.97 MB. |

### 5.4 Baseline and conflict protocol

CPUI's README documents an idle 800×600 window at roughly 27–28 MB, and Winc reports 35 MB with a 100 MB file open. The owner's memory targets are lower than the framework's published floor, so the owner has ruled that **CPUI's published parameters are the enforced gate** wherever a Mote target sits below them. That ruling removes the need to file a budget-conflict issue.

1. In Phase 0, build CPUI's `hello` example and an empty Mote shell, measure cold start and memory with `cargo xtask bench --baseline`, and record the numbers in `benches/budgets.toml` under `[baseline]` per machine.
2. Where a target is below the measured framework floor, the enforced gate is CPUI's figure (idle ≤ 30 MB at 800×600 visible, run-to-window ≤ 100 ms, empty-shell executable ≤ 3.0 MB) and the owner's number stays in `[target]`. Do **not** relax a target, do **not** fake a measurement, and do **not** open a conflict issue for this case.
3. Investigate how far the floor can be lowered (smaller windows, releasing buffers when hidden, font/glyph cache limits, stripping, `opt-level`/`lto`/`panic=abort`/`codegen-units`). Record findings in `docs/PERF.md` (untracked) and, when a real improvement lands, tighten `[enforced]` with the owner's agreement.
4. Every PR that touches `mote-core`, `mote-workspace` or any render path runs `cargo xtask bench --quick`; the nightly workflow runs the full suite.

### 5.5 Benchmark tooling

- Phase 0 task: inspect the CPUI repository and its Performance guide for built-in benchmarking tooling (including any `cpui bench` command). If it exists, wrap it from xtask. If it does not, implement the process-level measurements in xtask: spawn the binary, time to first frame via a harness hook, sample RSS (Linux `/proc/<pid>/status`, Windows working set via a safe crate), drive scripted scrolls, and compare with `budgets.toml`.
- Micro-benchmarks for `mote-core` and `mote-workspace` use `divan` or `criterion`, living in each crate's `benches/`.
- Commands:

```
cargo xtask bench                 # full suite against budgets, non-zero exit on violation
cargo xtask bench --quick         # startup, memory, one scroll scenario (used in CI)
cargo xtask bench --baseline      # record baseline numbers (Phase 0 only; owner-approved changes later)
cargo xtask bench --json out.json # machine-readable results (uploaded as a workflow artifact)
```

- Fixture repositories for benchmarks (small, medium, 100k commits, 50k files) are generated by `cargo xtask fixtures`, never committed.

---

## 6. Design fidelity rules (designs are law)

### 6.1 Where designs live

```
designs/
├── MANIFEST.md                 # table: screen, file, owning crate/module, phase, status
├── tokens/                     # exported design system + design scheme screens
├── app/<NN>-<screen-name>.png  # every application screen
└── website/<NN>-<screen-name>.png
```

Rules:

- Designs are **tracked** in git. Only the PNG exports (and optional `source/` exports, A4) and the manifest. **Never** the Stitch project ID, URL, API key or MCP configuration (N8).
- Pull designs in Phase 0 through the connected Stitch MCP: list projects, pick the one(s) with "mote" in the name, export each screen's image, name files `<NN>-<kebab-screen-name>.png`. The set that exists in Stitch at import time defines the scope of `v0.1.0` (Section 1 scope rule).
- `MANIFEST.md` columns: `#`, `Screen`, `File`, `Module`, `Phase`, `Status` (`pending | in progress | matched | blocked`), `Notes`. The agent assigns the phase from Section 7.3.
- Light-mode variants are not separate screens. The design system includes light variables; implement the theme switch in code and verify both themes against the token sheet.

### 6.2 Fidelity requirements

For every screen:

1. Layout, dimensions, spacing and alignment match the PNG at the design canvas (app 1440×900; website 1440 wide; mobile 390×844) on a 4 px grid.
2. Colors, type (Inter, JetBrains Mono, the scale in the design scheme), radii, borders, elevation and density match the tokens exactly. Tokens live in one place (`mote-app/src/theme`) and are generated from, or validated against, `designs/tokens`.
3. Copy matches character for character, including labels, helper text, sample-state text and shortcut hints. Sample data in the design (e.g., `api-gateway`) is replaced by real data at runtime, but empty/loading/error variants use the designed text.
4. Every state shown (default, hover, active, focus, disabled, selected, loading, empty, error, confirmation) exists and looks as designed.
5. Icons are the designed set (1.5 px stroke, 16/20 px). Use `cpui-icons` where an icon matches; draw custom icons where the design requires.
6. Nothing the design omits may be added; nothing the design shows may be omitted. A control that belongs to an unfinished capability is rendered exactly as designed, disabled where the design says so, with a code comment per N7.
7. The CPU renderer has no blur or glass. Designs were created with that constraint; if a design element cannot be drawn, stop and ask (N19).

### 6.3 Verification loop (no PR or workflow gate; the agent verifies by itself)

CPUI's current release exposes a testing harness that renders the app headlessly and makes screenshots easy. Phase 0 locates it (CPUI docs, examples, `crates/`, `tools/`), records the exact API in `docs/HARNESS.md` (untracked), and wraps it as:

```
cargo xtask design shot <screen-id> [--theme dark|light] [--state <state>]   # render a screen to target/design/<screen-id>.png
cargo xtask design diff <screen-id>                                          # side-by-side, overlay and numeric diff against designs/app/<file>.png
cargo xtask design check --all                                               # every manifest screen, summary table
```

For each screen:

1. Open the design PNG and read it carefully (measure, do not eyeball).
2. Implement the view.
3. Render it with the harness at the design canvas size and scale 1.0, with realistic fixture data.
4. Compare with the design (side by side plus overlay). Fix every difference: spacing, color, text, icon, state.
5. Repeat until the diff is clean apart from unavoidable text anti-aliasing and real data, then set `Status = matched` in `MANIFEST.md` and note the screenshot path in `docs/PROGRESS.md`.
6. Repeat for the light theme and for every designed state.

There is no PR template checkbox or CI job for design matching; the agent owns it. The owner can run `cargo xtask design check --all` at any time to audit.

### 6.4 What to do when a design is wrong or impossible

Stop, document the exact problem (screen, element, why), propose the smallest alternative, and ask the owner. Do not implement the alternative until approved.

---

## 7. Ordered phases with exit criteria

Phases run in order, 0 to 10. Phase 9 (website) may run in parallel with Phases 2–8 once Phase 1 is gated. Do not start a phase until the previous gate passes. A phase gate is: every exit criterion met, `cargo xtask ci` green locally, `dev` CI green, `docs/PROGRESS.md` updated, then the `dev` → `main` flow (Section 9.2).

### 7.1 Overview

| Phase | Name (internal; never public) | Outcome |
| --- | --- | --- |
| 0 | Scaffolding and setup | Repository, GitHub configuration, workspace, website app, designs, CI, tooling, baseline |
| 1 | Foundation | Theme, components, window shell, Home |
| 2 | Git engine | `mote-core` and `mote-gitcli`, no UI |
| 3 | Repository experience | Every in-repo screen |
| 4 | Worktrees and multi-repo | Worktrees, workspaces, cross-repo search, bulk operations |
| 5 | Accounts and onboarding | Accounts, credentials, SSH, clone/open/create, onboarding |
| 6 | Providers and collaboration | GitHub, Forgejo/Codeberg, GitLab; PRs, issues, checks, inbox |
| 7 | Terminal | `cpui-ghostty` dock, full-screen, settings |
| 8 | Global experience and settings | Palette, switcher, overlays, tasks, notifications, all states, all settings, updater |
| 9 | Website | Every website screen, docs content, deployment |
| 10 | Hardening and release readiness | Budgets, packaging, signing, notices, dry runs, `v0.1.0` |

### 7.2 Phase details

#### Phase 0 — Scaffolding and setup

All scaffolding happens here, before any feature code.

Tasks:

1. **Tooling check:** `rustc`/`cargo` (stable, at least CPUI's minimum supported Rust; pin in `rust-toolchain.toml`), `gh` (authenticated), `git`, Node LTS, `pnpm`, `cargo-deny`, `cargo-audit`, `cargo-about`, `git-cliff`, `typos`. Install what is missing and record versions in `docs/TOOLING.md`.
2. **Repository:** create the private repo (Section 10.1), set `dev` as the default branch, create `main`, add the initial commit with license, README, governance files and `.gitignore`.
3. **Workspace:** crate skeletons from Section 4, `xtask` with the commands in Section 13.4 (stubs return clear "not yet implemented" errors), `VERSION` = `0.1.0`, pinned `cpui`, `cpui-ghostty`, `git2`; SPDX headers; `deny.toml`; `about.toml`.
4. **CPUI check:** run CPUI's `hello` example, confirm the version pair works, locate the test harness and any benchmark tooling (Sections 5.5, 6.3).
5. **Website app:** scaffold `sites/` (Section 17): Vite + React + React Router + pnpm, routes for every website screen as empty pages using the design tokens, build passing, Vercel config present but not connected.
6. **Designs:** import every screen from Stitch into `designs/` (Section 6.1), write `MANIFEST.md` with phase assignments from Section 7.3, commit only the PNGs and manifest.
7. **GitHub configuration:** labels, templates, rulesets, Dependabot, advisories workflow, Discussions, Project, tag rules, secrets (Section 10).
8. **CI/CD:** all workflows from Section 13 created; non-release workflows green; release workflows validated by dry run.
9. **Baseline:** `cargo xtask bench --baseline` for the CPUI `hello` example and the empty Mote shell on Linux and Windows (Section 5.4).
10. **Rehearsal:** make a trivial change on `dev`, watch CI pass, open the `dev` → `main` PR through `gh`, and have the owner review and merge it. This proves the pipeline before real work.

Exit criteria:

- Repo exists, private, `dev` default, rulesets active, Dependabot configured as in Section 10.6, Discussions on, Project created, labels created.
- `cargo xtask ci` green locally; the same checks green on `dev` on Ubuntu and Windows runners.
- `cargo build --release -p mote` produces a window that renders through the harness; `cargo xtask design shot` works on a trivial view.
- `designs/MANIFEST.md` lists every screen with a phase and `pending` status.
- `sites/` builds with `pnpm build`.
- Baseline numbers recorded; any budget conflict filed (Section 5.4).
- Rehearsal PR merged to `main` with no release.

#### Phase 1 — Foundation

Tasks: theme tokens for dark and light (single source), embedded fonts (Inter, JetBrains Mono), icon set, component library covering everything in the design system sheet (buttons, toggles, checkboxes, radios, segmented controls, inputs, selects, tabs with dirty dot, chips and badges, avatars with provider badge, tooltips, toasts, context menu, modal, list/tree/table rows, progress, skeleton, scrollbar, key caps, the dot-orbit loader, graph nodes with the glowing HEAD dot, file-status icons, diff gutter), window shell (custom title bar with controls, 48 px icon rail, 260 px context sidebar, 320 px inspector, terminal dock handle, 24 px status bar), appearance and density settings wired to theme, Home screen with fixture data.

Exit: Design System, Design Scheme and Home matched in dark and light; component gallery example runs; `design check` passes for these screens; startup and memory within the interim gates.

#### Phase 2 — Git engine

Tasks (no UI): repository open/discover/clone/init; status with rename detection; commit graph model with lane assignment and chunked loading; diff (hunks, word-level, binary and large-file handling); blame; file history; tree browsing at any ref; staging (file, hunk, line); commit, amend, signing; branches, tags, stash (with preview), reflog; merge (strategies, conflict detection), cherry-pick, revert, reset (soft, mixed, hard); remotes (fetch, pull, push, prune, upstream) behind a `CredentialProvider` trait; worktrees (add, list, lock, prune, remove); patch export and apply; bisect state handling; `mote-gitcli` for interactive rebase, hooks, LFS and submodules with progress and cancellation; fixture generator; unit and integration tests with temporary repositories; micro-benchmarks.

Exit: test suite green on Linux and Windows; benchmarks within budgets (status, open+first 200 commits, graph chunking); no CPUI dependency in these crates; every destructive operation returns a plan that the UI can confirm.

#### Phase 3 — Repository experience

Tasks: build every in-repo screen (map in 7.3) with real engine data: shell, graph, commit details, changes and diff, file history and blame, file tree browser, branches manager and compare, tags and releases, stash and patch manager, reflog and recovery, bisect, submodules and LFS, hooks, repository settings and remotes, merge dialog, reset/revert/cherry-pick dialogs, interactive rebase planner, conflict resolver, context menus for these screens, and the empty/loading/error/confirmation states for each.

Exit: all listed screens `matched` in dark and light; a full day-to-day workflow (stage, commit, branch, merge, rebase, resolve conflicts, stash, tag) works end to end in a fixture repo and in a real repo; graph scroll and status budgets pass with the 100k-commit and 50k-file fixtures.

#### Phase 4 — Worktrees and multi-repo

Tasks: worktrees list, detail, create dialog, switcher, cross-repo overview; workspaces overview and the multi-repo workspace view; workspace editor; cross-repo search with index status; bulk operations (fetch, pull, push, checkout) with the results panel; per-worktree status feeding the sidebar and status bar.

Exit: all listed screens `matched`; 20 repositories open in a workspace within the multi-repo memory budget; bulk pull on 12 repos reports success, conflict, failure and skipped states exactly as designed.

#### Phase 5 — Accounts and onboarding

Tasks: accounts store and OS keychain, SSH agent/keys/config/known hosts, HTTPS token storage, repo-to-account mapping rules with the rule tester, accounts manager and account detail, credential prompts (token, passphrase, two-factor, device sign-in), clone, open repository, create repository, clone progress, onboarding flow (welcome through add repositories), Git identity and signing setup.

Exit: all listed screens `matched`; two accounts of one provider plus a third provider push to the correct remotes with no prompts in the rehearsal environment; secrets never appear in logs (checked by a test that scans logs and config); the credential prompts appear in the designed situations only.

#### Phase 6 — Providers and collaboration

Tasks: `Provider` trait and the GitHub adapter, then Forgejo (Codeberg, Gitea), then GitLab (including self-hosted), then the generic adapter; PR list, PR detail, create PR, PR review (inline threads, suggestions, review submission, merge options with branch-rule reasons); issues list, issue detail, create/edit issue with branch-from-issue; checks and CI detail with logs and annotations; unified inbox across accounts; notifications; provider connection health with rate-limit meters; releases view in the tag and release manager.

Exit: all listed screens `matched`; every capability works against all three real providers using test accounts, or against recorded fixtures where a live account is unavailable (documented in `docs/PROVIDERS.md`); capability-missing states shown correctly for providers that lack a feature.

#### Phase 7 — Terminal

Tasks: `mote-terminal` with `cpui-ghostty` and PTY sessions, per-repo and per-worktree tabs, splits, scrollback search, links, Ghostty config and theme import, terminal dock, full-screen terminal, terminal settings, "send to Mote" actions.

Exit: all listed screens `matched`; resize, scrollback, selection, copy/paste, links and IME work on Linux and Windows; terminal memory counted in the budgets; every `unsafe` block carries a `// SAFETY:` comment and sits only in the allowed crate.

#### Phase 8 — Global experience and settings

Tasks: command palette, quick switcher, shortcuts overlay (with the remappable shortcuts table), tasks panel and notifications center, the full states sheets (empty, loading, errors, confirmations), every settings page (General, Appearance, Git, Accounts, SSH and credentials, Integrations, Terminal, Workspaces, Notifications, Keyboard shortcuts, Performance, Privacy, Advanced, About and updates), update available dialog, crash recovery and safe mode, signed in-app updater.

Exit: all listed screens `matched`; every setting persists and takes effect; shortcut conflicts detected as designed; updater verifies a signed test manifest and rejects a tampered one; crash recovery restores the previous session in a forced-crash test.

#### Phase 9 — Website

Tasks: implement every website screen (Section 17) with design fidelity, content (copy from the designs, docs articles, blog posts, changelog, roadmap, legal pages), mobile layouts, deployment on Vercel preview and production.

Exit: all website screens `matched` against their PNGs at 1440 px and 390 px; Lighthouse accessibility ≥ 95 and performance ≥ 90 on Landing and Download; no dead links; forms behave per A5.

#### Phase 10 — Hardening and release readiness

Tasks: full benchmark pass and budget resolution, accessibility pass (keyboard reachability, focus order, contrast), packaging for every format (Section 14), signing and update keys (Section 15), third-party notices, release dry run on a throwaway tag, clean-machine install tests, documentation complete, `release-notes/v0.1.0.md` written, `CHANGELOG.md` initialized.

Exit: all screens in `MANIFEST.md` are `matched`; all budgets met or documented as owner-approved exceptions; every package installs, launches, updates and uninstalls on clean Windows and Linux machines; release notes written; the first-release checklist (Section 12.5) is complete.

### 7.3 Screen-to-phase map

The manifest is authoritative: it lists the screens that exist in the design project at import time. This map assigns known screen names to phases. Screens not named here go to the phase of their area; ask the owner if unsure. Empty/loading/error/confirmation states are implemented with the screen that owns them; the dedicated state sheets complete in Phase 8.

| Phase | Screens |
| --- | --- |
| 1 | Design System; Design Scheme; Home |
| 3 | Repository Workspace (and Light variant); Changes & Diff Viewer; Conflict Resolver; Interactive Rebase; Stash & Patch Manager; Tag & Release Manager; File History & Blame; Submodules & LFS; Reflog & Recovery; Git Bisect; Repository Settings & Remotes; Branches Manager; Branch Compare; Merge Dialog; Reset, Revert and Cherry-pick Dialogs; Git Hooks; File Tree Browser; Context Menus |
| 4 | Repositories; Multi-Repo Workspaces; Worktrees; Create Worktree and Switcher; Cross-Repo Search Results; Workspace Editor; Bulk Operation Results |
| 5 | Onboarding; Accounts & Providers; Account Detail and Repo-to-Account Mapping; Credential Prompts; Clone Repository; Create Repository; Open Repository and Clone Progress |
| 6 | Unified Inbox; Pull Request Detail; Create Pull Request; PR List; Pull Request Review; Issue Detail; Issues List; Create / Edit Issue; Checks and CI Detail; Provider Connection Health |
| 7 | Terminal Dock (Expanded); Full-Screen Terminal; Terminal Settings |
| 8 | Command Palette; Quick Switcher; Keyboard Shortcuts Overlay; Tasks Panel and Notifications Center; States: Empty and Loading; States: Errors and Confirmations; Update Available and Crash Recovery; Settings (overview) and Settings: Git, SSH and Credentials, Integrations, Notifications, Keyboard Shortcuts, Performance, Privacy, Advanced, About and Updates |
| 9 | Website: Landing Page; Features Overview; Worktrees; Accounts and Providers; Multi-Repo Workspaces and Terminal; Compare; Download; Pricing and Early Access; Docs Home; Docs Article; Changelog; Roadmap; Open Source and Contributing; FAQ and Support; Blog Index; Blog Post; Privacy and Security; Legal Page Template; 404; Mobile Landing; Mobile Download |

---

## 8. Milestones

Each phase gate produces one `dev` → `main` merge with no release. The only public GitHub milestone is the release milestone (`v0.1.0`, later `v0.1.1`, …); phase names are internal (N7).

| Gate | Condition | `main` receives |
| --- | --- | --- |
| G0 | Phase 0 exit criteria met | Scaffolding, tooling, designs, workflows |
| G1 | Phase 1 exit criteria met | Foundation UI |
| G2 | Phase 2 exit criteria met | Git engine |
| G3 | Phase 3 exit criteria met | Repository experience |
| G4 | Phase 4 exit criteria met | Worktrees and multi-repo |
| G5 | Phase 5 exit criteria met | Accounts and onboarding |
| G6 | Phase 6 exit criteria met | Providers and collaboration |
| G7 | Phase 7 exit criteria met | Terminal |
| G8 | Phase 8 exit criteria met | Global experience and settings |
| G9 | Phase 9 exit criteria met | Website |
| G10 | Phase 10 exit criteria met + first-release checklist | Release candidate, then `v0.1.0` through the release flow |

Until `v0.1.0` ships, merges to `main` carry no tag and trigger no release. From `v0.1.0` onward, the tag-driven flow in Section 12 is in force for all releases.

---

## 9. Branching, commits and pull requests

### 9.1 Branches

| Branch | Purpose | Who can update it |
| --- | --- | --- |
| `dev` | Default branch. All development happens here. | Owner and the agent push directly. Everyone else opens a PR into `dev`. |
| `main` | Production code. Releases are built from it. | Only an approved PR from `dev` with passing checks. |

- No long-lived feature branches for the owner or the agent: work in small, atomic commits on `dev`. Keep `dev` green at all times; if CI turns red, fix it before anything else.
- Sync before pushing: `git pull --rebase origin dev`, then run the checks, then push.
- Contributors work on forks and short-lived topic branches and open PRs against `dev` (never `main`).

### 9.2 `dev` → `main`

**Before the first release (applies from day 1).** After each phase gate:

1. `cargo xtask ci` passes locally (fmt, clippy, tests, docs, deny, site build, commit lint).
2. `dev` is pushed and the required checks are green on the latest `dev` commit.
3. `cargo xtask promote` opens a PR from `dev` to `main` through `gh`, as the owner's account (A8). It refuses to run unless step 1 and step 2 hold (it queries check status with `gh`). PR title: `Update main with verified changes from dev`. The body lists the user-facing changes in formal language (no phases, no designs, no tooling).
4. The required checks run again on the PR (the same non-release workflows: format, lint, tests on Linux and Windows, docs, dependency policy, website build, commit lint, DCO).
5. **The owner reviews and merges.** The agent never merges a PR into `main`, with no exceptions (9.7). The PR is authored by the owner's account, so GitHub will not accept a self-approval; the owner's merge is the approval.
6. Merge with a **merge commit** (keeps `dev` and `main` histories aligned; do not squash). No tag, no release is produced.

**From the first release onward.** The release flow in Section 12 applies for tagged releases. Untagged phase-style promotions continue as above for ordinary updates.

### 9.3 Contributor flow

Fork → topic branch → PR into `dev` → required checks (including DCO) → owner review → **squash merge** with a Conventional Commit title. PRs into `main` from anyone other than the release flow are closed with a pointer to `dev`.

### 9.4 Commit messages (N6)

Format: Conventional Commits, imperative mood, subject at most 72 characters, no trailing period, plus a DCO sign-off.

```
<type>(<scope>): <subject>

<optional body: what changed and why, in user-facing terms>

Signed-off-by: Name <email>
```

Types: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, `revert`. Scopes: `graph`, `diff`, `staging`, `branches`, `worktrees`, `workspaces`, `accounts`, `providers`, `github`, `forgejo`, `gitlab`, `prs`, `issues`, `terminal`, `settings`, `updates`, `ui`, `site`, `docs`, `build`, `release`, `deps`.

Write like a professional product changelog entry. Describe the capability or fix, not the process.

| Bad (internal lingo) | Good |
| --- | --- |
| `phase 3 graph wip` | `feat(graph): render the commit graph with virtualized lanes` |
| `match stitch design for branches screen` | `feat(branches): add the branches manager with filters and bulk actions` |
| `agent fixes lint` | `style: apply formatting and resolve lint warnings` |
| `finish accounts batch` | `feat(accounts): support multiple accounts per provider` |
| `fix stuff` | `fix(diff): keep word-level highlights aligned after line wraps` |
| `tmp commit before refactor` | (do not commit; finish the change first) |

**Forbidden in commit messages, PR titles, PR bodies, issue titles, release notes, the changelog and any user-facing text:** `phase`, `gate`, `batch`, `wip`, `tmp`, `stitch`, `design`/`designs`/`as designed`, `screen` (when referring to the design file), `agent`, `claude`, `llm`, `todo`, `fixme`, `hack`, `misc`, `stuff`, `oops`, tool or prompt names, milestone codes (`G0`…`G10`). (`design` is allowed in the technical sense inside code identifiers; it is not allowed as a reference to the design project.)

Enforcement: `cargo xtask lint-commits <range>` and the `commits` CI job check format, sign-off and the forbidden list on every commit and PR title. A failing commit is fixed before the push (amend or `git rebase` locally, never rewrite `dev` or `main` history after pushing).

### 9.5 Code comments for later-phase capabilities (N7)

When a capability belongs to a later phase and you must leave a stub, a disabled control or a placeholder, add a comment with the phase details. This is the **only** place phase references are allowed.

```rust
// Phase 6 (Providers): wire this list to `Provider::list_prs` for the selected account.
// Inputs: repo remote, account from the mapping rules. Behavior: paginate, show
// the draft/approved/failing states exactly as in the PR List screen. Remove this
// comment when implemented.
```

Rules: begin with `Phase <n> (<internal name>):`; state what is missing, the inputs, the expected behavior and the screen concerned; never put phase text in user-visible strings, logs or errors; remove the comment when the capability lands. `cargo xtask phase-todos` lists every such comment grouped by phase and is used at each gate (a gate for phase N fails if a `Phase N` comment remains).

### 9.6 Pull request content

PR titles follow 9.4. Contributor PR template (Section 10.5) asks for a summary, testing, and sign-off. For `dev` → `main`, the body is generated by `cargo xtask promote` from the Conventional Commits since the last promotion (grouped by type, user-facing wording only).

### 9.7 Agent identity and guardrails (A8)

The agent works **as the owner**. Every GitHub action goes through the owner's authenticated `gh` session and every commit uses the owner's git identity. There is no GitHub App and no bot account.

**Session start checks.** Run `gh auth status` (the account must be the owner, with the scopes `repo`, `workflow` and `project`), `git config user.name` and `git config user.email`. If anything is missing or different, stop and ask. Never print, store, copy or create tokens. If a task needs another scope, ask the owner to run `gh auth refresh -s <scope>`.

**Commits.** Authored with the owner's identity and signed off (`git commit -s`). No agent, tool or `Co-authored-by` trailers (N6).

**Allowed without asking:** push to `dev`; open the `dev` → `main` PR with `cargo xtask promote`; create and edit issues and project items in formal wording; comment and label; dispatch the non-publishing workflows in 13.1; create release tags only through the release flow (12.2).

**Never, even though the account could do it. Stop and ask the owner:**

- Merge any PR into `main` (including `gh pr merge --admin` or any flag that skips checks), or enable auto-merge on it.
- Approve or dismiss reviews, or push to `main`.
- Force-push anywhere; delete branches, tags, releases, Discussions or the repository.
- Change rulesets, branch protection, Actions permissions, secrets, collaborators or repository visibility after Phase 0, including "temporarily".
- Approve the `release` environment deployment, publish or edit a published release, or publish packages.
- Post announcements as the owner without showing the draft first.
- Change the owner's account or `gh` configuration.

A blocking rule is never a thing to work around: if a ruleset or check stops you, stop and ask. The owner's merge of each `dev` → `main` and release PR is the human approval; GitHub cannot enforce these limits against the owner's own account, so they bind the agent by instruction.

**Audit trail.** At each gate, list in `docs/PROGRESS.md` every `gh` write action performed (PRs, issues, labels, project changes) so the owner can review them.

---

## 10. GitHub setup and templates

Run this in Phase 0, before any feature code. Use `gh`, authenticated as the owner, for everything. The agent works through the same authenticated session (A8, 9.7). Replace `OWNER` with the owner's account.

### 10.1 Create the repository

```bash
gh repo create OWNER/mote --private --description "Mote: a fast, free and open-source desktop Git client." \
  --homepage "https://example.invalid" --disable-wiki
cd mote && git init -b main && git remote add origin git@github.com:OWNER/mote.git
# initial commit on main (license, README, governance files), then:
git push -u origin main
git switch -c dev && git push -u origin dev
gh repo edit OWNER/mote --default-branch dev
```

### 10.2 Repository settings

```bash
gh repo edit OWNER/mote --enable-issues --enable-discussions --enable-projects \
  --enable-merge-commit --enable-squash-merge --disable-rebase-merge \
  --delete-branch-on-merge=false \
  --add-topic git --add-topic git-client --add-topic rust --add-topic desktop-app --add-topic cpui
gh api -X PUT repos/OWNER/mote/vulnerability-alerts
gh api -X PUT repos/OWNER/mote/automated-security-fixes
gh api -X PUT repos/OWNER/mote/private-vulnerability-reporting
```

- `delete-branch-on-merge` **must** stay off, or merging `dev` into `main` would delete `dev`.
- Enable secret scanning and push protection if the owner's plan offers them for private repositories; they are available for public repositories.
- Settings → Actions: allow GitHub-authored and verified actions only; pin every action by full commit SHA in workflows; default workflow permissions `read`.
- Settings → Pages is not used. The website deploys on Vercel (Section 17).

### 10.3 Rulesets

Create the three rulesets from `.github/rulesets/*.json` with `gh api repos/OWNER/mote/rulesets --method POST --input <file>`. Use the exact check names from the first successful workflow run.

`main.json` — protect production:

```json
{
  "name": "main-protection",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["refs/heads/main"], "exclude": [] } },
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    { "type": "pull_request", "parameters": {
        "required_approving_review_count": 0,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": false,
        "require_last_push_approval": false,
        "required_review_thread_resolution": true } },
    { "type": "required_status_checks", "parameters": {
        "strict_required_status_checks_policy": true,
        "required_status_checks": [
          { "context": "fmt" }, { "context": "clippy" },
          { "context": "test (ubuntu-latest)" }, { "context": "test (windows-latest)" },
          { "context": "doc" }, { "context": "deny" }, { "context": "build" },
          { "context": "site" }, { "context": "commits" }, { "context": "dco" } ] } }
  ],
  "bypass_actors": []
}
```

`main` requires a pull request and passing checks but **0 approvals**, because the PR author (the owner's account, which the agent uses) cannot approve their own PR and a required approval would deadlock the flow. The human approval is the owner's deliberate merge. `bypass_actors` stays empty, so nobody, including the owner, can skip the PR or the checks.

`dev.json` — pushes by the owner and the agent allowed, everyone else via PR with checks:

```json
{
  "name": "dev-protection",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["refs/heads/dev"], "exclude": [] } },
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    { "type": "pull_request", "parameters": {
        "required_approving_review_count": 1,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": false,
        "require_last_push_approval": false,
        "required_review_thread_resolution": false } },
    { "type": "required_status_checks", "parameters": {
        "strict_required_status_checks_policy": false,
        "required_status_checks": [
          { "context": "fmt" }, { "context": "clippy" },
          { "context": "test (ubuntu-latest)" }, { "context": "test (windows-latest)" },
          { "context": "commits" }, { "context": "dco" } ] } }
  ],
  "bypass_actors": [
    { "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always" }
  ]
}
```

(`actor_id` 5 is the repository admin role, which covers the owner and therefore the agent, since the agent works as the owner. Contributor PRs into `dev` still need one approving review from the owner.) Because the owner and agent bypass the PR requirement, the checks still run on every push to `dev` and a red `dev` is a stop-the-line event (9.1).

`tags.json` — release tags are protected:

```json
{
  "name": "release-tags",
  "target": "tag",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["refs/tags/v*"], "exclude": [] } },
  "rules": [ { "type": "update" }, { "type": "deletion" }, { "type": "non_fast_forward" } ],
  "bypass_actors": [ { "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always" } ]
}
```

### 10.4 Labels

Create with `gh label create`. Keep the set small and formal.

| Group | Labels |
| --- | --- |
| Type | `bug`, `enhancement`, `documentation`, `question`, `security`, `dependencies`, `performance`, `accessibility` |
| Area | `area: graph`, `area: diff`, `area: accounts`, `area: providers`, `area: worktrees`, `area: terminal`, `area: settings`, `area: website`, `area: build` |
| Provider | `provider: github`, `provider: forgejo`, `provider: gitlab` |
| Platform | `os: windows`, `os: linux` |
| Status | `needs-triage`, `confirmed`, `blocked`, `wontfix`, `duplicate` |
| Community | `good first issue`, `help wanted` |

### 10.5 Templates and community files

All under `.github/` unless noted. Wording is formal and user-facing.

- `ISSUE_TEMPLATE/bug_report.yml` (issue form): fields — Summary, Steps to reproduce, Expected behavior, Actual behavior, Mote version (`dropdown` or text), OS and version, Git provider, "Copy diagnostics" output (textarea, with the note that secrets are redacted), checkbox "I searched existing issues". Auto-label `bug`, `needs-triage`.
- `ISSUE_TEMPLATE/feature_request.yml`: Problem, Proposed solution, Alternatives considered, Additional context. Label `enhancement`, `needs-triage`.
- `ISSUE_TEMPLATE/config.yml`: `blank_issues_enabled: false`; contact links to Discussions (Q&A) and to `SECURITY.md` for vulnerabilities.
- `PULL_REQUEST_TEMPLATE.md`: Summary; Type of change; How it was tested; Screenshots (UI changes); Checklist — Conventional Commit title, `Signed-off-by` on all commits (DCO), tests added or updated, documentation updated, no new dependency unless justified.
- `CODEOWNERS`: `* @OWNER` (and the owner for `.github/`, `designs/`, `AGENTS.md`).
- `SECURITY.md`: supported versions, how to report privately (GitHub private vulnerability reporting and a contact email), expected response times, disclosure policy.
- `CONTRIBUTING.md`: development setup (`rust-toolchain.toml`, `cargo xtask test`, `cargo xtask ci`), branch rules (open PRs against `dev`), Conventional Commits, DCO sign-off, style, how to run benchmarks, how to report bugs, code of conduct link.
- `CODE_OF_CONDUCT.md`: Contributor Covenant 2.1 with the owner's contact for reports.
- `DCO` (repo root): the Developer Certificate of Origin 1.1 text.
- `FUNDING.yml`: added only when the owner provides sponsor links.
- `LICENSE`: GPL-3.0 full text. `NOTICE`: third-party attributions (generated by `cargo about` in release builds). SPDX header in every source file: `// SPDX-License-Identifier: GPL-3.0-or-later` (use the equivalent comment syntax for other file types).

### 10.6 Dependabot and advisories (N9)

Goal: nothing updates just because a newer version exists. Only vulnerabilities trigger action. A vulnerability with a fix → PR. Anything else → issue.

`.github/dependabot.yml` — version updates disabled by a zero PR limit:

```yaml
version: 2
updates:
  - package-ecosystem: cargo
    directory: /
    schedule: { interval: weekly }
    open-pull-requests-limit: 0
  - package-ecosystem: npm
    directory: /sites
    schedule: { interval: weekly }
    open-pull-requests-limit: 0
  - package-ecosystem: github-actions
    directory: /
    schedule: { interval: weekly }
    open-pull-requests-limit: 0
```

- Dependabot **security updates** stay enabled in repository settings (10.2). They open a PR only when an advisory affects a dependency and a patched version exists. Label those PRs `security` and `dependencies`. Review the PR for compatibility, run the full CI, and merge into `dev`.
- Ignore minor and patch version bumps that carry no advisory. Do not run `cargo update`, `pnpm update` or edit versions to "keep up".
- `.github/workflows/advisories.yml` runs weekly and on demand. It runs `cargo audit`, `cargo deny check advisories`, and `pnpm audit --json` in `sites/`, then `cargo xtask advisories` creates or updates one tracking issue titled `Dependency advisories` (labels `dependencies`, `security`) listing findings that have **no** open Dependabot security PR: unfixed vulnerabilities, unmaintained or yanked crates, and licence or ban violations. It closes the issue when the list is empty. It never edits dependencies and never opens PRs.
- A critical vulnerability with no fix: add an owner-visible note in the issue with a mitigation (feature flag, workaround) and track the upstream fix.

### 10.7 Discussions, Project, secrets

- **Discussions** (enabled by `gh repo edit`). Categories are created in the web UI (no supported API at the time of writing): Announcements (maintainers only), General, Q&A (answerable), Ideas, Show and tell, Roadmap feedback. Pin a welcome post that links to the docs and the contributing guide.
- **Project:** `gh project create --owner OWNER --title "Mote"`. Fields: Status (Backlog, Ready, In progress, In review, Done), Area, Phase (single-select; internal and visible only to the owner while the project is private), Target release. Views: Board by Status, Table by Phase, Roadmap by Target release. Add every issue to the project with a workflow rule.
- **Milestones:** only release milestones (`v0.1.0`, …).
- **Secrets** (never printed in logs or committed): `UPDATE_SIGNING_KEY` (ed25519 private key, A11), `GPG_PRIVATE_KEY` and `GPG_PASSPHRASE` (checksum signing), `WINDOWS_SIGNING_*` (added when signing exists). Vercel is connected through its GitHub integration; no tokens in the repo.
- **Environments:** `release` environment with required reviewer (the owner) guarding the publishing job.

---

## 11. Progress tracking

Progress is tracked in three places, kept consistent:

1. **`docs/PROGRESS.md` (untracked).** Updated after every task and every gate. Structure: current phase; a table of screens with `Status` mirroring `designs/MANIFEST.md`; completed tasks with dates and evidence (test command output summary, screenshot paths, bench numbers); open blockers; questions for the owner; decisions log (date, decision, reason).
2. **`designs/MANIFEST.md` (tracked).** Screen status only: `pending`, `in progress`, `matched`, `blocked`.
3. **GitHub Project.** Issues and PRs with the Status and Phase fields. Close an issue only when its Definition of Done (Section 18) is met.

Commands:

```
cargo xtask progress        # prints phase status, screens matched/total, open phase comments, budget status
cargo xtask phase-todos     # lists every "Phase n" code comment grouped by phase
cargo xtask design check --all
```

Cadence: update `docs/PROGRESS.md` before ending any session and report to the owner at each gate with: what shipped, evidence, what is next, and any blocker. Never report a task as done without the evidence from N16.

---

## 12. Release workflow

### 12.1 Principles

- Releases are built **from `main`**, after an approved PR from `dev` that carries the release tag.
- A release exists only if every check passes. No manual uploads, no editing published assets.
- Versions follow semantic versioning. The version lives in the `VERSION` file (single source) and is mirrored into `Cargo.toml` files and `sites/` by `cargo xtask release prepare`.
- `v0.1.0` contains every designed capability. Later releases ship minor updates and fixes on top of it.
- **Release notes and the changelog are different documents** (12.4).

### 12.2 The flow

```
dev  ──(prepare commit)──►  tag vX.Y.Z on dev  ──►  release-candidate workflow
                                                        │ all CI + packaging dry run pass
                                                        ▼
                                          PR dev → main  "Release vX.Y.Z"
                                                        │ owner reviews and merges (merge commit)
                                                        ▼
                                  release workflow on main: build, sign, publish
```

1. **Prepare (on `dev`).** `cargo xtask release prepare X.Y.Z` bumps `VERSION` and crate versions, updates `CHANGELOG.md` with `git-cliff`, and creates `release-notes/vX.Y.Z.md` from the diff against the previous release tag. Complete the notes by hand (12.4). Commit with `chore(release): prepare vX.Y.Z`, sign-off included.
2. **Tag (on `dev`).** `git tag -s vX.Y.Z -m "Mote vX.Y.Z"` on the prepare commit, then `git push origin vX.Y.Z`. The tag must be on `dev`. (Alternatively trigger `release-candidate` manually with the tag name via `workflow_dispatch`.)
3. **Release candidate.** `release-candidate.yml` verifies: the tag commit is an ancestor of `dev`; `VERSION` equals the tag; `release-notes/vX.Y.Z.md` exists and contains every required section; `CHANGELOG.md` has the entry. It then runs the full CI, `cargo xtask bench`, and a packaging dry run for every format on Ubuntu and Windows (artifacts uploaded to the workflow run, not published). If all pass it opens a PR `dev` → `main` titled `Release vX.Y.Z`, body = the release notes, label `release`.
4. **Review and merge.** The owner reviews the notes and the artifacts and merges with a merge commit (the owner's merge is the approval, see 9.7). The agent never merges release PRs.
5. **Publish.** `release.yml` runs on the push to `main`. It detects the release by finding the `v*` tag on the merged `dev` commit (`git tag --points-at HEAD^2`), verifies the merged tree equals the tag's tree, waits for the owner's approval on the `release` environment, rebuilds from `main`, packages, generates checksums and signatures, creates the GitHub Release from the tag with `release-notes/vX.Y.Z.md` as the body, uploads all assets, and publishes the update manifest.
6. **Verify.** Run the post-release checks (Section 20).

**Automation switch.** Until the first release has shipped and been verified, tag pushes do **not** start the pipeline automatically. The workflows are gated by the repository variable `RELEASE_AUTOMATION` (default `disabled`) and are run with `workflow_dispatch` under owner supervision. After `v0.1.0` is verified, the owner sets `RELEASE_AUTOMATION=enabled`, and from then on a signed tag on `dev` starts the flow by itself. The `dev` → `main` merge-only-when-CI-is-green practice applies from day 1 regardless (Section 9.2).

### 12.3 Pre-release rehearsal

Before `v0.1.0`, rehearse with release-candidate tags `v0.1.0-rc.1`, `-rc.2`, …: run `release-candidate` and `release` in a **throwaway** setting (draft GitHub Release, deleted afterwards) to prove every step. Pre-release tags never reach `main`.

### 12.4 Release notes versus changelog

| | `CHANGELOG.md` | `release-notes/vX.Y.Z.md` |
| --- | --- | --- |
| Scope | History of **all** releases from the first | **One** release: what changed compared with the previous release |
| Detail | Concise entries grouped by type | Very detailed, explanatory, user-facing |
| Format | Keep a Changelog; generated with `git-cliff` from Conventional Commits, then curated | Hand-finished from a generated skeleton |
| Audience | Anyone scanning the history | Users deciding to upgrade |
| Published | In the repo and on the website changelog page | As the GitHub Release body, in the release PR and on the website |

Required sections of every release-notes file (the workflow fails if any is missing):

1. **Title and date** — `Mote vX.Y.Z — <date>`
2. **Summary** — two to four sentences: what this release is about.
3. **Highlights** — the three to six most important changes, each with a short explanation and, where useful, a screenshot path.
4. **What's new** — every added capability, grouped by area (Repositories, Worktrees, Accounts and providers, Pull requests and issues, Terminal, Settings, Website/docs).
5. **Improvements** — behavior and performance changes, with measured numbers where relevant (before/after).
6. **Fixes** — every user-visible bug fixed, each with a one-line description and the issue link.
7. **Security** — advisories addressed (with identifiers) or "No security changes."
8. **Performance** — benchmark results against the budgets and against the previous release (cold start, memory with one and many repositories, idle memory, graph scroll).
9. **Platform notes** — OS-specific behavior, known platform limitations.
10. **Known issues** — open problems with issue links and workarounds.
11. **Upgrade notes** — settings migrations, behavior changes, anything that needs user action; "None." if nothing.
12. **Downloads** — table of every package: file name, platform, architecture, size, SHA-256.
13. **Verify your download** — checksum and signature commands, link to the public key.
14. **Contributors** — thanks to everyone with merged work since the previous release.
15. **Full comparison** — link `https://github.com/OWNER/mote/compare/vPREV...vX.Y.Z`.

`v0.1.0` notes are written as the initial release: replace "compared with the previous release" with the complete capability list by area, system requirements, installation, first steps, documentation links, known limitations (no macOS), and the privacy statement.

Language: formal, user-facing, no phases, no designs, no internal terms (N6, N18).

### 12.5 First-release checklist (`v0.1.0`)

- [ ] Every screen in `designs/MANIFEST.md` is `matched`; `cargo xtask design check --all` clean.
- [ ] `cargo xtask phase-todos` reports no remaining phase comments.
- [ ] `cargo xtask ci` and `cargo xtask bench` pass; budgets met or owner-approved exceptions recorded in the release notes.
- [ ] All packages built for Windows and Linux; installed, launched, upgraded (from an earlier release candidate), and uninstalled on clean machines.
- [ ] The updater installs a signed test update and rejects a tampered manifest.
- [ ] Bundled git (if shipped) licence and source offer included; `THIRD_PARTY_NOTICES` generated; `cargo deny check` clean.
- [ ] Update key and GPG key created, backed up offline, public keys published.
- [ ] `release-notes/v0.1.0.md` complete; `CHANGELOG.md` initialized.
- [ ] Website complete and deployed to production on the Vercel hostname with the real download links ready.
- [ ] Docs cover every capability; FAQ, privacy and legal pages complete.
- [ ] Release-candidate rehearsal run at least once end to end.
- [ ] Owner merge of the release PR recorded.
- [ ] After publishing: Section 20 verification, then Section 16 (go public) per the owner's decision.

### 12.6 Every-release checklist

- [ ] `dev` green; no open `blocker` issues.
- [ ] Release notes and changelog entry complete; benchmark table included.
- [ ] `cargo xtask release prepare` ran; tag signed and on `dev`.
- [ ] Release candidate workflow green; PR to `main` merged by the owner.
- [ ] Release workflow published; assets verified (checksums, signatures, manifest).
- [ ] Website changelog and download pages show the new version.
- [ ] Discussions announcement posted; milestone closed; next milestone created.

### 12.7 Patch and hotfix releases

A fix for a released version follows the same path: fix on `dev`, `cargo xtask release prepare X.Y.(Z+1)`, tag, release candidate, PR to `main`, publish. There is no separate hotfix branch (the two-branch model has none). If `dev` contains unreleased work that is not ready, finish or hide it behind its disabled-state UI (N7) before tagging; never cherry-pick onto `main`.

---

## 13. CI/CD workflows and automation

### 13.1 Workflows

| File | Trigger | Purpose |
| --- | --- | --- |
| `ci.yml` | push to `dev`; PRs to `dev` and `main` | All non-release checks (13.2) |
| `release-candidate.yml` | tag `v*` pushed to `dev`; `workflow_dispatch` (gated by `RELEASE_AUTOMATION`, except manual runs) | Validate a release, dry-run packaging, open the PR to `main` |
| `release.yml` | push to `main`; `workflow_dispatch` | Build, sign, publish the GitHub Release and update manifest |
| `advisories.yml` | weekly cron; `workflow_dispatch` | Advisory scan and the single tracking issue (Section 10.6) |
| `bench.yml` | nightly cron; `workflow_dispatch` | Full benchmark suite, results as artifacts, issue on regression |
| `dco.yml` | PRs | DCO sign-off check (or the DCO app) |
| `site-preview.yml` | PRs touching `sites/` | Build check; Vercel produces the preview |

### 13.2 `ci.yml` jobs (the required check names)

| Job (check name) | Runs |
| --- | --- |
| `fmt` | `cargo fmt --all -- --check` |
| `clippy` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `test (ubuntu-latest)` | `cargo xtask test --all` on Ubuntu |
| `test (windows-latest)` | `cargo xtask test --all` on Windows |
| `doc` | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` |
| `deny` | `cargo deny check` (licenses incl. GPL-3.0 compatibility, bans, sources, advisories) |
| `build` | `cargo build --release -p mote` on both OSes; `cargo xtask bench --quick` on Linux |
| `site` | `pnpm install --frozen-lockfile && pnpm build && pnpm lint` in `sites/` |
| `commits` | `cargo xtask lint-commits` on the pushed range or PR commits and the PR title |
| `dco` | Sign-off present on every commit |

### 13.3 Workflow rules

- Pin every third-party action by full commit SHA; minimal `permissions:` per job; no secrets in `pull_request` jobs from forks.
- Use `concurrency` groups to cancel superseded runs on the same ref (never cancel release workflows).
- Cache `~/.cargo`, `target/` and the pnpm store keyed on lockfiles.
- Never print secrets; mask derived values; upload logs only after redaction.
- The publishing job uses the `release` environment (owner approval required).
- Workflows call `cargo xtask <command>` so everything runs identically on a laptop.

### 13.4 `cargo xtask` command reference

| Command | Purpose |
| --- | --- |
| `cargo xtask test [--all]` | Test crates changed since HEAD, or the whole workspace |
| `cargo xtask ci` | Run everything in `ci.yml` locally, in order, stop on first failure |
| `cargo xtask bench [--quick\|--baseline\|--json <file>]` | Benchmarks against `benches/budgets.toml` |
| `cargo xtask fixtures` | Generate benchmark and test fixture repositories |
| `cargo xtask design shot <id> [--theme] [--state]` | Render a screen through the harness |
| `cargo xtask design diff <id>` | Compare a rendered screen with its design |
| `cargo xtask design check --all` | Summarize design fidelity for every manifest screen |
| `cargo xtask progress` | Status summary (phases, screens, comments, budgets) |
| `cargo xtask phase-todos` | List `Phase n` code comments |
| `cargo xtask lint-commits <range>` | Commit format, sign-off and forbidden-word check |
| `cargo xtask promote` | Open the `dev` → `main` PR after local and remote checks pass |
| `cargo xtask advisories` | Create/update/close the advisories tracking issue |
| `cargo xtask release prepare <version>` | Bump versions, changelog, release notes skeleton |
| `cargo xtask release verify <tag>` | Validate tag, notes, changelog and version consistency |
| `cargo xtask dist <step>` | Packaging steps (Section 14.3) |
| `cargo xtask keys <cmd>` | Generate and verify update and signing keys |
| `cargo xtask licenses` | Generate third-party notices (`cargo about`) |

---

## 14. Packaging and distribution (per step)

> **Before implementing this section (Phase 10), read the CPUI "Packaging and distribution" guide at https://cpui.io/guides/distribution/** (the owner's reference). Reconcile this section with it. Where they differ on packaging mechanics, the guide wins; record the differences in `docs/DISTRIBUTION.md`. Winc (the reference application) is the model for formats, the `xtask` structure and portable-mode behavior.

### 14.1 Targets and names

| Platform | Format | File name |
| --- | --- | --- |
| Linux x86_64 | AppImage | `mote-X.Y.Z-x86_64.AppImage` |
| Linux x86_64 | Debian package | `mote_X.Y.Z_amd64.deb` |
| Linux x86_64 | RPM package | `mote-X.Y.Z-1.x86_64.rpm` |
| Linux x86_64 | Archive | `mote-X.Y.Z-linux-x86_64.tar.gz` |
| Windows x86_64 | NSIS installer | `mote-X.Y.Z-x86_64-setup.exe` |
| Windows x86_64 | MSI | `mote-X.Y.Z-x86_64.msi` |
| Windows x86_64 | Portable ZIP | `mote-X.Y.Z-windows-x86_64-portable.zip` |
| All | Checksums | `SHA256SUMS`, `SHA256SUMS.asc` |
| All | Update manifest | `latest.json`, `latest.json.sig` |

Requirements: Windows 10 1809 or later; Linux with glibc 2.28 or later, X11 or Wayland.

### 14.2 Staging layout

`cargo xtask dist stage --os <linux|windows>` builds `cargo build --release --locked -p mote` (with `lto`, `codegen-units=1`, `panic=abort`, `strip` as the budgets allow), then assembles `target/dist/stage/<os>/`:

```
mote[.exe]   LICENSE   NOTICE   THIRD_PARTY_NOTICES.html   README.txt
share/applications/mote.desktop  share/icons/hicolor/*/apps/mote.png  share/metainfo/mote.metainfo.xml   (Linux)
bin/git/...  GIT_LICENSE  GIT_SOURCE.txt                                                               (only if git is bundled)
data/                                                                                                  (portable ZIP only, empty)
```

The `mote` command (`mote .`, `mote clone <url>`, `mote --version`) lands on `PATH` for the installers and the deb/rpm; the portable ZIP and AppImage offer the command through the app (Settings → Integrations).

### 14.3 Steps, commands, outputs, verification

Each step has one command, one output location (`target/dist/`) and one verification. Run in order; each step refuses to run if the previous output is missing.

| Step | Command | Tool | Output | Verification |
| --- | --- | --- | --- | --- |
| 1. Notices | `cargo xtask licenses` | `cargo-about` | `THIRD_PARTY_NOTICES.html` | `cargo deny check licenses` passes |
| 2. Stage | `cargo xtask dist stage --os linux` / `--os windows` | cargo | `target/dist/stage/<os>/` | `mote --version` prints the VERSION value; file list matches 14.2 |
| 3. AppImage | `cargo xtask dist appimage` | `appimagetool` | `.AppImage` | Runs headless smoke test; `--appimage-extract` lists expected files |
| 4. Deb | `cargo xtask dist deb` | `cargo-deb` | `.deb` | `dpkg-deb --info/--contents`; install and remove in a clean container |
| 5. RPM | `cargo xtask dist rpm` | `cargo-generate-rpm` | `.rpm` | `rpm -qpl`; install and remove in a clean container |
| 6. Tarball | `cargo xtask dist tar` | `tar` | `.tar.gz` | Extracts and runs |
| 7. NSIS | `cargo xtask dist nsis` | `makensis` | `-setup.exe` | Silent install, launch, uninstall in a clean VM; PATH entry added and removed |
| 8. MSI | `cargo xtask dist msi` | WiX (`cargo-wix`) | `.msi` | `msiexec` install, launch, uninstall in a clean VM |
| 9. Portable | `cargo xtask dist zip` | `zip` | portable `.zip` | Runs from any folder; settings land in `data/` |
| 10. Checksums | `cargo xtask dist checksums` | built in | `SHA256SUMS` | `sha256sum -c` passes |
| 11. Sign | `cargo xtask dist sign` | `gpg`, ed25519 | `SHA256SUMS.asc`, `latest.json.sig` | `gpg --verify`; manifest signature verified with the embedded public key |
| 12. Manifest | `cargo xtask dist manifest` | built in | `latest.json` | Schema check; URLs, sizes and hashes match artifacts |
| 13. Verify all | `cargo xtask dist verify target/dist` | built in | report | Names match 14.1; sizes plausible; every artifact accounted for |
| 14. Smoke | `cargo xtask dist smoke <artifact>` | VM/container | report | Installs, runs the harness smoke scenario, checks first-frame time and memory |

`cargo xtask dist all --os <linux|windows>` runs steps 1–14 for that OS and stops at the first failure. Packaging runs on native runners (Ubuntu for Linux formats, Windows for Windows formats); there is no cross-packaging.

### 14.4 Desktop integration

- Linux: valid `.desktop` file (`desktop-file-validate`), AppStream metadata (`appstreamcli validate`), icons at 16–512 px, MIME association for `x-scheme-handler/mote` if the protocol handler is enabled.
- Windows: Start-menu shortcut, optional "Open in Mote" Explorer context-menu entry and `mote://` handler (both offered by the installer and by Settings → Integrations), uninstaller that removes them.

### 14.5 Package managers (after `v0.1.0`, A7)

winget, Scoop, Flathub and an Arch repository are added in later releases. Each gets its own manifest generated by `cargo xtask dist manifest --format <winget|scoop|flatpak|arch>` and reviewed by the owner.

---

## 15. Signing, notices and bundled git

### 15.1 What is signed

| Item | Mechanism | Verified by |
| --- | --- | --- |
| Release tags | `git tag -s` (GPG) | `git tag -v vX.Y.Z` |
| `SHA256SUMS` | Detached GPG signature `SHA256SUMS.asc` | `gpg --verify SHA256SUMS.asc SHA256SUMS` |
| Update manifest `latest.json` | ed25519 signature `latest.json.sig` (A11) | The app, using the embedded public key |
| Windows binaries and installers | Not signed in `v0.1.0` (A12) | Checksums and signed checksum file |

### 15.2 Keys

- `cargo xtask keys generate-update-key` creates the ed25519 pair. The public key is committed in `crates/mote-update/keys/` and embedded at build time. The private key goes only into the `UPDATE_SIGNING_KEY` Actions secret and an offline backup (never into the repository, logs or artifacts).
- Create a dedicated GPG key for releases; publish the public key in `keys/mote-release.asc`, on the website (Privacy and Security page and Download page) and on a public keyserver once the repo is public.
- Key rotation: ship an update signed by the old key that embeds the new public key; keep the old key valid until the rotation release is widely installed; document the procedure in `docs/KEYS.md` (untracked) and announce it in the release notes.
- Loss or leak of a private key is a security incident: stop releases, rotate, publish an advisory.

### 15.3 Windows code signing

`v0.1.0` ships unsigned installers, so Windows SmartScreen may show an "unrecognized app" warning. Mitigations: signed checksums, a clear download-page note with the exact steps ("More info → Run anyway") and the verification commands, and the website troubleshooting entry. After the first public release the owner may pursue a certificate:

- **SignPath Foundation** offers code signing for open-source projects; it generally requires an already released, public project, so apply after `v0.1.0` is public.
- **Microsoft's Trusted Signing service**, if the owner's country and organization type are eligible (check current eligibility).
- **A purchased OV or EV code-signing certificate** from a certificate authority.

When a signing option is secured: add `cargo xtask dist sign --windows`, store credentials as Actions secrets in the `release` environment, sign the binary, installers and MSI, timestamp every signature, verify with `signtool verify /pa`, and update the Download page.

### 15.4 Linux

Checksums and the signed checksum file for `v0.1.0`. A signed apt/rpm/Arch repository comes with the package-manager work after the first release (A7).

### 15.5 Third-party notices and bundled git

- Generate `THIRD_PARTY_NOTICES.html` with `cargo about` (using `about.toml`) for every release; ship it in every package and in the About page's licenses list.
- Ship `LICENSE` (GPL-3.0) and `NOTICE`. Preserve CPUI's Apache-2.0 notice, and include the licenses of fonts (Inter and JetBrains Mono, SIL OFL) and icon sources.
- libgit2 is GPLv2 with a linking exception, which permits linking it unmodified from a GPL-3.0-or-later program. If libgit2 is ever modified, the modified source must be distributed.
- **Bundled git** (the Settings design offers "bundled git"): git is GPLv2. If it ships, include its license text (`GIT_LICENSE`), a statement of the exact version, and a written offer or link to the corresponding source (`GIT_SOURCE.txt`), and list it in the notices. Mote itself being GPL-3.0-or-later does not change git's licensing. If bundling is not shipped in `v0.1.0`, the setting still exists as designed and explains that the system git is used; confirm with the owner before choosing (A15).
- `cargo deny check licenses` must pass with GPL-3.0-or-later compatibility; any dependency with an incompatible license (for example GPL-2.0-only code) is rejected.

### 15.6 Update security

HTTPS only; verify the manifest signature before any download; verify each artifact's hash; reject version downgrades; replace the installation atomically; keep the previous version until the new one starts; on failure roll back and show the designed error state.

---

## 16. Going public

The repository is private until after the first successful release (owner's decision). "Successful" means: `v0.1.0` published from the private repo, verified on clean machines (Section 20), and approved by the owner.

Pre-flight checklist (the agent runs and reports; the owner flips visibility):

- [ ] History scan: no secrets, tokens, keys, personal data, or Stitch project IDs/URLs in any commit (`gitleaks` or `trufflehog` over the full history); if a leak is found, stop and plan a history rewrite with the owner *before* going public.
- [ ] `docs/`, `doclinks.txt` and local files confirmed untracked; nothing private in `AGENTS.md`, issues, PRs, Discussions, project items or release notes.
- [ ] License headers present everywhere; `LICENSE`, `NOTICE`, `DCO`, `README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md` complete.
- [ ] Rulesets verified active on `main`, `dev` and tags; Actions permissions restricted; fork-PR workflow approvals set to "require approval for first-time contributors".
- [ ] Dependabot alerts and security updates on; secret scanning and push protection on; private vulnerability reporting on.
- [ ] Discussions categories created and a welcome post pinned; issue templates tested; labels present; `good first issue` and `help wanted` issues seeded.
- [ ] Repository description, topics, homepage (the Vercel URL), social preview image set.
- [ ] Release assets, checksums, signatures and the public keys are reachable once public; the website Download page links resolve.
- [ ] Website production deployment live; the Open Source and Contributing page, FAQ and Privacy pages final.

Flip (owner only): `gh repo edit OWNER/mote --visibility public --accept-visibility-change-consequences`. Then: re-verify the Download page against the public assets, post the launch announcement in Discussions, enable `RELEASE_AUTOMATION=enabled` if not already set, and apply for Windows signing (15.3).

---

## 17. Website (`sites/`)

### 17.1 Stack and structure

Vite + React + React Router, TypeScript, pnpm, plain CSS variables generated from the design tokens (dark and light, `prefers-color-scheme` and a toggle). No UI kit that overrides the design. Static prerendering for every route. No analytics or third-party trackers.

```
sites/
├── package.json  pnpm-lock.yaml  vite.config.ts  vercel.json
├── src/  (routes, components, styles, tokens.css generated from designs/tokens)
├── content/
│   ├── docs/     (MDX)   ├── blog/ (MDX)   ├── legal/ (MD)
├── public/       (favicon: the mote dot, og images, robots.txt)
└── scripts/      (build-time data: releases, changelog, search index)
```

### 17.2 Routes (one per design screen)

| Route | Screen |
| --- | --- |
| `/` | Landing Page (and Mobile Landing) |
| `/features` | Features Overview |
| `/features/worktrees` | Worktrees |
| `/features/accounts` | Accounts and Providers |
| `/features/workspaces` | Multi-Repo Workspaces and Terminal |
| `/compare` | Compare |
| `/download` | Download (and Mobile Download) |
| `/pricing` | Pricing and Early Access (free and open source) |
| `/docs`, `/docs/*` | Docs Home, Docs Article |
| `/changelog` | Changelog (rendered from `CHANGELOG.md` and `release-notes/`) |
| `/roadmap` | Roadmap |
| `/open-source` | Open Source and Contributing |
| `/faq` | FAQ and Support |
| `/blog`, `/blog/:slug` | Blog Index, Blog Post |
| `/privacy` | Privacy and Security |
| `/terms`, `/legal/*` | Legal Page Template (Terms, Privacy policy, License, Acknowledgements) |
| `*` | 404 |

### 17.3 Requirements

- Pixel fidelity per Section 6 at 1440 px and 390 px; global navbar and footer exactly as designed; the open-source patch (GitHub link with stars, "Open source" pill, "Built in the open" band) applied.
- **Download page** reads the latest release from the GitHub Releases API at build time (static JSON), shows the detected OS, checksums and signature steps; macOS shows "Coming soon" with the notify form. If the API is unavailable the build keeps the last known data and flags it.
- **Changelog and release notes** come from the repository files; no manual copy.
- **Docs search:** a build-time index (for example FlexSearch) behind the search field and `Ctrl+K`.
- **Compare page:** every claim about another product is verified against that product's current public documentation before publishing, with a "Last verified" date and footnotes. Remove any claim that cannot be verified.
- **Forms** per A5: validation, success and error states exactly as designed; no data stored in the repository; honeypot spam protection; the privacy note matches behavior.
- **SEO and sharing:** titles, descriptions, canonical URLs, Open Graph images, sitemap, `robots.txt`, structured data for the software application.
- **Accessibility and performance:** keyboard navigable, focus visible, landmarks, alt text, contrast AA; Lighthouse accessibility ≥ 95 and performance ≥ 90 on Landing and Download.
- **Content:** docs articles cover every capability, with screenshots taken from the real app. All text is formal and user-facing (N18).

### 17.4 Vercel

Project root `sites/`; install `pnpm install --frozen-lockfile`; build `pnpm build`; output `dist`. Preview deployments for PRs touching `sites/`; production deploys from `main`. Environment variables for forms and the GitHub API token (read-only, optional) live in Vercel, never in the repository. Use the `*.vercel.app` hostname until the owner supplies a domain (A13); when a domain arrives, add it in Vercel and update canonical URLs, Open Graph URLs and the repository homepage.

---

## 18. Definition of done

**A change (commit) is done when:**

- It compiles with no warnings; `cargo fmt`, clippy (`-D warnings`) and its tests pass.
- It has tests for new logic (unit tests for engine code; integration tests with temporary repositories for Git behavior).
- The commit message follows Section 9.4 and is signed off.
- No secrets, no leftover debug output, no `Phase` comment for the current phase, no unrelated edits.

**A screen is done when:**

- Its view is implemented per Section 6, and `cargo xtask design diff` is clean for dark and light and for every designed state.
- It works with real data, not only fixtures; loading, empty, error and confirmation states exist as designed.
- Keyboard navigation and focus order work; contrast meets the tokens.
- It stays within the performance budgets (benchmarked where it can affect them).
- The `MANIFEST.md` status is `matched` with evidence in `docs/PROGRESS.md`.

**A phase is done when:** every exit criterion in Section 7 is met, there are no remaining `Phase n` comments for that phase, the gate checks pass, and the owner has merged the `dev` → `main` PR.

**The first release is done when:** the checklist in 12.5 is complete, the GitHub Release is published with notes and verified assets, the website is live, and the post-release checks in Section 20 pass.

---

## 19. Troubleshooting

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| `cargo xtask promote` refuses to open the PR | Local `ci` failed or a required check on the latest `dev` commit is red or pending | Fix the failure, push, wait for green, run again |
| Required check "never reports" on a PR | Check name in the ruleset differs from the job name | Use the exact job name from a successful run; update the ruleset JSON |
| Owner cannot approve the `dev` → `main` PR | GitHub does not allow an author to approve their own PR, and the agent opens PRs as the owner | `main` requires 0 approvals; the owner reviews and merges (9.7) |
| A `gh` command fails with a permissions error | Token is missing a scope (`repo`, `workflow`, `project`) | The owner runs `gh auth refresh -s <scope>`; the agent never edits credentials |
| `dev` branch disappeared after a merge | "Delete branch on merge" enabled | Disable it (10.2); restore `dev` from the remote reflog or a clone; the deletion rule should have prevented this, so recheck the ruleset |
| Release workflow did not start after tagging | `RELEASE_AUTOMATION` is `disabled`, tag not on `dev`, or tag pattern mismatch | Run with `workflow_dispatch`, or enable the variable after the first release; check the tag is an ancestor of `dev` and starts with `v` |
| `release verify` says notes are incomplete | A required section is missing in `release-notes/vX.Y.Z.md` | Add every section from 12.4 |
| Dependabot opened version-update PRs | `open-pull-requests-limit` not set to 0 | Fix `dependabot.yml`; close the PRs |
| Advisory issue keeps reappearing | Finding has no fix or is unmaintained | Track the upstream; add a documented, time-boxed exception in `deny.toml` if the owner agrees |
| Commit lint fails on a message | Forbidden word, wrong type/scope, missing sign-off | Amend locally (before pushing) and re-run `cargo xtask lint-commits` |
| DCO check fails | Missing `Signed-off-by` | `git commit --amend -s` locally; contributors use `git rebase --signoff` |
| Design diff will not go clean | Wrong canvas size/scale, theme, fixture data, font fallback or sub-pixel text | Render at the exact canvas size and scale 1.0; use the fixed fixtures; confirm embedded fonts load; compare layout first, then colors, then text |
| Design element cannot be drawn on the CPU renderer | Blur, translucency or effect unsupported by CPUI | Stop and ask the owner (N19) |
| Memory budget fails but code looks lean | Framework floor (CPUI idle window) higher than the target | Follow the conflict protocol in 5.4; do not edit numbers silently |
| Startup slower than budget | Eager repo loading, font loading on the main thread, large embedded assets | Defer work after first frame, lazy-load, subset fonts, measure with `bench --quick` |
| `git2` error crossing threads | `Repository` shared between threads | One handle per thread; pass paths, not handles (5.1) |
| Push uses the wrong account | Mapping rule order or missing rule | Run the rule tester (Accounts); first matching rule wins; add a specific rule above the broad one |
| SSH works in terminal but not in Mote | `~/.ssh/config` host alias not parsed or key not loaded in the agent | Check the parsed Host table in Settings → SSH; load the key; test the connection |
| Terminal renders wrongly or panics | `cpui-ghostty` and CPUI version mismatch, or the FFI boundary | Use the pinned, compatible pair; keep `unsafe` isolated in `mote-terminal` |
| AppImage fails to start | Missing FUSE | Run with `--appimage-extract-and-run`; document on the Download page |
| Windows SmartScreen warning | Unsigned installer | Expected in `v0.1.0`; follow the Download page steps; pursue signing (15.3) |
| MSI/NSIS install leaves PATH entry | Uninstaller step missing | Fix the installer script; re-run the clean-VM test |
| `cargo deny` rejects a dependency | License incompatible with GPL-3.0-or-later, banned or yanked crate | Choose an alternative; escalate to the owner before adding an exception |
| Website build fails on the Download page | GitHub API unavailable or rate-limited | Use the cached release JSON; provide a read-only token in Vercel if needed |
| Updater rejects a valid update | Manifest signed with a different key or URL/hash mismatch | Verify with `cargo xtask keys verify`; regenerate the manifest with `dist manifest` |

---

## 20. Post-release

Run within 24 hours of each release, and fully for `v0.1.0`:

1. **Assets:** every file in 14.1 is attached to the GitHub Release; sizes and hashes match `SHA256SUMS`; `gpg --verify` passes; the update manifest verifies.
2. **Clean-machine checks:** download from the release page, install, launch, connect an account, open a repository, update from the previous version, uninstall, on clean Windows and Linux machines.
3. **Website:** Download, Changelog, Docs and Roadmap show the new version; links resolve; the notes page matches the release notes.
4. **Updater:** the previous version offers and installs the new one.
5. **Discussions and issues:** announcement posted; milestone closed; the next milestone created; carried-over issues retargeted.
6. **Monitoring:** watch new issues and Discussions for 72 hours; label and triage; fix regressions through the patch flow (12.7).
7. **Retrospective note** in `docs/PROGRESS.md`: what went wrong, what to automate.
8. **Housekeeping:** archive release artifacts and signing records offline; confirm key backups.

---

## 21. Completeness checklist

Use this to verify this file is complete and followed. Each item points to the section that covers it.

- [x] Product brief — Section 1
- [x] Non-negotiable rules — Section 2
- [x] Assumptions to confirm — Section 3
- [x] Repository layout — Section 4
- [x] Architecture, crates and boundaries — Section 5
- [x] Performance budgets, baseline, benchmark tooling (including `cargo xtask bench`) — Sections 5.3–5.5
- [x] Design-fidelity rules and the harness verification loop — Section 6
- [x] Ordered phases with exit criteria and the screen-to-phase map — Section 7
- [x] Milestones and gates — Section 8
- [x] Branching, `dev` → `main` flow, contributor flow — Sections 9.1–9.3
- [x] Commit rules and forbidden lingo; phase comments — Sections 9.4–9.5
- [x] Agent identity (operates as the owner via `gh`) and guardrails — Section 9.7
- [x] GitHub setup: repo, settings, rulesets, labels, templates, Discussions, Project, secrets — Section 10
- [x] Dependabot (security only, issues instead of PRs except CVEs) and advisories workflow — Section 10.6
- [x] Progress tracking — Section 11
- [x] Release workflow, release notes versus changelog, checklists, hotfixes — Section 12
- [x] CI/CD workflows and `cargo xtask` reference — Section 13
- [x] Per-step packaging with commands, outputs and verification — Section 14
- [x] Signing, keys, notices, bundled git, update security — Section 15
- [x] Going public — Section 16
- [x] Website: stack, routes, requirements, Vercel — Section 17
- [x] Definition of done — Section 18
- [x] Troubleshooting table — Section 19
- [x] Post-release — Section 20
- [x] Stitch project ID never recorded; designs tracked as PNG with a manifest — N8, Section 6.1
- [x] Free, open source, GPL-3.0-or-later; DCO; SPDX headers — N4, Section 10.5

**Open items for the owner** (decide before or during Phase 0): A1 (`or-later` or `only`), A2 (memory targets versus the CPUI floor), A5 (forms provider), A12 (Windows signing route), A15 (bundle git or use the system git).
