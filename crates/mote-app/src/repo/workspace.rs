// SPDX-License-Identifier: GPL-3.0-or-later

//! Repository workspace view: repository details, commit graph and status.

use cpui::{Style, Ui};

use crate::MoteApp;
use crate::components::{self, Colour};
use crate::theme;

/// Renders the repository workspace as routed page content (no legacy shell).
pub fn render_page(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);

    let Some(snapshot) = app.repo_snapshot.clone() else {
        // Factual loading / empty / error state — never dummy data.
        let path = app.repo_path.clone();
        let err = app.repo_error.clone();
        let loading = app.repo_rx.is_some();
        let quick = path
            .as_ref()
            .and_then(|p| app.statuses().iter().find(|s| &s.path == p).cloned());
        ui.column().w_fill().p(24.0).gap(12.0).children(|ui| {
            ui.text("Repository")
                .font_semibold()
                .text_size(22.0)
                .text_color(theme.foreground);
            if let Some(err) = err {
                ui.container(Style::column())
                    .w_fill()
                    .rounded(8.0)
                    .bg(palette.removed.alpha(0.12))
                    .border(1.0, palette.removed.alpha(0.4))
                    .p(12.0)
                    .gap(6.0)
                    .children(|ui| {
                        ui.text("Could not open this repository.")
                            .font_medium()
                            .text_size(13.0)
                            .text_color(palette.removed);
                        ui.text(&err)
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    });
            } else if loading {
                ui.row().gap(8.0).items_center().children(|ui| {
                    let _ = ui.spinner();
                    ui.text("Loading repository details…")
                        .text_size(13.0)
                        .text_color(theme.muted_foreground);
                });
                if let Some(path) = &path {
                    ui.text(path.display().to_string())
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                }
                if let Some(status) = quick {
                    ui.container(Style::column())
                        .w_fill()
                        .rounded(10.0)
                        .bg(theme.surface)
                        .border(1.0, theme.border)
                        .p(12.0)
                        .gap(8.0)
                        .children(|ui| {
                            ui.text("Known details")
                                .font_semibold()
                                .text_size(13.0)
                                .text_color(theme.foreground);
                            detail_row(ui, "Name", &status.name, false);
                            detail_row(
                                ui,
                                "Branch",
                                status.head_branch.as_deref().unwrap_or("Detached HEAD"),
                                false,
                            );
                            detail_row(
                                ui,
                                "Head",
                                if status.head_oid.is_empty() {
                                    "—"
                                } else {
                                    &status.head_oid
                                },
                                true,
                            );
                            detail_row(
                                ui,
                                "Remote",
                                status.remote_url.as_deref().unwrap_or("No remote"),
                                true,
                            );
                            detail_row(ui, "Worktrees", &status.worktree_count.to_string(), false);
                            detail_row(
                                ui,
                                "Sync",
                                &format!("↑{} · ↓{}", status.ahead, status.behind),
                                false,
                            );
                        });
                }
            } else {
                ui.text("No repository is open. Open a repository from Home or Repositories.")
                    .text_size(13.0)
                    .text_color(theme.muted_foreground);
            }
        });
        return;
    };

    let repo_name = snapshot
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| snapshot.path.display().to_string());

    ui.column().w_fill().p(16.0).gap(12.0).children(|ui| {
        // Header
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.column().gap(4.0).children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        ui.text(&repo_name)
                            .font_semibold()
                            .text_size(22.0)
                            .text_color(theme.foreground);
                        if let Some(branch) = &snapshot.head_branch {
                            components::mono_pill(ui, branch);
                        }
                        if !snapshot.head_oid.is_empty() {
                            ui.text(&snapshot.head_oid)
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        }
                    });
                    ui.text(snapshot.path.display().to_string())
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            });

        if app.repo_rx.is_some() {
            ui.row().gap(8.0).items_center().children(|ui| {
                let _ = ui.spinner();
                ui.text("Loading more repository details…")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
        }

        // Summary cards
        ui.row().w_fill().gap(10.0).items_stretch().children(|ui| {
            stat_card(ui, "Changed files", &snapshot.status.len().to_string());
            stat_card(ui, "Branches", &snapshot.branches.len().to_string());
            stat_card(ui, "Tags", &snapshot.tags.len().to_string());
            stat_card(ui, "Stashes", &snapshot.stash.len().to_string());
        });

        // Main content: commit graph + inspector
        ui.row().w_fill().gap(12.0).items_start().children(|ui| {
            // Commit graph
            ui.container(Style::column())
                .w_fill()
                .rounded(10.0)
                .bg(theme.surface)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .h(36.0)
                        .px(12.0)
                        .items_center()
                        .justify_between()
                        .bg(theme.surface)
                        .children(|ui| {
                            ui.text("Commit graph")
                                .font_semibold()
                                .text_size(13.0)
                                .text_color(theme.foreground);
                            ui.text(format!("{} commits loaded", snapshot.graph.len()))
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                    ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
                    if snapshot.graph.is_empty() {
                        ui.container(Style::row()).p(16.0).children(|ui| {
                            ui.text("No commits yet.")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                        });
                    } else {
                        for commit in &snapshot.graph {
                            let lane = palette
                                .lanes
                                .get(commit.lane)
                                .copied()
                                .unwrap_or(theme.accent);
                            ui.row()
                                .w_fill()
                                .min_h(30.0)
                                .px(12.0)
                                .gap(8.0)
                                .items_center()
                                .border(1.0, theme.border)
                                .children(|ui| {
                                    components::dot(ui, Colour(lane), 8.0);
                                    ui.text(&commit.commit.short_id)
                                        .mono()
                                        .text_size(11.0)
                                        .text_color(theme.accent);
                                    ui.text(&commit.commit.summary)
                                        .text_size(12.0)
                                        .text_color(theme.foreground);
                                    ui.text(&commit.commit.author)
                                        .text_size(11.0)
                                        .text_color(theme.muted_foreground);
                                    if !commit.commit.refs.is_empty() {
                                        ui.text(commit.commit.refs.join(" "))
                                            .mono()
                                            .text_size(11.0)
                                            .text_color(theme.muted_foreground);
                                    }
                                });
                        }
                    }
                });

            // Inspector
            ui.container(Style::column())
                .w(320.0)
                .rounded(10.0)
                .bg(theme.surface)
                .border(1.0, theme.border)
                .p(12.0)
                .gap(8.0)
                .children(|ui| {
                    ui.text("Details")
                        .font_semibold()
                        .text_size(13.0)
                        .text_color(theme.foreground);
                    detail_row(ui, "Path", &snapshot.path.display().to_string(), true);
                    detail_row(
                        ui,
                        "Head",
                        snapshot.head_branch.as_deref().unwrap_or("Detached HEAD"),
                        false,
                    );
                    detail_row(
                        ui,
                        "Commit",
                        if snapshot.head_oid.is_empty() {
                            "None"
                        } else {
                            &snapshot.head_oid
                        },
                        true,
                    );
                    detail_row(
                        ui,
                        "Changed files",
                        &snapshot.status.len().to_string(),
                        false,
                    );
                    detail_row(ui, "Branches", &snapshot.branches.len().to_string(), false);
                    detail_row(ui, "Tags", &snapshot.tags.len().to_string(), false);
                    detail_row(ui, "Stashes", &snapshot.stash.len().to_string(), false);

                    if !snapshot.status.is_empty() {
                        ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
                        ui.text("Changed files")
                            .font_medium()
                            .text_size(12.0)
                            .text_color(theme.foreground);
                        for entry in snapshot.status.iter().take(20) {
                            ui.text(&entry.path)
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        }
                        if snapshot.status.len() > 20 {
                            ui.text(format!("…and {} more", snapshot.status.len() - 20))
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        }
                    }
                });
        });
    });
}

fn stat_card(ui: &mut Ui<'_>, label: &str, value: &str) {
    let theme = ui.theme();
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

fn detail_row(ui: &mut Ui<'_>, label: &str, value: &str, mono: bool) {
    let theme = ui.theme();
    ui.row().w_fill().gap(8.0).items_start().children(|ui| {
        ui.container(Style::row()).w(90.0).children(|ui| {
            ui.text(label)
                .text_size(10.0)
                .text_color(theme.muted_foreground);
        });
        let mut t = ui.text(value);
        t = t.text_size(11.0).text_color(theme.foreground);
        if mono {
            t = t.mono();
        }
        let _ = t;
    });
}

/// Legacy entry point kept for the old screen bypass (no-op content only).
pub fn render(ui: &mut Ui<'_>, app: &mut MoteApp) {
    render_page(ui, app);
}
