// SPDX-License-Identifier: GPL-3.0-or-later

//! The workspace editor: available repositories, current workspace members
//! and workspace behavior settings.

use std::path::PathBuf;

use cpui::{IconName, Style, Ui};

use crate::app::MoteApp;
use crate::components::{self, Tone};

/// Renders the screen.
pub fn view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .h_fill()
        .p(16.0)
        .gap(12.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        ui.text("Workspaces")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        ui.text("/")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        ui.container(Style::row())
                            .w(280.0)
                            .h(30.0)
                            .rounded(6.0)
                            .bg(theme.background)
                            .border(1.0, theme.border)
                            .px(8.0)
                            .items_center()
                            .children(|ui| {
                                ui.text_input(&mut app.editor_name)
                                    .placeholder("Workspace name");
                            });
                        components::mono_pill(
                            ui,
                            if app.editor_name.trim().is_empty() {
                                "Untitled"
                            } else {
                                app.editor_name.as_str()
                            },
                        );
                    });
                    ui.row().gap(8.0).items_center().children(|ui| {
                        if ui.button("Delete").small().clicked() {
                            let name = app.editor_name.clone();
                            app.workspaces.retain(|workspace| workspace.name != name);
                            app.selected_repositories.clear();
                            app.navigate(crate::Route::Workspaces);
                        }
                        if ui.button("Cancel").small().clicked() {
                            app.navigate(crate::Route::Workspaces);
                        }
                        if ui.button("Save workspace").small().primary().clicked() {
                            app.save_workspace_editor();
                        }
                    });
                });
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .rounded(8.0)
                .bg(theme.accent.alpha(0.10))
                .border(1.0, theme.accent.alpha(0.35))
                .px(12.0)
                .py(8.0)
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        components::dot(ui, components::Colour(theme.accent), 6.0);
                        ui.text(format!(
                            "{} repositories in this workspace · {} available to add",
                            app.editor_paths.len(),
                            available_paths(app).len()
                        ))
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    });
                    // Phase 5 (Accounts and onboarding): clone remote
                    // repositories that are not present on disk yet.
                    components::disabled_small(ui, "Clone now");
                });
            if app.repo_scan_open {
                crate::multi::repositories::repo_scan_panel(ui, app);
            }
            ui.row()
                .w_fill()
                .h_fill()
                .items_start()
                .gap(14.0)
                .children(|ui| {
                    available_panel(ui, app);
                    members_panel(ui, app);
                });
        });
}

fn available_paths(app: &MoteApp) -> Vec<PathBuf> {
    app.editor_available
        .iter()
        .filter(|path| !app.editor_paths.iter().any(|member| member == *path))
        .cloned()
        .collect()
}

fn short_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

fn available_panel(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let available = available_paths(app);
    ui.container(Style::column())
        .w(430.0)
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
                    ui.text(format!("Available repositories ({})", available.len()))
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    ui.row().gap(6.0).items_center().children(|ui| {
                        if ui
                            .button("Scan folder")
                            .small()
                            .icon(IconName::Folder)
                            .clicked()
                        {
                            app.repo_scan_open = !app.repo_scan_open;
                            if app.repo_scan_open
                                && app.repo_scan_root.trim().is_empty()
                                && let Some(home) = std::env::var_os("HOME")
                                    .or_else(|| std::env::var_os("USERPROFILE"))
                            {
                                app.repo_scan_root = home.to_string_lossy().into_owned();
                            }
                        }
                        if ui.button("Add all").small().icon(IconName::Plus).clicked() {
                            for path in &available {
                                app.editor_paths.push(path.clone());
                            }
                        }
                    });
                });
            if available.is_empty() {
                ui.text("Every known repository is already in this workspace.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            for path in available {
                let name = short_name(&path);
                let (_, row) = ui
                    .container(Style::row())
                    .w_fill()
                    .h(38.0)
                    .px(8.0)
                    .gap(8.0)
                    .items_center()
                    .rounded(6.0)
                    .border(1.0, theme.border)
                    .children_with_response(|ui| {
                        ui.text(name)
                            .font_medium()
                            .text_size(11.0)
                            .text_color(theme.foreground);
                        ui.row().w_fill().justify_end().children(|ui| {
                            components::status_pill(ui, "Local", Tone::Success);
                        });
                    });
                if row.clicked() {
                    app.editor_paths.push(path);
                }
            }
        });
}

fn members_panel(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(12.0)
        .gap(10.0)
        .children(|ui| {
            ui.text(format!("In this workspace ({})", app.editor_paths.len()))
                .font_semibold()
                .text_size(12.0)
                .text_color(theme.foreground);
            if app.editor_paths.is_empty() {
                ui.text("No repositories added yet.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            let mut remove_index = None;
            for (index, member) in app.editor_paths.iter().enumerate() {
                let name = short_name(member);
                let branch = app
                    .statuses()
                    .iter()
                    .find(|status| &status.path == member)
                    .and_then(|status| status.head_branch.clone());
                ui.container(Style::row())
                    .w_fill()
                    .h(36.0)
                    .px(8.0)
                    .gap(8.0)
                    .items_center()
                    .rounded(6.0)
                    .border(1.0, theme.border)
                    .children(|ui| {
                        ui.text("⋮⋮")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                        ui.text(name)
                            .font_medium()
                            .text_size(11.0)
                            .text_color(theme.foreground);
                        if let Some(branch) = branch {
                            components::mono_pill(ui, &branch);
                        }
                        ui.row().w_fill().justify_end().children(|ui| {
                            if ui.button("×").small().clicked() {
                                remove_index = Some(index);
                            }
                        });
                    });
            }
            if let Some(index) = remove_index {
                app.editor_paths.remove(index);
            }
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            // Phase 8 (Global experience and settings): persist and edit the
            // workspace behavior settings below in application settings.
            settings_row(ui, "Auto-fetch", "Not configured");
            settings_row(ui, "Startup", "Open all repositories");
            settings_row(ui, "Saved layout", "Restore last view");
            settings_row(ui, "Default account", "From mapping rules");
        });
}

fn settings_row(ui: &mut Ui<'_>, label: &str, value: &str) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(26.0)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(label)
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text(value)
                .mono()
                .text_size(10.5)
                .text_color(theme.foreground);
        });
}
