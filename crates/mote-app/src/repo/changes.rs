// SPDX-License-Identifier: GPL-3.0-or-later

//! Changes and diff viewer with staging inspector.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::theme;

fn clear() -> Color {
    Color::hex(0x000000).alpha(0.0)
}

/// The changes and diff viewer screen.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    if app.repo_snapshot.is_some() {
        let snapshot = app.repo_snapshot.clone().unwrap_or_else(|| unreachable!());
        real_changes(ui, app, &snapshot);
        return;
    }
    shell::frame(ui, |ui| {
        shell::refs_sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                diff_viewer(ui);
                staging_inspector(ui);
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
        .gap(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(4.0).items_center().children(|ui| {
                outlined_button(ui, "Fetch", Some("Ctrl+Shift+F"));
                outlined_button(ui, "Pull", None);
                outlined_button(ui, "Push ↑2", None);
                shell::vline(ui, 16.0);
                outlined_button(ui, "Branch", None);
                outlined_button(ui, "Stash", None);
                ui.text("Undo")
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.container(Style::row())
                    .p(2.0)
                    .gap(2.0)
                    .rounded(4.0)
                    .bg(theme.muted)
                    .border(1.0, theme.border)
                    .items_center()
                    .children(|ui| {
                        ui.container(Style::row())
                            .h(24.0)
                            .px(8.0)
                            .rounded(4.0)
                            .items_center()
                            .children(|ui| {
                                ui.text("Commit graph")
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                        ui.container(Style::row())
                            .h(24.0)
                            .px(8.0)
                            .rounded(4.0)
                            .bg(palette.accent_subtle)
                            .items_center()
                            .children(|ui| {
                                ui.text("Changes (3)")
                                    .font_semibold()
                                    .text_size(11.0)
                                    .text_color(theme.accent);
                            });
                    });
                input_box(ui, 192.0, "Filter changed files…");
            });
        });
}

/// An outlined button with an optional keyboard hint.
pub fn outlined_button(ui: &mut Ui<'_>, label: &str, kbd: Option<&str>) {
    let theme = ui.theme();
    ui.container(Style::row())
        .h(28.0)
        .px(8.0)
        .gap(4.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(12.0).text_color(theme.foreground);
            if let Some(k) = kbd {
                ui.text(k)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
        });
}

/// A text input placeholder box of the given width.
pub fn input_box(ui: &mut Ui<'_>, width: f32, placeholder: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .w(width)
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .children(|ui| {
            ui.text(placeholder)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
        });
}

fn diff_viewer(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w_fill()
        .h_fill()
        .bg(theme.background)
        .children(|ui| {
            // File header bar.
            ui.row()
                .w_fill()
                .h(36.0)
                .px(12.0)
                .gap(12.0)
                .items_center()
                .justify_between()
                .bg(theme.surface)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.row().gap(8.0).items_center().children(|ui| {
                        badge(ui, "M", palette.accent_subtle, theme::palette_for(&theme).modified);
                        ui.text("src/auth/rate_limit.rs")
                            .mono()
                            .text_size(12.0)
                            .text_color(theme.foreground);
                        ui.text("+24")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.success);
                        ui.text("−8")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.danger);
                    });
                    ui.row().gap(8.0).items_center().children(|ui| {
                        ui.container(Style::row())
                            .p(2.0)
                            .gap(2.0)
                            .rounded(4.0)
                            .bg(theme.muted)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                segment(ui, "Unified", true);
                                segment(ui, "Split", false);
                            });
                        outlined_button(ui, "Whole file", None);
                    });
                });
            // Hunk 1.
            hunk_header(ui, "@@ -38,9 +38,14 @@ impl SlidingWindowLimiter {");
            context_line(ui, "38", "38", "pub fn check_quota(&mut self, account_id: &str) -> Result<QuotaState, RateError> {");
            context_line(ui, "39", "39", "let now = Instant::now();");
            removed_line(ui, "40", "let window = ", "Duration::from_secs(60)", ";");
            removed_line(ui, "41", "let retry = ", "false", ";");
            added_line(ui, "", "40", "let window = ", "self.config.window_duration()", ";");
            added_line(ui, "", "41", "let retry = ", "self.config.allow_burst_retry", ";");
            added_line(ui, "", "42", "let bucket = self.buckets.entry(account_id.to_owned()).or_default();", "", "");
            added_line(ui, "", "43", "bucket.prune_before(now - window);", "", "");
            context_line(ui, "42", "44", "if bucket.len() >= self.config.max_requests {");
            context_line(ui, "43", "45", "return Err(RateError::LimitExceeded { retry_after: window });");
            context_line(ui, "44", "46", "}");
            // Hunk 2.
            hunk_header(ui, "@@ -71,5 +73,7 @@ impl SlidingWindowLimiter {");
            context_line(ui, "71", "73", "pub fn remaining(&self, account_id: &str) -> usize {");
            added_line(ui, "", "74", "let used = self.buckets.get(account_id).map_or(0, VecDeque::len);", "", "");
            added_line(ui, "", "75", "self.config.max_requests.saturating_sub(used)", "", "");
        });
}

fn segment(ui: &mut Ui<'_>, label: &str, active: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let (bg, fg) = if active {
        (palette.accent_subtle, theme.accent)
    } else {
        (clear(), theme.muted_foreground)
    };
    ui.container(Style::row())
        .h(24.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(11.0).text_color(fg);
        });
}

fn badge(ui: &mut Ui<'_>, label: &str, bg: Color, fg: Color) {
    ui.container(Style::row())
        .px(4.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg)
        .children(|ui| {
            ui.text(label).mono().text_size(11.0).text_color(fg);
        });
}

fn hunk_header(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(28.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(theme.muted)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text(label)
                .mono()
                .text_size(11.0)
                .text_color(palette.info);
            ui.row().gap(4.0).items_center().children(|ui| {
                hunk_button(
                    ui,
                    "Stage hunk",
                    theme.surface,
                    theme.border,
                    theme.foreground,
                );
                hunk_button(
                    ui,
                    "Discard hunk",
                    palette.diff_removed_bg,
                    theme.danger,
                    theme.danger,
                );
            });
        });
}

fn hunk_button(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.container(Style::row())
        .px(8.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.text(label).text_size(11.0).text_color(fg);
        });
}

#[allow(clippy::too_many_arguments)]
fn diff_row(
    ui: &mut Ui<'_>,
    bg: Color,
    checkbox: bool,
    old: &str,
    new: &str,
    sign: &str,
    sign_colour: Color,
    before: &str,
    word: Option<&str>,
    after: &str,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(20.0)
        .px(8.0)
        .items_center()
        .bg(bg)
        .children(|ui| {
            if checkbox {
                ui.container(Style::row())
                    .size(12.0, 12.0)
                    .rounded(2.0)
                    .bg(theme.surface)
                    .border(1.0, theme.border_strong);
            } else {
                ui.container(Style::row()).w(12.0);
            }
            number_cell(ui, old, 40.0, theme.muted_foreground);
            number_cell(ui, new, 40.0, theme.muted_foreground);
            ui.container(Style::row())
                .w(20.0)
                .items_center()
                .justify_center()
                .children(|ui| {
                    ui.text(sign).mono().text_size(12.0).text_color(sign_colour);
                });
            ui.text(before).mono().text_size(12.0).text_color(
                if bg == clear() || bg == theme.background {
                    theme.muted_foreground
                } else {
                    theme.foreground
                },
            );
            if let Some(word) = word {
                let word_bg = if bg == palette.diff_added_bg {
                    Color::hex(0x2C4434)
                } else {
                    Color::hex(0x47272A)
                };
                ui.container(Style::row()).bg(word_bg).children(|ui| {
                    ui.text(word)
                        .mono()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                });
            }
            if !after.is_empty() {
                ui.text(after)
                    .mono()
                    .text_size(12.0)
                    .text_color(theme.foreground);
            }
        });
}

fn number_cell(ui: &mut Ui<'_>, value: &str, width: f32, colour: Color) {
    ui.container(Style::row())
        .w(width)
        .justify_end()
        .pr(8.0)
        .children(|ui| {
            ui.text(value).mono().text_size(11.0).text_color(colour);
        });
}

fn context_line(ui: &mut Ui<'_>, old: &str, new: &str, text: &str) {
    let theme = ui.theme();
    diff_row(
        ui,
        theme.background,
        false,
        old,
        new,
        "",
        theme.muted_foreground,
        text,
        None,
        "",
    );
}

fn removed_line(ui: &mut Ui<'_>, old: &str, before: &str, word: &str, after: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    diff_row(
        ui,
        palette.diff_removed_bg,
        true,
        old,
        "",
        "-",
        theme.danger,
        before,
        Some(word),
        after,
    );
}

fn added_line(ui: &mut Ui<'_>, old: &str, new: &str, before: &str, word: &str, after: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    if word.is_empty() {
        diff_row(
            ui,
            palette.diff_added_bg,
            true,
            old,
            new,
            "+",
            theme.success,
            before,
            None,
            after,
        );
    } else {
        diff_row(
            ui,
            palette.diff_added_bg,
            true,
            old,
            new,
            "+",
            theme.success,
            before,
            Some(word),
            after,
        );
    }
}

fn staging_inspector(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w(320.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(12.0)
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("Staged changes (1)")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                            ui.text("Unstage all")
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                    inspector_file(ui, "", "A", "src/auth/pkce.rs", "+84", theme.success, false);
                    ui.row()
                        .w_fill()
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("Unstaged changes (2)")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                            ui.row().gap(8.0).children(|ui| {
                                ui.text("Discard").text_size(11.0).text_color(theme.danger);
                                ui.text("Stage all")
                                    .text_size(11.0)
                                    .text_color(theme.accent);
                            });
                        });
                    inspector_file(
                        ui,
                        "",
                        "M",
                        "src/auth/rate_limit.rs",
                        "+24 −8",
                        theme.muted_foreground,
                        true,
                    );
                    inspector_file(
                        ui,
                        "",
                        "M",
                        "src/providers/codeberg.rs",
                        "+11 −3",
                        theme.muted_foreground,
                        false,
                    );
                });
            // Commit box.
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(8.0)
                .border(1.0, theme.border)
                .bg(theme.surface)
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("Commit message")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                            ui.text("44/72")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                    text_box(ui, "feat(auth): add sliding-window rate limiter", false);
                    text_box(ui, "Optional description…", true);
                    ui.row().w_fill().gap(12.0).items_center().children(|ui| {
                        checkbox(ui, "Amend");
                        checkbox(ui, "Sign commit (SSH)");
                    });
                    ui.row().w_fill().gap(4.0).items_center().children(|ui| {
                        let on_accent = palette.on_accent;
                        ui.container(Style::row())
                            .h(28.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .bg(theme.accent)
                            .items_center()
                            .justify_center()
                            .w(206.0)
                            .children(|ui| {
                                ui.text("Commit 1 file")
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(on_accent);
                                ui.container(Style::row())
                                    .px(4.0)
                                    .rounded(4.0)
                                    .bg(theme.accent_active)
                                    .children(|ui| {
                                        ui.text("Ctrl+Enter")
                                            .mono()
                                            .text_size(11.0)
                                            .text_color(on_accent);
                                    });
                            });
                        outlined_button(ui, "Commit & Push", None);
                    });
                });
        });
}

fn inspector_file(
    ui: &mut Ui<'_>,
    _hint: &str,
    status: &str,
    path: &str,
    counts: &str,
    count_colour: Color,
    selected: bool,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let (bg, border) = if selected {
        (palette.accent_subtle, theme.accent)
    } else {
        (theme.muted, theme.border)
    };
    let status_colour = match status {
        "A" => theme.success,
        "M" => palette.modified,
        _ => theme.danger,
    };
    ui.row()
        .w_fill()
        .h(28.0)
        .px(8.0)
        .gap(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.container(Style::row())
                    .size(14.0, 14.0)
                    .rounded(2.0)
                    .bg(theme.surface)
                    .border(1.0, theme.border_strong);
                ui.text(status)
                    .mono()
                    .text_size(11.0)
                    .text_color(status_colour);
                ui.text(path)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.foreground)
                    .truncate();
            });
            ui.text(counts)
                .mono()
                .text_size(11.0)
                .text_color(count_colour);
        });
}

fn text_box(ui: &mut Ui<'_>, text: &str, multiline: bool) {
    let theme = ui.theme();
    ui.container(Style::row())
        .w_fill()
        .h(if multiline { 52.0 } else { 28.0 })
        .px(8.0)
        .py(if multiline { 8.0 } else { 0.0 })
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .children(|ui| {
            ui.text(text).text_size(12.0).text_color(if multiline {
                theme.muted_foreground
            } else {
                theme.foreground
            });
        });
}

fn checkbox(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.row().gap(4.0).items_center().children(|ui| {
        ui.container(Style::row())
            .size(14.0, 14.0)
            .rounded(2.0)
            .bg(theme.muted)
            .border(1.0, theme.border_strong);
        ui.text(label)
            .text_size(11.0)
            .text_color(theme.muted_foreground);
    });
}

fn real_changes(ui: &mut Ui<'_>, app: &mut crate::MoteApp, snapshot: &crate::worker::RepoSnapshot) {
    let theme = ui.theme();
    shell::frame(ui, |ui| {
        shell::refs_sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                ui.column()
                    .w_fill()
                    .h_fill()
                    .bg(theme.background)
                    .children(|ui| {
                        ui.row()
                            .w_fill()
                            .h(32.0)
                            .px(12.0)
                            .items_center()
                            .gap(8.0)
                            .bg(theme.surface)
                            .border(1.0, theme.border)
                            .children(|ui| {
                                ui.text("Changes")
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.text(format!("{} file(s)", snapshot.status.len()))
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                        ui.scroll().w_fill().h_fill().children(|ui| {
                            if snapshot.status.is_empty() {
                                ui.container(Style::row()).p(16.0).children(|ui| {
                                    ui.text("Working tree is clean.")
                                        .text_size(12.0)
                                        .text_color(theme.muted_foreground);
                                });
                            }
                            for entry in &snapshot.status {
                                ui.row()
                                    .w_fill()
                                    .h(28.0)
                                    .px(12.0)
                                    .gap(8.0)
                                    .items_center()
                                    .border(1.0, theme.border)
                                    .children(|ui| {
                                        ui.text(&entry.path)
                                            .mono()
                                            .text_size(11.0)
                                            .text_color(theme.foreground);
                                        ui.text(format!(
                                            "index {} · worktree {}",
                                            entry.index_status, entry.worktree_status
                                        ))
                                        .mono()
                                        .text_size(11.0)
                                        .text_color(theme.muted_foreground);
                                        if entry.untracked {
                                            ui.text("untracked")
                                                .text_size(11.0)
                                                .text_color(theme.muted_foreground);
                                        }
                                        ui.spacer();
                                        let path = entry.path.clone();
                                        if ui.button("Stage").small().clicked() {
                                            app.dispatch_action(
                                                crate::worker::RepoAction::StageFile(path.clone()),
                                            );
                                        }
                                        if ui.button("Unstage").small().clicked() {
                                            app.dispatch_action(
                                                crate::worker::RepoAction::UnstageFile(path),
                                            );
                                        }
                                    });
                            }
                        });
                    });
                ui.column()
                    .w(320.0)
                    .h_fill()
                    .p(12.0)
                    .gap(8.0)
                    .bg(theme.surface)
                    .border(1.0, theme.border)
                    .children(|ui| {
                        ui.text("Staging")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(theme.foreground);
                        ui.text("Select a file to stage, unstage or discard its changes.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    });
            });
            shell::terminal_handle(ui);
        });
    });
}
