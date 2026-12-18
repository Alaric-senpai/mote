# Mote design screens

Tracked exports of every designed screen, imported during scaffolding. Each PNG
is a 1440 x 1024 screenshot at scale 1.0; that canvas applies to every screen,
including the website screens, and is the reference canvas for all comparisons.

Light mode is not a separate screen set: the design system ships light tokens and
the theme switch is implemented in code. The light references below exist so both
themes can be verified against the same screen.

`app/source/` and `website/source/` hold the exported HTML for reference only. They
are not part of the application build and are never shipped.

Status values follow `AGENTS.md` section 6.1.

| # | Screen | File | Module | Phase | Status | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| 00 | Design Scheme | tokens/00-design-scheme.png | mote-app | 1 | pending | Tokens implemented in `crates/mote-app/src/theme.rs` and verified by theme tests and the gallery render. The reference sheet layout itself is not reproduced pixel-for-pixel (mean channel diff 45.66, 25.88% over tolerance 16); owner decision pending on token-source equivalence. |
| 01 | Home | app/01-home.png | mote-app | 1 | matched | Verified with `cargo xtask design check` in dark and light (01 dark: mean sRGB channel diff 10.06, 11.29% of channels over tolerance 16; residual is text anti-aliasing). Shared shell: title bar, 48px rail, terminal handle, status bar. |
| 02 | Repositories | app/02-repositories.png | mote-app | 4 | pending |  |
| 03 | Repository Workspace | app/03-repository-workspace.png | mote-app | 3 | pending | Default dark theme repository workspace. |
| 04 | Changes & Diff Viewer | app/04-changes-diff-viewer.png | mote-app | 3 | pending |  |
| 05 | Unified Inbox | app/05-unified-inbox.png | mote-app | 6 | pending |  |
| 06 | Pull Request Detail | app/06-pull-request-detail.png | mote-app | 6 | pending |  |
| 07 | Worktrees | app/07-worktrees.png | mote-app | 4 | pending |  |
| 08 | Conflict Resolver | app/08-conflict-resolver.png | mote-app | 3 | pending |  |
| 09 | Accounts & Providers | app/09-accounts-providers.png | mote-app | 5 | pending |  |
| 10 | Terminal Dock (Expanded) | app/10-terminal-dock-expanded.png | mote-app | 7 | pending |  |
| 11 | Settings | app/11-settings.png | mote-app | 8 | pending |  |
| 12 | Command Palette | app/12-command-palette.png | mote-app | 8 | pending |  |
| 13 | Multi-Repo Workspaces | app/13-multi-repo-workspaces.png | mote-app | 4 | pending |  |
| 14 | Repository Workspace (Light) | app/14-repository-workspace-light.png | mote-app | 3 | pending | Light theme reference for the repository workspace. |
| 15 | Clone Repository | app/15-clone-repository.png | mote-app | 5 | pending |  |
| 16 | Interactive Rebase | app/16-interactive-rebase.png | mote-app | 3 | pending |  |
| 17 | Onboarding | app/17-onboarding.png | mote-app | 5 | matched | dark diff mean 3.07, 3.39% (threshold mean<=12, <=15%) |
| 18 | Issue Detail | app/18-issue-detail.png | mote-app | 6 | pending |  |
| 19 | Stash & Patch Manager | app/19-stash-patch-manager.png | mote-app | 3 | pending |  |
| 20 | Tag & Release Manager | app/20-tag-release-manager.png | mote-app | 3 | pending |  |
| 21 | File History & Blame | app/21-file-history-blame.png | mote-app | 3 | pending |  |
| 22 | Submodules & LFS | app/22-submodules-lfs.png | mote-app | 3 | pending |  |
| 23 | Reflog & Recovery | app/23-reflog-recovery.png | mote-app | 3 | pending |  |
| 24 | Create Pull Request | app/24-create-pull-request.png | mote-app | 6 | pending |  |
| 25 | Repository Settings & Remotes | app/25-repository-settings-remotes.png | mote-app | 3 | pending |  |
| 26 | Git Bisect | app/26-git-bisect.png | mote-app | 3 | pending |  |
| 27 | Branches Manager | app/27-branches-manager.png | mote-app | 3 | pending |  |
| 28 | Branch Compare | app/28-branch-compare.png | mote-app | 3 | pending |  |
| 29 | Merge Dialog | app/29-merge-dialog.png | mote-app | 3 | pending |  |
| 30 | Reset, Revert and Cherry-pick Dialogs | app/30-reset-revert-and-cherry-pick-dialogs.png | mote-app | 3 | pending |  |
| 31 | States: Empty and Loading | app/31-states-empty-and-loading.png | mote-app | 8 | pending |  |
| 32 | States: Errors and Confirmations | app/32-states-errors-and-confirmations.png | mote-app | 8 | pending |  |
| 33 | Pull Requests List | app/33-pull-requests-list.png | mote-app | 6 | pending |  |
| 34 | Issues List | app/34-issues-list.png | mote-app | 6 | pending |  |
| 35 | Create / Edit Issue | app/35-create-edit-issue.png | mote-app | 6 | pending |  |
| 36 | Pull Request Review | app/36-pull-request-review.png | mote-app | 6 | pending |  |
| 37 | Create Worktree and Switcher | app/37-create-worktree-and-switcher.png | mote-app | 4 | pending |  |
| 38 | Context Menus | app/38-context-menus.png | mote-app | 3 | pending |  |
| 39 | Credential Prompts | app/39-credential-prompts.png | mote-app | 5 | pending |  |
| 40 | Tasks Panel and Notifications Center | app/40-tasks-panel-and-notifications-center.png | mote-app | 8 | pending |  |
| 41 | Cross-Repo Search Results | app/41-cross-repo-search-results.png | mote-app | 4 | pending |  |
| 42 | Quick Switcher | app/42-quick-switcher.png | mote-app | 8 | pending |  |
| 43 | Keyboard Shortcuts Overlay | app/43-keyboard-shortcuts-overlay.png | mote-app | 8 | pending |  |
| 44 | Create Repository | app/44-create-repository.png | mote-app | 5 | pending |  |
| 45 | Open Repository and Clone Progress | app/45-open-repository-and-clone-progress.png | mote-app | 5 | pending |  |
| 46 | Workspace Editor | app/46-workspace-editor.png | mote-app | 4 | pending |  |
| 47 | Bulk Operation Results | app/47-bulk-operation-results.png | mote-app | 4 | pending |  |
| 48 | Account Detail and Repo-to-Account Mapping | app/48-account-detail-and-repo-to-account-mapping.png | mote-app | 5 | pending |  |
| 49 | Checks and CI Detail | app/49-checks-and-ci-detail.png | mote-app | 6 | pending |  |
| 50 | Provider Connection Health | app/50-provider-connection-health.png | mote-app | 6 | pending |  |
| 51 | Git Hooks | app/51-git-hooks.png | mote-app | 3 | pending |  |
| 52 | File Tree Browser | app/52-file-tree-browser.png | mote-app | 3 | pending |  |
| 53 | Full-Screen Terminal | app/53-full-screen-terminal.png | mote-app | 7 | pending |  |
| 54 | Terminal Settings | app/54-terminal-settings.png | mote-app | 7 | pending |  |
| 55 | Update Available and Crash Recovery | app/55-update-available-and-crash-recovery.png | mote-app | 8 | pending |  |
| 56 | Settings: Git | app/56-settings-git.png | mote-app | 8 | pending |  |
| 57 | Settings: SSH and Credentials | app/57-settings-ssh-and-credentials.png | mote-app | 8 | pending |  |
| 58 | Settings: Integrations | app/58-settings-integrations.png | mote-app | 8 | pending |  |
| 59 | Settings: Notifications | app/59-settings-notifications.png | mote-app | 8 | pending |  |
| 60 | Settings: Keyboard Shortcuts | app/60-settings-keyboard-shortcuts.png | mote-app | 8 | pending |  |
| 61 | Settings: Performance | app/61-settings-performance.png | mote-app | 8 | pending |  |
| 62 | Settings: Privacy | app/62-settings-privacy.png | mote-app | 8 | pending |  |
| 63 | Settings: Advanced (Logs and Diagnostics) | app/63-settings-advanced-logs-and-diagnostics.png | mote-app | 8 | pending |  |
| 64 | Settings: About and Updates | app/64-settings-about-and-updates.png | mote-app | 8 | pending |  |
| 65 | Website: Landing Page | website/65-website-landing-page.png | sites/ | 9 | pending | App preview embedded from the repository workspace screen. |
| 66 | Website: Features Overview | website/66-website-features-overview.png | sites/ | 9 | pending | App preview embedded from the home screen. |
| 67 | Website: Worktrees | website/67-website-worktrees.png | sites/ | 9 | pending | App preview embedded from the worktrees screen. |
| 68 | Website: Accounts and Providers | website/68-website-accounts-and-providers.png | sites/ | 9 | pending | App previews embedded from the accounts and inbox screens. |
| 69 | Website: Multi-Repo Workspaces and Terminal | website/69-website-multi-repo-workspaces-and-terminal.png | sites/ | 9 | pending | App previews embedded from the workspaces and terminal screens. |
| 70 | Website: Compare | website/70-website-compare.png | sites/ | 9 | pending |  |
| 71 | Website: Download | website/71-website-download.png | sites/ | 9 | pending |  |
| 72 | Website: Pricing and Early Access | website/72-website-pricing-and-early-access.png | sites/ | 9 | pending |  |
| 73 | Website: Docs Home | website/73-website-docs-home.png | sites/ | 9 | pending |  |
| 74 | Website: Docs Article | website/74-website-docs-article.png | sites/ | 9 | pending |  |
| 75 | Website: Changelog | website/75-website-changelog.png | sites/ | 9 | pending |  |
| 76 | Website: Roadmap | website/76-website-roadmap.png | sites/ | 9 | pending |  |
| 77 | Website: Open Source and Contributing | website/77-website-open-source-and-contributing.png | sites/ | 9 | pending |  |
| 78 | Website: FAQ and Support | website/78-website-faq-and-support.png | sites/ | 9 | pending |  |
| 79 | Website: Blog Index | website/79-website-blog-index.png | sites/ | 9 | pending |  |
| 80 | Website: Blog Post | website/80-website-blog-post.png | sites/ | 9 | pending |  |
| 81 | Website: Privacy and Security | website/81-website-privacy-and-security.png | sites/ | 9 | pending |  |
| 82 | Website: Legal Page Template | website/82-website-legal-page-template.png | sites/ | 9 | pending |  |
| 83 | Website: 404 Page | website/83-website-404-page.png | sites/ | 9 | pending |  |
| 84 | Website: Mobile Landing Page | website/84-website-mobile-landing-page.png | sites/ | 9 | pending | 390 px mobile viewport centred on the 1440 px canvas; app preview embedded from the repository workspace screen. |
| 85 | Website: Mobile Download Page | website/85-website-mobile-download-page.png | sites/ | 9 | pending | 390 px mobile viewport centred on the 1440 px canvas. |
