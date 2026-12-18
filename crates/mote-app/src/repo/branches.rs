// SPDX-License-Identifier: GPL-3.0-or-later

//! The branches manager: grouped branch table with a detail inspector.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The branches manager screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        sidebar(ui);
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            toolbar(ui);
            banner(ui);
            bulk_bar(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    table_panel(ui);
                    inspector_panel(ui);
                });
            footer(ui);
            shell::terminal_handle(ui);
        });
    });
}

pub(crate) fn sidebar(ui: &mut Ui<'_>) {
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
                    ui.row().gap(4.0).items_center().children(|ui| {
                        ui.text("HEAD:")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                        ui.text("feat/auth-refresh")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.accent);
                        ui.text("↑3 ↓1")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(8.0)
                .gap(12.0)
                .children(|ui| {
                    ui.column().w_fill().gap(2.0).children(|ui| {
                        nav(ui, "Workspace", "", false);
                        nav(ui, "Changes", "4", false);
                        nav(ui, "Commit graph", "142", false);
                        nav(ui, "Branches", "33", true);
                        nav(ui, "Branch compare", "", false);
                        nav(ui, "Worktrees", "2", false);
                        nav(ui, "Tags & releases", "14", false);
                        nav(ui, "Stashes", "2", false);
                    });
                    ui.column()
                        .w_fill()
                        .gap(2.0)
                        .pt(8.0)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.container(Style::row()).px(8.0).py(4.0).children(|ui| {
                                ui.text("Remotes")
                                    .font_semibold()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                            nav(ui, "origin", "14", false);
                            nav(ui, "upstream", "6", false);
                            nav(ui, "codeberg", "4", false);
                        });
                    let _ = palette;
                });
        });
}

pub(crate) fn nav(ui: &mut Ui<'_>, label: &str, count: &str, active: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let transparent = Color::hex(0x000000).alpha(0.0);
    let (bg, border, fg) = if active {
        (palette.accent_subtle, theme.accent, theme.accent)
    } else {
        (transparent, transparent, theme.muted_foreground)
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
            ui.text(label)
                .font_semibold()
                .text_size(12.0)
                .text_color(fg);
            if !count.is_empty() {
                ui.text(count).mono().text_size(11.0).text_color(fg);
            }
        });
}

pub(crate) fn pill(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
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

pub(crate) fn outline(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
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

fn toolbar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(48.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.container(Style::row())
                .w(180.0)
                .h(28.0)
                .px(8.0)
                .rounded(4.0)
                .bg(theme.muted)
                .border(1.0, theme.border)
                .items_center()
                .children(|ui| {
                    ui.text("Filter branches…")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            for (label, active) in [
                ("All", true),
                ("Local", false),
                ("Remote", false),
                ("Merged", false),
                ("Stale", false),
                ("Mine", false),
            ] {
                let (bg, border, fg) = if active {
                    (palette.accent_subtle, theme.accent, theme.accent)
                } else {
                    (theme.muted, theme.border, theme.muted_foreground)
                };
                pill(ui, label, bg, border, fg);
            }
            ui.row().gap(4.0).items_center().children(|ui| {
                outline(
                    ui,
                    "Sort: Recent activity",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                outline(ui, "Fetch", theme.muted, theme.border, theme.foreground);
                outline(
                    ui,
                    "Prune remote branches",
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
                        ui.text("New branch")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(palette.on_accent);
                    });
            });
        });
}

fn banner(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(36.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(palette.diff_added_bg)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text("5 merged branches can be cleaned up")
                .text_size(12.0)
                .text_color(theme.success);
            outline(ui, "Review", theme.muted, theme.border, theme.foreground);
        });
}

fn bulk_bar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(40.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text("3 selected")
                .font_semibold()
                .text_size(12.0)
                .text_color(theme.accent);
            outline(
                ui,
                "Delete selected",
                palette.diff_removed_bg,
                theme.border,
                theme.danger,
            );
            outline(
                ui,
                "Push selected",
                theme.muted,
                theme.border,
                theme.foreground,
            );
            outline(ui, "Compare", theme.muted, theme.border, theme.foreground);
            outline(
                ui,
                "Clear",
                theme.muted,
                theme.border,
                theme.muted_foreground,
            );
        });
}

fn table_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .col_span(8)
        .h_fill()
        .border(1.0, theme.border)
        .children(|ui| {
            ui.container(
                Style::grid_cols(12)
                    .w_fill()
                    .h(32.0)
                    .px(12.0)
                    .items_center()
                    .bg(theme.surface)
                    .border(1.0, theme.border),
            )
            .children(|ui| {
                head(ui, 3, "Branch");
                head(ui, 2, "Upstream");
                head(ui, 1, "Ahead/Behind");
                head(ui, 3, "Last commit");
                head(ui, 1, "Updated");
                head(ui, 2, "Status");
            });
            group_header(ui, "Local (9)", "");
            branch_row(
                ui,
                "feat/auth-refresh",
                "origin/feat/auth-refresh",
                "↑3 ↓1",
                "EV",
                "Rotate refresh tokens on 401",
                "14m ago",
                "Diverged",
                true,
                false,
            );
            branch_row(
                ui,
                "main",
                "origin/main",
                "↓2",
                "MK",
                "chore: bump axum to 0.7.9",
                "2h ago",
                "Protected",
                false,
                false,
            );
            branch_row(
                ui,
                "fix/rate-limit",
                "origin/fix/rate-limit",
                "↑1",
                "",
                "Worktree: ../api-hotfix",
                "",
                "Checkout · Merge · Rebase · Compare · Push · Create PR · …",
                false,
                true,
            );
            branch_row(
                ui,
                "feat/oauth-pkce",
                "origin/feat/oauth-pkce",
                "0 / 0",
                "EV",
                "Verify code_verifier length",
                "4d ago",
                "Merged",
                false,
                false,
            );
            branch_row(
                ui,
                "chore/grpc-cleanup",
                "origin/chore/grpc-cleanup",
                "—",
                "SR",
                "Drop unused proto v1 stubs",
                "12d ago",
                "Gone upstream",
                false,
                false,
            );
            branch_row(
                ui,
                "exp/wasm-filter",
                "origin/exp/wasm-filter",
                "↑4 ↓38",
                "AL",
                "Prototype proxy-wasm host ABI",
                "96d ago",
                "Stale 90d+",
                false,
                false,
            );
            group_header(ui, "origin (14)", "GitHub · @acme-corp");
            branch_row(
                ui,
                "origin/develop",
                "Remote",
                "↑6",
                "",
                "feat(cache): redis cluster failover",
                "35m ago",
                "Protected",
                false,
                false,
            );
            branch_row(
                ui,
                "origin/release/v2.4",
                "Remote",
                "↓1",
                "",
                "docs: update migration guide",
                "1d ago",
                "Clean",
                false,
                false,
            );
            collapsed_group(ui, "upstream (6)", "GitHub · @elena-dev");
            collapsed_group(ui, "codeberg (4)", "Codeberg · @elena-oss");
        });
}

fn head(ui: &mut Ui<'_>, span: u32, label: &str) {
    let theme = ui.theme();
    ui.container(Style::row().col_span(span)).children(|ui| {
        ui.text(label)
            .text_size(11.0)
            .text_color(theme.muted_foreground);
    });
}

fn group_header(ui: &mut Ui<'_>, label: &str, sub: &str) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(28.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .bg(theme.muted)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text(label)
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            if !sub.is_empty() {
                ui.text(sub)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
        });
}

fn collapsed_group(ui: &mut Ui<'_>, label: &str, sub: &str) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(32.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("▸")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                ui.text(label)
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                ui.text(sub)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn branch_row(
    ui: &mut Ui<'_>,
    name: &str,
    upstream: &str,
    ab: &str,
    who: &str,
    msg: &str,
    updated: &str,
    status: &str,
    selected: bool,
    actions: bool,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let transparent = Color::hex(0x000000).alpha(0.0);
    let (bg, border) = if selected {
        (palette.accent_subtle, theme.accent)
    } else {
        (transparent, transparent)
    };
    ui.container(
        Style::grid_cols(12)
            .w_fill()
            .h(if selected { 44.0 } else { 36.0 })
            .px(12.0)
            .items_center()
            .bg(bg)
            .border(if selected { 1.0 } else { 0.0 }, border),
    )
    .children(|ui| {
        ui.container(Style::row().col_span(3).gap(4.0))
            .children(|ui| {
                if selected {
                    components::dot(ui, Colour(theme.accent), 8.0);
                }
                ui.text(name)
                    .mono()
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(if selected {
                        theme.accent
                    } else {
                        theme.foreground
                    });
            });
        ui.container(Style::row().col_span(2)).children(|ui| {
            ui.text(upstream)
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
        ui.container(Style::row().col_span(1)).children(|ui| {
            ui.text(ab)
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
        ui.container(Style::row().col_span(3).gap(4.0))
            .children(|ui| {
                if !who.is_empty() {
                    ui.text(who)
                        .font_semibold()
                        .text_size(10.0)
                        .text_color(theme.accent);
                }
                ui.text(msg).text_size(11.0).text_color(if actions {
                    theme.accent
                } else {
                    theme.foreground
                });
            });
        ui.container(Style::row().col_span(1)).children(|ui| {
            ui.text(updated)
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
        ui.container(Style::row().col_span(2)).children(|ui| {
            if actions {
                ui.text(status)
                    .text_size(10.0)
                    .text_color(theme.muted_foreground);
            } else {
                let (sbg, sfg) = match status {
                    "Diverged" => (palette.accent_subtle, theme.accent),
                    "Merged" => (palette.diff_added_bg, theme.success),
                    "Protected" => (theme.muted, theme.foreground),
                    "Stale 90d+" => (palette.diff_removed_bg, theme.danger),
                    _ => (theme.muted, theme.muted_foreground),
                };
                pill(ui, status, sbg, theme.border, sfg);
            }
        });
    });
}

fn inspector_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(4)
        .h_fill()
        .p(12.0)
        .gap(8.0)
        .bg(theme.surface)
        .children(|ui| {
            ui.text("Inspector actions")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("feat/auth-refresh")
                        .mono()
                        .font_semibold()
                        .text_size(13.0)
                        .text_color(theme.foreground);
                    pill(
                        ui,
                        "Current",
                        palette.accent_subtle,
                        theme.accent,
                        theme.accent,
                    );
                });
            ui.text("Tracking origin/feat/auth-refresh")
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.column().w_fill().gap(4.0).children(|ui| {
                ui.text("Tip commit")
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                ui.text("a4f91c2")
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.accent);
                ui.text("Rotate refresh tokens on 401 and invalidate family")
                    .text_size(12.0)
                    .text_color(theme.foreground);
                ui.text("Elena Vance · 14m ago")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Versus main")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("+12 ahead · −2 behind")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                });
            ui.column()
                .w_fill()
                .p(8.0)
                .gap(4.0)
                .rounded(4.0)
                .bg(theme.muted)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("Linked pull request")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                            ui.text("Open").text_size(11.0).text_color(theme.accent);
                        });
                    ui.text("#418 · Refresh token rotation")
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    ui.text("GitHub · @acme-corp · 2/2 checks passing")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            ui.text("Unprotected feature branch. Force-push allowed with lease.")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text("Last 5 commits")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            for (hash, msg) in [
                ("a4f91c2", "Rotate refresh tokens on 401"),
                ("88b31e0", "Add token family revocation store"),
                ("5c02d9a", "Handle clock skew in JWT leeway"),
                ("3e91f44", "Extract auth middleware config"),
                ("19d4a02", "Add integration tests for refresh"),
            ] {
                ui.row().w_fill().gap(8.0).items_center().children(|ui| {
                    ui.text(hash)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.accent);
                    ui.text(msg).text_size(11.0).text_color(theme.foreground);
                });
            }
            ui.row().w_fill().gap(4.0).pt(8.0).children(|ui| {
                outline(ui, "Checkout", theme.muted, theme.border, theme.foreground);
                outline(ui, "Merge", theme.muted, theme.border, theme.foreground);
                outline(ui, "Compare", theme.muted, theme.border, theme.foreground);
                outline(
                    ui,
                    "Delete",
                    palette.diff_removed_bg,
                    theme.border,
                    theme.danger,
                );
            });
        });
}

fn footer(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(28.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text("33 branches (9 local, 24 remote) · 5 merged · 2 stale")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text("Last fetched: 2m ago")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

/// The branches manager, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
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
                    ui.text("Branches")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(format!("{} branches", branches.len()))
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    if branches.is_empty() {
                        ui.text("No branches.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for branch in &branches {
                        let name = branch.name.clone();
                        let upstream = branch.upstream.clone().unwrap_or_else(|| "-".to_owned());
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
                                if branch.is_head {
                                    ui.text("HEAD")
                                        .font_semibold()
                                        .text_size(10.0)
                                        .text_color(theme.accent);
                                }
                                if branch.is_remote {
                                    ui.text("remote")
                                        .text_size(10.0)
                                        .text_color(theme.muted_foreground);
                                }
                                ui.text(upstream)
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.text(branch.target.chars().take(7).collect::<String>())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.spacer();
                                if !branch.is_head
                                    && !branch.is_remote
                                    && ui.button("Checkout").small().clicked()
                                {
                                    app.dispatch_action(crate::worker::RepoAction::CheckoutBranch(
                                        name.clone(),
                                    ));
                                }
                                if !branch.is_remote
                                    && !branch.is_head
                                    && ui.button("Delete").small().danger().clicked()
                                {
                                    app.dispatch_action(crate::worker::RepoAction::DeleteBranch(
                                        name.clone(),
                                    ));
                                }
                                let _ = &name;
                            });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
