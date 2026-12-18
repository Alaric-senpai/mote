// SPDX-License-Identifier: GPL-3.0-or-later

//! The multi-repository workspaces screen: workspace list, selected workspace
//! detail, repository table, and the last bulk operation log.

use cpui::{IconName, Style, Ui};
use mote_workspace::{RepositoryState, RepositoryStatus};

use crate::app::MoteApp;
use crate::components;
use crate::theme;

/// Renders the screen.
pub fn view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    ui.row().w_fill().h_fill().items_stretch().children(|ui| {
        workspace_list(ui, app);
        ui.scroll()
            .w_fill()
            .h_fill()
            .scrollbar(cpui::Scrollbar::Scroll)
            .children(|ui| {
                ui.column().w_fill().p(16.0).gap(12.0).children(|ui| {
                    detail_header(ui, app);
                    stats_row(ui, app);
                    repo_table(ui, app);
                    selected_repo_card(ui, app);
                    log_card(ui, app);
                });
            });
    });
}

fn workspace_summary(app: &MoteApp, workspace_paths: usize, active: bool) -> String {
    if active {
        if let Some(statuses) = &app.workspace_statuses {
            if statuses.is_empty() {
                return "No repositories".to_owned();
            }
            if app.workspace_rx.is_some() {
                let ready = statuses
                    .iter()
                    .filter(|status| status.state != mote_workspace::RepositoryState::Unopened)
                    .count();
                return format!(
                    "{} repos · checking {ready}/{}",
                    statuses.len(),
                    statuses.len()
                );
            }
            let dirty: usize = statuses.iter().map(|status| status.dirty_count).sum();
            let behind: usize = statuses.iter().map(|status| status.behind).sum();
            if dirty == 0 && behind == 0 {
                return format!("{} repos · clean", statuses.len());
            }
            return format!(
                "{} repos · {dirty} changed · {behind} behind",
                statuses.len()
            );
        }
        return format!("{workspace_paths} repos · loading");
    }
    format!("{workspace_paths} repos")
}

fn workspace_list(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let workspaces = app.workspaces.clone();
    let mut switch_to = None;
    ui.container(Style::column())
        .w(236.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .h(38.0)
                .px(12.0)
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text(format!("Workspaces ({})", workspaces.len()))
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                    if ui.button("New").small().icon(IconName::Plus).clicked() {
                        app.open_workspace_editor(String::new(), Vec::new());
                    }
                });
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            ui.scroll()
                .w_fill()
                .h_fill()
                .scrollbar(cpui::Scrollbar::Scroll)
                .children(|ui| {
                    ui.column().w_fill().gap(0.0).children(|ui| {
                        if workspaces.is_empty() {
                            ui.column().p(12.0).gap(6.0).children(|ui| {
                                ui.text("No workspaces yet.")
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.text("Create one to group repositories for batch operations.")
                                    .text_size(10.5)
                                    .text_color(theme.muted_foreground);
                            });
                        }
                        for (index, workspace) in workspaces.iter().enumerate() {
                            let active = workspace.name == app.workspace_name;
                            let summary = workspace_summary(app, workspace.paths.len(), active);
                            let (_, response) = ui
                                .container(Style::column())
                                .w_fill()
                                .px(12.0)
                                .py(8.0)
                                .gap(2.0)
                                .bg(if active {
                                    theme.accent.alpha(0.12)
                                } else {
                                    theme.surface
                                })
                                .children_with_response(|ui| {
                                    ui.row().w_fill().items_center().justify_between().children(
                                        |ui| {
                                            ui.text(&workspace.name)
                                                .font_medium()
                                                .text_size(12.0)
                                                .text_color(if active {
                                                    theme.accent
                                                } else {
                                                    theme.foreground
                                                });
                                            ui.text(format!("{} repos", workspace.paths.len()))
                                                .text_size(10.0)
                                                .text_color(theme.muted_foreground);
                                        },
                                    );
                                    ui.text(summary)
                                        .text_size(10.0)
                                        .mono()
                                        .text_color(theme.muted_foreground);
                                });
                            if response.clicked() {
                                switch_to = Some(index);
                            }
                        }
                    });
                });
        });
    if let Some(index) = switch_to {
        app.switch_workspace(index);
    }
}

fn detail_header(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let name = app.workspace_name.clone();
    let total = app.workspace_paths.len();
    let statuses: &[RepositoryStatus] = app.statuses();
    let description = if app.workspace_rx.is_some() {
        format!("Inspecting {total} repositories…")
    } else if total == 0 {
        "This workspace has no repositories yet. Add repositories to run batch operations."
            .to_owned()
    } else {
        let clean = statuses
            .iter()
            .filter(|s| s.dirty_count == 0 && s.conflict_count == 0)
            .count();
        let changed = statuses
            .iter()
            .filter(|s| s.dirty_count > 0 || s.conflict_count > 0)
            .count();
        format!("{total} repositories · {clean} clean · {changed} with local changes")
    };
    ui.row()
        .w_fill()
        .items_start()
        .justify_between()
        .gap(12.0)
        .children(|ui| {
            ui.column().gap(4.0).children(|ui| {
                ui.row().gap(8.0).items_center().children(|ui| {
                    ui.text(&name)
                        .font_semibold()
                        .text_size(18.0)
                        .text_color(theme.foreground);
                    components::mono_pill(ui, &format!("{total} repos"));
                });
                ui.text(description)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                if ui.button("Refresh").small().clicked() {
                    app.refresh_workspace();
                }
                if ui.button("+ Add repo").small().clicked() {
                    app.open_workspace_editor(name.clone(), app.workspace_paths.clone());
                }
                if ui
                    .button(format!("Fetch all ({})", app.action_targets().len()))
                    .small()
                    .icon(IconName::Refresh)
                    .clicked()
                {
                    app.bulk_filter = 0;
                    app.run_bulk(true);
                    app.navigate(crate::Route::Bulk);
                }
            });
        });
}

fn stats_row(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let statuses = app.statuses();
    let dirty: usize = statuses.iter().map(|status| status.dirty_count).sum();
    let ahead: usize = statuses.iter().map(|status| status.ahead).sum();
    let behind: usize = statuses.iter().map(|status| status.behind).sum();
    let repos = if app.workspace_paths.is_empty() {
        statuses.len()
    } else {
        app.workspace_paths.len()
    };
    let stats: [(&str, String); 4] = [
        ("Repositories", repos.to_string()),
        ("Uncommitted files", dirty.to_string()),
        ("Remote sync delta", format!("↑{ahead} · ↓{behind}")),
        // Phase 6 (Providers and collaboration): count open pull requests
        // across every connected provider for this workspace.
        ("Open pull requests", "—".to_owned()),
    ];
    ui.row().w_fill().gap(10.0).items_stretch().children(|ui| {
        for (label, value) in stats {
            ui.container(Style::column())
                .w_fill()
                .rounded(10.0)
                .bg(theme.surface)
                .border(1.0, theme.border)
                .p(12.0)
                .gap(4.0)
                .children(|ui| {
                    ui.text(label)
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                    ui.text(value)
                        .font_semibold()
                        .text_size(18.0)
                        .text_color(theme.foreground);
                });
        }
    });
}

fn provider_label(remote_url: Option<&str>) -> String {
    let Some(url) = remote_url else {
        return "No remote".to_owned();
    };
    let lower = url.to_ascii_lowercase();
    if lower.contains("github") {
        "GitHub".to_owned()
    } else if lower.contains("gitlab") {
        "GitLab".to_owned()
    } else if lower.contains("codeberg") {
        "Codeberg".to_owned()
    } else if lower.contains("forgejo") {
        "Forgejo".to_owned()
    } else if lower.contains("gitea") {
        "Gitea".to_owned()
    } else {
        url.to_owned()
    }
}

fn sync_label(status: &RepositoryStatus) -> String {
    match (status.ahead, status.behind) {
        (0, 0) => "Up to date".to_owned(),
        (ahead, 0) => format!("↑{ahead} ahead"),
        (0, behind) => format!("↓{behind} behind"),
        (ahead, behind) => format!("↑{ahead} ↓{behind}"),
    }
}

fn working_label(status: &RepositoryStatus) -> String {
    if status.conflict_count > 0 {
        format!("{} conflicts", status.conflict_count)
    } else if status.dirty_count > 0 {
        format!("{} modified", status.dirty_count)
    } else {
        "Clean".to_owned()
    }
}

fn repo_table(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let statuses: Vec<RepositoryStatus> = app.statuses().to_vec();
    let mut open_path = None;
    let mut fetch_path = None;
    let mut select_path = None;
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .h(32.0)
                .px(12.0)
                .gap(12.0)
                .items_center()
                .children(|ui| {
                    table_cell(ui, "Repository", 220.0);
                    table_cell(ui, "Branch", 150.0);
                    table_cell(ui, "Sync", 120.0);
                    table_cell(ui, "Working tree", 120.0);
                    table_cell(ui, "Actions", 0.0);
                });
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            if app.workspace_rx.is_some() {
                ui.container(Style::row())
                    .w_fill()
                    .px(12.0)
                    .py(10.0)
                    .children(|ui| {
                        ui.text("Loading repository status…")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
            } else if statuses.is_empty() {
                ui.container(Style::row())
                    .w_fill()
                    .px(12.0)
                    .py(10.0)
                    .children(|ui| {
                        ui.text("No repositories in this workspace.")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
            }
            for status in &statuses {
                let branch = status.head_branch.clone().unwrap_or_else(|| {
                    if status.state == RepositoryState::Unopened {
                        "Checking…".to_owned()
                    } else {
                        "—".to_owned()
                    }
                });
                let selected = app.selected_repository.as_deref() == Some(status.path.as_path());
                let (sync, sync_colour) = if status.state == RepositoryState::Unopened {
                    ("Checking…".to_owned(), theme.muted_foreground)
                } else {
                    let sync = sync_label(status);
                    let colour = if status.behind > status.ahead {
                        palette.info
                    } else if status.ahead > 0 {
                        theme.accent
                    } else {
                        palette.added
                    };
                    (sync, colour)
                };
                let (working, working_colour) = match status.state {
                    RepositoryState::Unopened => ("Checking…".to_owned(), theme.muted_foreground),
                    RepositoryState::Failed => ("Unavailable".to_owned(), palette.removed),
                    RepositoryState::Ready => {
                        let working = working_label(status);
                        let colour = if status.dirty_count > 0 || status.conflict_count > 0 {
                            if status.conflict_count > 0 {
                                palette.conflict
                            } else {
                                palette.modified
                            }
                        } else {
                            theme.muted_foreground
                        };
                        (working, colour)
                    }
                };
                let (_, response) = ui
                    .container(Style::row())
                    .w_fill()
                    .h(36.0)
                    .px(12.0)
                    .gap(12.0)
                    .items_center()
                    .bg(if selected {
                        theme.accent.alpha(0.08)
                    } else {
                        theme.surface
                    })
                    .children_with_response(|ui| {
                        ui.container(Style::column())
                            .w(220.0)
                            .gap(1.0)
                            .children(|ui| {
                                ui.text(&status.name)
                                    .font_medium()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                let provider = if status.state == RepositoryState::Unopened {
                                    "Checking…".to_owned()
                                } else {
                                    provider_label(status.remote_url.as_deref())
                                };
                                ui.text(provider)
                                    .text_size(10.0)
                                    .text_color(theme.muted_foreground);
                            });
                        ui.container(Style::row())
                            .w(150.0)
                            .items_center()
                            .children(|ui| {
                                components::mono_pill(ui, &branch);
                            });
                        ui.container(Style::row())
                            .w(120.0)
                            .items_center()
                            .children(|ui| {
                                ui.text(sync).text_size(11.0).text_color(sync_colour);
                            });
                        ui.container(Style::row())
                            .w(120.0)
                            .items_center()
                            .children(|ui| {
                                ui.text(working).text_size(11.0).text_color(working_colour);
                            });
                        ui.row().gap(6.0).items_center().children(|ui| {
                            if ui.button("Open").small().clicked() {
                                open_path = Some(status.path.clone());
                            }
                            if ui.button("Fetch").small().clicked() {
                                fetch_path = Some(status.path.clone());
                            }
                        });
                    });
                if response.clicked() {
                    select_path = Some(status.path.clone());
                }
                ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            }
        });
    if let Some(path) = select_path {
        app.selected_repository = Some(path);
    }
    if let Some(path) = open_path {
        app.open_repository(path);
        app.screen = crate::app::Screen::Home;
        app.navigate(crate::Route::Workspace);
    }
    if let Some(path) = fetch_path {
        app.selected_repositories = vec![path];
        app.bulk_filter = 0;
        app.run_bulk(true);
        app.navigate(crate::Route::Bulk);
    }
}

fn state_label(state: RepositoryState) -> (&'static str, components::Tone) {
    match state {
        RepositoryState::Unopened => ("Unopened", components::Tone::Neutral),
        RepositoryState::Ready => ("Ready", components::Tone::Success),
        RepositoryState::Failed => ("Failed", components::Tone::Danger),
    }
}

fn selected_repo_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let selected: Option<RepositoryStatus> = app.selected_repository.as_ref().and_then(|path| {
        app.statuses()
            .iter()
            .find(|status| &status.path == path)
            .cloned()
    });
    let Some(status) = selected else {
        let message = if app.selected_repository.is_some() {
            "The selected repository is not loaded in this workspace."
        } else {
            "Select a repository row to inspect its details."
        };
        ui.container(Style::column())
            .w_fill()
            .rounded(10.0)
            .bg(theme.surface)
            .border(1.0, theme.border)
            .p(12.0)
            .children(|ui| {
                ui.text(message)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
        return;
    };
    let (state_text, state_tone) = state_label(status.state);
    let branch = status.head_branch.clone().unwrap_or_else(|| "—".to_owned());
    let provider = provider_label(status.remote_url.as_deref());
    let mut open_path = None;
    let mut fetch_path = None;
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(12.0)
        .gap(8.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(8.0)
                .children(|ui| {
                    ui.text("Selected repository")
                        .font_medium()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    components::status_pill(ui, state_text, state_tone);
                });
            ui.text(&status.name)
                .font_semibold()
                .text_size(14.0)
                .text_color(theme.foreground);
            ui.text(status.path.display().to_string())
                .mono()
                .text_size(10.0)
                .text_color(theme.muted_foreground);
            detail_field(ui, "Branch", &branch, true);
            detail_field(ui, "Head commit", &status.head_oid, true);
            detail_field(ui, "Sync", &sync_label(&status), false);
            detail_field(ui, "Working tree", &working_label(&status), false);
            detail_field(ui, "Worktrees", &status.worktree_count.to_string(), false);
            detail_field(ui, "Provider", &provider, false);
            detail_field(
                ui,
                "Remote",
                status
                    .remote_url
                    .as_deref()
                    .unwrap_or("No remote configured"),
                true,
            );
            if let Some(error) = &status.error {
                ui.text(error)
                    .text_size(11.0)
                    .text_color(theme::palette_for(&theme).removed);
            }
            ui.row().gap(8.0).items_center().children(|ui| {
                if ui.button("Open").small().clicked() {
                    open_path = Some(status.path.clone());
                }
                if ui.button("Fetch").small().clicked() {
                    fetch_path = Some(status.path.clone());
                }
            });
        });
    if let Some(path) = open_path {
        app.open_repository(path);
        app.screen = crate::app::Screen::Home;
        app.navigate(crate::Route::Workspace);
    }
    if let Some(path) = fetch_path {
        app.selected_repositories = vec![path];
        app.bulk_filter = 0;
        app.run_bulk(true);
        app.navigate(crate::Route::Bulk);
    }
}

fn detail_field(ui: &mut Ui<'_>, label: &str, value: &str, monospaced: bool) {
    let theme = ui.theme();
    ui.row().w_fill().gap(12.0).items_start().children(|ui| {
        ui.container(Style::row()).w(110.0).children(|ui| {
            ui.text(label)
                .text_size(10.0)
                .text_color(theme.muted_foreground);
        });
        let mut text = ui.text(value).text_size(11.0).text_color(theme.foreground);
        if monospaced {
            text = text.mono();
        }
        let _ = text;
    });
}

fn table_cell(ui: &mut Ui<'_>, label: &str, width: f32) {
    let theme = ui.theme();
    let mut row = ui.container(Style::row()).items_center().py(0.0);
    if width > 0.0 {
        row = row.w(width);
    }
    row.children(|ui| {
        ui.text(label)
            .font_medium()
            .text_size(10.0)
            .text_color(theme.muted_foreground);
    });
}

fn log_card(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let outcomes = app.bulk_outcomes.as_deref().unwrap_or(&[]);
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(12.0)
        .gap(6.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Last batch operation")
                        .font_medium()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    if let Some(operation) = &app.bulk_operation {
                        let succeeded = outcomes.iter().filter(|outcome| outcome.ok).count();
                        ui.text(format!(
                            "{operation} · {}/{} completed",
                            succeeded,
                            outcomes.len()
                        ))
                        .mono()
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                    }
                });
            if outcomes.is_empty() {
                ui.text("No batch operation has run in this workspace yet.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            for outcome in outcomes.iter().take(8) {
                let tag = if outcome.ok { "ok" } else { "err" };
                let colour = if outcome.ok {
                    palette.added
                } else {
                    palette.removed
                };
                ui.row().w_fill().gap(8.0).items_center().children(|ui| {
                    ui.text(tag)
                        .mono()
                        .font_semibold()
                        .text_size(10.0)
                        .text_color(colour);
                    ui.text(&outcome.name)
                        .font_medium()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    ui.text(&outcome.detail)
                        .mono()
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                });
            }
        });
}
