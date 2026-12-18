// SPDX-License-Identifier: GPL-3.0-or-later

//! The worktrees screen inside the repository shell: worktree list,
//! selected worktree inspector and working-tree summary.

use cpui::{IconName, Style, Ui};
use mote_core::worktree::WorktreeInfo;

use crate::app::{MoteApp, Screen};
use crate::components::{self, Tone};
use crate::repo::shell;
use crate::theme;
use crate::worker::RepoAction;

/// Renders the screen.
pub fn render(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let worktrees: Vec<WorktreeInfo> = app
        .repo_snapshot
        .as_ref()
        .map(|snapshot| snapshot.worktrees.clone())
        .unwrap_or_default();
    shell::frame(ui, |ui| {
        shell::refs_sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            header(ui, app, &worktrees);
            ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                list(ui, app, &worktrees);
                inspector(ui, app, &worktrees);
            });
        });
    });
}

fn header(ui: &mut Ui<'_>, app: &mut MoteApp, worktrees: &[WorktreeInfo]) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(44.0)
        .px(14.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("Worktrees")
                    .font_semibold()
                    .text_size(15.0)
                    .text_color(theme.foreground);
                let repo_name = app
                    .repo_snapshot
                    .as_ref()
                    .map(|snapshot| {
                        snapshot
                            .path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_else(|| snapshot.path.display().to_string())
                    })
                    .unwrap_or_else(|| "No repository".to_owned());
                ui.text(format!("{} worktrees · {repo_name}", worktrees.len()))
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                // Phase 4 (Worktrees and multi-repo): run `git worktree
                // prune` on the open repository and reload the snapshot.
                components::disabled_small(ui, "Prune stale");
                if ui.button("+ Create worktree").small().primary().clicked() {
                    app.screen = Screen::WorktreeSwitcher;
                }
                components::shortcut_hint(ui, "Ctrl+Shift+W");
            });
        });
}

fn short_oid(head: &Option<String>) -> String {
    head.as_deref()
        .map(|oid| oid.chars().take(7).collect())
        .unwrap_or_else(|| "—".to_owned())
}

fn list(ui: &mut Ui<'_>, app: &mut MoteApp, worktrees: &[WorktreeInfo]) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let repo_path = app
        .repo_snapshot
        .as_ref()
        .map(|snapshot| snapshot.path.clone());
    let selected_path = app.selected_worktree.clone();
    ui.container(Style::column())
        .w_fill()
        .h_fill()
        .p(12.0)
        .gap(8.0)
        .children(|ui| {
            if worktrees.is_empty() {
                ui.text("Open a repository to list its worktrees.")
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
            }
            for (index, row) in worktrees.iter().enumerate() {
                let is_main = repo_path.as_deref() == Some(row.path.as_path()) || index == 0;
                let selected = selected_path.as_deref() == Some(row.path.as_path());
                let badge = if row.is_locked {
                    "Locked"
                } else if is_main {
                    "Main"
                } else {
                    "Unlocked"
                };
                let badge_tone = if row.is_locked {
                    Tone::Neutral
                } else if is_main {
                    Tone::Accent
                } else {
                    Tone::Success
                };
                let head = short_oid(&row.head);
                let (_, response) = ui
                    .container(Style::column())
                    .w_fill()
                    .rounded(8.0)
                    .bg(if selected {
                        theme.accent.alpha(0.10)
                    } else {
                        theme.surface
                    })
                    .border(1.0, if selected { theme.accent } else { theme.border })
                    .p(10.0)
                    .gap(6.0)
                    .children_with_response(|ui| {
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.row().gap(8.0).items_center().children(|ui| {
                                    ui.icon(IconName::Folder)
                                        .size(14.0)
                                        .text_color(theme.muted_foreground);
                                    ui.text(row.path.display().to_string())
                                        .font_medium()
                                        .text_size(12.0)
                                        .text_color(theme.foreground);
                                });
                                components::status_pill(ui, badge, badge_tone);
                            });
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.row().gap(8.0).items_center().children(|ui| {
                                    components::mono_pill(ui, &row.name);
                                    if let Some(reason) = &row.lock_reason {
                                        ui.text(reason)
                                            .text_size(11.0)
                                            .text_color(theme.muted_foreground);
                                    }
                                    ui.text(format!("HEAD {head}"))
                                        .mono()
                                        .text_size(11.0)
                                        .text_color(palette.info);
                                });
                                ui.row().gap(8.0).items_center().children(|ui| {
                                    // Phase 7 (Terminal): open a terminal session
                                    // rooted at this worktree.
                                    components::disabled_small(ui, "Terminal");
                                    // Phase 8 (Global experience and settings):
                                    // open this worktree in the configured editor.
                                    components::disabled_small(ui, "Editor");
                                });
                            });
                    });
                if response.clicked() {
                    app.selected_worktree = Some(row.path.clone());
                }
            }
        });
}

fn inspector(ui: &mut Ui<'_>, app: &mut MoteApp, worktrees: &[WorktreeInfo]) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let selected_path = app.selected_worktree.clone();
    let selected = selected_path
        .as_ref()
        .and_then(|path| worktrees.iter().find(|row| &row.path == path))
        .or_else(|| worktrees.first())
        .cloned();
    let snapshot = app.repo_snapshot.as_ref();
    let is_current = selected
        .as_ref()
        .zip(snapshot.map(|s| &s.path))
        .is_some_and(|(worktree, current)| &worktree.path == current);
    let status_entries = if is_current {
        snapshot
            .map(|snapshot| snapshot.status.iter().take(8).cloned().collect::<Vec<_>>())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let selected_count = snapshot.map(|snapshot| snapshot.status.len()).unwrap_or(0);
    ui.container(Style::column())
        .w(320.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(14.0)
        .gap(10.0)
        .children(|ui| {
            ui.text("Selected worktree")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            let Some(worktree) = &selected else {
                ui.text("No worktree selected.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                return;
            };
            ui.row().gap(6.0).items_center().children(|ui| {
                components::status_pill(
                    ui,
                    if worktree.is_locked {
                        "Locked"
                    } else {
                        "Unlocked"
                    },
                    if worktree.is_locked {
                        Tone::Neutral
                    } else {
                        Tone::Success
                    },
                );
                ui.text(worktree.path.display().to_string())
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.foreground);
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                components::mono_pill(ui, &worktree.name);
                ui.text(format!("HEAD {}", short_oid(&worktree.head)))
                    .mono()
                    .text_size(10.5)
                    .text_color(theme.muted_foreground);
            });
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            ui.text("Open in")
                .text_size(10.0)
                .text_color(theme.muted_foreground);
            ui.row().gap(6.0).children(|ui| {
                // Phase 7 (Terminal): open a terminal session at this worktree.
                components::disabled_small(ui, "Terminal");
                // Phase 8 (Global experience and settings): open the external editor.
                components::disabled_small(ui, "Editor");
                if ui.button("Files").small().clicked() {
                    app.open_repository(worktree.path.clone());
                    app.screen = Screen::Home;
                    app.navigate(crate::Route::Workspace);
                }
            });
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text(format!(
                        "Working tree ({})",
                        if is_current { selected_count } else { 0 }
                    ))
                    .font_medium()
                    .text_size(11.0)
                    .text_color(theme.foreground);
                    ui.text(if is_current {
                        "Uncommitted"
                    } else {
                        "Not loaded"
                    })
                    .text_size(10.0)
                    .text_color(theme.muted_foreground);
                });
            if !is_current {
                ui.text("Open this worktree to load its working tree.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            for file in &status_entries {
                let letter = status_letter(file);
                ui.row()
                    .w_fill()
                    .h(26.0)
                    .items_center()
                    .gap(6.0)
                    .children(|ui| {
                        components::file_status(ui, letter);
                        ui.text(&file.path)
                            .mono()
                            .text_size(10.5)
                            .text_color(theme.foreground);
                        ui.row()
                            .w_fill()
                            .justify_end()
                            .gap(4.0)
                            .items_center()
                            .children(|ui| {
                                if file.untracked {
                                    ui.text("untracked")
                                        .mono()
                                        .text_size(10.0)
                                        .text_color(palette.added);
                                }
                            });
                    });
            }
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            ui.row().w_fill().gap(8.0).children(|ui| {
                if ui.button("Lock").small().clicked() {
                    // Phase 4 (Worktrees and multi-repo): toggle the lock state
                    // through the Git CLI wrapper and reload the worktrees.
                    app.status_message = Some(format!(
                        "Lock state for {} is managed with git worktree",
                        worktree.name
                    ));
                }
                if ui.button("Remove").small().clicked() {
                    app.dispatch_action(RepoAction::RemoveWorktree(worktree.name.clone()));
                }
            });
        });
}

fn status_letter(entry: &mote_core::status::StatusEntry) -> &'static str {
    let text = if entry.index_status != "clean" {
        &entry.index_status
    } else {
        &entry.worktree_status
    };
    if entry.untracked {
        "?"
    } else if text.contains("new") || text.contains("added") {
        "A"
    } else if text.contains("deleted") {
        "D"
    } else if text.contains("renamed") {
        "R"
    } else {
        "M"
    }
}
