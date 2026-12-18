// SPDX-License-Identifier: GPL-3.0-or-later

//! The create-worktree dialog and the worktree switcher.

use std::path::{Path, PathBuf};

use cpui::{IconName, Style, Ui};

use crate::app::{MoteApp, Screen};
use crate::components::{self, Tone};
use crate::theme;
use crate::worker::RepoAction;

/// Renders the screen.
pub fn render(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .h_fill()
        .bg(theme.background)
        .children(|ui| {
            title_bar(ui, app);
            ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                sidebar(ui, app);
                ui.scroll().w_fill().h_fill().children(|ui| {
                    ui.column().w_fill().p(18.0).gap(14.0).children(|ui| {
                        create_dialog(ui, app);
                        switcher_list(ui, app);
                    });
                });
            });
            status_bar(ui, app);
        });
}

fn repo_name(app: &MoteApp) -> String {
    app.repo_snapshot
        .as_ref()
        .map(|snapshot| {
            snapshot
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| snapshot.path.display().to_string())
        })
        .unwrap_or_else(|| "No repository".to_owned())
}

fn title_bar(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(36.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                components::dot(ui, components::Colour(theme.accent), 9.0);
                ui.text("Mote")
                    .font_semibold()
                    .text_size(13.0)
                    .text_color(theme.foreground);
                ui.text(repo_name(app))
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                if let Some(branch) = app
                    .repo_snapshot
                    .as_ref()
                    .and_then(|snapshot| snapshot.head_branch.clone())
                {
                    ui.text(format!("· worktree: {branch}"))
                        .text_size(11.0)
                        .text_color(theme.foreground);
                }
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text(&app.workspace_name)
                    .mono()
                    .text_size(10.5)
                    .text_color(theme.muted_foreground);
                components::icon_button(ui, IconName::Minus, "Minimize");
                components::icon_button(ui, IconName::WindowMaximize, "Maximize");
                components::icon_button(ui, IconName::Close, "Close");
            });
        });
}

fn sidebar(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w(232.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .h(40.0)
                .px(12.0)
                .items_center()
                .children(|ui| {
                    ui.text(format!("{} · Worktrees", repo_name(app)))
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                });
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            for (label, active) in [("Create worktree", true), ("Switch worktree", false)] {
                ui.container(Style::row())
                    .w_fill()
                    .h(32.0)
                    .px(12.0)
                    .items_center()
                    .bg(if active {
                        theme.accent.alpha(0.12)
                    } else {
                        theme.surface
                    })
                    .children(|ui| {
                        ui.text(label).text_size(11.0).text_color(if active {
                            theme.accent
                        } else {
                            theme.muted_foreground
                        });
                    });
            }
        });
}

fn field_label(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.text(label)
        .text_size(10.5)
        .text_color(theme.muted_foreground);
}

fn create_dialog(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let path = app.worktree_path.trim().to_owned();
    let folder_exists = !path.is_empty() && Path::new(&path).exists();
    let can_create = !app.worktree_name.trim().is_empty() && !path.is_empty() && !folder_exists;
    ui.container(Style::column())
        .w_fill()
        .max_w(760.0)
        .rounded(12.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(16.0)
        .gap(10.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Create worktree")
                        .font_semibold()
                        .text_size(15.0)
                        .text_color(theme.foreground);
                    ui.text(repo_name(app))
                        .mono()
                        .text_size(10.5)
                        .text_color(theme.muted_foreground);
                });
            ui.row().gap(12.0).children(|ui| {
                ui.column().w_fill().gap(4.0).children(|ui| {
                    field_label(ui, "Worktree name");
                    ui.text_input(&mut app.worktree_name)
                        .placeholder("feat-auth-refresh");
                });
                ui.column().w_fill().gap(4.0).children(|ui| {
                    field_label(ui, "Branch name");
                    ui.text_input(&mut app.worktree_branch)
                        .placeholder("feat/auth-refresh");
                });
            });
            ui.column().w_fill().gap(4.0).children(|ui| {
                field_label(ui, "Worktree folder path");
                ui.row().w_fill().gap(8.0).items_center().children(|ui| {
                    ui.text_input(&mut app.worktree_path)
                        .placeholder("../api-gateway-auth");
                    // Phase 4 (Worktrees and multi-repo): open a native folder
                    // picker and write the chosen directory into the field.
                    components::disabled_small(ui, "Browse…");
                });
            });
            if folder_exists {
                ui.row()
                    .w_fill()
                    .rounded(6.0)
                    .bg(theme.danger.alpha(0.10))
                    .border(1.0, theme.danger.alpha(0.4))
                    .px(10.0)
                    .py(6.0)
                    .children(|ui| {
                        ui.text(
                            "Folder already exists on disk — choose a new path or empty directory.",
                        )
                        .text_size(11.0)
                        .text_color(theme.danger);
                    });
            }
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text(format!(
                        "Will create worktree in {}",
                        if path.is_empty() {
                            "the chosen folder"
                        } else {
                            &path
                        }
                    ))
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                    ui.row().gap(8.0).items_center().children(|ui| {
                        if ui.button("Cancel").small().clicked() {
                            app.screen = Screen::Worktrees;
                        }
                        if ui.button("Create worktree").small().primary().clicked() && can_create {
                            app.dispatch_action(RepoAction::CreateWorktree(
                                app.worktree_name.trim().to_owned(),
                                path.clone(),
                            ));
                            app.status_message = Some(format!(
                                "Creating worktree {} at {path}",
                                app.worktree_name.trim()
                            ));
                            app.screen = Screen::Worktrees;
                        }
                    });
                });
        });
}

fn switcher_list(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let worktrees = app
        .repo_snapshot
        .as_ref()
        .map(|snapshot| snapshot.worktrees.clone())
        .unwrap_or_default();
    let current_path = app
        .repo_snapshot
        .as_ref()
        .map(|snapshot| snapshot.path.clone());
    let mut switch_to: Option<PathBuf> = None;
    ui.container(Style::column())
        .w_fill()
        .max_w(760.0)
        .rounded(12.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(14.0)
        .gap(8.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Switch worktree")
                        .font_semibold()
                        .text_size(13.0)
                        .text_color(theme.foreground);
                    components::shortcut_hint(ui, "Ctrl+Shift+W");
                });
            if worktrees.is_empty() {
                ui.text("No worktrees loaded for this repository.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            for (index, row) in worktrees.iter().enumerate() {
                let is_main = index == 0;
                let is_current = current_path.as_deref() == Some(row.path.as_path());
                let head = row
                    .head
                    .as_deref()
                    .map(|oid| oid.chars().take(7).collect::<String>())
                    .unwrap_or_else(|| "—".to_owned());
                ui.container(Style::row())
                    .w_fill()
                    .h(46.0)
                    .px(10.0)
                    .gap(10.0)
                    .items_center()
                    .rounded(8.0)
                    .border(1.0, theme.border)
                    .children(|ui| {
                        ui.icon(IconName::GitBranch)
                            .size(14.0)
                            .text_color(if is_main { theme.accent } else { palette.info });
                        ui.column().w(190.0).gap(2.0).children(|ui| {
                            ui.text(&row.name)
                                .font_medium()
                                .text_size(12.0)
                                .text_color(theme.foreground);
                            ui.text(row.path.display().to_string())
                                .mono()
                                .text_size(10.0)
                                .text_color(theme.muted_foreground);
                        });
                        if is_main {
                            components::status_pill(ui, "main worktree", Tone::Neutral);
                        } else if row.is_locked {
                            components::status_pill(ui, "locked", Tone::Neutral);
                        } else {
                            components::status_pill(ui, &format!("HEAD {head}"), Tone::Info);
                        }
                        ui.row().w_fill().justify_end().gap(6.0).children(|ui| {
                            if !is_current && ui.button("Switch").small().primary().clicked() {
                                switch_to = Some(row.path.clone());
                            }
                            // Phase 7 (Terminal): open a terminal in this
                            // worktree once terminal sessions can be started.
                            components::disabled_small(ui, "Terminal");
                            if ui.button("Folder").small().clicked() {
                                switch_to = Some(row.path.clone());
                            }
                        });
                    });
            }
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            ui.row()
                .w_fill()
                .items_center()
                .justify_end()
                .gap(8.0)
                .children(|ui| {
                    if ui.button("Manage worktrees").small().clicked() {
                        app.screen = Screen::Worktrees;
                    }
                });
        });
    if let Some(path) = switch_to {
        app.open_repository(path);
        app.screen = Screen::Home;
        app.navigate(crate::Route::Workspace);
    }
}

fn status_bar(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(24.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            components::dot(ui, components::Colour(palette.info), 6.0);
            ui.text(
                app.status_message
                    .clone()
                    .unwrap_or_else(|| "Ready".to_owned()),
            )
            .text_size(10.5)
            .text_color(theme.muted_foreground);
        });
}
