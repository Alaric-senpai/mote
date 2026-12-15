// SPDX-License-Identifier: GPL-3.0-or-later

//! The Home view: greeting, quick actions, workspaces, recent repositories,
//! items needing attention, recent activity and accounts.

use cpui::{Color, IconName, Style, Ui};

use crate::app::MoteApp;
use crate::components::{self, Colour, Tone};

struct Repository {
    name: &'static str,
    owner: &'static str,
    handle: &'static str,
    branch: &'static str,
    position: &'static str,
    status: &'static str,
    tone: Tone,
    worktrees: &'static str,
    age: &'static str,
    actions: bool,
}

const REPOSITORIES: &[Repository] = &[
    Repository {
        name: "api-gateway",
        owner: "acme-corp",
        handle: "@acme-corp",
        branch: "feat/auth",
        position: "↓2",
        status: "3 dirty",
        tone: Tone::Accent,
        worktrees: "2 wt",
        age: "12m ago",
        actions: true,
    },
    Repository {
        name: "mobile-app",
        owner: "acme-corp",
        handle: "@acme-corp",
        branch: "fix/offline-cache",
        position: "↑3 ↓2",
        status: "",
        tone: Tone::Neutral,
        worktrees: "",
        age: "48m ago",
        actions: false,
    },
    Repository {
        name: "docs-site",
        owner: "elena-oss",
        handle: "@elena-oss",
        branch: "main",
        position: "",
        status: "Clean",
        tone: Tone::Success,
        worktrees: "",
        age: "2h ago",
        actions: false,
    },
    Repository {
        name: "mote-core",
        owner: "elena-dev",
        handle: "@elena-dev",
        branch: "main",
        position: "↓4",
        status: "",
        tone: Tone::Neutral,
        worktrees: "1 wt",
        age: "3h ago",
        actions: false,
    },
    Repository {
        name: "billing-worker",
        owner: "finops",
        handle: "@elena-gitlab",
        branch: "release/2.4",
        position: "",
        status: "Fetch error",
        tone: Tone::Danger,
        worktrees: "",
        age: "5h ago",
        actions: false,
    },
    Repository {
        name: "design-tokens",
        owner: "elena-dev",
        handle: "@elena-dev",
        branch: "feat/light-mode",
        position: "",
        status: "1 dirty",
        tone: Tone::Accent,
        worktrees: "",
        age: "Yesterday",
        actions: false,
    },
    Repository {
        name: "cli-runner",
        owner: "elena-oss",
        handle: "@elena-oss",
        branch: "main",
        position: "",
        status: "Clean",
        tone: Tone::Success,
        worktrees: "",
        age: "2d ago",
        actions: false,
    },
    Repository {
        name: "infra-k8s",
        owner: "acme-corp",
        handle: "@acme-corp",
        branch: "prod",
        position: "",
        status: "Clean",
        tone: Tone::Success,
        worktrees: "",
        age: "4d ago",
        actions: false,
    },
];

struct AttentionItem {
    context: &'static str,
    title: &'static str,
    pill: &'static str,
    tone: Tone,
    age: &'static str,
}

const ATTENTION: &[AttentionItem] = &[
    AttentionItem {
        context: "@acme-corp · api-gateway #412",
        title: "Rate limiter middleware for public webhooks",
        pill: "Review requested",
        tone: Tone::Accent,
        age: "24m",
    },
    AttentionItem {
        context: "@elena-oss · cli-runner #88",
        title: "cargo test (ubuntu-latest) failed on worktree_prune",
        pill: "Check failed",
        tone: Tone::Danger,
        age: "1h",
    },
    AttentionItem {
        context: "@elena-dev · mote-core #195",
        title: "Support ssh-agent forwarding on Linux Wayland",
        pill: "Assigned",
        tone: Tone::Info,
        age: "3h",
    },
    AttentionItem {
        context: "@acme-corp · mobile-app #287",
        title: "@elena-dev can we cut release/3.1 after merge?",
        pill: "Mentioned",
        tone: Tone::Success,
        age: "5h",
    },
];

/// Renders the Home view into the shell's content area.
pub fn home_view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = crate::theme::palette_for(&theme);

    ui.column().w_fill().p(24.0).gap(16.0).children(|ui| {
        // Greeting row.
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.column().gap(4.0).children(|ui| {
                    ui.row().gap(10.0).items_baseline().children(|ui| {
                        ui.text("Good evening")
                            .font_semibold()
                            .text_size(28.0)
                            .text_color(theme.foreground);
                        ui.text("Saturday, Dec 12")
                            .text_size(13.0)
                            .text_color(theme.muted_foreground);
                    });
                    ui.text("3 repos need attention · 2 reviews waiting")
                        .text_size(13.0)
                        .text_color(theme.muted_foreground);
                });
                ui.row().gap(6.0).items_center().children(|ui| {
                    let _ = ui
                        .button("Fetch all")
                        .small()
                        .icon(IconName::Refresh)
                        .clicked();
                    components::shortcut_hint(ui, "Ctrl+Shift+F");
                });
            });

        // Quick actions.
        ui.row().w_fill().gap(12.0).children(|ui| {
            action_card(
                ui,
                IconName::Folder,
                theme.accent,
                "Open repository",
                "Ctrl+O",
            );
            action_card(
                ui,
                IconName::Download,
                palette.info,
                "Clone repository",
                "Ctrl+Shift+N",
            );
            action_card(
                ui,
                IconName::Plus,
                palette.added,
                "Create repository",
                "Ctrl+N",
            );
            action_card(
                ui,
                IconName::Layers,
                theme.foreground,
                "New workspace",
                "Ctrl+W",
            );
        });

        // Workspaces.
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.text("Workspaces")
                    .font_semibold()
                    .text_size(16.0)
                    .text_color(theme.foreground);
                let _ = ui.button("Manage workspaces").ghost().small().clicked();
            });
        ui.row().w_fill().gap(12.0).children(|ui| {
            workspace_card(ui, "Client work", "6", "2 dirty · 4 ahead");
            workspace_card(ui, "Open source", "4", "All clean · 1 behind");
            workspace_card(ui, "Personal", "9", "1 dirty · 2 worktrees active");
        });

        // Repositories and attention, side by side.
        ui.row().w_fill().gap(12.0).items_start().children(|ui| {
            repositories_card(ui, app.workspace_statuses.clone());
            attention_card(ui, app);
        });

        // Bottom cards.
        ui.row().w_fill().gap(12.0).items_start().children(|ui| {
            worktrees_card(ui);
            activity_card(ui);
            accounts_card(ui);
        });
    });
}

fn action_card(ui: &mut Ui<'_>, icon: IconName, colour: Color, label: &str, shortcut: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .w_fill()
        .h(52.0)
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .px(14.0)
        .gap(10.0)
        .items_center()
        .children(|ui| {
            ui.icon(icon).size(18.0).text_color(colour);
            ui.text(label)
                .font_medium()
                .text_size(13.0)
                .text_color(theme.foreground);
            ui.spacer();
            components::shortcut_hint(ui, shortcut);
        });
}

fn workspace_card(ui: &mut Ui<'_>, name: &str, count: &str, summary: &str) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(14.0)
        .gap(6.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        ui.text(name)
                            .font_semibold()
                            .text_size(14.0)
                            .text_color(theme.foreground);
                        ui.text(format!("({count})"))
                            .text_size(13.0)
                            .text_color(theme.muted_foreground);
                        ui.icon(IconName::Cloud)
                            .size(13.0)
                            .text_color(theme.muted_foreground);
                        ui.icon(IconName::Users)
                            .size(13.0)
                            .text_color(theme.muted_foreground);
                    });
                    let _ = ui.button("Open all").small().clicked();
                });
            ui.text(summary)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
        });
}

fn repositories_card(ui: &mut Ui<'_>, live: Option<Vec<mote_workspace::RepositoryStatus>>) {
    let theme = ui.theme();
    let palette = crate::theme::palette_for(&theme);
    let count = match &live {
        Some(statuses) => format!("{} repositories", statuses.len()),
        None => format!("{} repositories", REPOSITORIES.len()),
    };
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .px(14.0)
                .py(10.0)
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Recent repositories")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(count)
                        .text_size(12.0)
                        .text_color(palette.text_tertiary);
                });
            divider(ui);
            match &live {
                Some(statuses) => {
                    for (index, status) in statuses.iter().enumerate() {
                        if index > 0 {
                            divider(ui);
                        }
                        live_repository_row(ui, status);
                    }
                    if statuses.is_empty() {
                        ui.row()
                            .w_fill()
                            .h(38.0)
                            .px(14.0)
                            .items_center()
                            .children(|ui| {
                                ui.text("No repositories in this workspace.")
                                    .text_size(12.0)
                                    .text_color(theme.muted_foreground);
                            });
                    }
                }
                None => {
                    for (index, repo) in REPOSITORIES.iter().enumerate() {
                        if index > 0 {
                            divider(ui);
                        }
                        repository_row(ui, repo);
                    }
                }
            }
        });
}

fn live_repository_row(ui: &mut Ui<'_>, status: &mote_workspace::RepositoryStatus) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(38.0)
        .px(14.0)
        .gap(8.0)
        .items_center()
        .children(|ui| {
            ui.icon(IconName::Commit)
                .size(16.0)
                .text_color(theme.muted_foreground);
            ui.text(&status.name)
                .font_medium()
                .text_size(13.0)
                .text_color(theme.foreground);
            if let Some(branch) = &status.head_branch {
                components::mono_pill(ui, branch);
            }
            if !status.head_oid.is_empty() {
                ui.text(&status.head_oid)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            match status.state {
                mote_workspace::RepositoryState::Failed => {
                    components::status_pill(ui, "Failed", Tone::Danger);
                }
                mote_workspace::RepositoryState::Ready if status.conflict_count > 0 => {
                    components::status_pill(
                        ui,
                        &format!("{} conflicts", status.conflict_count),
                        Tone::Danger,
                    );
                }
                mote_workspace::RepositoryState::Ready if status.dirty_count > 0 => {
                    components::status_pill(
                        ui,
                        &format!("{} dirty", status.dirty_count),
                        Tone::Accent,
                    );
                }
                mote_workspace::RepositoryState::Ready => {
                    components::status_pill(ui, "Clean", Tone::Success);
                }
                mote_workspace::RepositoryState::Unopened => {
                    components::status_pill(ui, "Not opened", Tone::Neutral);
                }
            }
            if status.worktree_count > 1 {
                components::mono_pill(ui, &format!("{} worktrees", status.worktree_count));
            }
            ui.spacer();
            if status.state == mote_workspace::RepositoryState::Failed
                && let Some(error) = &status.error
            {
                ui.text(error)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
        });
}

fn divider(ui: &mut Ui<'_>) {
    let border = ui.theme().border;
    ui.container(Style::row()).w_fill().h(1.0).bg(border);
}

fn repository_row(ui: &mut Ui<'_>, repo: &Repository) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(38.0)
        .px(14.0)
        .gap(8.0)
        .items_center()
        .children(|ui| {
            ui.icon(IconName::Commit)
                .size(16.0)
                .text_color(theme.muted_foreground);
            ui.text(repo.name)
                .font_medium()
                .text_size(13.0)
                .text_color(theme.foreground);
            ui.text(repo.owner)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            components::mono_pill(ui, repo.handle);
            components::mono_pill(ui, repo.branch);
            if !repo.position.is_empty() {
                ui.text(repo.position)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.accent);
            }
            if !repo.status.is_empty() {
                components::status_pill(ui, repo.status, repo.tone);
            }
            if !repo.worktrees.is_empty() {
                components::mono_pill(ui, repo.worktrees);
            }
            ui.spacer();
            ui.text(repo.age)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            if repo.actions {
                let _ = ui.button("Open").small().clicked();
                let _ = ui.button("Term").ghost().small().clicked();
                let _ = ui.button("Fetch").ghost().small().clicked();
            }
        });
}

fn attention_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w(430.0)
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.column().px(14.0).py(10.0).gap(10.0).children(|ui| {
                ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                    components::dot(ui, Colour(theme.accent), 7.0);
                    ui.text("Needs your attention")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.spacer();
                    ui.segmented(&mut app.attention).small().children(|group| {
                        group.item(0_u8, "All");
                        group.item(1_u8, "PRs");
                        group.item(2_u8, "Issues");
                        group.item(3_u8, "Checks");
                    });
                    let _ = ui.button("Open inbox").ghost().small().clicked();
                });
            });
            divider(ui);
            for (index, item) in ATTENTION.iter().enumerate() {
                if index > 0 {
                    divider(ui);
                }
                ui.row()
                    .w_fill()
                    .px(14.0)
                    .py(8.0)
                    .gap(8.0)
                    .items_center()
                    .children(|ui| {
                        ui.column().w_fill().gap(2.0).children(|ui| {
                            ui.row().w_fill().items_center().children(|ui| {
                                ui.text(item.context)
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.spacer();
                                components::status_pill(ui, item.pill, item.tone);
                            });
                            ui.row().w_fill().items_center().children(|ui| {
                                ui.text(item.title)
                                    .text_size(13.0)
                                    .text_color(theme.foreground);
                                ui.spacer();
                                ui.text(item.age)
                                    .text_size(12.0)
                                    .text_color(theme.muted_foreground);
                            });
                        });
                    });
            }
        });
}

fn worktrees_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(14.0)
        .gap(10.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Active worktrees")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text("3 active")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            worktree_row(
                ui,
                "~/wt/api-gateway-auth",
                "feat/auth",
                theme.accent,
                "3 dirty",
            );
            worktree_row(
                ui,
                "~/wt/mote-core-win32",
                "fix/ntfs-lock",
                crate::theme::palette_for(&theme).info,
                "Clean",
            );
        });
}

fn worktree_row(ui: &mut Ui<'_>, path: &str, branch: &str, branch_colour: Color, state: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .w_fill()
        .rounded(6.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .px(10.0)
        .py(8.0)
        .items_center()
        .gap(8.0)
        .children(|ui| {
            ui.column().gap(2.0).children(|ui| {
                ui.text(path)
                    .mono()
                    .text_size(12.0)
                    .text_color(theme.foreground);
                ui.row().gap(6.0).items_center().children(|ui| {
                    ui.text(branch)
                        .mono()
                        .text_size(11.0)
                        .text_color(branch_colour);
                    ui.text(state)
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            });
            ui.spacer();
            let _ = ui
                .button("")
                .ghost()
                .small()
                .icon(IconName::Terminal)
                .tooltip("Open terminal")
                .clicked();
        });
}

fn activity_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(14.0)
        .gap(10.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Recent activity")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text("Across repos")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            activity_row(
                ui,
                "Elena Vance",
                "Committed a94f2c1 in api-gateway",
                "Elena Vance · 14m ago",
            );
            activity_row(
                ui,
                "Marcus Klein",
                "Merged PR #192 into main (mote-core)",
                "Marcus Klein · 1h ago",
            );
            activity_row(
                ui,
                "Elena Vance",
                "Pushed 2 commits to docs-site",
                "Elena Vance · 2h ago",
            );
        });
}

fn activity_row(ui: &mut Ui<'_>, name: &str, line: &str, sub: &str) {
    let theme = ui.theme();
    ui.row().w_fill().gap(10.0).items_center().children(|ui| {
        ui.avatar(name).size(26.0);
        ui.column().gap(1.0).children(|ui| {
            ui.text(line).text_size(13.0).text_color(theme.foreground);
            ui.text(sub)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
        });
    });
}

fn accounts_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(14.0)
        .gap(10.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Accounts")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    let _ = ui.button("+ Add account").ghost().small().clicked();
                });
            account_row(ui, "@elena-dev", "Connected", Tone::Success);
            account_row(ui, "@elena-oss", "Token expiring", Tone::Accent);
            account_row(ui, "@elena-gitlab", "Reconnect needed", Tone::Danger);
        });
}

fn account_row(ui: &mut Ui<'_>, handle: &str, status: &str, tone: Tone) {
    let theme = ui.theme();
    ui.container(Style::row())
        .w_fill()
        .rounded(6.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .px(10.0)
        .py(8.0)
        .items_center()
        .gap(8.0)
        .children(|ui| {
            ui.icon(IconName::GitBranch)
                .size(16.0)
                .text_color(theme.muted_foreground);
            ui.text(handle)
                .mono()
                .text_size(12.0)
                .text_color(theme.foreground);
            ui.spacer();
            components::status_pill(ui, status, tone);
        });
}
