// SPDX-License-Identifier: GPL-3.0-or-later

//! Reset, revert and cherry-pick confirmation dialogs.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::theme;

/// The reset, revert and cherry-pick dialogs screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    ui.column()
                        .col_span(6)
                        .h_fill()
                        .p(12.0)
                        .gap(12.0)
                        .children(|ui| {
                            reset_dialog(ui);
                            revert_dialog(ui);
                        });
                    ui.column()
                        .col_span(6)
                        .h_fill()
                        .p(12.0)
                        .gap(12.0)
                        .children(|ui| {
                            revert_merge_dialog(ui);
                            cherry_pick_dialog(ui);
                        });
                });
            undo_toast(ui);
        });
    });
}

fn card(ui: &mut Ui<'_>, title: &str, label: &str) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(title)
                .font_semibold()
                .text_size(14.0)
                .text_color(theme.foreground);
            if !label.is_empty() {
                ui.container(Style::row())
                    .px(6.0)
                    .py(2.0)
                    .rounded(4.0)
                    .bg(theme.muted)
                    .border(1.0, theme.border)
                    .children(|ui| {
                        ui.text(label)
                            .mono()
                            .text_size(10.0)
                            .text_color(theme.muted_foreground);
                    });
            }
        });
}

fn shell_card(ui: &mut Ui<'_>, f: impl FnOnce(&mut Ui<'_>)) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .p(16.0)
        .gap(12.0)
        .rounded(12.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            f(ui);
        });
}

fn reset_dialog(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    shell_card(ui, |ui| {
        card(ui, "1 · Reset to commit", "feat/auth-refresh");
        ui.column().gap(2.0).children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("a1b2c3d")
                    .mono()
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(theme.accent);
                ui.text("Extract auth middleware config")
                    .text_size(12.0)
                    .text_color(theme.foreground);
            });
            ui.text("Elena Vance · Yesterday · 5 commits will move")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
        ui.container(Style::grid_cols(3).w_fill().gap(8.0))
            .children(|ui| {
                mode_card(
                    ui, "Soft", "Commits", "moved", "Staging", "kept", "Working", "kept", false,
                );
                mode_card(
                    ui, "Mixed", "Commits", "moved", "Staging", "unstaged", "Working", "kept",
                    false,
                );
                mode_card(
                    ui,
                    "Hard",
                    "Commits",
                    "moved",
                    "Staging",
                    "discarded",
                    "Working",
                    "discarded",
                    true,
                );
            });
        ui.column()
            .w_fill()
            .p(8.0)
            .gap(4.0)
            .rounded(4.0)
            .bg(palette.diff_removed_bg)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.text("This discards 4 uncommitted changes")
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(theme.danger);
                ui.text("Hide files")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                for f in [
                    "src/auth/refresh.rs",
                    "src/middleware/jwt.rs",
                    "tests/refresh_rotation.rs",
                    "Cargo.toml",
                ] {
                    ui.text(f)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                }
            });
        ui.row().gap(8.0).items_center().children(|ui| {
            checkbox_box(ui, false);
            ui.text("I understand these local changes cannot be recovered from git")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
        footer_buttons(ui, "Cancel", "Esc", "Reset hard", true);
    });
}

#[allow(clippy::too_many_arguments)]
fn mode_card(
    ui: &mut Ui<'_>,
    title: &str,
    a: &str,
    b: &str,
    c: &str,
    d: &str,
    e: &str,
    f: &str,
    selected: bool,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let bg = if selected {
        palette.diff_removed_bg
    } else {
        theme.muted
    };
    let border = if selected { theme.danger } else { theme.border };
    ui.column()
        .p(8.0)
        .gap(4.0)
        .rounded(8.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.text(title)
                .font_semibold()
                .text_size(12.0)
                .text_color(if selected {
                    theme.danger
                } else {
                    theme.foreground
                });
            for (k, v) in [(a, b), (c, d), (e, f)] {
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text(k)
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                        ui.text(v)
                            .font_semibold()
                            .text_size(11.0)
                            .text_color(theme.foreground);
                    });
            }
        });
}

fn checkbox_box(ui: &mut Ui<'_>, checked: bool) {
    let theme = ui.theme();
    let bg = if checked { theme.accent } else { theme.muted };
    ui.container(Style::row())
        .w(16.0)
        .h(16.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, theme.border)
        .items_center()
        .justify_center()
        .children(|ui| {
            if checked {
                ui.text("✓")
                    .text_size(11.0)
                    .text_color(Color::hex(0xffffff));
            }
        });
}

fn revert_dialog(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    shell_card(ui, |ui| {
        card(ui, "2 · Revert commit", "main");
        ui.column().gap(2.0).children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("7e4c901")
                    .mono()
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(theme.accent);
                ui.text("Enable strict CORS preflight cache")
                    .text_size(12.0)
                    .text_color(theme.foreground);
            });
            ui.text("Marcus Kim · 3h ago · 2 files")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
        ui.row().gap(8.0).items_center().children(|ui| {
            checkbox_box(ui, true);
            ui.text("Create revert commit automatically")
                .text_size(12.0)
                .text_color(theme.foreground);
        });
        ui.column().gap(4.0).children(|ui| {
            ui.text("Commit message preview")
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
                    ui.text("Revert \"Enable strict CORS preflight cache\"")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                });
        });
        footer_buttons(ui, "Cancel", "Esc", "Revert", false);
    });
}

fn revert_merge_dialog(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    shell_card(ui, |ui| {
        card(ui, "3 · Revert merge commit", "4f81d0c");
        ui.text("Conflict warning variant")
            .font_semibold()
            .text_size(11.0)
            .text_color(theme.warning);
        ui.column().gap(4.0).children(|ui| {
            ui.text("Mainline parent (-m)")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            parent_row(ui, "Parent 1 (main)", "c91e02a", true);
            parent_row(ui, "Parent 2 (feat/billing)", "90ab114", false);
        });
        ui.column()
            .w_fill()
            .p(8.0)
            .gap(4.0)
            .rounded(4.0)
            .bg(palette.diff_removed_bg)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.text("Reverting this merge will conflict in 2 files")
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(theme.danger);
                for f in ["src/routes/webhook.rs", "src/billing/invoice.rs"] {
                    ui.text(f)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                }
                ui.text("Opens conflict resolver if needed")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
        footer_buttons(ui, "Cancel", "Esc", "Revert", false);
    });
}

fn parent_row(ui: &mut Ui<'_>, label: &str, hash: &str, selected: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let bg = if selected {
        palette.accent_subtle
    } else {
        theme.muted
    };
    ui.row()
        .w_fill()
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, if selected { theme.accent } else { theme.border })
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(label).text_size(11.0).text_color(theme.foreground);
            ui.text(hash)
                .mono()
                .text_size(11.0)
                .text_color(theme.accent);
        });
}

fn cherry_pick_dialog(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    shell_card(ui, |ui| {
        card(ui, "4 · Cherry-pick 3 commits", "Target: main");
        ui.text("Ordered list with draggable handles")
            .text_size(11.0)
            .text_color(theme.muted_foreground);
        for (n, hash, msg) in [
            ("1", "3e91f44", "Extract auth middleware config"),
            ("2", "5c02d9a", "Handle clock skew in JWT leeway"),
            ("3", "a4f91c2", "Rotate refresh tokens on 401"),
        ] {
            ui.row()
                .w_fill()
                .h(32.0)
                .px(8.0)
                .gap(8.0)
                .rounded(4.0)
                .bg(theme.muted)
                .border(1.0, theme.border)
                .items_center()
                .children(|ui| {
                    ui.text("⠿")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text(hash)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.accent);
                    ui.text(msg).text_size(11.0).text_color(theme.foreground);
                    ui.text(n)
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
        }
        ui.row().gap(8.0).items_center().children(|ui| {
            checkbox_box(ui, true);
            ui.text("Commit immediately")
                .text_size(12.0)
                .text_color(theme.foreground);
        });
        ui.row().gap(8.0).items_center().children(|ui| {
            checkbox_box(ui, false);
            ui.text("Record origin (-x)")
                .text_size(12.0)
                .text_color(theme.foreground);
        });
        ui.container(Style::row())
            .w_fill()
            .p(8.0)
            .rounded(4.0)
            .bg(palette.diff_added_bg)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.text("Conflict preview: all 3 commits apply cleanly onto main")
                    .text_size(11.0)
                    .text_color(theme.success);
            });
        footer_buttons(ui, "Cancel", "Esc", "Cherry-pick", false);
    });
}

fn footer_buttons(ui: &mut Ui<'_>, cancel: &str, key: &str, primary: &str, danger: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .gap(8.0)
        .items_center()
        .justify_end()
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text(cancel)
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                ui.text(key)
                    .mono()
                    .text_size(10.0)
                    .text_color(theme.muted_foreground);
            });
            let bg = if danger { theme.danger } else { theme.accent };
            let fg = if danger {
                Color::hex(0xffffff)
            } else {
                palette.on_accent
            };
            ui.container(Style::row())
                .h(28.0)
                .px(12.0)
                .rounded(4.0)
                .bg(bg)
                .items_center()
                .children(|ui| {
                    ui.text(primary)
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(fg);
                });
        });
}

fn undo_toast(ui: &mut Ui<'_>) {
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
            ui.text("Reset to a1b2c3d")
                .text_size(12.0)
                .text_color(theme.foreground);
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("Undo")
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(theme.accent);
                ui.text("Ctrl+Z")
                    .mono()
                    .text_size(10.0)
                    .text_color(theme.muted_foreground);
            });
        });
}

/// Confirmation actions for revert, cherry-pick and reset, wired to the loaded repository.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let graph = snapshot.graph.clone();
    let branches = snapshot.branches.clone();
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
                    ui.text("Commit Actions")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text("Reset hard discards local changes and moves HEAD.")
                        .text_size(12.0)
                        .text_color(theme.danger);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    ui.text("Recent commits")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    for item in graph.iter().take(8) {
                        let oid = item.commit.oid.clone();
                        let short = item.commit.short_id.clone();
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(short)
                                    .mono()
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.accent);
                                ui.text(item.commit.summary.clone())
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.spacer();
                                if ui.button("Cherry-pick").small().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::CherryPick(
                                        oid.clone(),
                                    ));
                                }
                                if ui.button("Revert").small().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::RevertCommit(
                                        oid.clone(),
                                    ));
                                }
                                if ui.button("Reset hard here").small().danger().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::ResetHard(
                                        oid.clone(),
                                    ));
                                }
                            });
                    }
                    if graph.is_empty() {
                        ui.text("No commits.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    ui.text("Branch tips")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    for branch in &branches {
                        if branch.is_remote {
                            continue;
                        }
                        let target = branch.target.clone();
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
                                ui.spacer();
                                if ui.button("Cherry-pick tip").small().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::CherryPick(
                                        target.clone(),
                                    ));
                                }
                            });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
