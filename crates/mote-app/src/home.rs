// SPDX-License-Identifier: GPL-3.0-or-later

//! The Home view: greeting, quick actions, workspaces, recent repositories,
//! items needing attention, active worktrees, recent commits and accounts.

use std::time::{SystemTime, UNIX_EPOCH};

use cpui::{Color, IconName, Style, Ui};
use mote_workspace::{RepositoryState, RepositoryStatus};

use crate::Route;
use crate::app::{MoteApp, NamedWorkspace, Screen};
use crate::components::{self, Tone};

/// Renders the Home view into the shell's content area.
pub fn home_view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = crate::theme::palette_for(&theme);
    let (greeting, date) = greeting_and_date();

    ui.column().w_fill().p(24.0).gap(16.0).children(|ui| {
        if let Some(notice) = app.config_notice.clone() {
            notice_banner(ui, &notice);
        }
        if let Some(error) = app.repo_error.clone() {
            notice_banner(ui, &error);
        }

        // Greeting row.
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.column().gap(4.0).children(|ui| {
                    ui.row().gap(10.0).items_baseline().children(|ui| {
                        ui.text(&greeting)
                            .font_semibold()
                            .text_size(28.0)
                            .text_color(theme.foreground);
                        ui.text(&date)
                            .text_size(13.0)
                            .text_color(theme.muted_foreground);
                    });
                    ui.text(home_subtitle(app))
                        .text_size(13.0)
                        .text_color(theme.muted_foreground);
                });
                let can_fetch = !app.workspace_paths.is_empty();
                let mut fetch_all = false;
                ui.row().gap(6.0).items_center().children(|ui| {
                    if ui
                        .button("Fetch all")
                        .small()
                        .icon(IconName::Refresh)
                        .disabled(!can_fetch)
                        .clicked()
                    {
                        fetch_all = true;
                    }
                    components::shortcut_hint(ui, "Ctrl+Shift+F");
                });
                if fetch_all {
                    app.bulk_filter = 0;
                    app.run_bulk(true);
                    app.navigate(Route::Bulk);
                }
            });

        // Quick actions.
        let mut new_workspace = false;
        ui.row().w_fill().gap(12.0).children(|ui| {
            // Phase 5 (Accounts and onboarding): open the designed folder
            // picker, scan the chosen folder and load the selected repository
            // through `MoteApp::open_repository`; the shortcut belongs to the
            // keyboard layer.
            let _ = action_card(
                ui,
                IconName::Folder,
                theme.accent,
                "Open repository",
                "Ctrl+O",
                false,
            );
            // Phase 5 (Accounts and onboarding): open the clone dialog with
            // the remote URL, account mapping and destination fields.
            let _ = action_card(
                ui,
                IconName::Download,
                palette.info,
                "Clone repository",
                "Ctrl+Shift+N",
                false,
            );
            // Phase 5 (Accounts and onboarding): open the create-repository
            // dialog (provider, owner, name and visibility).
            let _ = action_card(
                ui,
                IconName::Plus,
                palette.added,
                "Create repository",
                "Ctrl+N",
                false,
            );
            if action_card(
                ui,
                IconName::Layers,
                theme.foreground,
                "New workspace",
                "Ctrl+W",
                true,
            ) {
                new_workspace = true;
            }
        });
        if new_workspace {
            app.open_workspace_editor("New workspace".to_owned(), Vec::new());
        }

        // Workspaces.
        let mut manage_workspaces = false;
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.text("Workspaces")
                    .font_semibold()
                    .text_size(16.0)
                    .text_color(theme.foreground);
                if ui.button("Manage workspaces").ghost().small().clicked() {
                    manage_workspaces = true;
                }
            });
        if manage_workspaces {
            app.navigate(Route::Workspaces);
        }
        let workspaces = app.workspaces.clone();
        let mut switch_to: Option<usize> = None;
        if workspaces.is_empty() {
            empty_card(
                ui,
                "No workspaces yet",
                "Create a workspace to group repositories and work across them together.",
            );
        } else {
            ui.row().w_fill().gap(12.0).children(|ui| {
                for (index, workspace) in workspaces.iter().enumerate() {
                    if workspace_card(ui, app, workspace) {
                        switch_to = Some(index);
                    }
                }
            });
        }
        if let Some(index) = switch_to {
            app.switch_workspace(index);
            app.navigate(Route::Workspaces);
        }

        // Repositories and attention, side by side.
        ui.row().w_fill().gap(12.0).items_start().children(|ui| {
            repositories_card(ui, app);
            attention_card(ui, app);
        });

        // Bottom cards.
        ui.row().w_fill().gap(12.0).items_start().children(|ui| {
            worktrees_card(ui, app);
            activity_card(ui, app);
            accounts_card(ui);
        });
    });
}

fn home_subtitle(app: &MoteApp) -> String {
    if app.workspace_paths.is_empty() {
        return "No repositories in this workspace".to_owned();
    }
    let Some(statuses) = &app.workspace_statuses else {
        return format!("Checking {} repositories…", app.workspace_paths.len());
    };
    if app.workspace_rx.is_some() {
        let ready = statuses
            .iter()
            .filter(|status| status.state != RepositoryState::Unopened)
            .count();
        return format!("Checking repositories… {ready}/{}", statuses.len());
    }
    let attention = statuses
        .iter()
        .filter(|status| {
            status.state == RepositoryState::Failed
                || status.conflict_count > 0
                || status.dirty_count > 0
                || status.behind > 0
        })
        .count();
    if attention == 0 {
        format!("{} repositories · all clean", statuses.len())
    } else {
        format!(
            "{} repositories · {} need attention",
            statuses.len(),
            attention
        )
    }
}

fn notice_banner(ui: &mut Ui<'_>, message: &str) {
    let theme = ui.theme();
    let palette = crate::theme::palette_for(&theme);
    ui.container(Style::row())
        .w_fill()
        .rounded(8.0)
        .bg(palette.removed.alpha(0.12))
        .border(1.0, palette.removed.alpha(0.4))
        .px(12.0)
        .py(8.0)
        .children(|ui| {
            ui.text(message).text_size(12.0).text_color(palette.removed);
        });
}

fn empty_card(ui: &mut Ui<'_>, title: &str, description: &str) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(14.0)
        .gap(4.0)
        .children(|ui| {
            ui.text(title)
                .font_semibold()
                .text_size(14.0)
                .text_color(theme.foreground);
            ui.text(description)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
        });
}

fn action_card(
    ui: &mut Ui<'_>,
    icon: IconName,
    colour: Color,
    label: &str,
    shortcut: &str,
    enabled: bool,
) -> bool {
    let theme = ui.theme();
    let foreground = if enabled {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let icon_colour = if enabled {
        colour
    } else {
        theme.muted_foreground
    };
    if !enabled {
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
                ui.icon(icon).size(18.0).text_color(icon_colour);
                ui.text(label)
                    .font_medium()
                    .text_size(13.0)
                    .text_color(foreground);
                ui.spacer();
                components::shortcut_hint(ui, shortcut);
            });
        return false;
    }
    let (_, response) = ui
        .container(Style::row())
        .w_fill()
        .h(52.0)
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .px(14.0)
        .gap(10.0)
        .items_center()
        .children_with_response(|ui| {
            ui.icon(icon).size(18.0).text_color(icon_colour);
            ui.text(label)
                .font_medium()
                .text_size(13.0)
                .text_color(foreground);
            ui.spacer();
            components::shortcut_hint(ui, shortcut);
        });
    response.clicked()
}

fn workspace_card(ui: &mut Ui<'_>, app: &MoteApp, workspace: &NamedWorkspace) -> bool {
    let theme = ui.theme();
    let active = app.workspace_name == workspace.name && app.workspace_paths == workspace.paths;
    let summary = workspace_summary(app, workspace, active);
    let mut open = false;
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
                        ui.text(&workspace.name)
                            .font_semibold()
                            .text_size(14.0)
                            .text_color(theme.foreground);
                        ui.text(format!("({})", workspace.paths.len()))
                            .text_size(13.0)
                            .text_color(theme.muted_foreground);
                        ui.icon(IconName::Cloud)
                            .size(13.0)
                            .text_color(theme.muted_foreground);
                        ui.icon(IconName::Users)
                            .size(13.0)
                            .text_color(theme.muted_foreground);
                    });
                    if ui.button("Open all").small().clicked() {
                        open = true;
                    }
                });
            ui.text(summary)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
        });
    open
}

fn workspace_summary(app: &MoteApp, workspace: &NamedWorkspace, active: bool) -> String {
    if !active {
        return format!("{} repositories", workspace.paths.len());
    }
    let Some(statuses) = &app.workspace_statuses else {
        return "Checking repositories…".to_owned();
    };
    if statuses.is_empty() {
        return "No repositories".to_owned();
    }
    let failed = statuses
        .iter()
        .filter(|status| status.state == RepositoryState::Failed)
        .count();
    let conflicts: usize = statuses.iter().map(|status| status.conflict_count).sum();
    let dirty: usize = statuses.iter().map(|status| status.dirty_count).sum();
    let ahead: usize = statuses.iter().map(|status| status.ahead).sum();
    let behind: usize = statuses.iter().map(|status| status.behind).sum();
    let worktrees: usize = statuses
        .iter()
        .map(|status| status.worktree_count.saturating_sub(1))
        .sum();
    let mut parts: Vec<String> = Vec::new();
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    if conflicts > 0 {
        parts.push(format!("{conflicts} conflicts"));
    }
    if dirty > 0 {
        parts.push(format!("{dirty} dirty"));
    }
    if ahead > 0 {
        parts.push(format!("{ahead} ahead"));
    }
    if behind > 0 {
        parts.push(format!("{behind} behind"));
    }
    if worktrees > 0 {
        parts.push(format!("{worktrees} worktrees active"));
    }
    if parts.is_empty() {
        "All clean".to_owned()
    } else {
        parts.join(" · ")
    }
}

fn repositories_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = crate::theme::palette_for(&theme);
    let statuses = app.workspace_statuses.clone();
    let count = match &statuses {
        Some(statuses) => format!("{} repositories", statuses.len()),
        None => "Loading".to_owned(),
    };
    let mut open_path = None;
    let mut fetch_path = None;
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
            match &statuses {
                Some(statuses) if statuses.is_empty() => {
                    ui.column().px(14.0).py(14.0).gap(4.0).children(|ui| {
                        ui.text("No repositories in this workspace")
                            .text_size(13.0)
                            .text_color(theme.foreground);
                        ui.text("Repositories added to the workspace appear here.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    });
                }
                Some(statuses) => {
                    for (index, status) in statuses.iter().enumerate() {
                        if index > 0 {
                            divider(ui);
                        }
                        let (open, fetch) = live_repository_row(ui, status);
                        if open {
                            open_path = Some(status.path.clone());
                        }
                        if fetch {
                            fetch_path = Some(status.path.clone());
                        }
                    }
                }
                None => {
                    ui.row()
                        .w_fill()
                        .h(38.0)
                        .px(14.0)
                        .gap(8.0)
                        .items_center()
                        .children(|ui| {
                            components::dot_orbit(ui, theme.muted_foreground);
                            ui.text("Checking repositories…")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                        });
                }
            }
        });
    if let Some(path) = open_path {
        app.open_repository(path);
        app.screen = Screen::Home;
        app.navigate(crate::Route::Workspace);
    }
    if let Some(path) = fetch_path {
        app.selected_repositories = vec![path];
        app.bulk_filter = 0;
        app.run_bulk(true);
        app.navigate(Route::Bulk);
    }
}

fn live_repository_row(ui: &mut Ui<'_>, status: &RepositoryStatus) -> (bool, bool) {
    let theme = ui.theme();
    let mut open = false;
    let mut fetch = false;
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
            if status.ahead > 0 {
                ui.text(format!("↑{}", status.ahead))
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.accent);
            }
            if status.behind > 0 {
                ui.text(format!("↓{}", status.behind))
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.accent);
            }
            match status.state {
                RepositoryState::Failed => {
                    components::status_pill(ui, "Failed", Tone::Danger);
                }
                RepositoryState::Ready if status.conflict_count > 0 => {
                    components::status_pill(
                        ui,
                        &format!("{} conflicts", status.conflict_count),
                        Tone::Danger,
                    );
                }
                RepositoryState::Ready if status.dirty_count > 0 => {
                    components::status_pill(
                        ui,
                        &format!("{} dirty", status.dirty_count),
                        Tone::Accent,
                    );
                }
                RepositoryState::Ready => {
                    components::status_pill(ui, "Clean", Tone::Success);
                }
                RepositoryState::Unopened => {
                    components::status_pill(ui, "Not opened", Tone::Neutral);
                }
            }
            if status.worktree_count > 1 {
                components::mono_pill(ui, &format!("{} worktrees", status.worktree_count));
            }
            ui.spacer();
            if status.state == RepositoryState::Failed
                && let Some(error) = &status.error
            {
                ui.text(error)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            if ui.button("Open").small().clicked() {
                open = true;
            }
            if ui.button("Fetch").ghost().small().clicked() {
                fetch = true;
            }
            // Phase 7 (Terminal): open a terminal session for this repository
            // once terminal sessions are wired.
            components::disabled_small(ui, "Term");
        });
    (open, fetch)
}

fn divider(ui: &mut Ui<'_>) {
    let border = ui.theme().border;
    ui.container(Style::row()).w_fill().h(1.0).bg(border);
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
                    components::dot(ui, components::Colour(theme.accent), 7.0);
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
                    // Phase 6 (Providers): open the unified inbox route once
                    // provider accounts and pull-request data are wired.
                    components::disabled_small(ui, "Open inbox");
                });
            });
            divider(ui);
            ui.column().px(14.0).py(14.0).gap(4.0).children(|ui| {
                ui.text("Nothing needs attention")
                    .text_size(13.0)
                    .text_color(theme.foreground);
                ui.text(
                    "Reviews, mentions and check failures appear here once a provider account is connected.",
                )
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            });
        });
}

fn worktrees_card(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let snapshot = app.repo_snapshot.as_ref();
    let worktrees = snapshot
        .map(|snapshot| snapshot.worktrees.as_slice())
        .unwrap_or(&[]);
    let count = match snapshot {
        Some(_) => format!("{} active", worktrees.len()),
        None => "No repository".to_owned(),
    };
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
                    ui.text(count)
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            if worktrees.is_empty() {
                ui.text(match snapshot {
                    Some(_) => "No linked worktrees.",
                    None => "Open a repository to see its worktrees.",
                })
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            } else {
                for worktree in worktrees {
                    worktree_row(ui, worktree);
                }
            }
        });
}

fn worktree_row(ui: &mut Ui<'_>, worktree: &mote_core::worktree::WorktreeInfo) {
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
                ui.text(worktree.path.display().to_string())
                    .mono()
                    .text_size(12.0)
                    .text_color(theme.foreground);
                ui.row().gap(6.0).items_center().children(|ui| {
                    ui.text(&worktree.name)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.accent);
                    if let Some(head) = &worktree.head {
                        ui.text(head.chars().take(7).collect::<String>())
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    }
                    if worktree.is_locked {
                        components::status_pill(ui, "Locked", Tone::Neutral);
                    }
                });
            });
            ui.spacer();
            // Phase 7 (Terminal): open a terminal session at this worktree
            // once terminal sessions are wired.
            components::disabled_small(ui, "Terminal");
        });
}

fn activity_card(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let snapshot = app.repo_snapshot.as_ref();
    let repo_name = snapshot
        .and_then(|snapshot| snapshot.path.file_name())
        .map(|name| name.to_string_lossy().into_owned());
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
                    ui.text(if snapshot.is_some() {
                        "Current repository"
                    } else {
                        "No repository"
                    })
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                });
            match snapshot {
                Some(snapshot) if !snapshot.graph.is_empty() => {
                    let now = unix_now();
                    let repo_name = repo_name.as_deref().unwrap_or("repository");
                    for laned in snapshot.graph.iter().take(3) {
                        let commit = &laned.commit;
                        activity_row(
                            ui,
                            &commit.author,
                            &format!("Committed {} in {}", commit.short_id, repo_name),
                            &format!("{} · {}", commit.author, relative_time(now, commit.time)),
                        );
                    }
                }
                Some(_) => {
                    ui.text("No commits yet in this repository.")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                }
                None => {
                    ui.text("Open a repository to see recent commits.")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                }
            }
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
                    // Phase 5 (Accounts and onboarding): open the accounts
                    // manager and credential flow once account storage is
                    // wired into the application state.
                    components::disabled_small(ui, "+ Add account");
                });
            ui.text("No accounts connected")
                .text_size(13.0)
                .text_color(theme.foreground);
            ui.text(
                "Connect a hosting account to handle pull requests, issues and checks from Mote.",
            )
            .text_size(12.0)
            .text_color(theme.muted_foreground);
        });
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn relative_time(now: i64, then: i64) -> String {
    let delta = now.saturating_sub(then).max(0);
    if delta < 60 {
        "just now".to_owned()
    } else if delta < 3_600 {
        format!("{}m ago", delta / 60)
    } else if delta < 86_400 {
        format!("{}h ago", delta / 3_600)
    } else {
        format!("{}d ago", delta / 86_400)
    }
}

fn greeting_and_date() -> (String, String) {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    greeting_and_date_from_secs(seconds)
}

fn greeting_and_date_from_secs(seconds: u64) -> (String, String) {
    let days = (seconds / 86_400) as i64;
    let hour = (seconds % 86_400) / 3_600;
    let greeting = match hour {
        0..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    };
    let weekdays = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let weekday = weekdays[((days + 4).rem_euclid(7)) as usize];
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (year, month, day) = civil_from_days(days);
    let month_name = months
        .get((month as usize).saturating_sub(1))
        .copied()
        .unwrap_or("Jan");
    (
        greeting.to_owned(),
        format!("{weekday}, {month_name} {day}, {year}"),
    )
}

/// Converts days since the Unix epoch to a civil `(year, month, day)` date.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year + i64::from(month <= 2);
    (year, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_match_known_days() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(10_957), (2000, 1, 1));
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
    }

    #[test]
    fn greeting_and_date_are_derived_from_the_clock() {
        // 2024-01-01T05:00:00Z is a Monday morning.
        let (greeting, date) = greeting_and_date_from_secs(19_723 * 86_400 + 5 * 3_600);
        assert_eq!(greeting, "Good morning");
        assert_eq!(date, "Monday, Jan 1, 2024");
        // 19:00Z the same day is evening.
        let (greeting, _) = greeting_and_date_from_secs(19_723 * 86_400 + 19 * 3_600);
        assert_eq!(greeting, "Good evening");
    }

    #[test]
    fn relative_time_is_live_from_commit_timestamps() {
        let now = 1_000_000;
        assert_eq!(relative_time(now, now), "just now");
        assert_eq!(relative_time(now, now - 5 * 60), "5m ago");
        assert_eq!(relative_time(now, now - 2 * 3_600), "2h ago");
        assert_eq!(relative_time(now, now - 3 * 86_400), "3d ago");
    }
}
