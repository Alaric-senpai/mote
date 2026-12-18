// SPDX-License-Identifier: GPL-3.0-or-later

//! Onboarding steps two and three.
//!
//! Step two lets the user pick which scanned repositories join the active
//! workspace and name that workspace. Step three confirms what was imported
//! before handing control to the main application.

use cpui::{Style, Ui};

use crate::MoteApp;
use crate::app::NamedWorkspace;
use crate::components::{self, Colour, Tone};

/// Renders onboarding step two or three.
pub fn render(ui: &mut Ui<'_>, app: &mut MoteApp, step: u32) {
    match step {
        2 => step_two(ui, app),
        _ => step_three(ui, app),
    }
}

/// Repositories discovered by the scan that are still selected.
fn selected_indices(app: &MoteApp) -> Vec<usize> {
    app.onboarding_repos
        .as_ref()
        .map(|repos| {
            repos
                .iter()
                .enumerate()
                .filter(|(_, repo)| {
                    !app.onboarding_deselected
                        .iter()
                        .any(|name| name == &repo.name)
                })
                .map(|(index, _)| index)
                .collect()
        })
        .unwrap_or_default()
}

fn step_two(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let selected = selected_indices(app);
    let workspace_name = workspace_display_name(app);
    let subtitle = match &app.onboarding_repos {
        Some(repos) if repos.is_empty() => format!(
            "No Git repositories were found in {}. Go back and scan another folder.",
            app.onboarding_root.trim()
        ),
        Some(repos) => format!(
            "{} of {} repositories will join the \"{workspace_name}\" workspace.",
            selected.len(),
            repos.len()
        ),
        None => "Scan a local folder on the previous step to list repositories.".to_owned(),
    };
    ui.column().w(820.0).gap(20.0).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.row().gap(8.0).items_center().children(|ui| {
                    components::dot(ui, Colour(theme.accent), 8.0);
                    ui.text("Step 2 of 3")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.accent);
                    ui.text("· Choose repositories and workspace")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
                if ui.button("← Back").ghost().small().clicked() {
                    app.onboarding_step = 1;
                }
            });
        ui.column().w_fill().gap(4.0).children(|ui| {
            ui.text("Import your repositories")
                .font_semibold()
                .text_size(28.0)
                .text_color(theme.foreground);
            ui.text(subtitle)
                .text_size(13.0)
                .text_color(theme.muted_foreground);
        });
        repositories_card(ui, app);
        workspace_card(ui, app);
        ui.column().w_fill().pt(12.0).gap(12.0).children(|ui| {
            let border = theme.border;
            ui.container(Style::row()).w_fill().h(1.0).bg(border);
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Selections can be changed later in the workspace editor.")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    if selected_indices(app).is_empty() {
                        ui.row().gap(8.0).items_center().children(|ui| {
                            // Phase 5 (Accounts and onboarding): scanning a
                            // folder without repositories can create a new
                            // repository or clone a remote; both need the
                            // clone and authentication flows.
                            disabled(ui, "Import & continue");
                        });
                    } else if ui.button("Import & continue →").primary().clicked() {
                        let chosen = selected_indices(app);
                        import_selected(app, &chosen);
                        app.onboarding_step = 3;
                    }
                });
        });
    });
}

fn repositories_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let selected = selected_indices(app);
    let total = app.onboarding_repos.as_ref().map(Vec::len).unwrap_or(0);
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(16.0)
        .gap(12.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Repositories")
                        .font_semibold()
                        .text_size(16.0)
                        .text_color(theme.foreground);
                    ui.text(format!("{} of {} selected", selected.len(), total))
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.accent);
                });
            let border = theme.border;
            ui.container(Style::row()).w_fill().h(1.0).bg(border);
            match &app.onboarding_repos {
                Some(repos) if !repos.is_empty() => {
                    let names: Vec<String> = repos.iter().map(|repo| repo.name.clone()).collect();
                    let branches: Vec<String> =
                        repos.iter().map(|repo| repo.branch.clone()).collect();
                    let paths: Vec<String> = repos
                        .iter()
                        .map(|repo| repo.path.display().to_string())
                        .collect();
                    ui.scroll()
                        .w_fill()
                        .h(240.0)
                        .scrollbar(cpui::Scrollbar::Scroll)
                        .children(|ui| {
                            ui.column().w_fill().gap(0.0).children(|ui| {
                                for (index, name) in names.iter().enumerate() {
                                    if index > 0 {
                                        let border = theme.border;
                                        ui.container(Style::row()).w_fill().h(1.0).bg(border);
                                    }
                                    let mut checked =
                                        !app.onboarding_deselected.iter().any(|n| n == name);
                                    let before = checked;
                                    ui.row()
                                        .w_fill()
                                        .h(46.0)
                                        .items_center()
                                        .justify_between()
                                        .children(|ui| {
                                            ui.row().gap(8.0).items_center().children(|ui| {
                                                ui.checkbox(&mut checked, name);
                                                ui.column().gap(1.0).children(|ui| {
                                                    ui.text(paths[index].clone())
                                                        .text_size(10.0)
                                                        .text_color(theme.muted_foreground);
                                                });
                                            });
                                            if branches[index].is_empty() {
                                                ui.text("detached")
                                                    .mono()
                                                    .text_size(11.0)
                                                    .text_color(theme.muted_foreground);
                                            } else {
                                                components::mono_pill(ui, &branches[index]);
                                            }
                                        });
                                    if checked != before {
                                        if checked {
                                            app.onboarding_deselected.retain(|n| n != name);
                                        } else {
                                            app.onboarding_deselected.push(name.clone());
                                        }
                                    }
                                }
                            });
                        });
                }
                _ => {
                    ui.text("No repositories scanned yet.")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                }
            }
            if let Some(error) = &app.onboarding_error {
                ui.text(error.clone())
                    .text_size(11.0)
                    .text_color(theme.danger);
            }
        });
}

fn workspace_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(16.0)
        .gap(12.0)
        .children(|ui| {
            ui.text("Workspace name")
                .font_semibold()
                .text_size(14.0)
                .text_color(theme.foreground);
            ui.text_input(&mut app.workspace_name)
                .placeholder("Workspace");
            ui.text(
                "The workspace groups these repositories for cross-repository status and search.",
            )
            .text_size(11.0)
            .text_color(theme.muted_foreground);
        });
}

fn import_selected(app: &mut MoteApp, selected: &[usize]) {
    let paths: Vec<std::path::PathBuf> = selected
        .iter()
        .filter_map(|index| app.onboarding_repos.as_ref()?.get(*index))
        .map(|repo| repo.path.clone())
        .collect();
    let name = workspace_display_name(app);
    app.workspace_name = name.clone();
    app.workspace_paths = paths.clone();
    if let Some(existing) = app
        .workspaces
        .iter_mut()
        .find(|workspace| workspace.name == name)
    {
        existing.paths = paths;
    } else {
        app.workspaces.push(NamedWorkspace { name, paths });
    }
    app.selected_repositories.clear();
    app.remember_repository_in_workspace();
    app.refresh_workspace();
}

fn workspace_display_name(app: &MoteApp) -> String {
    let trimmed = app.workspace_name.trim();
    if trimmed.is_empty() {
        "Workspace".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn step_three(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.column().w(820.0).gap(20.0).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.row().gap(8.0).items_center().children(|ui| {
                    components::dot(ui, Colour(theme.accent), 8.0);
                    ui.text("Step 3 of 3")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.accent);
                    ui.text("· Ready to work")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
                if ui.button("← Back").ghost().small().clicked() {
                    app.onboarding_step = 2;
                }
            });
        ui.column().w_fill().gap(4.0).children(|ui| {
            ui.text("You're all set")
                .font_semibold()
                .text_size(28.0)
                .text_color(theme.foreground);
            ui.text("Review your workspace and connected providers, then open Mote.")
                .text_size(13.0)
                .text_color(theme.muted_foreground);
        });
        ui.container(Style::grid_cols(2).w_fill().gap(16.0))
            .children(|ui| {
                workspace_summary(ui, app);
                providers_summary(ui, app);
            });
        ui.column().w_fill().pt(12.0).gap(12.0).children(|ui| {
            let border = theme.border;
            ui.container(Style::row()).w_fill().h(1.0).bg(border);
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("You can reopen this setup from Settings later.")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    if ui.button("Open Mote →").primary().clicked() {
                        app.finish_onboarding();
                    }
                });
        });
    });
}

fn workspace_summary(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let name = workspace_display_name(app);
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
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
                    ui.text("Workspace")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    components::status_pill(
                        ui,
                        &format!("{} repositories", app.workspace_paths.len()),
                        Tone::Accent,
                    );
                });
            ui.text(name)
                .font_semibold()
                .text_size(18.0)
                .text_color(theme.foreground);
            let border = theme.border;
            ui.container(Style::row()).w_fill().h(1.0).bg(border);
            if app.workspace_paths.is_empty() {
                ui.text("No repositories were imported. You can add them at any time from the repositories screen.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            } else {
                ui.scroll()
                    .w_fill()
                    .h(240.0)
                    .scrollbar(cpui::Scrollbar::Scroll)
                    .children(|ui| {
                        ui.column().w_fill().gap(6.0).children(|ui| {
                            for path in &app.workspace_paths {
                                let name = path
                                    .file_name()
                                    .map(|name| name.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| path.display().to_string());
                                let branch = app
                                    .onboarding_repos
                                    .as_ref()
                                    .and_then(|repos| repos.iter().find(|repo| repo.path == *path))
                                    .map(|repo| repo.branch.clone())
                                    .unwrap_or_default();
                                ui.row()
                                    .w_fill()
                                    .items_center()
                                    .justify_between()
                                    .children(|ui| {
                                        ui.text(name)
                                            .text_size(12.0)
                                            .text_color(theme.foreground);
                                        if branch.is_empty() {
                                            ui.text("detached")
                                                .mono()
                                                .text_size(11.0)
                                                .text_color(theme.muted_foreground);
                                        } else {
                                            components::mono_pill(ui, &branch);
                                        }
                                    });
                            }
                        });
                    });
            }
        });
}

fn providers_summary(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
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
                    ui.text("Providers")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    components::status_pill(
                        ui,
                        &format!("{} connected", app.onboarding_connected.len()),
                        if app.onboarding_connected.is_empty() {
                            Tone::Neutral
                        } else {
                            Tone::Success
                        },
                    );
                });
            let border = theme.border;
            ui.container(Style::row()).w_fill().h(1.0).bg(border);
            if app.onboarding_connected.is_empty() {
                ui.text("No providers connected yet. You can connect one from Settings when you need pull requests or issues.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            } else {
                ui.column().w_fill().gap(8.0).children(|ui| {
                    for provider in &app.onboarding_connected {
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text(provider.clone())
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                components::status_pill(ui, "Connected", Tone::Success);
                            });
                    }
                });
            }
            ui.text("Credentials are stored locally in your OS keychain.")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn disabled(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .rounded(6.0)
        .border(1.0, theme.border)
        .px(10.0)
        .py(5.0)
        .children(|ui| {
            ui.text(label)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
        });
}
