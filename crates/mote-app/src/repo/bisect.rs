// SPDX-License-Identifier: GPL-3.0-or-later

//! Git bisect workspace with candidate inspector and automated test runner.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The git bisect screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            toolbar(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    range_panel(ui);
                    runner_panel(ui);
                });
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

fn toolbar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let transparent = Color::hex(0x000000).alpha(0.0);
    ui.row()
        .w_fill()
        .h(48.0)
        .px(16.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(10.0).items_center().children(|ui| {
                ui.text("Git Bisect")
                    .font_semibold()
                    .text_size(15.0)
                    .text_color(theme.foreground);
                pill(
                    ui,
                    "~3 steps remaining (11 revisions)",
                    theme.muted,
                    theme.border,
                    theme.muted_foreground,
                );
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                let _ = palette;
                ui.container(Style::row())
                    .h(30.0)
                    .px(12.0)
                    .rounded(4.0)
                    .bg(palette.diff_added_bg)
                    .border(1.0, theme.success)
                    .items_center()
                    .children(|ui| {
                        ui.text("Mark Good")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(theme.success);
                    });
                ui.container(Style::row())
                    .h(30.0)
                    .px(12.0)
                    .rounded(4.0)
                    .bg(palette.diff_removed_bg)
                    .border(1.0, theme.danger)
                    .items_center()
                    .children(|ui| {
                        ui.text("Mark Bad")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(theme.danger);
                    });
                ui.container(Style::row())
                    .h(30.0)
                    .px(12.0)
                    .rounded(4.0)
                    .bg(theme.muted)
                    .border(1.0, theme.border)
                    .items_center()
                    .children(|ui| {
                        ui.text("Skip").text_size(12.0).text_color(theme.foreground);
                    });
                ui.container(Style::row())
                    .h(30.0)
                    .px(12.0)
                    .rounded(4.0)
                    .bg(transparent)
                    .border(1.0, theme.border)
                    .items_center()
                    .children(|ui| {
                        ui.text("Reset bisect")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    });
            });
        });
}

fn section_title(ui: &mut Ui<'_>, title: &str, meta: Option<&str>) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(title)
                .font_semibold()
                .text_size(13.0)
                .text_color(theme.foreground);
            if let Some(meta) = meta {
                ui.text(meta)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
        });
}

fn range_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(7)
        .h_fill()
        .p(16.0)
        .gap(12.0)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(8.0)
                .rounded(8.0)
                .bg(theme.surface)
                .border(1.0, theme.border)
                .children(|ui| {
                    section_title(ui, "Search range", Some("Step 2 of 4"));
                    ui.text("Search range (bad: a94f2c1 → good: 55f981e)")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.row()
                        .w_fill()
                        .h(6.0)
                        .rounded(3.0)
                        .bg(theme.muted)
                        .children(|ui| {
                            ui.container(Style::row())
                                .w(64.0)
                                .h(6.0)
                                .rounded(3.0)
                                .bg(theme.accent);
                        });
                });
            ui.column()
                .w_fill()
                .gap(0.0)
                .rounded(8.0)
                .bg(theme.surface)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .px(12.0)
                        .py(8.0)
                        .items_center()
                        .justify_between()
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.text("Current Bisect HEAD")
                                .font_semibold()
                                .text_size(12.0)
                                .text_color(theme.foreground);
                            pill(
                                ui,
                                "Bad",
                                palette.diff_removed_bg,
                                theme.danger,
                                theme.danger,
                            );
                        });
                    commit_row(
                        ui,
                        "a94f2c1",
                        "Add PKCE token refresh for Codeberg OAuth",
                        "Bad",
                        theme.danger,
                        false,
                    );
                    commit_row(
                        ui,
                        "3d81a04",
                        "Wire keyring fallback when libsecret is unavailable",
                        "Testing HEAD",
                        theme.accent,
                        false,
                    );
                    commit_row(
                        ui,
                        "e20c44b",
                        "Merge PR #409: Rate limit webhook retries",
                        "",
                        theme.muted_foreground,
                        true,
                    );
                    commit_row(
                        ui,
                        "91a4d72",
                        "Add exponential backoff jitter to webhook queue",
                        "",
                        theme.muted_foreground,
                        false,
                    );
                    commit_row(
                        ui,
                        "55f981e",
                        "Release v2.4.1 — bump TLS min version to 1.3",
                        "Good",
                        theme.success,
                        false,
                    );
                });
        });
}

fn commit_row(
    ui: &mut Ui<'_>,
    hash: &str,
    msg: &str,
    badge: &str,
    badge_colour: Color,
    selected: bool,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let (bg, border) = if selected {
        (palette.accent_subtle, theme.accent)
    } else {
        (
            Color::hex(0x000000).alpha(0.0),
            Color::hex(0x000000).alpha(0.0),
        )
    };
    ui.row()
        .w_fill()
        .h(42.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(bg)
        .border(if selected { 1.0 } else { 0.0 }, border)
        .children(|ui| {
            ui.row().gap(10.0).items_center().children(|ui| {
                if selected {
                    components::dot(ui, Colour(theme.accent), 8.0);
                }
                ui.text(hash)
                    .mono()
                    .text_size(11.0)
                    .text_color(if selected {
                        theme.accent
                    } else {
                        theme.muted_foreground
                    });
                ui.text(msg)
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(if selected {
                        theme.foreground
                    } else {
                        theme.muted_foreground
                    });
            });
            if !badge.is_empty() {
                pill(ui, badge, theme.muted, badge_colour, badge_colour);
            }
        });
}

fn runner_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(5)
        .h_fill()
        .p(16.0)
        .gap(12.0)
        .bg(theme.surface)
        .children(|ui| {
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(8.0)
                .rounded(8.0)
                .bg(theme.background)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Automated Test Runner / Candidate Inspector")
                        .font_semibold()
                        .text_size(13.0)
                        .text_color(theme.foreground);
                    ui.row()
                        .w_fill()
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("e20c44b")
                                .mono()
                                .font_semibold()
                                .text_size(12.0)
                                .text_color(theme.accent);
                            pill(
                                ui,
                                "Checked out (detached)",
                                theme.muted,
                                theme.border,
                                theme.muted_foreground,
                            );
                        });
                    ui.text("Merge PR #409: Rate limit webhook retries")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    ui.text("Automated test command")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.row().w_fill().gap(8.0).items_center().children(|ui| {
                        ui.container(Style::row())
                            .h(32.0)
                            .w_fill()
                            .px(8.0)
                            .rounded(4.0)
                            .bg(theme.muted)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text("cargo test webhook::retry_backoff")
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.foreground);
                            });
                        ui.container(Style::row())
                            .h(32.0)
                            .px(12.0)
                            .rounded(4.0)
                            .bg(theme.accent)
                            .items_center()
                            .children(|ui| {
                                ui.text("Run auto")
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(palette.on_accent);
                            });
                    });
                    ui.container(Style::row())
                        .w_fill()
                        .p(8.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.text("$ cargo test webhook::retry_backoff")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                    ui.text("test result: ok. 6 passed; 0 failed")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.success);
                });
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(6.0)
                .rounded(8.0)
                .bg(theme.background)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Bisect log")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    ui.text("git bisect start")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("git bisect bad a94f2c1")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("git bisect good 55f981e")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
        });
}

/// The Git Bisect view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let bisect = snapshot.bisect.clone();
    let bisect_range = if snapshot.graph.len() >= 2 {
        Some((
            snapshot.graph.first().expect("checked").commit.oid.clone(),
            snapshot.graph.last().expect("checked").commit.oid.clone(),
        ))
    } else {
        None
    };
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
                    ui.text("Git Bisect")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(if bisect.active {
                        "In progress".to_owned()
                    } else {
                        "Not active".to_owned()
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
                    if bisect.active {
                        ui.text(format!(
                            "Bad: {}",
                            bisect.bad.clone().unwrap_or_else(|| "-".to_owned())
                        ))
                        .mono()
                        .text_size(12.0)
                        .text_color(theme.danger);
                        ui.text(format!("Good: {} marked", bisect.good.len()))
                            .text_size(12.0)
                            .text_color(theme.success);
                        if let Some(original) = &bisect.original_head {
                            ui.text(format!(
                                "Started from {}",
                                original.chars().take(7).collect::<String>()
                            ))
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                        }
                        ui.row().gap(8.0).items_center().children(|ui| {
                            if ui.button("Mark good").small().primary().clicked() {
                                app.dispatch_action(crate::worker::RepoAction::BisectMark(true));
                            }
                            if ui.button("Mark bad").small().danger().clicked() {
                                app.dispatch_action(crate::worker::RepoAction::BisectMark(false));
                            }
                            if ui.button("Reset bisect").small().ghost().clicked() {
                                app.dispatch_action(crate::worker::RepoAction::BisectReset);
                            }
                        });
                    } else {
                        ui.text("Bisect is not active.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        if let Some((bad, good)) = &bisect_range {
                            let bad = bad.clone();
                            let good = good.clone();
                            if ui.button("Start bisect").small().primary().clicked() {
                                app.dispatch_action(crate::worker::RepoAction::BisectStart(
                                    bad, good,
                                ));
                            }
                        } else {
                            ui.text("At least two commits are required.")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                        }
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
