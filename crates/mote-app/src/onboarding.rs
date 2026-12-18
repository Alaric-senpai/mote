// SPDX-License-Identifier: GPL-3.0-or-later

//! First-time setup: the three-step onboarding flow.
//!
//! Step one connects providers and scans a local folder for repositories.
//! Steps two and three are rendered by [`steps`].

use std::path::PathBuf;

use cpui::{IconName, Style, Ui};

use crate::MoteApp;
use crate::components::{self, Colour};
use crate::theme;

/// One repository discovered by scanning a local folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedRepo {
    /// Relative display name, for example `acme-corp/api-gateway`.
    pub name: String,
    /// Absolute path to the repository working tree.
    pub path: PathBuf,
    /// Current branch of the repository, or an empty string when detached.
    pub branch: String,
}

/// The onboarding view: step one by default, or the step stored on the app.
pub fn view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .h_fill()
        .bg(theme.background)
        .children(|ui| {
            header(ui, app);
            ui.container(Style::column())
                .w_fill()
                .h_fill()
                .items_center()
                .justify_center()
                .p(24.0)
                .children(|ui| {
                    let step = app.onboarding_step.clamp(1, 3);
                    if step == 1 {
                        step_one(ui, app);
                    } else {
                        steps::render(ui, app, step);
                    }
                });
            footer(ui);
        });
}

/// The 36px onboarding title bar with its own window controls.
fn header(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(36.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                components::dot(ui, Colour(theme.accent), 10.0);
                ui.text("Mote")
                    .font_semibold()
                    .text_size(14.0)
                    .text_color(theme.foreground);
                ui.container(Style::row())
                    .px(4.0)
                    .py(2.0)
                    .rounded(4.0)
                    .bg(theme.muted)
                    .border(1.0, theme.border)
                    .children(|ui| {
                        ui.text("First-time setup")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                if ui
                    .button("")
                    .ghost()
                    .small()
                    .icon(IconName::Minus)
                    .tooltip("Minimize")
                    .clicked()
                {
                    app.pending_minimize = true;
                }
                if ui
                    .button("")
                    .ghost()
                    .small()
                    .icon(IconName::WindowMaximize)
                    .tooltip("Maximize")
                    .clicked()
                {
                    let maximized = ui.window_maximized();
                    ui.set_window_maximized(!maximized);
                }
                if ui
                    .button("")
                    .ghost()
                    .small()
                    .icon(IconName::Close)
                    .tooltip("Close")
                    .clicked()
                {
                    ui.request_close();
                }
            });
        });
}

/// The 24px onboarding status bar.
fn footer(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(24.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(4.0).items_center().children(|ui| {
                components::dot(ui, Colour(theme.success), 6.0);
                ui.text("Keychain ready")
                    .text_size(11.0)
                    .text_color(theme.success);
            });
            ui.text(format!("v{}", mote_version::version()))
                .mono()
                .text_size(11.0)
                .text_color(theme.foreground);
        });
}

fn step_one(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    poll_scan(app);
    ui.column()
        .w(820.0)
        .gap(20.0)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        components::dot(ui, Colour(theme.accent), 8.0);
                        ui.text("Step 1 of 3")
                            .font_semibold()
                            .text_size(11.0)
                            .text_color(theme.accent);
                        ui.text("· Accounts & local repositories")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                    if ui.button("Skip setup →").ghost().small().clicked() {
                        app.finish_onboarding();
                    }
                });
            ui.column().w_fill().gap(4.0).children(|ui| {
                ui.text("Welcome to Mote")
                    .font_semibold()
                    .text_size(28.0)
                    .text_color(theme.foreground);
                ui.text(
                    "A calm, CPU-rendered Git client for Windows and Linux. Connect unlimited accounts and bring your local repositories in one step.",
                )
                .text_size(13.0)
                .text_color(theme.muted_foreground);
            });
            ui.container(Style::grid_cols(2).w_fill().gap(16.0))
                .children(|ui| {
                    providers_card(ui, app);
                    scan_card(ui, app);
                });
            footer_actions(ui, app);
        });
}

fn providers_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.container(Style::column())
        .w_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(16.0)
        .gap(12.0)
        .children(|ui| {
            ui.column().w_fill().gap(8.0).children(|ui| {
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text("1. Connect providers")
                            .font_semibold()
                            .text_size(16.0)
                            .text_color(theme.foreground);
                        ui.text("Unlimited accounts")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                let border = theme.border;
                ui.container(Style::row()).w_fill().h(1.0).bg(border);
            });
            ui.column().w_fill().gap(8.0).children(|ui| {
                provider_row(ui, app, ProviderKind::GitHub);
                provider_row(ui, app, ProviderKind::GitLab);
                provider_row(ui, app, ProviderKind::Codeberg);
            });
        });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProviderKind {
    GitHub,
    GitLab,
    Codeberg,
}

fn provider_id(kind: ProviderKind) -> &'static str {
    match kind {
        ProviderKind::GitHub => "GitHub",
        ProviderKind::GitLab => "GitLab",
        ProviderKind::Codeberg => "Codeberg / Forgejo",
    }
}

fn provider_row(ui: &mut Ui<'_>, app: &mut MoteApp, kind: ProviderKind) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let id = provider_id(kind);
    let connected = app.onboarding_connected.iter().any(|name| name == id);
    let selected = connected;
    let bg = if selected {
        palette.accent_subtle
    } else {
        theme.muted
    };
    let border = if selected { theme.accent } else { theme.border };
    let (title, subtitle) = match kind {
        ProviderKind::GitHub => ("GitHub", "OAuth or access token"),
        ProviderKind::GitLab => ("GitLab", "Cloud or self-hosted"),
        ProviderKind::Codeberg => ("Codeberg / Forgejo", "OAuth PKCE or access token"),
    };
    ui.row()
        .w_fill()
        .p(8.0)
        .rounded(6.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                let icon_colour = if selected {
                    theme.accent
                } else {
                    theme.muted_foreground
                };
                provider_icon(ui, kind, icon_colour);
                ui.column().gap(0.0).children(|ui| {
                    ui.text(title)
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    ui.text(subtitle).text_size(11.0).text_color(if selected {
                        theme.accent
                    } else {
                        theme.muted_foreground
                    });
                });
            });
            if connected {
                ui.container(Style::row())
                    .px(8.0)
                    .py(2.0)
                    .rounded(4.0)
                    .bg(palette.diff_added_bg)
                    .children(|ui| {
                        ui.text("Connected")
                            .font_semibold()
                            .text_size(11.0)
                            .text_color(theme.success);
                    });
            } else {
                // Phase 5 (Accounts and onboarding): start the provider's OAuth
                // or access-token flow and store the credential in the OS
                // keychain once the provider adapters and credential store are
                // wired into onboarding.
                let border = theme.border;
                ui.container(Style::row())
                    .rounded(5.0)
                    .border(1.0, border)
                    .px(8.0)
                    .py(3.0)
                    .children(|ui| {
                        ui.text("Connect")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
            }
        });
}

fn provider_icon(ui: &mut Ui<'_>, kind: ProviderKind, colour: cpui::Color) {
    ui.canvas(16.0, 16.0).paint(move |p| match kind {
        ProviderKind::GitHub => {
            p.rounded(cpui::Rect::new(1.0, 1.0, 14.0, 14.0), 7.0, colour);
        }
        ProviderKind::GitLab => {
            p.line((8.0, 14.0), (2.0, 8.0), 1.5, colour);
            p.line((8.0, 14.0), (14.0, 8.0), 1.5, colour);
            p.line((2.0, 8.0), (4.0, 2.5), 1.5, colour);
            p.line((14.0, 8.0), (12.0, 2.5), 1.5, colour);
            p.line((4.0, 2.5), (6.0, 6.0), 1.5, colour);
            p.line((12.0, 2.5), (10.0, 6.0), 1.5, colour);
            p.line((6.0, 6.0), (10.0, 6.0), 1.5, colour);
        }
        ProviderKind::Codeberg => {
            p.rounded(
                cpui::Rect::new(1.0, 1.0, 14.0, 14.0),
                7.0,
                colour.alpha(0.0),
            );
            for (a, b) in [
                ((8.0, 1.5), (11.5, 2.4)),
                ((14.5, 8.0), (13.6, 11.5)),
                ((8.0, 14.5), (4.5, 13.6)),
                ((1.5, 8.0), (2.4, 4.5)),
                ((4.7, 2.6), (2.6, 4.7)),
                ((11.3, 2.6), (13.4, 4.7)),
                ((2.6, 11.3), (4.7, 13.4)),
                ((11.3, 13.4), (13.4, 11.3)),
            ] {
                p.line(a, b, 1.5, colour);
            }
            p.line((8.0, 4.5), (8.0, 11.5), 1.5, colour);
            p.line((4.5, 8.0), (11.5, 8.0), 1.5, colour);
        }
    });
}

fn scan_card(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let rows: Vec<(String, String)> = match &app.onboarding_repos {
        Some(repos) => repos
            .iter()
            .map(|repo| (repo.name.clone(), repo.branch.clone()))
            .collect(),
        None => Vec::new(),
    };
    ui.container(Style::column())
        .w_fill()
        .h_fill()
        .rounded(10.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(16.0)
        .gap(12.0)
        .children(|ui| {
            ui.column().w_fill().gap(8.0).children(|ui| {
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text("2. Scan local folders")
                            .font_semibold()
                            .text_size(16.0)
                            .text_color(theme.foreground);
                    ui.text(format!("{} found", rows.len()))
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.accent);
                    });
                let border = theme.border;
                ui.container(Style::row()).w_fill().h(1.0).bg(border);
            });
            ui.row().w_fill().gap(4.0).items_center().children(|ui| {
                ui.text_input(&mut app.onboarding_root)
                    .icon(IconName::Folder);
                if ui.button("Scan").small().clicked() {
                    start_scan(app);
                }
            });
            ui.scroll()
                .w_fill()
                .h(240.0)
                .scrollbar(cpui::Scrollbar::Scroll)
                .children(|ui| {
            ui.container(Style::column())
                .w_fill()
                .rounded(6.0)
                .bg(theme.muted)
                .border(1.0, theme.border)
                .children(|ui| {
                    if rows.is_empty() {
                        ui.row().w_fill().h(40.0).px(12.0).items_center().children(|ui| {
                            if app.onboarding_rx.is_some() {
                                ui.text("Scanning…")
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            } else {
                                ui.text("No folders scanned yet. Enter a folder above and select Scan.")
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            }
                        });
                    }
                    for (index, (name, branch)) in rows.iter().enumerate() {
                        if index > 0 {
                            let border = theme.border;
                            ui.container(Style::row()).w_fill().h(1.0).bg(border);
                        }
                        let mut checked = !app.onboarding_deselected.iter().any(|n| n == name);
                        let before = checked;
                        ui.row()
                            .w_fill()
                            .h(40.0)
                            .px(12.0)
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.checkbox(&mut checked, name);
                                ui.text(branch)
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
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
            if let Some(error) = &app.onboarding_error {
                ui.text(error.clone())
                    .text_size(11.0)
                    .text_color(theme.danger);
            }
        });
}

fn footer_actions(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.column().w_fill().pt(12.0).gap(12.0).children(|ui| {
        let border = theme.border;
        ui.container(Style::row()).w_fill().h(1.0).bg(border);
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.text("Credentials are stored locally in your OS keychain.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                ui.row().gap(8.0).items_center().children(|ui| {
                    // Phase 5 (Accounts and onboarding): cloning a remote
                    // repository opens the clone dialog once the repository
                    // flow exposes it.
                    let border = theme.border;
                    ui.container(Style::row())
                        .rounded(6.0)
                        .border(1.0, border)
                        .px(10.0)
                        .py(5.0)
                        .children(|ui| {
                            ui.text("Clone a repo instead")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                        });
                    if ui.button("Continue to Mote →").primary().clicked() {
                        app.onboarding_step = 2;
                    }
                });
            });
    });
}

/// Starts a background scan of the onboarding root folder.
pub fn start_scan(app: &mut MoteApp) {
    let root = app.onboarding_root.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = scan_folder(&root);
        let _ = tx.send(result);
    });
    app.onboarding_rx = Some(rx);
    app.onboarding_error = None;
}

/// Applies the result of a finished scan, if one is ready.
pub fn poll_scan(app: &mut MoteApp) {
    let Some(rx) = &app.onboarding_rx else {
        return;
    };
    match rx.try_recv() {
        Ok(Ok(repos)) => {
            app.onboarding_repos = Some(repos);
            app.onboarding_deselected.clear();
            app.onboarding_rx = None;
            app.onboarding_error = None;
        }
        Ok(Err(error)) => {
            app.onboarding_error = Some(error);
            app.onboarding_rx = None;
        }
        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
            app.onboarding_rx = None;
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => {}
    }
}

/// Expands a leading `~/` against the user's home directory.
pub(crate) fn expand_root(root: &str) -> Result<PathBuf, String> {
    let trimmed = root.trim();
    if trimmed.is_empty() {
        return Err("Enter a folder to scan.".to_owned());
    }
    if let Some(rest) = trimmed.strip_prefix("~/") {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .ok_or_else(|| "The home folder could not be resolved.".to_owned())?;
        Ok(PathBuf::from(home).join(rest))
    } else if trimmed == "~" {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .ok_or_else(|| "The home folder could not be resolved.".to_owned())
    } else {
        Ok(PathBuf::from(trimmed))
    }
}

/// Scans `root` up to two levels deep for Git working trees.
pub(crate) fn scan_folder(root: &str) -> Result<Vec<ScannedRepo>, String> {
    let base = expand_root(root)?;
    // If the selected folder is itself a repository, return it immediately.
    if base.join(".git").exists() {
        let name = base
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| base.display().to_string());
        let branch = mote_core::repo::open(&base)
            .ok()
            .and_then(|repo| repo.head_branch())
            .unwrap_or_default();
        return Ok(vec![ScannedRepo {
            name,
            path: base,
            branch,
        }]);
    }
    let entries = std::fs::read_dir(&base)
        .map_err(|error| format!("Could not read {}: {error}", base.display()))?;
    let mut first_level: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    first_level.sort();
    let mut repos = Vec::new();
    for child in first_level {
        let mut candidates: Vec<(String, PathBuf)> = Vec::new();
        if child.join(".git").exists() {
            let name = child
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            candidates.push((name, child.clone()));
        } else if let Ok(grandchildren) = std::fs::read_dir(&child) {
            let mut nested: Vec<PathBuf> = grandchildren
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| path.is_dir() && path.join(".git").exists())
                .collect();
            nested.sort();
            let owner = child
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            for repo in nested {
                let repo_name = repo
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                candidates.push((format!("{owner}/{repo_name}"), repo));
            }
        }
        for (name, path) in candidates {
            let branch = mote_core::repo::open(&path)
                .ok()
                .and_then(|repo| repo.head_branch())
                .unwrap_or_default();
            repos.push(ScannedRepo { name, path, branch });
        }
    }
    Ok(repos)
}

mod steps;
