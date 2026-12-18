// SPDX-License-Identifier: GPL-3.0-or-later

//! Merge dialog presented in clean and conflicted variants over the workspace.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::theme;

/// The merge dialog screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        ui.column()
            .w_fill()
            .h_fill()
            .min_w(0.0)
            .p(16.0)
            .gap(12.0)
            .children(|ui| {
                background(ui);
                ui.row().w_fill().gap(16.0).items_start().children(|ui| {
                    modal(ui, false);
                    modal(ui, true);
                });
            });
    });
}

fn background(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .p(12.0)
        .gap(4.0)
        .rounded(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text("Local branches")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text("main · feat/auth-refresh · fix/rate-limit")
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text("Commit graph — main")
                .font_semibold()
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            ui.text("chore: bump axum to 0.7.9")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text("Rotate refresh tokens on 401")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text("docs: update migration guide")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn modal(ui: &mut Ui<'_>, conflicts: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w(560.0)
        .rounded(12.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.container(Style::row())
                .px(8.0)
                .py(2.0)
                .rounded(4.0)
                .bg(theme.muted)
                .children(|ui| {
                    ui.text(if conflicts { "Variant B" } else { "Variant A" })
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                });
            ui.row()
                .w_fill()
                .h(44.0)
                .px(16.0)
                .items_center()
                .justify_between()
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Merge into main")
                        .font_semibold()
                        .text_size(16.0)
                        .text_color(theme.foreground);
                    ui.text("×")
                        .text_size(16.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column().w_fill().p(16.0).gap(12.0).children(|ui| {
                ui.column().gap(4.0).children(|ui| {
                    ui.text("Source branch")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.row()
                        .w_fill()
                        .h(32.0)
                        .px(8.0)
                        .gap(8.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("feat/auth-refresh")
                                .mono()
                                .text_size(12.0)
                                .text_color(theme.foreground);
                            ui.text("12 commits")
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                });
                ui.column().gap(4.0).children(|ui| {
                    ui.text("Merge strategy")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.row()
                        .w_fill()
                        .h(32.0)
                        .gap(4.0)
                        .items_center()
                        .children(|ui| {
                            for (label, active) in [
                                ("Default", !conflicts),
                                ("No fast-forward", conflicts),
                                ("Fast-forward only", false),
                                ("Squash", false),
                            ] {
                                let (bg, fg) = if active {
                                    (palette.accent_subtle, theme.accent)
                                } else {
                                    (theme.muted, theme.muted_foreground)
                                };
                                ui.container(Style::row())
                                    .px(8.0)
                                    .py(4.0)
                                    .rounded(4.0)
                                    .bg(bg)
                                    .border(1.0, if active { theme.accent } else { theme.border })
                                    .items_center()
                                    .children(|ui| {
                                        ui.text(label)
                                            .font_semibold()
                                            .text_size(11.0)
                                            .text_color(fg);
                                    });
                            }
                        });
                    ui.text(if conflicts {
                        "Always creates a merge commit (--no-ff) to preserve branch history."
                    } else {
                        "Fast-forwards when possible, otherwise creates a standard merge commit."
                    })
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                });
                ui.column().gap(6.0).children(|ui| {
                    checkbox(ui, "Commit immediately");
                    checkbox(ui, "Sign commit");
                    checkbox(ui, "Auto-stash uncommitted changes");
                });
                ui.row().gap(8.0).items_center().children(|ui| {
                    ui.text("12 commits · 8 files changed ·")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("+340")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.success);
                    ui.text("−96")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.danger);
                });
                if conflicts {
                    ui.column()
                        .w_fill()
                        .p(12.0)
                        .gap(4.0)
                        .rounded(8.0)
                        .bg(palette.diff_removed_bg)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.text("3 files will conflict")
                                .font_semibold()
                                .text_size(12.0)
                                .text_color(theme.danger);
                            ui.text("You can resolve them next")
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                            for f in ["src/auth/refresh.rs", "src/middleware/jwt.rs", "Cargo.lock"]
                            {
                                ui.row()
                                    .w_fill()
                                    .items_center()
                                    .justify_between()
                                    .children(|ui| {
                                        ui.text(f)
                                            .mono()
                                            .text_size(11.0)
                                            .text_color(theme.foreground);
                                        ui.text("Both modified")
                                            .text_size(11.0)
                                            .text_color(theme.danger);
                                    });
                            }
                        });
                } else {
                    ui.column()
                        .w_fill()
                        .p(12.0)
                        .gap(4.0)
                        .rounded(8.0)
                        .bg(palette.diff_added_bg)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.text("Clean merge. No conflicts expected.")
                                .font_semibold()
                                .text_size(12.0)
                                .text_color(theme.success);
                        });
                }
                ui.column().gap(4.0).children(|ui| {
                    ui.text("Commit message")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.container(Style::row())
                        .w_fill()
                        .h(32.0)
                        .px(8.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center()
                        .children(|ui| {
                            ui.text("Merge branch 'feat/auth-refresh' into main")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                        });
                });
            });
            ui.row()
                .w_fill()
                .h(52.0)
                .px(16.0)
                .gap(8.0)
                .items_center()
                .justify_between()
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        ui.text("Cancel")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        ui.text("Esc")
                            .mono()
                            .text_size(10.0)
                            .text_color(theme.muted_foreground);
                    });
                    ui.container(Style::row())
                        .h(32.0)
                        .px(16.0)
                        .rounded(4.0)
                        .bg(theme.accent)
                        .items_center()
                        .gap(8.0)
                        .children(|ui| {
                            ui.text(if conflicts {
                                "Merge and resolve conflicts"
                            } else {
                                "Merge"
                            })
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(palette.on_accent);
                            ui.text("Enter")
                                .mono()
                                .text_size(10.0)
                                .text_color(palette.on_accent);
                        });
                });
        });
}

fn checkbox(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.row().gap(8.0).items_center().children(|ui| {
        ui.container(Style::row())
            .w(16.0)
            .h(16.0)
            .rounded(4.0)
            .bg(theme.accent)
            .items_center()
            .justify_center()
            .children(|ui| {
                ui.text("✓")
                    .text_size(11.0)
                    .text_color(Color::hex(0xffffff));
            });
        ui.text(label).text_size(12.0).text_color(theme.foreground);
    });
}

/// The merge panel, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let branches = snapshot.branches.clone();
    let head = snapshot
        .head_branch
        .clone()
        .unwrap_or_else(|| "detached HEAD".to_owned());
    shell::frame(ui, |ui| {
        shell::refs_sidebar(ui);
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            ui.row()
                .w_fill()
                .h(40.0)
                .px(12.0)
                .gap(8.0)
                .items_center()
                .justify_between()
                .bg(theme.surface)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text(format!("Merge into {head}"))
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text("Fast-forward when possible, otherwise a merge commit.")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    for branch in &branches {
                        if branch.is_head || branch.is_remote {
                            continue;
                        }
                        let name = branch.name.clone();
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(branch.name.clone())
                                    .mono()
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.text(branch.target.chars().take(7).collect::<String>())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.spacer();
                                if ui.button("Merge").small().primary().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::MergeBranch(
                                        name.clone(),
                                    ));
                                }
                            });
                    }
                    if branches
                        .iter()
                        .filter(|b| !b.is_head && !b.is_remote)
                        .count()
                        == 0
                    {
                        ui.text("No other local branches to merge.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
