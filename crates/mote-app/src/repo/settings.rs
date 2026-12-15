// SPDX-License-Identifier: GPL-3.0-or-later

//! Repository settings: remotes, identity overrides and local hooks.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The repository settings and remotes screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            toolbar(ui);
            ui.column()
                .w_fill()
                .h_fill()
                .p(16.0)
                .gap(12.0)
                .children(|ui| {
                    remotes_card(ui);
                    ui.container(Style::grid_cols(2).w_fill().gap(12.0))
                        .children(|ui| {
                            identity_card(ui);
                            hooks_card(ui);
                        });
                });
            shell::terminal_handle(ui);
        });
    });
}

fn toolbar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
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
                outline(
                    ui,
                    "← Commit graph",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                ui.text("Repository Settings & Remotes")
                    .font_semibold()
                    .text_size(15.0)
                    .text_color(theme.foreground);
                ui.text("~/projects/acme-corp/api-gateway")
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.container(Style::row())
                .h(28.0)
                .px(12.0)
                .rounded(4.0)
                .bg(theme.accent)
                .items_center()
                .children(|ui| {
                    ui.text("Save .git/config")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(palette.on_accent);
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

fn remotes_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w_fill()
        .p(12.0)
        .gap(4.0)
        .rounded(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .pb(8.0)
                .children(|ui| {
                    ui.column().gap(2.0).children(|ui| {
                        ui.text("Remotes")
                            .font_semibold()
                            .text_size(14.0)
                            .text_color(theme.foreground);
                        ui.text("Per-remote fetch/push URLs and credential bindings.")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                    outline(
                        ui,
                        "+ Add remote",
                        theme.muted,
                        theme.border,
                        theme.foreground,
                    );
                });
            remote_row(
                ui,
                "origin",
                "GitHub · @acme-corp",
                "git@github.com:acme-corp/api-gateway.git",
                palette.accent_subtle,
                theme.accent,
                theme.accent,
                &["Test SSH", "Edit"],
                false,
            );
            remote_row(
                ui,
                "codeberg-mirror",
                "Codeberg · @elena-oss",
                "https://codeberg.org/elena-oss/api-gateway.git",
                theme.muted,
                theme.border,
                palette.info,
                &["Edit", "Remove"],
                true,
            );
        });
}

#[allow(clippy::too_many_arguments)]
fn remote_row(
    ui: &mut Ui<'_>,
    name: &str,
    pill_label: &str,
    url: &str,
    dot_bg: Color,
    dot_border: Color,
    dot_colour: Color,
    actions: &[&str],
    danger_last: bool,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w_fill()
        .pt(10.0)
        .gap(6.0)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        components::dot(ui, Colour(dot_colour), 8.0);
                        let _ = (dot_bg, dot_border);
                        ui.text(name)
                            .mono()
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(if name == "origin" {
                                theme.accent
                            } else {
                                theme.foreground
                            });
                        pill(
                            ui,
                            pill_label,
                            theme.muted,
                            theme.border,
                            theme.muted_foreground,
                        );
                    });
                    ui.row().gap(6.0).items_center().children(|ui| {
                        for (i, action) in actions.iter().enumerate() {
                            if danger_last && i == actions.len() - 1 {
                                outline(
                                    ui,
                                    action,
                                    palette.diff_removed_bg,
                                    theme.border,
                                    theme.danger,
                                );
                            } else {
                                outline(ui, action, theme.muted, theme.border, theme.foreground);
                            }
                        }
                    });
                });
            ui.text(url)
                .mono()
                .text_size(11.0)
                .text_color(if name == "origin" {
                    theme.foreground
                } else {
                    theme.muted_foreground
                });
        });
}

fn identity_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .p(12.0)
        .gap(8.0)
        .rounded(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text("Repository identity override")
                .font_semibold()
                .text_size(13.0)
                .text_color(theme.foreground);
            field_label(ui, "Account credential");
            select_box(ui, "@acme-corp (GitHub Enterprise)");
            field_label(ui, "user.email (local override)");
            input_box(ui, "elena@acme.dev");
        });
}

fn hooks_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .p(12.0)
        .gap(6.0)
        .rounded(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text("Git hooks (.git/hooks)")
                .font_semibold()
                .text_size(13.0)
                .text_color(theme.foreground);
            hook_row(ui, "pre-commit", "Enabled (cargo fmt)", true);
            hook_row(ui, "commit-msg", "Enabled (conventional)", true);
            hook_row(ui, "pre-push", "Disabled", false);
            let _ = palette;
        });
}

fn field_label(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.text(label)
        .text_size(11.0)
        .text_color(theme.muted_foreground);
}

fn select_box(ui: &mut Ui<'_>, value: &str) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(32.0)
        .px(8.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(value).text_size(12.0).text_color(theme.foreground);
            ui.text("▾")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn input_box(ui: &mut Ui<'_>, value: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .w_fill()
        .h(32.0)
        .px(8.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .children(|ui| {
            ui.text(value)
                .mono()
                .text_size(12.0)
                .text_color(theme.foreground);
        });
}

fn hook_row(ui: &mut Ui<'_>, name: &str, status: &str, enabled: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(32.0)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(name).mono().text_size(11.0).text_color(if enabled {
                theme.foreground
            } else {
                theme.muted_foreground
            });
            pill(
                ui,
                status,
                if enabled {
                    palette.diff_added_bg
                } else {
                    theme.muted
                },
                if enabled { theme.success } else { theme.border },
                if enabled {
                    theme.success
                } else {
                    theme.muted_foreground
                },
            );
        });
}

/// The Repository Settings & Remotes view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let remotes = snapshot.remotes.clone();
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
                    ui.text("Repository Settings & Remotes")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(
                        snapshot
                            .head_branch
                            .clone()
                            .unwrap_or_else(|| "No branch".to_owned()),
                    )
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    if remotes.is_empty() {
                        ui.text("No remotes configured.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for (name, url) in &remotes {
                        let remote_name = name.clone();
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(name.clone())
                                    .mono()
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.text(url.clone())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.spacer();
                                if ui.button("Fetch").small().primary().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::FetchRemote(
                                        remote_name.clone(),
                                    ));
                                }
                            });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
