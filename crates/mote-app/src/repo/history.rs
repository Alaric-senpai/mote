// SPDX-License-Identifier: GPL-3.0-or-later

//! File history and annotated blame view.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The file history and blame screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    revisions(ui);
                    blame(ui);
                });
            shell::terminal_handle(ui);
        });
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
            ui.row().gap(12.0).items_center().children(|ui| {
                ui.text("← Commit graph")
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                ui.text("src/auth/pkce.rs")
                    .mono()
                    .font_semibold()
                    .text_size(13.0)
                    .text_color(theme.foreground);
                ui.text("171 lines")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                pill(
                    ui,
                    "Blame",
                    theme.accent,
                    theme::palette_for(&theme).on_accent,
                );
                pill(ui, "Diff", theme.muted, theme.foreground);
                pill(ui, "Raw", theme.muted, theme.foreground);
                pill(ui, "Copy permalink", theme.muted, theme.foreground);
            });
        });
}

fn pill(ui: &mut Ui<'_>, label: &str, bg: Color, fg: Color) {
    ui.container(Style::row())
        .h(26.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(11.0).text_color(fg);
        });
}

fn revisions(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(4)
        .h_fill()
        .p(12.0)
        .gap(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Revisions (4)")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("Follow renames: On")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            revision(
                ui,
                "a94f2c1",
                "14m ago",
                "Add PKCE token refresh for Codeberg OAuth",
                "Elena Vance · ",
                "+84",
                true,
                theme.accent,
            );
            revision(
                ui,
                "3d81a04",
                "1h ago",
                "Wire keyring fallback when libsecret is unavailable",
                "Elena Vance · ",
                "+22 −6",
                false,
                palette.lanes[1],
            );
            revision(
                ui,
                "7b1e09d",
                "2d ago",
                "Normalize Codeberg OAuth redirect URI",
                "Marcus K. · ",
                "+11 −3",
                false,
                palette.lanes[0],
            );
            revision(
                ui,
                "e20c44b",
                "5d ago",
                "Initial S256 code verifier implementation",
                "Sora K. · ",
                "+54",
                false,
                palette.lanes[3],
            );
        });
}

#[allow(clippy::too_many_arguments)]
fn revision(
    ui: &mut Ui<'_>,
    hash: &str,
    age: &str,
    title: &str,
    author: &str,
    stat: &str,
    selected: bool,
    dot: Color,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let (bg, border) = if selected {
        (palette.accent_subtle, theme.accent)
    } else {
        (theme.surface, theme.border)
    };
    ui.column()
        .w_fill()
        .p(8.0)
        .gap(2.0)
        .rounded(8.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.row().gap(4.0).items_center().children(|ui| {
                        components::dot(ui, Colour(dot), 6.0);
                        ui.text(hash)
                            .mono()
                            .text_size(11.0)
                            .text_color(if selected {
                                theme.accent
                            } else {
                                theme.muted_foreground
                            });
                    });
                    ui.text(age)
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            ui.text(title)
                .font_semibold()
                .text_size(12.0)
                .text_color(theme.foreground);
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text(author)
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text(stat)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.success);
                });
        });
}

fn blame(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(8)
        .h_fill()
        .bg(theme.background)
        .children(|ui| {
            ui.row()
                .w_fill()
                .h(28.0)
                .px(12.0)
                .bg(theme.surface)
                .border(1.0, theme.border)
                .items_center()
                .children(|ui| {
                    ui.container(Style::row()).w(120.0).children(|ui| {
                        ui.text("Commit & Author")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                    ui.container(Style::row()).w(44.0).children(|ui| {
                        ui.text("Line")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                    ui.text("Source")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column().w_fill().h_fill().children(|ui| {
                block(
                    ui,
                    "e20c44b · Sora",
                    "5d",
                    1,
                    "use sha2::{Digest, Sha256};",
                    false,
                    Color::hex(0x000000).alpha(0.0),
                );
                // Blank continuation lines within the block.
                cont_line(
                    ui,
                    2,
                    "use base64::engine::general_purpose::URL_SAFE_NO_PAD;",
                    false,
                    Color::hex(0x000000).alpha(0.0),
                );
                block(
                    ui,
                    "3d81a04 · Elena",
                    "1h",
                    3,
                    "use crate::auth::keyring::KeyringStore;",
                    false,
                    theme.muted,
                );
                cont_line(ui, 4, "", false, theme.muted);
                block(
                    ui,
                    "a94f2c1 · Elena",
                    "14m",
                    5,
                    "pub async fn refresh_pkce_token(",
                    true,
                    palette.accent_subtle,
                );
                let lines = [
                    "    store: &KeyringStore,",
                    "    account_id: &str,",
                    ") -> Result {",
                    "    let refresh = store.get_refresh_token(account_id)?;",
                    "    let next = exchange_refresh_grant(&refresh).await?;",
                    "    store.save_session(account_id, &next)?;",
                    "    Ok(next)",
                    "}",
                ];
                for (i, line) in lines.iter().enumerate() {
                    cont_line(ui, i as u32 + 6, line, true, palette.accent_subtle);
                }
            });
        });
}

fn block(ui: &mut Ui<'_>, who: &str, age: &str, line: u32, src: &str, selected: bool, bg: Color) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(24.0)
        .bg(bg)
        .items_center()
        .children(|ui| {
            ui.row()
                .w(120.0)
                .px(8.0)
                .gap(4.0)
                .items_center()
                .children(|ui| {
                    ui.text(who).mono().text_size(10.0).text_color(if selected {
                        theme.accent
                    } else {
                        theme.muted_foreground
                    });
                    ui.text(age)
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                });
            ui.container(Style::row()).w(44.0).children(|ui| {
                ui.text(line.to_string())
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.text(src)
                .mono()
                .text_size(11.0)
                .text_color(theme.foreground);
        });
}

fn cont_line(ui: &mut Ui<'_>, line: u32, src: &str, _selected: bool, bg: Color) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(24.0)
        .bg(bg)
        .items_center()
        .children(|ui| {
            ui.container(Style::row()).w(120.0).children(|ui| {
                let _ = ui;
            });
            ui.container(Style::row()).w(44.0).children(|ui| {
                ui.text(line.to_string())
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.text(src)
                .mono()
                .text_size(11.0)
                .text_color(theme.foreground);
        });
}

/// The File History & Blame view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let history_path = snapshot.history_path.clone();
    let history = snapshot.history.clone();
    let blame = snapshot.blame.clone();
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
                    ui.text("File History & Blame")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(
                        history_path
                            .clone()
                            .unwrap_or_else(|| "No file selected".to_owned()),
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
                    if history_path.is_none() {
                        ui.text("No file selected yet.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for commit in &history {
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(commit.short_id.clone())
                                    .mono()
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.accent);
                                ui.text(commit.summary.clone())
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.spacer();
                                ui.text(commit.author.clone())
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                    }
                    ui.text("Blame")
                        .font_semibold()
                        .text_size(13.0)
                        .text_color(theme.foreground);
                    if blame.is_empty() {
                        ui.text("No blame information.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for hunk in &blame {
                        let range = format!(
                            "{}..{}",
                            hunk.final_start_line,
                            hunk.final_start_line + hunk.num_lines.saturating_sub(1)
                        );
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(hunk.author.clone())
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.text(hunk.commit.chars().take(7).collect::<String>())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.text(range)
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.text(hunk.summary.clone())
                                    .text_size(12.0)
                                    .text_color(theme.muted_foreground);
                            });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
