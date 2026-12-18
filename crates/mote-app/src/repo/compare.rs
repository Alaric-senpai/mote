// SPDX-License-Identifier: GPL-3.0-or-later

//! Branch comparison: changed files, unified diff and commit ranges.

use cpui::{Color, Style, Ui};

use super::branches::{outline, pill, sidebar};
use super::shell;
use crate::theme;

/// The branch compare screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        sidebar(ui);
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            header(ui);
            tabs(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    file_tree(ui);
                    diff_pane(ui);
                    inspector_panel(ui);
                });
            shell::terminal_handle(ui);
        });
    });
}

fn header(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(48.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(6.0).items_center().children(|ui| {
                ui.text("Base")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                pill(ui, "main", theme.muted, theme.border, theme.foreground);
                ui.text("Compare")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                pill(
                    ui,
                    "feat/auth-refresh",
                    palette.accent_subtle,
                    theme.accent,
                    theme.accent,
                );
                pill(
                    ui,
                    "12 ahead",
                    palette.diff_added_bg,
                    theme.border,
                    theme.success,
                );
                pill(
                    ui,
                    "2 behind",
                    theme.muted,
                    theme.border,
                    theme.muted_foreground,
                );
                pill(
                    ui,
                    "8 files",
                    theme.muted,
                    theme.border,
                    theme.muted_foreground,
                );
                ui.text("+340")
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.success);
                ui.text("−96")
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.danger);
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                outline(
                    ui,
                    "Copy range",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                outline(
                    ui,
                    "Cherry-pick selected",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                ui.container(Style::row())
                    .h(28.0)
                    .px(8.0)
                    .rounded(4.0)
                    .bg(theme.accent)
                    .items_center()
                    .children(|ui| {
                        ui.text("Merge")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(palette.on_accent);
                    });
                outline(
                    ui,
                    "Create pull request",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
            });
        });
}

fn tabs(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(36.0)
        .px(12.0)
        .gap(16.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            for (label, count, active) in [
                ("Commits", "14", false),
                ("Files", "8", true),
                ("Diff", "main..feat/auth-refresh", false),
            ] {
                ui.row().gap(4.0).items_center().children(|ui| {
                    ui.text(label)
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(if active {
                            theme.accent
                        } else {
                            theme.muted_foreground
                        });
                    ui.text(count)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            }
        });
}

fn file_tree(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .col_span(3)
        .w(260.0)
        .h_fill()
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row()
                .w_fill()
                .h(32.0)
                .px(12.0)
                .items_center()
                .justify_between()
                .bg(theme.surface)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Changed files (8)")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("Unified")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            file_row(ui, "M", "src/auth/refresh.rs", "+84 −18", true);
            file_row(ui, "A", "src/auth/family_store.rs", "+112", false);
            file_row(ui, "M", "src/middleware/jwt.rs", "+48 −22", false);
            file_row(ui, "M", "src/routes/session.rs", "+34 −14", false);
            file_row(ui, "D", "src/auth/legacy_pat.rs", "−42", false);
            file_row(ui, "A", "tests/refresh_rotation.rs", "+62", false);
            file_row(ui, "M", "src/auth/token.rs", "+18 −6", false);
            file_row(ui, "M", "Cargo.toml", "+4 −2", false);
        });
}

fn file_row(ui: &mut Ui<'_>, letter: &str, name: &str, stat: &str, selected: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let transparent = Color::hex(0x000000).alpha(0.0);
    let (bg, fg) = if selected {
        (palette.accent_subtle, theme.accent)
    } else {
        (transparent, theme.foreground)
    };
    let letter_colour = match letter {
        "A" => theme.success,
        "D" => theme.danger,
        _ => theme.accent,
    };
    ui.row()
        .w_fill()
        .h(32.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .bg(bg)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text(letter)
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(letter_colour);
                ui.text(name).mono().text_size(11.0).text_color(fg);
            });
            ui.text(stat)
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn diff_pane(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column().col_span(6).h_fill().border(1.0, theme.border).children(|ui| {
        ui.row().w_fill().h(32.0).px(12.0).gap(8.0).items_center().justify_between().bg(theme.surface).border(1.0, theme.border).children(|ui| {
            ui.text("src/auth/refresh.rs  +84 −18 · 2 hunks").mono().text_size(11.0).text_color(theme.foreground);
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("Hunk 1").font_semibold().text_size(11.0).text_color(theme.accent);
                ui.text("Hunk 2").text_size(11.0).text_color(theme.muted_foreground);
            });
        });
        diff_line(ui, palette.diff_added_bg, Some(""), Some("88/92"), "let jti = Uuid::new_v4();", theme.foreground, false);
        hunk_header(ui, "@@ -42,8 +42,12 @@ pub async fn rotate_token(store: &FamilyStore, token: &str) -> Result {");
        diff_line(ui, Color::hex(0x000000).alpha(0.0), Some("42"), Some("42"), "let claims = decode_refresh(token)?;", theme.foreground, false);
        diff_line(ui, palette.diff_removed_bg, Some("43"), Some(""), "if store.is_expired(&claims.jti) {", theme.danger, true);
        diff_line(ui, palette.diff_added_bg, Some(""), Some("43"), "if store.was_rotated(&claims.jti).await? {", theme.success, true);
        diff_line(ui, palette.diff_added_bg, Some(""), Some(""), "store.revoke_family(&claims.family_id).await?;", theme.success, true);
        diff_line(ui, palette.diff_added_bg, Some(""), Some(""), "return Err(AuthError::ReuseDetected);", theme.success, true);
        diff_line(ui, Color::hex(0x000000).alpha(0.0), Some("44"), Some("46"), "}", theme.foreground, false);
        diff_line(ui, palette.diff_removed_bg, Some("45"), Some("3600"), "let next = issue_pair(&claims.sub, )?;", theme.danger, true);
        diff_line(ui, palette.diff_added_bg, Some(""), Some("47"), "let next = issue_pair(&claims.sub, claims.family_id, TTL_SECONDS)?;", theme.success, true);
        diff_line(ui, palette.diff_added_bg, Some(""), Some("48"), "store.record_rotation(&claims.jti, &next.refresh_jti).await?;", theme.success, true);
        diff_line(ui, Color::hex(0x000000).alpha(0.0), Some("46"), Some("49"), "Ok(next)", theme.foreground, false);
        hunk_header(ui, "@@ -88,5 +92,7 @@ fn issue_pair(sub: &str, family_id: Uuid, ttl: u64) -> Result {");
        diff_line(ui, Color::hex(0x000000).alpha(0.0), Some("88"), Some("92"), "let jti = Uuid::new_v4();", theme.foreground, false);
        diff_line(ui, palette.diff_added_bg, Some(""), Some("93"), "let leeway = Duration::seconds(15);", theme.success, true);
        diff_line(ui, Color::hex(0x000000).alpha(0.0), Some("89"), Some("94"), "sign_jwt(sub, family_id, jti, ttl)", theme.foreground, false);
        ui.column().w_fill().p(12.0).gap(4.0).border(1.0, theme.border).children(|ui| {
            ui.text("Only in base (main)  2").font_semibold().text_size(11.0).text_color(theme.muted_foreground);
            ui.text("d92a11f  chore: bump axum to 0.7.9  MK · 2h").text_size(11.0).text_color(theme.foreground);
            ui.text("Only in compare (feat/auth-refresh)  12").font_semibold().text_size(11.0).text_color(theme.muted_foreground);
            ui.text("a4f91c2  Rotate refresh tokens on 401  EV · 14m").text_size(11.0).text_color(theme.foreground);
        });
    });
}

fn hunk_header(ui: &mut Ui<'_>, text: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.container(Style::row())
        .w_fill()
        .h(24.0)
        .px(12.0)
        .bg(palette.accent_subtle)
        .items_center()
        .children(|ui| {
            ui.text(text)
                .mono()
                .text_size(11.0)
                .text_color(theme.accent);
        });
}

fn diff_line(
    ui: &mut Ui<'_>,
    bg: Color,
    old_no: Option<&str>,
    new_no: Option<&str>,
    text: &str,
    fg: Color,
    strong: bool,
) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(20.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .bg(bg)
        .children(|ui| {
            if let Some(n) = old_no {
                ui.text(n)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            if let Some(n) = new_no {
                ui.text(n)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            if strong {
                ui.text(text)
                    .mono()
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(fg);
            } else {
                ui.text(text).mono().text_size(11.0).text_color(fg);
            }
        });
}

fn inspector_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(3)
        .w(320.0)
        .h_fill()
        .p(12.0)
        .gap(8.0)
        .bg(theme.surface)
        .children(|ui| {
            ui.text("File details")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text("src/auth/refresh.rs")
                .mono()
                .font_semibold()
                .text_size(13.0)
                .text_color(theme.foreground);
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("Modified").text_size(11.0).text_color(theme.accent);
                ui.text("+84 −18")
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.text("Touched by 3 commits")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            for (hash, msg) in [
                ("a4f91c2", "Rotate refresh tokens on 401"),
                ("88b31e0", "Add token family revocation"),
                ("5c02d9a", "Handle clock skew in JWT leeway"),
            ] {
                ui.row().w_fill().gap(8.0).items_center().children(|ui| {
                    ui.text(hash)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.accent);
                    ui.text(msg).text_size(11.0).text_color(theme.foreground);
                });
            }
            ui.column()
                .w_fill()
                .p(8.0)
                .gap(4.0)
                .rounded(4.0)
                .bg(palette.diff_added_bg)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Mergeability")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("No conflicts with main")
                        .text_size(12.0)
                        .text_color(theme.success);
                });
            outline(
                ui,
                "Open file history & blame",
                theme.muted,
                theme.border,
                theme.foreground,
            );
        });
}

/// The branch compare view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let branches = snapshot.branches.clone();
    let status = snapshot.status.clone();
    let head = snapshot
        .head_branch
        .clone()
        .unwrap_or_else(|| "HEAD".to_owned());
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
                    ui.text(format!("Compare with {head}"))
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(format!("{} changed files", status.len()))
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    ui.text("Branches")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    for branch in &branches {
                        if branch.is_head || branch.is_remote {
                            continue;
                        }
                        let name = branch.name.clone();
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
                                if ui.button("Cherry-pick tip").small().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::CherryPick(
                                        target.clone(),
                                    ));
                                }
                            });
                    }
                    ui.text("Changed files")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    if status.is_empty() {
                        ui.text("Working tree is clean.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for entry in &status {
                        ui.text(entry.path.clone())
                            .mono()
                            .text_size(12.0)
                            .text_color(theme.foreground);
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
