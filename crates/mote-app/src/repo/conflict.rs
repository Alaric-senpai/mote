// SPDX-License-Identifier: GPL-3.0-or-later

//! Merge conflict resolver: conflicted file list and three-pane resolution view.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The conflict resolver screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        conflict_sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.column().w_fill().h_fill().children(|ui| {
                ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                    ours_pane(ui);
                    theirs_pane(ui);
                });
                result_pane(ui);
            });
            shell::terminal_handle(ui);
        });
    });
}

fn conflict_sidebar(ui: &mut Ui<'_>) {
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
                            ui.container(Style::row())
                                .px(6.0)
                                .py(2.0)
                                .rounded(2.0)
                                .bg(theme.muted)
                                .border(1.0, palette.conflict)
                                .children(|ui| {
                                    ui.text("Merge in progress")
                                        .font_semibold()
                                        .text_size(11.0)
                                        .text_color(palette.conflict);
                                });
                            ui.text("2/3 left")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                    ui.text("feat/auth ← origin/main")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(8.0)
                .gap(12.0)
                .children(|ui| {
                    ui.column().w_fill().gap(2.0).children(|ui| {
                        ui.container(Style::row()).px(8.0).py(4.0).children(|ui| {
                            ui.text("Conflicted (2)")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                        conflict_row(ui, "src/auth/oauth.rs", "2", true);
                        conflict_row(ui, "src/config/routes.rs", "1", false);
                    });
                    ui.column()
                        .w_fill()
                        .gap(2.0)
                        .pt(8.0)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.container(Style::row()).px(8.0).py(4.0).children(|ui| {
                                ui.text("Resolved (1)")
                                    .font_semibold()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                            ui.row()
                                .w_fill()
                                .h(32.0)
                                .px(8.0)
                                .items_center()
                                .justify_between()
                                .children(|ui| {
                                    ui.row().gap(4.0).items_center().children(|ui| {
                                        ui.text("✓")
                                            .mono()
                                            .text_size(11.0)
                                            .text_color(theme.success);
                                        ui.text("Cargo.lock")
                                            .mono()
                                            .text_size(11.0)
                                            .text_color(theme.muted_foreground);
                                    });
                                    ui.text("Staged").text_size(11.0).text_color(theme.success);
                                });
                        });
                });
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(8.0)
                .border(1.0, theme.border)
                .children(|ui| {
                    disabled_wide(
                        ui,
                        "Complete merge (2 left)",
                        theme.muted,
                        theme.border,
                        palette.text_disabled,
                    );
                    danger_wide(ui, "Abort merge");
                });
        });
}

fn conflict_row(ui: &mut Ui<'_>, path: &str, count: &str, selected: bool) {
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
        .h(32.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(4.0).items_center().children(|ui| {
                ui.text("!")
                    .mono()
                    .text_size(11.0)
                    .text_color(palette.conflict);
                ui.text(path)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.foreground);
            });
            ui.text(count)
                .mono()
                .text_size(11.0)
                .text_color(palette.conflict);
        });
}

fn disabled_wide(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.row()
        .w_fill()
        .h(28.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(label).text_size(12.0).text_color(fg);
        });
}

fn danger_wide(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(28.0)
        .rounded(4.0)
        .bg(palette.diff_removed_bg)
        .border(1.0, theme.danger)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(label).text_size(12.0).text_color(theme.danger);
        });
}

fn toolbar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(40.0)
        .px(12.0)
        .gap(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.container(Style::row())
                    .px(6.0)
                    .py(2.0)
                    .rounded(2.0)
                    .bg(theme.muted)
                    .border(1.0, palette.conflict)
                    .children(|ui| {
                        ui.text("!")
                            .mono()
                            .text_size(11.0)
                            .text_color(palette.conflict);
                    });
                ui.text("src/auth/oauth.rs")
                    .mono()
                    .text_size(12.0)
                    .text_color(theme.foreground);
                ui.text("Conflict 1 of 2")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                shell::vline(ui, 16.0);
                small_outline(ui, "↑ Prev");
                small_outline(ui, "↓ Next");
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                outline_button(ui, "Accept all Ours");
                outline_button(ui, "Accept all Theirs");
                accent_button(ui, "Mark resolved");
            });
        });
}

fn outline_button(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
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

fn small_outline(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .h(24.0)
        .px(8.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(11.0).text_color(theme.foreground);
        });
}

fn accent_button(ui: &mut Ui<'_>, label: &str) {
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

fn pane_header(ui: &mut Ui<'_>, dot: Color, title: &str, action: &str, action_colour: Color) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(32.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                components::dot(ui, Colour(dot), 8.0);
                ui.text(title)
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(theme.foreground);
            });
            ui.container(Style::row())
                .h(24.0)
                .px(8.0)
                .rounded(4.0)
                .bg(theme.muted)
                .border(1.0, action_colour)
                .items_center()
                .children(|ui| {
                    ui.text(action).text_size(11.0).text_color(action_colour);
                });
        });
}

fn code_line(
    ui: &mut Ui<'_>,
    number: &str,
    text: &str,
    bg: Color,
    side: Option<Color>,
    fg: Color,
    pad: f32,
) {
    let muted = ui.theme().muted_foreground;
    ui.row().w_fill().bg(bg).items_center().children(|ui| {
        if let Some(side) = side {
            ui.container(Style::row()).w(2.0).h(18.0).bg(side);
        }
        ui.container(Style::row()).px(pad).py(2.0).children(|ui| {
            ui.text(number)
                .mono()
                .text_size(12.0)
                .text_color(if side.is_some() { fg } else { muted });
            ui.text("  ").mono().text_size(12.0).text_color(fg);
            ui.text(text).mono().text_size(12.0).text_color(fg);
        });
    });
}

fn ours_pane(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w_fill()
        .h_fill()
        .border(1.0, theme.border)
        .children(|ui| {
            pane_header(
                ui,
                palette.info,
                "Ours · feat/auth (Current)",
                "Accept Ours",
                palette.info,
            );
            ui.column()
                .w_fill()
                .h_fill()
                .p(8.0)
                .bg(theme.background)
                .children(|ui| {
                    code_line(
                        ui,
                        "84",
                        "pub async fn refresh_token(&self, acct: &Account) -> Result<Token> {",
                        theme.background,
                        None,
                        theme.muted_foreground,
                        8.0,
                    );
                    code_line(
                        ui,
                        "85",
                        "    let verifier = self.pkce_store.get(&acct.id)?;",
                        palette.diff_added_bg,
                        Some(palette.info),
                        theme.foreground,
                        8.0,
                    );
                    code_line(
                        ui,
                        "86",
                        "    self.exchange_with_pkce(&acct.refresh_token, verifier).await",
                        palette.diff_added_bg,
                        Some(palette.info),
                        theme.foreground,
                        8.0,
                    );
                    code_line(
                        ui,
                        "87",
                        "}",
                        theme.background,
                        None,
                        theme.muted_foreground,
                        8.0,
                    );
                });
        });
}

fn theirs_pane(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column().w_fill().h_fill().children(|ui| {
        pane_header(
            ui,
            palette.conflict,
            "Theirs · origin/main (Incoming)",
            "Accept Theirs",
            palette.conflict,
        );
        ui.column()
            .w_fill()
            .h_fill()
            .p(8.0)
            .bg(theme.background)
            .children(|ui| {
                code_line(
                    ui,
                    "84",
                    "pub async fn refresh_token(&self, acct: &Account) -> Result<Token> {",
                    theme.background,
                    None,
                    theme.muted_foreground,
                    8.0,
                );
                code_line(
                    ui,
                    "85",
                    "    let client = self.http_client_with_timeout(acct.proxy.as_ref())?;",
                    theme.muted,
                    Some(palette.conflict),
                    theme.foreground,
                    8.0,
                );
                code_line(
                    ui,
                    "86",
                    "    client.post_refresh(&acct.refresh_token).await",
                    theme.muted,
                    Some(palette.conflict),
                    theme.foreground,
                    8.0,
                );
                code_line(
                    ui,
                    "87",
                    "}",
                    theme.background,
                    None,
                    theme.muted_foreground,
                    8.0,
                );
            });
    });
}

fn result_pane(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column().w_fill().h_fill().children(|ui| {
        ui.row()
            .w_fill()
            .h(32.0)
            .px(12.0)
            .items_center()
            .justify_between()
            .bg(theme.surface)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.row().gap(8.0).items_center().children(|ui| {
                    components::dot(ui, Colour(theme.accent), 8.0);
                    ui.text("Result (Combined Output)")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    ui.text("Editable")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
                ui.row().gap(4.0).items_center().children(|ui| {
                    small_outline(ui, "Accept Both");
                    small_outline(ui, "Reset");
                });
            });
        ui.column()
            .w_fill()
            .h_fill()
            .p(12.0)
            .bg(theme.background)
            .children(|ui| {
                code_line(
                    ui,
                    "84",
                    "pub async fn refresh_token(&self, acct: &Account) -> Result<Token> {",
                    theme.background,
                    None,
                    theme.muted_foreground,
                    8.0,
                );
                code_line(
                    ui,
                    "85",
                    "    let verifier = self.pkce_store.get(&acct.id)?;",
                    palette.accent_subtle,
                    Some(theme.accent),
                    theme.foreground,
                    8.0,
                );
                code_line(
                    ui,
                    "86",
                    "    let client = self.http_client_with_timeout(acct.proxy.as_ref())?;",
                    palette.accent_subtle,
                    Some(theme.accent),
                    theme.foreground,
                    8.0,
                );
                code_line(
                    ui,
                    "87",
                    "    client.exchange_with_pkce(&acct.refresh_token, verifier).await",
                    palette.accent_subtle,
                    Some(theme.accent),
                    theme.foreground,
                    8.0,
                );
                code_line(
                    ui,
                    "88",
                    "}",
                    theme.background,
                    None,
                    theme.muted_foreground,
                    8.0,
                );
            });
    });
}

/// The conflict resolver, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let conflicts = snapshot.conflicts.clone();
    shell::frame(ui, |ui| {
        shell::refs_sidebar(ui);
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            ui.row().w_fill().h(40.0).px(12.0).gap(8.0).items_center().justify_between().bg(theme.surface).border(1.0, theme.border).children(|ui| {
                ui.text("Conflict Resolver").font_semibold().text_size(14.0).text_color(theme.foreground);
                ui.text(format!("{} conflicted", conflicts.len())).text_size(12.0).text_color(theme.muted_foreground);
            });
            ui.column().w_fill().h_fill().p(12.0).gap(6.0).children(|ui| {
                if conflicts.is_empty() {
                    ui.text("No merge conflicts.").text_size(12.0).text_color(theme.muted_foreground);
                }
                for path in &conflicts {
                    ui.row().w_fill().h(36.0).px(8.0).gap(8.0).rounded(4.0).border(1.0, theme.danger).items_center().children(|ui| {
                        ui.text(path.clone()).mono().font_semibold().text_size(12.0).text_color(theme.foreground);
                        ui.spacer();
                        ui.text("Conflict").font_semibold().text_size(11.0).text_color(theme.danger);
                    });
                }
                ui.text("Resolve each file in your editor, then stage it from Changes and continue the operation from Rebase.").text_size(12.0).text_color(theme.muted_foreground);
            });
            shell::terminal_handle(ui);
        });
    });
}
