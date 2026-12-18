// SPDX-License-Identifier: GPL-3.0-or-later

//! The repositories overview: fleet-wide repository table with filters and
//! selection actions.

use std::path::PathBuf;

use cpui::{IconName, Style, Ui};
use mote_workspace::{RepositoryState, RepositoryStatus};

use crate::app::{MoteApp, Screen};
use crate::components;
use crate::theme;

/// Renders the screen.
pub fn view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);

    ui.column().w_fill().p(16.0).gap(10.0).children(|ui| {
        header(ui, app);
        filters(ui, app);
        if app.repo_scan_open {
            repo_scan_panel(ui, app);
        }
        if !app.selected_repositories.is_empty() {
            selection_bar(ui, app);
        }

        // Table card.
        ui.container(Style::column())
            .w_fill()
            .rounded(10.0)
            .bg(theme.surface)
            .border(1.0, theme.border)
            .children(|ui| {
                table_header(ui, app);
                let statuses: Vec<RepositoryStatus> = app
                    .statuses()
                    .iter()
                    .filter(|status| status_matches(app, status))
                    .cloned()
                    .collect();
                if statuses.is_empty() {
                    let message = if app.workspace_rx.is_some() {
                        "Loading repository status…".to_owned()
                    } else if app.statuses().is_empty() {
                        "No repositories are loaded in this workspace.".to_owned()
                    } else {
                        "No repositories match the current filters.".to_owned()
                    };
                    ui.container(Style::row())
                        .w_fill()
                        .px(12.0)
                        .py(12.0)
                        .children(|ui| {
                            ui.text(message)
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                }
                let mut toggle: Option<PathBuf> = None;
                let mut open: Option<PathBuf> = None;
                let mut fetch: Option<PathBuf> = None;
                let mut terminal_path: Option<PathBuf> = None;
                for status in &statuses {
                    let action = table_row(ui, status, app);
                    match action {
                        RowAction::Toggle => toggle = Some(status.path.clone()),
                        RowAction::Open => open = Some(status.path.clone()),
                        RowAction::Fetch => fetch = Some(status.path.clone()),
                        RowAction::Terminal => terminal_path = Some(status.path.clone()),
                        RowAction::None => {}
                    }
                }
                if let Some(path) = toggle {
                    if let Some(index) = app
                        .selected_repositories
                        .iter()
                        .position(|selected| selected == &path)
                    {
                        app.selected_repositories.remove(index);
                    } else {
                        app.selected_repositories.push(path);
                    }
                }
                if let Some(path) = open {
                    app.open_repository(path);
                    app.screen = Screen::Home;
                    app.navigate(crate::Route::Workspace);
                }
                if let Some(path) = fetch {
                    app.selected_repositories = vec![path];
                    app.bulk_filter = 0;
                    app.run_bulk(true);
                    app.navigate(crate::Route::Bulk);
                }
                if terminal_path.is_some() {
                    // Phase 7 (Terminal): open a terminal session for the
                    // selected repository once terminal sessions exist.
                }
                let _ = palette;
            });
    });
}

fn status_matches(app: &MoteApp, status: &RepositoryStatus) -> bool {
    let query = app.repo_filter.trim().to_ascii_lowercase();
    let matches_query = query.is_empty()
        || status.name.to_ascii_lowercase().contains(&query)
        || status
            .path
            .display()
            .to_string()
            .to_ascii_lowercase()
            .contains(&query)
        || status
            .head_branch
            .as_deref()
            .unwrap_or("")
            .to_ascii_lowercase()
            .contains(&query);
    let matches_status = match app.repo_status_filter {
        1 => status.dirty_count > 0 || status.conflict_count > 0,
        2 => status.behind > 0,
        3 => status.state == RepositoryState::Failed,
        _ => true,
    };
    matches_query && matches_status
}

fn header(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let total = app.statuses().len();
    let shown = app
        .statuses()
        .iter()
        .filter(|status| status_matches(app, status))
        .count();
    ui.row()
        .w_fill()
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(10.0).items_center().children(|ui| {
                ui.text("Repositories")
                    .font_semibold()
                    .text_size(20.0)
                    .text_color(theme.foreground);
                ui.container(Style::row())
                    .rounded(5.0)
                    .bg(theme.surface)
                    .border(1.0, theme.border)
                    .px(8.0)
                    .py(2.0)
                    .children(|ui| {
                        ui.text(format!("{shown} shown · {total} total"))
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.row().items_center().gap(6.0).children(|ui| {
                    if ui
                        .button("Fetch all")
                        .small()
                        .icon(IconName::Refresh)
                        .clicked()
                    {
                        app.selected_repositories.clear();
                        app.bulk_filter = 0;
                        app.run_bulk(true);
                        app.navigate(crate::Route::Bulk);
                    }
                    components::shortcut_hint(ui, "Ctrl+Shift+F");
                });
                ui.row().items_center().gap(6.0).children(|ui| {
                    if ui
                        .button("Open repository")
                        .small()
                        .icon(IconName::Folder)
                        .clicked()
                    {
                        app.repo_scan_open = !app.repo_scan_open;
                        if app.repo_scan_open
                            && app.repo_scan_root.trim().is_empty()
                            && let Some(home) =
                                std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
                        {
                            app.repo_scan_root = home.to_string_lossy().into_owned();
                        }
                    }
                });
                // Phase 5 (Accounts and onboarding): wire "Clone repository"
                // to the clone flow once remote and credential selection exist.
                ui.row().items_center().gap(6.0).children(|ui| {
                    disabled_button(ui, "Clone repository", IconName::Download);
                });
            });
        });
}

fn disabled_button(ui: &mut Ui<'_>, label: &str, icon: IconName) {
    let theme = ui.theme();
    ui.container(Style::row())
        .rounded(6.0)
        .border(1.0, theme.border)
        .px(8.0)
        .py(4.0)
        .items_center()
        .gap(5.0)
        .children(|ui| {
            ui.icon(icon).size(12.0).text_color(theme.muted_foreground);
            ui.text(label)
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn filters(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.container(Style::row())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .px(10.0)
        .py(8.0)
        .items_center()
        .gap(8.0)
        .children(|ui| {
            // Filter text field.
            ui.container(Style::row())
                .w(300.0)
                .h(28.0)
                .rounded(6.0)
                .bg(theme.background)
                .border(1.0, theme.border)
                .px(8.0)
                .items_center()
                .gap(6.0)
                .children(|ui| {
                    ui.icon(IconName::Search)
                        .size(13.0)
                        .text_color(theme.muted_foreground);
                    ui.text_input(&mut app.repo_filter)
                        .placeholder("Filter by name, owner, branch...")
                        .icon(IconName::Search);
                });

            // Phase 5 (Accounts and onboarding): provider, account and
            // organization filters depend on the accounts store and mapping
            // rules; render them disabled until those catalogs are wired.
            disabled_dropdown(ui, "Provider:", "All");
            disabled_dropdown(ui, "Account:", "All");
            disabled_dropdown(ui, "Org:", "All");

            // Status pill tabs.
            let dirty = app
                .statuses()
                .iter()
                .filter(|status| status.dirty_count > 0 || status.conflict_count > 0)
                .count();
            let behind = app
                .statuses()
                .iter()
                .filter(|status| status.behind > 0)
                .count();
            let failed = app
                .statuses()
                .iter()
                .filter(|status| status.state == RepositoryState::Failed)
                .count();
            let tabs: [(u8, String); 4] = [
                (0, "All".to_owned()),
                (1, format!("Dirty ({dirty})")),
                (2, format!("Behind ({behind})")),
                (3, format!("Error ({failed})")),
            ];
            ui.row().gap(2.0).items_center().children(|ui| {
                for (filter, label) in tabs {
                    let active = app.repo_status_filter == filter;
                    let (_, response) =
                        ui.container(Style::row())
                            .rounded(6.0)
                            .border(1.0, if active { theme.accent } else { theme.border })
                            .px(9.0)
                            .py(3.0)
                            .bg(if active {
                                theme.accent.alpha(0.10)
                            } else {
                                theme.surface
                            })
                            .children_with_response(|ui| {
                                ui.text(label).font_semibold().text_size(12.0).text_color(
                                    if active {
                                        theme.accent
                                    } else {
                                        theme.muted_foreground
                                    },
                                );
                            });
                    if response.clicked() {
                        app.repo_status_filter = filter;
                    }
                }
            });

            ui.row()
                .w_fill()
                .justify_end()
                .items_center()
                .gap(6.0)
                .children(|ui| {
                    // Phase 8 (Global experience and settings): sorting preferences
                    // are not yet persisted; keep the designed control visible.
                    disabled_dropdown(ui, "Sort:", "Last activity");
                    // View toggles remain visual until a settings-backed layout
                    // preference exists.
                    ui.container(Style::row())
                        .size(28.0, 28.0)
                        .rounded(6.0)
                        .bg(theme.accent.alpha(0.12))
                        .items_center()
                        .justify_center()
                        .children(|ui| {
                            ui.icon(IconName::Modules)
                                .size(14.0)
                                .text_color(theme.accent);
                        });
                    ui.container(Style::row())
                        .size(28.0, 28.0)
                        .rounded(6.0)
                        .items_center()
                        .justify_center()
                        .children(|ui| {
                            ui.icon(IconName::Menu)
                                .size(14.0)
                                .text_color(theme.muted_foreground);
                        });
                });
        });
}

fn truncate_label(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        return value.to_owned();
    }
    let mut out: String = value.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}
fn disabled_dropdown(ui: &mut Ui<'_>, label: &str, value: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .h(28.0)
        .rounded(6.0)
        .bg(theme.background)
        .border(1.0, theme.border)
        .px(9.0)
        .items_center()
        .gap(4.0)
        .children(|ui| {
            ui.row().gap(4.0).items_center().children(|ui| {
                ui.text(label)
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                ui.text(value)
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
            });
            ui.icon(IconName::ChevronDown)
                .size(12.0)
                .text_color(theme.muted_foreground);
        });
}

fn selection_bar(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let count = app.selected_repositories.len();
    ui.container(Style::row())
        .w_fill()
        .h(36.0)
        .rounded(8.0)
        .bg(palette.accent_subtle)
        .border(1.0, theme.accent.alpha(0.45))
        .px(10.0)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().items_center().gap(8.0).children(|ui| {
                components::dot(ui, components::Colour(theme.accent), 6.0);
                ui.text(format!(
                    "{count} {} selected",
                    if count == 1 {
                        "repository"
                    } else {
                        "repositories"
                    }
                ))
                .font_medium()
                .text_size(12.0)
                .text_color(theme.foreground);
                let (_, clear) = ui.container(Style::row()).children_with_response(|ui| {
                    ui.text("Clear selection")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
                if clear.clicked() {
                    app.selected_repositories.clear();
                }
            });
            ui.row().items_center().gap(6.0).children(|ui| {
                if ui.button("Fetch selected").small().clicked() {
                    app.bulk_filter = 0;
                    app.run_bulk(true);
                    app.navigate(crate::Route::Bulk);
                }
                // Phase 2 (Git engine): pull is not yet exposed as a bulk
                // operation; fetch is available while pull awaits integration.
                components::disabled_small(ui, "Pull selected");
                if ui.button("Add to workspace…").small().clicked() {
                    let paths = app.workspace_paths.clone();
                    app.open_workspace_editor(app.workspace_name.clone(), paths);
                }
                // Phase 7 (Terminal): open terminal sessions for selected
                // repositories once the terminal crate is integrated.
                components::disabled_small(ui, "Open in terminal");
            });
        });
}

fn table_header(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let all_selected = !app.statuses().is_empty()
        && app.statuses().iter().all(|status| {
            app.selected_repositories
                .iter()
                .any(|path| path == &status.path)
        });
    let cell = |ui: &mut Ui<'_>, label: &str| {
        ui.text(label)
            .text_size(11.0)
            .text_color(theme.muted_foreground);
    };
    let (_, checkbox_clicked) = ui
        .row()
        .w_fill()
        .h(34.0)
        .px(12.0)
        .items_center()
        .gap(8.0)
        .children_with_response(|ui| {
            let _ = checkbox(ui, all_selected);
            ui.container(Style::row())
                .w(240.0)
                .children(|ui| cell(ui, "Repository"));
            ui.container(Style::row())
                .w(106.0)
                .children(|ui| cell(ui, "Account"));
            ui.container(Style::row())
                .w(120.0)
                .children(|ui| cell(ui, "Branch"));
            ui.container(Style::row())
                .w(78.0)
                .children(|ui| cell(ui, "Sync"));
            ui.container(Style::row())
                .w(84.0)
                .children(|ui| cell(ui, "Changes"));
            ui.container(Style::row())
                .w(70.0)
                .children(|ui| cell(ui, "Worktrees"));
            ui.container(Style::row())
                .w_fill()
                .children(|ui| cell(ui, "Activity"));
            ui.container(Style::row())
                .w(150.0)
                .justify_end()
                .children(|ui| cell(ui, "Actions"));
        });
    if checkbox_clicked.clicked() {
        if all_selected {
            app.selected_repositories.clear();
        } else {
            app.selected_repositories = app
                .statuses()
                .iter()
                .map(|status| status.path.clone())
                .collect();
        }
    }
    ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
}

enum RowAction {
    None,
    Toggle,
    Open,
    Fetch,
    Terminal,
}

fn table_row(ui: &mut Ui<'_>, status: &RepositoryStatus, app: &MoteApp) -> RowAction {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let selected = app
        .selected_repositories
        .iter()
        .any(|path| path == &status.path);
    let mut action = RowAction::None;
    let failed = status.state == RepositoryState::Failed;
    let unopened = status.state == RepositoryState::Unopened;
    let (provider_icon, provider_label) = provider_details(status.remote_url.as_deref());
    let branch = status.head_branch.clone().unwrap_or_else(|| "—".to_owned());
    let repo_name = status.name.clone();
    let _repo_path = status.path.display().to_string();
    let branch_text = truncate_label(&branch, 18);
    let dirty = status.dirty_count;
    let conflict = status.conflict_count;
    let worktrees = status.worktree_count;
    let ahead = status.ahead;
    let behind = status.behind;
    let oid = if status.head_oid.is_empty() {
        "—".to_owned()
    } else {
        status.head_oid.chars().take(7).collect::<String>()
    };
    let state_label = match status.state {
        RepositoryState::Ready => format!("Ready · {oid}"),
        RepositoryState::Unopened => "Checking…".to_owned(),
        RepositoryState::Failed => "Failed".to_owned(),
    };
    let error_text = status.error.clone();
    ui.container(Style::row())
        .w_fill()
        .h(31.0)
        .px(12.0)
        .items_center()
        .gap(8.0)
        .bg(if selected {
            theme.accent.alpha(0.08)
        } else {
            theme.surface
        })
        .children(|ui| {
            let (_, clicked) = checkbox(ui, selected);
            if clicked {
                action = RowAction::Toggle;
            }

            // Repository name and path.
            ui.container(Style::row())
                .w(240.0)
                .items_center()
                .gap(6.0)
                .children(|ui| {
                    ui.icon(provider_icon)
                        .size(13.0)
                        .text_color(theme.muted_foreground);
                    ui.text(&repo_name)
                        .text_size(12.0)
                        .text_color(theme.foreground);
                });

            // Account/remote host chip.
            ui.container(Style::row()).w(106.0).children(|ui| {
                let label = if status.state == RepositoryState::Unopened {
                    "Checking…".to_owned()
                } else {
                    provider_label.clone()
                };
                components::mono_pill(ui, &label);
            });

            // Branch chip.
            ui.container(Style::row()).w(120.0).children(|ui| {
                let label = if status.state == RepositoryState::Unopened {
                    "Checking…".to_owned()
                } else {
                    branch_text.clone()
                };
                ui.container(Style::row())
                    .rounded(5.0)
                    .border(1.0, theme.border)
                    .px(6.0)
                    .py(1.0)
                    .children(|ui| {
                        ui.text(&label).mono().text_size(11.0).text_color(
                            if status.state == RepositoryState::Unopened {
                                theme.muted_foreground
                            } else {
                                theme.foreground
                            },
                        );
                    });
            });

            // Sync state.
            ui.container(Style::row())
                .w(78.0)
                .items_center()
                .gap(4.0)
                .children(|ui| {
                    if failed {
                        ui.text("Error")
                            .font_medium()
                            .text_size(11.0)
                            .text_color(palette.removed);
                    } else if unopened {
                        ui.text("Checking…")
                            .font_medium()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    } else if ahead == 0 && behind == 0 {
                        let colour = palette.added;
                        ui.container(Style::row())
                            .rounded(4.0)
                            .bg(colour.alpha(0.16))
                            .px(5.0)
                            .py(1.0)
                            .children(|ui| {
                                ui.text("Clean")
                                    .font_medium()
                                    .text_size(11.0)
                                    .text_color(colour);
                            });
                    } else {
                        if ahead > 0 {
                            ui.text(format!("↑{ahead}"))
                                .font_medium()
                                .text_size(11.0)
                                .text_color(theme.accent);
                        }
                        if behind > 0 {
                            ui.text(format!("↓{behind}"))
                                .font_medium()
                                .text_size(11.0)
                                .text_color(palette.info);
                        }
                    }
                });

            // Changes.
            ui.container(Style::row()).w(84.0).children(|ui| {
                if conflict > 0 {
                    ui.container(Style::row())
                        .rounded(4.0)
                        .bg(palette.conflict.alpha(0.14))
                        .border(1.0, palette.conflict.alpha(0.55))
                        .px(5.0)
                        .py(1.0)
                        .children(|ui| {
                            ui.text(format!("{conflict} conflict"))
                                .font_medium()
                                .text_size(11.0)
                                .text_color(palette.conflict);
                        });
                } else if dirty > 0 {
                    ui.container(Style::row())
                        .rounded(4.0)
                        .bg(palette.modified.alpha(0.14))
                        .border(1.0, palette.modified.alpha(0.55))
                        .px(5.0)
                        .py(1.0)
                        .children(|ui| {
                            ui.text(format!("{dirty} dirty"))
                                .font_medium()
                                .text_size(11.0)
                                .text_color(palette.modified);
                        });
                } else {
                    ui.text("—")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                }
            });

            // Worktrees.
            ui.container(Style::row()).w(70.0).children(|ui| {
                let label = if worktrees > 0 {
                    format!("{worktrees} wt")
                } else {
                    "—".to_owned()
                };
                ui.text(label).text_size(11.0).text_color(if worktrees > 0 {
                    theme.foreground
                } else {
                    theme.muted_foreground
                });
            });

            // Activity/state. Phase 2 (Git engine): last-activity timestamps
            // are not part of RepositoryStatus yet, so show the current state.
            ui.container(Style::row()).w_fill().children(|ui| {
                ui.text(state_label).text_size(11.0).text_color(if failed {
                    palette.removed
                } else {
                    theme.muted_foreground
                });
            });

            // Actions.
            ui.container(Style::row())
                .w(150.0)
                .justify_end()
                .items_center()
                .gap(4.0)
                .children(|ui| {
                    if failed {
                        if ui.button("Retry").small().clicked() {
                            action = RowAction::Fetch;
                        }
                        if let Some(error) = &error_text {
                            ui.text(error).text_size(10.0).text_color(palette.removed);
                        }
                    } else {
                        if ui.button("Open").small().clicked() {
                            action = RowAction::Open;
                        }
                        if ui.button("Term").small().clicked() {
                            action = RowAction::Terminal;
                        }
                        if ui.button("Fetch").small().clicked() {
                            action = RowAction::Fetch;
                        }
                    }
                });
        });
    ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
    action
}

fn provider_details(remote_url: Option<&str>) -> (IconName, String) {
    let Some(url) = remote_url else {
        return (IconName::Folder, "No remote".to_owned());
    };
    let lower = url.to_ascii_lowercase();
    if lower.contains("github") {
        (IconName::GitBranch, "GitHub".to_owned())
    } else if lower.contains("gitlab") {
        (IconName::GitBranch, "GitLab".to_owned())
    } else if lower.contains("codeberg") {
        (IconName::GitBranch, "Codeberg".to_owned())
    } else if lower.contains("forgejo") {
        (IconName::GitBranch, "Forgejo".to_owned())
    } else if lower.contains("gitea") {
        (IconName::GitBranch, "Gitea".to_owned())
    } else {
        (IconName::GitBranch, "Git".to_owned())
    }
}

fn checkbox(ui: &mut Ui<'_>, checked: bool) -> (bool, bool) {
    let theme = ui.theme();
    let (_, response) = ui
        .container(Style::row())
        .size(14.0, 14.0)
        .rounded(3.0)
        .bg(if checked { theme.accent } else { theme.surface })
        .border(1.0, if checked { theme.accent } else { theme.border })
        .items_center()
        .justify_center()
        .children_with_response(|ui| {
            if checked {
                ui.text("✓")
                    .font_semibold()
                    .text_size(9.0)
                    .text_color(theme.background);
            }
        });
    (checked, response.clicked())
}

pub(crate) fn repo_scan_panel(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(12.0)
        .gap(10.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Add local repositories")
                        .font_semibold()
                        .text_size(13.0)
                        .text_color(theme.foreground);
                    if ui.button("Close").small().clicked() {
                        app.repo_scan_open = false;
                    }
                });
            ui.text("Choose a folder to scan for Git repositories, then add the ones you want.")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.row().w_fill().gap(8.0).items_center().children(|ui| {
                if ui
                    .button("Choose folder")
                    .small()
                    .icon(IconName::Folder)
                    .clicked()
                    && let Some(folder) = rfd::FileDialog::new().pick_folder()
                {
                    app.repo_scan_root = folder.display().to_string();
                    app.start_repo_scan();
                }
                ui.container(Style::row())
                    .w_fill()
                    .h(30.0)
                    .rounded(6.0)
                    .bg(theme.background)
                    .border(1.0, theme.border)
                    .px(8.0)
                    .items_center()
                    .gap(6.0)
                    .children(|ui| {
                        ui.icon(IconName::Folder)
                            .size(13.0)
                            .text_color(theme.muted_foreground);
                        ui.text_input(&mut app.repo_scan_root)
                            .placeholder("Selected folder");
                    });
                let scanning = app.repo_scan_rx.is_some();
                if ui
                    .button(if scanning { "Scanning…" } else { "Scan" })
                    .small()
                    .primary()
                    .disabled(scanning)
                    .clicked()
                {
                    app.start_repo_scan();
                }
            });
            if let Some(error) = app.repo_scan_error.clone() {
                ui.text(error).text_size(11.0).text_color(palette.removed);
            }
            if app.repo_scan_rx.is_some() {
                ui.row().gap(8.0).items_center().children(|ui| {
                    let _ = ui.spinner();
                    ui.text("Scanning for repositories…")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            }
            if let Some(results) = app.repo_scan_results.clone() {
                if results.is_empty() && app.repo_scan_error.is_none() && app.repo_scan_rx.is_none()
                {
                    ui.text("No Git repositories were found in that folder.")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                }
                for repo in &results {
                    let key = repo.path.display().to_string();
                    let selected = app.repo_scan_selected.iter().any(|p| p == &key);
                    let already = app.workspace_paths.iter().any(|p| p == &repo.path);
                    let (_, response) = ui
                        .container(Style::row())
                        .w_fill()
                        .h(30.0)
                        .px(8.0)
                        .gap(8.0)
                        .items_center()
                        .rounded(6.0)
                        .border(1.0, theme.border)
                        .children_with_response(|ui| {
                            let mark = if selected { "●" } else { "○" };
                            ui.text(mark).text_size(12.0).text_color(if selected {
                                theme.accent
                            } else {
                                theme.muted_foreground
                            });
                            ui.text(&repo.name)
                                .text_size(12.0)
                                .text_color(theme.foreground);
                            ui.text(key.clone())
                                .mono()
                                .text_size(10.5)
                                .text_color(theme.muted_foreground);
                            ui.row().w_fill().justify_end().children(|ui| {
                                if already {
                                    ui.text("Already added")
                                        .text_size(10.5)
                                        .text_color(theme.muted_foreground);
                                } else if !repo.branch.is_empty() {
                                    ui.text(&repo.branch)
                                        .mono()
                                        .text_size(10.5)
                                        .text_color(theme.muted_foreground);
                                }
                            });
                        });
                    if response.clicked() && !already {
                        if let Some(i) = app.repo_scan_selected.iter().position(|p| p == &key) {
                            app.repo_scan_selected.remove(i);
                        } else {
                            app.repo_scan_selected.push(key);
                        }
                    }
                }
                let count = app.repo_scan_selected.len();
                ui.row().gap(8.0).items_center().children(|ui| {
                    if ui
                        .button(format!("Add selected ({count})"))
                        .small()
                        .primary()
                        .disabled(count == 0)
                        .clicked()
                    {
                        app.add_scanned_repositories();
                    }
                });
            }
        });
}
