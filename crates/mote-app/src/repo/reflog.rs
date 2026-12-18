// SPDX-License-Identifier: GPL-3.0-or-later

//! Reflog and orphaned-commit recovery workspace.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The reflog and recovery screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    entries_panel(ui);
                    inspector_panel(ui);
                });
            shell::terminal_handle(ui);
        });
    });
}

fn sidebar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column().w(260.0).h_fill().bg(theme.surface).border(1.0, theme.border).children(|ui| {
        ui.column().w_fill().p(12.0).gap(8.0).border(1.0, theme.border).children(|ui| {
            ui.row().w_fill().items_center().justify_between().children(|ui| {
                ui.text("acme-corp/api-gateway").font_semibold().text_size(12.0).text_color(theme.foreground);
                ui.container(Style::row()).px(6.0).py(2.0).rounded(4.0).bg(theme.muted).border(1.0, theme.border).children(|ui| {
                    ui.text("@acme-corp").text_size(11.0).text_color(theme.muted_foreground);
                });
            });
            ui.container(Style::row()).w_fill().h(28.0).px(8.0).rounded(4.0).bg(theme.muted).border(1.0, theme.border).items_center().children(|ui| {
                ui.text("Filter reflog entries…").text_size(12.0).text_color(theme.muted_foreground);
            });
        });
        ui.column().w_fill().h_fill().p(8.0).gap(12.0).children(|ui| {
            ui.container(Style::row()).px(8.0).py(4.0).children(|ui| {
                ui.text("Reflog sources").font_semibold().text_size(11.0).text_color(theme.muted_foreground);
            });
            source_row(ui, "HEAD", "48", true, theme.accent);
            source_row(ui, "refs/heads/feat/auth", "12", false, theme.foreground);
            source_row(ui, "refs/heads/main", "19", false, theme.muted_foreground);
            source_row(ui, "Dangling commits", "2", false, theme.warning);
            ui.column().w_fill().p(8.0).gap(4.0).rounded(4.0).bg(theme.muted).border(1.0, theme.border).children(|ui| {
                ui.text("Retention policy").font_semibold().text_size(11.0).text_color(theme.foreground);
                ui.text("Unreachable commits are kept locally for 30 days before garbage collection.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            let _ = palette;
        });
    });
}

fn source_row(ui: &mut Ui<'_>, label: &str, count: &str, active: bool, colour: Color) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let (bg, border) = if active {
        (palette.accent_subtle, theme.accent)
    } else {
        (
            Color::hex(0x000000).alpha(0.0),
            Color::hex(0x000000).alpha(0.0),
        )
    };
    ui.row()
        .w_fill()
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_between()
        .children(|ui| {
            if active {
                ui.text(label)
                    .mono()
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(colour);
            } else {
                ui.text(label).mono().text_size(11.0).text_color(colour);
            }
            ui.text(count).mono().text_size(11.0).text_color(colour);
        });
}

fn toolbar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(40.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("Reflog & Recovery")
                    .font_semibold()
                    .text_size(14.0)
                    .text_color(theme.foreground);
                ui.container(Style::row())
                    .px(6.0)
                    .py(2.0)
                    .rounded(4.0)
                    .bg(theme.muted)
                    .border(1.0, theme.border)
                    .children(|ui| {
                        ui.text("HEAD@{0..47}")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                outline(
                    ui,
                    "Show orphaned only",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                outline(
                    ui,
                    "Run git gc",
                    theme.muted,
                    theme.border,
                    theme.muted_foreground,
                );
            });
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

fn entries_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .col_span(7)
        .h_fill()
        .border(1.0, theme.border)
        .children(|ui| {
            ui.container(
                Style::grid_cols(12)
                    .w_fill()
                    .h(28.0)
                    .px(12.0)
                    .items_center()
                    .bg(theme.surface)
                    .border(1.0, theme.border),
            )
            .children(|ui| {
                head_cell(ui, 2, "Selector", false);
                head_cell(ui, 3, "Operation", false);
                head_cell(ui, 5, "Message / Target", false);
                head_cell(ui, 2, "Hash", true);
            });
            let palette = theme::palette_for(&theme);
            entry(
                ui,
                "HEAD@{0}",
                "commit",
                theme.success,
                "Add PKCE token refresh for Codeberg OAuth",
                "a94f2c1",
                theme.foreground,
                "normal",
            );
            entry(
                ui,
                "HEAD@{1}",
                "rebase (finish)",
                palette.info,
                "returning to refs/heads/feat/auth",
                "3d81a04",
                theme.muted_foreground,
                "normal",
            );
            entry(
                ui,
                "HEAD@{2}",
                "Orphaned",
                theme.accent,
                "Experimental rate-limiter token bucket",
                "8f01c44",
                theme.foreground,
                "selected",
            );
            entry(
                ui,
                "HEAD@{3}",
                "reset",
                theme.warning,
                "moving to HEAD~1",
                "7b1e09d",
                theme.muted_foreground,
                "normal",
            );
            entry(
                ui,
                "HEAD@{4}",
                "checkout",
                theme.muted_foreground,
                "moving from main to feat/auth",
                "7b1e09d",
                theme.muted_foreground,
                "normal",
            );
            entry(
                ui,
                "HEAD@{5}",
                "merge",
                theme.muted_foreground,
                "Merge PR #409: Rate limit webhook retries",
                "e20c44b",
                theme.foreground,
                "normal",
            );
        });
}

fn head_cell(ui: &mut Ui<'_>, span: u32, label: &str, right: bool) {
    let theme = ui.theme();
    let mut cell = ui.container(Style::row().col_span(span));
    if right {
        cell = cell.justify_end();
    }
    cell.children(|ui| {
        ui.text(label)
            .text_size(11.0)
            .text_color(theme.muted_foreground);
    });
}

#[allow(clippy::too_many_arguments)]
fn entry(
    ui: &mut Ui<'_>,
    selector: &str,
    op: &str,
    op_colour: Color,
    msg: &str,
    hash: &str,
    msg_colour: Color,
    state: &str,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let selected = state == "selected";
    let (bg, border) = if selected {
        (palette.accent_subtle, theme.accent)
    } else {
        (
            Color::hex(0x000000).alpha(0.0),
            Color::hex(0x000000).alpha(0.0),
        )
    };
    ui.container(
        Style::grid_cols(12)
            .w_fill()
            .h(if selected { 44.0 } else { 40.0 })
            .px(12.0)
            .items_center()
            .bg(bg)
            .border(if selected { 1.0 } else { 0.0 }, border),
    )
    .children(|ui| {
        ui.row().w_fill().items_center().children(|ui| {
            let mut selector_style = Style::row().col_span(2);
            selector_style = selector_style.gap(4.0);
            ui.container(selector_style).children(|ui| {
                if selected {
                    components::dot(ui, Colour(theme.accent), 8.0);
                }
                ui.text(selector)
                    .mono()
                    .text_size(11.0)
                    .text_color(if selected {
                        theme.accent
                    } else {
                        theme.muted_foreground
                    });
            });
            let mut op_span = Style::row().col_span(3);
            op_span = op_span.gap(4.0);
            ui.container(op_span).children(|ui| {
                if op == "Orphaned" {
                    ui.container(Style::row())
                        .px(4.0)
                        .py(2.0)
                        .rounded(3.0)
                        .bg(theme.surface)
                        .border(1.0, theme.accent)
                        .children(|ui| {
                            ui.text(op).text_size(11.0).text_color(theme.accent);
                        });
                } else {
                    ui.text(op).text_size(11.0).text_color(op_colour);
                }
            });
            ui.container(Style::row().col_span(5)).children(|ui| {
                if selected {
                    ui.text(msg)
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                } else {
                    ui.text(msg).text_size(12.0).text_color(msg_colour);
                }
            });
            ui.container(Style::row().col_span(2).justify_end())
                .children(|ui| {
                    ui.text(hash)
                        .mono()
                        .text_size(11.0)
                        .text_color(if selected {
                            theme.accent
                        } else {
                            theme.muted_foreground
                        });
                });
        });
    });
}

fn inspector_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(5)
        .h_fill()
        .p(12.0)
        .gap(8.0)
        .bg(theme.surface)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .pb(4.0)
                .children(|ui| {
                    ui.row().gap(4.0).items_center().children(|ui| {
                        components::dot(ui, Colour(theme.accent), 8.0);
                        ui.text("8f01c44")
                            .mono()
                            .text_size(12.0)
                            .text_color(theme.accent);
                    });
                    ui.container(Style::row())
                        .px(6.0)
                        .py(2.0)
                        .rounded(4.0)
                        .bg(palette.diff_removed_bg)
                        .children(|ui| {
                            ui.text("Unreachable · Expires in 29d")
                                .font_semibold()
                                .text_size(10.0)
                                .text_color(theme.danger);
                        });
                });
            ui.text("Experimental rate-limiter token bucket")
                .font_semibold()
                .text_size(14.0)
                .text_color(theme.foreground);
            ui.text("Dropped during 1 hour ago. No branch currently points to this commit.")
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            ui.container(Style::row())
                .w_fill()
                .h(28.0)
                .px(8.0)
                .rounded(4.0)
                .bg(theme.muted)
                .border(1.0, theme.border)
                .items_center()
                .children(|ui| {
                    ui.text("git reset --hard HEAD~1")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            ui.container(Style::row())
                .w_fill()
                .h(32.0)
                .rounded(4.0)
                .bg(theme.accent)
                .items_center()
                .justify_center()
                .children(|ui| {
                    ui.text("Create branch from 8f01c44")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(palette.on_accent);
                });
            ui.row().w_fill().gap(4.0).children(|ui| {
                ui.container(
                    Style::row()
                        .w_fill()
                        .h(28.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center()
                        .justify_center(),
                )
                .children(|ui| {
                    ui.text("Cherry-pick")
                        .text_size(12.0)
                        .text_color(theme.foreground);
                });
                ui.container(
                    Style::row()
                        .w_fill()
                        .h(28.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center()
                        .justify_center(),
                )
                .children(|ui| {
                    ui.text("Reset feat/auth here")
                        .text_size(12.0)
                        .text_color(theme.foreground);
                });
            });
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .pt(4.0)
                .children(|ui| {
                    ui.text("Changed files (2)")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    ui.text("+94 −12")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.success);
                });
            file_row(ui, "src/rate_limit/bucket.rs", "+72", theme.success);
            file_row(
                ui,
                "tests/bucket_test.rs",
                "+22 −12",
                theme.muted_foreground,
            );
        });
}

fn file_row(ui: &mut Ui<'_>, name: &str, stat: &str, stat_colour: Color) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(name)
                .mono()
                .text_size(11.0)
                .text_color(theme.foreground);
            ui.text(stat).mono().text_size(11.0).text_color(stat_colour);
        });
}

/// The reflog view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, snapshot: Option<&crate::worker::RepoSnapshot>) {
    let Some(snapshot) = snapshot else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    shell::frame(ui, |ui| {
        shell::refs_sidebar(ui);
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            ui.row()
                .w_fill()
                .h(40.0)
                .px(12.0)
                .items_center()
                .bg(theme.surface)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Reflog")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    if snapshot.reflog.is_empty() {
                        ui.text("No reflog entries.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for entry in &snapshot.reflog {
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(entry.new_id.chars().take(7).collect::<String>())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.accent);
                                ui.text(entry.message.clone())
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.text(entry.committer.clone())
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
