// SPDX-License-Identifier: GPL-3.0-or-later

//! Interactive rebase workspace: reorderable todo stack and resulting history preview.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The interactive rebase screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        side(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    plan_panel(ui);
                    preview_panel(ui);
                });
            shell::terminal_handle(ui);
        });
    });
}

fn side(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w(260.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(8.0)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("acme-corp/api-gateway")
                                .font_semibold()
                                .text_size(12.0)
                                .text_color(theme.foreground);
                            pill(
                                ui,
                                "@acme-corp",
                                theme.muted,
                                theme.border,
                                theme.muted_foreground,
                            );
                        });
                    ui.row()
                        .w_fill()
                        .px(8.0)
                        .py(4.0)
                        .rounded(4.0)
                        .bg(palette.accent_subtle)
                        .border(1.0, theme.accent)
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("Interactive rebase")
                                .text_size(11.0)
                                .text_color(theme.accent);
                            ui.text("5 → 2")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.accent);
                        });
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(8.0)
                .gap(12.0)
                .children(|ui| {
                    section_label(ui, "Source branch");
                    ref_row(ui, "feat/auth", "5 commits", theme.accent);
                    section_label(ui, "Onto base");
                    ref_row(ui, "origin/main", "7b1e09d", palette.info);
                    ui.column()
                        .w_fill()
                        .gap(4.0)
                        .pt(8.0)
                        .px(8.0)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.text("Quick actions")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                            action_button(ui, "Squash all into first");
                            action_button(ui, "Auto-apply fixup! commits");
                        });
                });
        });
}

fn section_label(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.container(Style::row()).px(8.0).py(4.0).children(|ui| {
        ui.text(label)
            .font_semibold()
            .text_size(11.0)
            .text_color(theme.muted_foreground);
    });
}

fn ref_row(ui: &mut Ui<'_>, name: &str, meta: &str, name_colour: Color) {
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
            ui.text(name).mono().text_size(11.0).text_color(name_colour);
            ui.text(meta)
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn action_button(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(12.0).text_color(theme.foreground);
        });
}

fn toolbar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(48.0)
        .px(16.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                components::dot(ui, Colour(theme.accent), 10.0);
                ui.text("Interactive Rebase")
                    .font_semibold()
                    .text_size(18.0)
                    .text_color(theme.foreground);
                pill(
                    ui,
                    "feat/auth → origin/main",
                    theme.muted,
                    theme.border,
                    theme.muted_foreground,
                );
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                button(ui, "Reset", theme.muted, theme.border, theme.foreground);
                button(
                    ui,
                    "Abort",
                    palette.diff_removed_bg,
                    theme.border,
                    theme.danger,
                );
                accent(ui, "Start rebase (2 commits)");
            });
        });
}

fn pill(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.container(Style::row())
        .px(8.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.text(label).mono().text_size(11.0).text_color(fg);
        });
}

fn button(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.container(Style::row())
        .h(28.0)
        .px(12.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(12.0).text_color(fg);
        });
}

fn accent(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.container(Style::row())
        .h(28.0)
        .px(12.0)
        .rounded(4.0)
        .bg(theme.accent)
        .items_center()
        .children(|ui| {
            ui.text(label)
                .font_semibold()
                .text_size(12.0)
                .text_color(palette.on_accent);
        });
}

fn plan_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .col_span(7)
        .h_fill()
        .p(16.0)
        .gap(12.0)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Rebase plan (applied top to bottom)")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    ui.row().gap(4.0).items_center().children(|ui| {
                        ui.text("Drag rows or press to reorder")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                        pill(
                            ui,
                            "Alt+↑↓",
                            theme.muted,
                            theme.border,
                            theme.muted_foreground,
                        );
                    });
                });
            ui.column().w_fill().gap(4.0).children(|ui| {
                todo_row(
                    ui,
                    "Pick",
                    "Add PKCE token refresh for Codeberg OAuth",
                    "Elena · 14m · 4 files (+142 −38)",
                    "a94f2c1",
                    theme.accent,
                    Some("selected"),
                );
                todo_row(
                    ui,
                    "Fixup",
                    "fixup! typo in PKCE verifier length",
                    "Melts into a94f2c1 · message discarded",
                    "f102c88",
                    theme::palette_for(&theme).info,
                    None,
                );
                todo_row(
                    ui,
                    "Reword",
                    "Wire keyring fallback when libsecret is unavailable",
                    "Elena · 1h · message edited",
                    "3d81a04",
                    theme.warning,
                    None,
                );
                todo_row(
                    ui,
                    "Squash",
                    "wip: handle locked gnome-keyring prompt",
                    "Squashes into 3d81a04 · combines messages",
                    "9c4e110",
                    theme.success,
                    None,
                );
                todo_row(
                    ui,
                    "Drop",
                    "temp debug log for oauth callback",
                    "Commit will be omitted from history",
                    "0e2a714",
                    theme.danger,
                    Some("drop"),
                );
            });
        });
}

fn todo_row(
    ui: &mut Ui<'_>,
    action: &str,
    title: &str,
    meta: &str,
    hash: &str,
    colour: Color,
    kind: Option<&str>,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let selected = kind == Some("selected");
    let drop_row = kind == Some("drop");
    let (bg, border) = if selected {
        (palette.accent_subtle, theme.accent)
    } else if drop_row {
        (palette.diff_removed_bg, theme.border)
    } else {
        (theme.surface, theme.border)
    };
    ui.row()
        .w_fill()
        .p(8.0)
        .gap(8.0)
        .rounded(8.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("⋮⋮")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                ui.container(Style::row())
                    .w(66.0)
                    .h(28.0)
                    .px(8.0)
                    .rounded(4.0)
                    .bg(if selected || drop_row {
                        theme.surface
                    } else {
                        theme.muted
                    })
                    .border(
                        1.0,
                        if selected || drop_row {
                            colour
                        } else {
                            theme.border
                        },
                    )
                    .items_center()
                    .children(|ui| {
                        ui.text(action)
                            .font_semibold()
                            .text_size(11.0)
                            .text_color(colour);
                    });
                ui.column().gap(2.0).children(|ui| {
                    if drop_row {
                        ui.text(title)
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    } else {
                        ui.text(title).text_size(12.0).text_color(theme.foreground);
                    }
                    ui.text(meta).text_size(11.0).text_color(if drop_row {
                        theme.danger
                    } else {
                        theme.muted_foreground
                    });
                });
            });
            ui.text(hash)
                .mono()
                .text_size(11.0)
                .text_color(if selected {
                    theme.accent
                } else {
                    theme.muted_foreground
                });
        });
}

fn preview_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(5)
        .h_fill()
        .p(16.0)
        .gap(12.0)
        .bg(theme.surface)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .pb(8.0)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Resulting history preview")
                        .font_semibold()
                        .text_size(13.0)
                        .text_color(theme.foreground);
                    ui.container(Style::row())
                        .px(8.0)
                        .py(2.0)
                        .rounded(4.0)
                        .bg(palette.diff_added_bg)
                        .children(|ui| {
                            ui.text("No conflicts predicted")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.success);
                        });
                });
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(8.0)
                .rounded(8.0)
                .bg(theme.background)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        components::dot(ui, Colour(theme.accent), 10.0);
                        ui.text("new-HEAD")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.accent);
                        ui.text("Add PKCE token refresh for Codeberg OAuth")
                            .text_size(12.0)
                            .text_color(theme.foreground);
                    });
                    history_indented(
                        ui,
                        palette.lanes[1],
                        "rewritten",
                        "Wire keyring fallback + locked prompt handling",
                        theme.foreground,
                        theme.muted_foreground,
                    );
                    history_indented(
                        ui,
                        palette.lanes[0],
                        "7b1e09d",
                        "origin/main · Fix worktree lock detection",
                        theme.muted_foreground,
                        palette.info,
                    );
                });
            ui.column()
                .w_fill()
                .gap(4.0)
                .pt(8.0)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Selected commit message (a94f2c1)")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    ui.row()
                        .w_fill()
                        .h(32.0)
                        .px(8.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center()
                        .children(|ui| {
                            ui.text("Add PKCE token refresh for Codeberg OAuth")
                                .text_size(12.0)
                                .text_color(theme.foreground);
                        });
                    ui.container(Style::row())
                        .w_fill()
                        .h(96.0)
                        .p(8.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border);
                });
        });
}

fn history_indented(
    ui: &mut Ui<'_>,
    dot: Color,
    label: &str,
    text: &str,
    text_colour: Color,
    label_colour: Color,
) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .gap(8.0)
        .items_center()
        .pl(12.0)
        .children(|ui| {
            shell::vline(ui, 18.0);
            components::dot(ui, Colour(dot), 8.0);
            ui.text(label)
                .mono()
                .text_size(11.0)
                .text_color(label_colour);
            ui.text(text).text_size(12.0).text_color(text_colour);
        });
    let _ = theme;
}

/// The interactive rebase view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let todo = snapshot.rebase_todo.clone();
    let in_progress = snapshot.rebase_in_progress;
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
                    ui.text("Interactive Rebase")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(if in_progress {
                        "In progress"
                    } else {
                        "Not in progress"
                    })
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    if todo.is_empty() {
                        ui.text(if in_progress {
                            "No todo entries."
                        } else {
                            "No rebase in progress."
                        })
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                    }
                    for line in &todo {
                        ui.text(line.clone())
                            .mono()
                            .text_size(12.0)
                            .text_color(theme.foreground);
                    }
                    if in_progress {
                        ui.row().gap(8.0).items_center().children(|ui| {
                            if ui.button("Continue").small().primary().clicked() {
                                app.dispatch_action(crate::worker::RepoAction::RebaseContinue);
                            }
                            if ui.button("Skip").small().clicked() {
                                app.dispatch_action(crate::worker::RepoAction::RebaseSkip);
                            }
                            if ui.button("Abort").small().danger().clicked() {
                                app.dispatch_action(crate::worker::RepoAction::RebaseAbort);
                            }
                        });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
