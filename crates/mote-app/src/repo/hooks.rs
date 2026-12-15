// SPDX-License-Identifier: GPL-3.0-or-later

//! Git hooks: local hook inventory, preview and recent run history.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::theme;

/// The Git hooks screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        hooks_list(ui);
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            main_detail(ui);
            shell::terminal_handle(ui);
        });
    });
}

fn pill(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.container(Style::row())
        .px(6.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.text(label)
                .font_semibold()
                .text_size(10.0)
                .text_color(fg);
        });
}

fn hooks_list(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w(280.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.column()
                .w_fill()
                .h_fill()
                .p(8.0)
                .gap(12.0)
                .children(|ui| {
                    ui.text("Client-side hooks")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    hook_row(ui, "pre-commit", "Active", true, true);
                    hook_row(ui, "commit-msg", "Active", true, false);
                    hook_row(ui, "prepare-commit-msg", "Sample", false, false);
                    hook_row(ui, "post-commit", "Inactive", false, false);
                    hook_row(ui, "pre-rebase", "Inactive", false, false);
                    hook_row(ui, "post-checkout", "Inactive", false, false);
                    hook_row(ui, "pre-push", "Active", true, false);
                    ui.text("Server-side (Info)")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    hook_row(ui, "pre-receive", "Remote only", false, false);
                    ui.column()
                        .w_fill()
                        .p(8.0)
                        .gap(4.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.text("Hooks shared via core.hooksPath")
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                            ui.text("Husky detected in repository.")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                            ui.row().gap(4.0).children(|ui| {
                                pill(
                                    ui,
                                    "Husky",
                                    palette.accent_subtle,
                                    theme.border,
                                    theme.accent,
                                );
                                pill(
                                    ui,
                                    "cargo-clippy",
                                    theme.muted,
                                    theme.border,
                                    theme.muted_foreground,
                                );
                            });
                        });
                });
        });
}

fn hook_row(ui: &mut Ui<'_>, name: &str, status: &str, active: bool, selected: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let transparent = Color::hex(0x000000).alpha(0.0);
    let (bg, border) = if selected {
        (palette.accent_subtle, theme.accent)
    } else {
        (transparent, transparent)
    };
    ui.row()
        .w_fill()
        .h(32.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(name)
                .mono()
                .text_size(11.0)
                .text_color(if selected {
                    theme.accent
                } else if active {
                    theme.foreground
                } else {
                    theme.muted_foreground
                });
            let (sbg, sfg) = match status {
                "Active" => (palette.diff_added_bg, theme.success),
                "Sample" => (theme.muted, theme.muted_foreground),
                _ => (theme.muted, theme.muted_foreground),
            };
            pill(ui, status, sbg, theme.border, sfg);
        });
}

fn outline(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.container(Style::row())
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(12.0).text_color(fg);
        });
}

fn main_detail(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column().w_fill().h_fill().p(16.0).gap(12.0).children(|ui| {
        ui.row().w_fill().gap(8.0).items_center().justify_between().children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("Hooks").font_semibold().text_size(15.0).text_color(theme.foreground);
                pill(ui, "core.hooksPath: .husky/", theme.muted, theme.border, theme.muted_foreground);
                ui.text("Runs on commits made in Mote").text_size(11.0).text_color(theme.muted_foreground);
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                outline(ui, "Run hooks", theme.muted, theme.border, theme.foreground);
                outline(ui, "Recent hook runs", theme.muted, theme.border, theme.foreground);
            });
        });
        ui.column().w_fill().gap(8.0).rounded(8.0).bg(theme.surface).border(1.0, theme.border).children(|ui| {
            ui.row().w_fill().h(40.0).px(12.0).gap(8.0).items_center().justify_between().border(1.0, theme.border).children(|ui| {
                ui.row().gap(8.0).items_center().children(|ui| {
                    ui.text(".husky/pre-commit").mono().font_semibold().text_size(12.0).text_color(theme.foreground);
                    pill(ui, "chmod +x", theme.muted, theme.border, theme.muted_foreground);
                    pill(ui, "sh", theme.muted, theme.border, theme.muted_foreground);
                });
                ui.row().gap(4.0).items_center().children(|ui| {
                    outline(ui, "Create from template ▾", theme.muted, theme.border, theme.foreground);
                    outline(ui, "Open in editor", theme.muted, theme.border, theme.foreground);
                    outline(ui, "Disable", theme.muted, theme.border, theme.danger);
                    ui.container(Style::row()).h(28.0).px(8.0).rounded(4.0).bg(theme.accent).items_center().children(|ui| {
                        ui.text("Test run").font_semibold().text_size(12.0).text_color(palette.on_accent);
                    });
                });
            });
            ui.column().p(12.0).gap(2.0).children(|ui| {
                for line in ["#!/usr/bin/env sh", "cargo fmt --check", "cargo clippy --all-targets -- -D warnings"] {
                    ui.text(line).mono().text_size(12.0).text_color(theme.foreground);
                }
            });
        });
        ui.column().w_fill().gap(8.0).rounded(8.0).bg(theme.surface).border(1.0, theme.border).p(12.0).children(|ui| {
            ui.text("Recent hook runs").font_semibold().text_size(12.0).text_color(theme.foreground);
            ui.row().w_fill().gap(8.0).items_center().justify_between().children(|ui| {
                ui.text("✕ pre-commit failed · 4m ago · 3.2s").text_size(11.0).text_color(theme.danger);
                outline(ui, "Commit anyway (--no-verify)", palette.diff_removed_bg, theme.border, theme.danger);
            });
            ui.text("cargo clippy failed: warning: unused import `Duration` in src/middleware/jwt.rs:19").mono().text_size(11.0).text_color(theme.danger);
            ui.text("✓ commit-msg passed · 14m ago · 0.1s").text_size(11.0).text_color(theme.success);
        });
    });
}

/// The Git Hooks view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let hooks = snapshot.hooks.clone();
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
                    ui.text("Git Hooks")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(format!("{} hooks", hooks.len()))
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    if hooks.is_empty() {
                        ui.text("No hooks installed.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for hook in &hooks {
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(hook.name.clone())
                                    .mono()
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                if hook.executable {
                                    ui.text("Executable")
                                        .font_semibold()
                                        .text_size(11.0)
                                        .text_color(theme.success);
                                } else {
                                    ui.text("Not executable")
                                        .text_size(11.0)
                                        .text_color(theme.muted_foreground);
                                }
                                ui.spacer();
                                ui.text(hook.path.display().to_string())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
