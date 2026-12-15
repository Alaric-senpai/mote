// SPDX-License-Identifier: GPL-3.0-or-later

//! Tag and release manager with release metadata and artifact list.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The tag and release manager screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    list_panel(ui);
                    editor_panel(ui);
                });
            shell::terminal_handle(ui);
        });
    });
}

fn sidebar(ui: &mut Ui<'_>) {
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
                            ui.container(Style::row())
                                .px(6.0)
                                .py(2.0)
                                .rounded(4.0)
                                .bg(theme.muted)
                                .border(1.0, theme.border)
                                .children(|ui| {
                                    ui.text("@acme-corp")
                                        .text_size(11.0)
                                        .text_color(theme.muted_foreground);
                                });
                        });
                    ui.container(Style::row())
                        .w_fill()
                        .h(28.0)
                        .px(8.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center()
                        .children(|ui| {
                            ui.text("Filter tags, releases…")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                        });
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(8.0)
                .gap(12.0)
                .children(|ui| {
                    ui.container(Style::row()).px(8.0).py(4.0).children(|ui| {
                        ui.text("Local branches")
                            .font_semibold()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                    branch_row(ui, "feat/auth", "↑2", palette.info, true);
                    branch_row(ui, "main", "↓1", theme.muted_foreground, false);
                    ui.column()
                        .w_fill()
                        .gap(2.0)
                        .pt(8.0)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            nav_section(ui, "Tags & Releases", "14", true);
                            nav_section(ui, "Stashes & Patches", "5", false);
                            nav_section(ui, "Worktrees", "2", false);
                        });
                });
        });
}

fn branch_row(ui: &mut Ui<'_>, name: &str, meta: &str, meta_colour: Color, strong: bool) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(28.0)
        .px(8.0)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(name).mono().text_size(11.0).text_color(if strong {
                theme.foreground
            } else {
                theme.muted_foreground
            });
            ui.text(meta).mono().text_size(11.0).text_color(meta_colour);
        });
}

fn nav_section(ui: &mut Ui<'_>, label: &str, count: &str, active: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let (bg, border, fg) = if active {
        (palette.accent_subtle, theme.accent, theme.accent)
    } else {
        (
            Color::hex(0x000000).alpha(0.0),
            Color::hex(0x000000).alpha(0.0),
            theme.muted_foreground,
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
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(fg);
            } else {
                ui.text(label).text_size(12.0).text_color(fg);
            }
            ui.text(count).mono().text_size(11.0).text_color(fg);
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
                ui.container(Style::row())
                    .h(28.0)
                    .px(8.0)
                    .rounded(4.0)
                    .bg(theme.accent)
                    .items_center()
                    .children(|ui| {
                        ui.text("+ Create tag")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(palette.on_accent);
                    });
                outline(
                    ui,
                    "Push all tags",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
            });
            ui.text("14 tags · 4 releases")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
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

fn list_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(5)
        .h_fill()
        .p(12.0)
        .gap(8.0)
        .border(1.0, theme.border)
        .children(|ui| {
            tag_card(
                ui,
                "v2.5.0-rc.1",
                "a94f2c1",
                "Draft",
                "Codeberg PKCE & NTFS worktrees",
                "Pre-release · Signed SSH · Local only",
                "draft",
                true,
            );
            tag_card(
                ui,
                "v2.4.1",
                "55f981e",
                "Latest",
                "Bump TLS min version to 1.3",
                "GitHub Release · Signed SSH · Yesterday",
                "latest",
                false,
            );
            tag_card(
                ui,
                "v2.4.0",
                "11c8a02",
                "",
                "Webhook retry queue with backoff",
                "GitHub Release · Signed SSH · Nov 28",
                "normal",
                false,
            );
            tag_card(
                ui,
                "v2.3.9",
                "9b40f12",
                "",
                "Annotated tag (no release)",
                "Signed GPG · Nov 14",
                "normal",
                false,
            );
            let _ = palette;
        });
}

#[allow(clippy::too_many_arguments)]
fn tag_card(
    ui: &mut Ui<'_>,
    tag: &str,
    hash: &str,
    badge: &str,
    title: &str,
    meta: &str,
    kind: &str,
    selected: bool,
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
        .p(10.0)
        .gap(4.0)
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
                        if selected {
                            components::dot(ui, Colour(theme.accent), 8.0);
                        }
                        ui.text(tag).mono().text_size(11.0).text_color(if selected {
                            theme.accent
                        } else {
                            theme.foreground
                        });
                        if kind == "draft" {
                            pill(ui, badge, theme.muted, theme.border, theme.muted_foreground);
                        } else if kind == "latest" {
                            pill(
                                ui,
                                badge,
                                palette.diff_added_bg,
                                theme.success,
                                theme.success,
                            );
                        }
                    });
                    ui.text(hash)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
            ui.text(title)
                .font_semibold()
                .text_size(12.0)
                .text_color(theme.foreground);
            ui.text(meta)
                .text_size(11.0)
                .text_color(theme.muted_foreground);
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

fn editor_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(7)
        .h_fill()
        .p(12.0)
        .gap(8.0)
        .bg(theme.background)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.column().gap(2.0).children(|ui| {
                        ui.row().gap(8.0).items_center().children(|ui| {
                            ui.text("v2.5.0-rc.1")
                                .mono()
                                .font_semibold()
                                .text_size(16.0)
                                .text_color(theme.accent);
                            pill(
                                ui,
                                "Verified SSH signature",
                                palette.diff_added_bg,
                                theme.success,
                                theme.success,
                            );
                        });
                        ui.text("Target commit: (feat/auth) a94f2c1")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                    ui.row().gap(4.0).items_center().children(|ui| {
                        outline(
                            ui,
                            "Delete",
                            palette.diff_removed_bg,
                            theme.border,
                            theme.danger,
                        );
                        outline(ui, "Push tag", theme.muted, theme.border, theme.foreground);
                        ui.container(Style::row())
                            .h(28.0)
                            .px(12.0)
                            .rounded(4.0)
                            .bg(theme.accent)
                            .items_center()
                            .children(|ui| {
                                ui.text("Publish release")
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(palette.on_accent);
                            });
                    });
                });
            ui.row()
                .w_fill()
                .h(32.0)
                .px(8.0)
                .rounded(4.0)
                .bg(theme.muted)
                .border(1.0, theme.border)
                .items_center()
                .children(|ui| {
                    ui.text("v2.5.0-rc.1 — Codeberg PKCE & NTFS worktrees")
                        .text_size(12.0)
                        .text_color(theme.foreground);
                });
            ui.row().gap(12.0).items_center().children(|ui| {
                checkbox(ui, "Mark as pre-release", true);
                checkbox(ui, "Mirror to Codeberg", true);
            });
            ui.text("Release notes (generated from commits since v2.4.1)")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.column()
                .w_fill()
                .p(8.0)
                .gap(2.0)
                .rounded(4.0)
                .bg(theme.muted)
                .border(1.0, theme.border)
                .children(|ui| {
                    for line in [
                        "### What's Changed",
                        "* Add PKCE token refresh for Codeberg OAuth (a94f2c1)",
                        "* Wire keyring fallback when libsecret is unavailable (3d81a04)",
                        "* Fix worktree lock detection on Windows NTFS (7b1e09d)",
                    ] {
                        ui.text(line)
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.foreground);
                    }
                });
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .pt(4.0)
                .children(|ui| {
                    ui.text("Release binaries (2)")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    outline(
                        ui,
                        "+ Attach file",
                        theme.muted,
                        theme.border,
                        theme.foreground,
                    );
                });
            binary_row(ui, "api-gateway-linux-x86_64.tar.gz", "14.2 MB");
            binary_row(ui, "api-gateway-win64.zip", "15.8 MB");
        });
}

fn checkbox(ui: &mut Ui<'_>, label: &str, checked: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row().gap(6.0).items_center().children(|ui| {
        let mark = if checked { "✓" } else { "" };
        ui.container(Style::row())
            .w(14.0)
            .h(14.0)
            .rounded(3.0)
            .bg(if checked { theme.accent } else { theme.muted })
            .border(1.0, if checked { theme.accent } else { theme.border })
            .items_center()
            .justify_center()
            .children(|ui| {
                ui.text(mark).text_size(10.0).text_color(palette.on_accent);
            });
        ui.text(label).text_size(12.0).text_color(theme.foreground);
    });
}

fn binary_row(ui: &mut Ui<'_>, name: &str, size: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(36.0)
        .px(8.0)
        .rounded(4.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                components::dot(ui, Colour(palette.info), 8.0);
                ui.text(name)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.foreground);
            });
            ui.text(size)
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

/// The tag manager, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let tags = snapshot.tags.clone();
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
                    ui.text("Tags")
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
                    if tags.is_empty() {
                        ui.text("No tags.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for tag in &tags {
                        let name = tag.name.clone();
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(tag.name.clone())
                                    .mono()
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.text(tag.target.chars().take(7).collect::<String>())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                if let Some(message) = &tag.message {
                                    ui.text(message.clone())
                                        .text_size(11.0)
                                        .text_color(theme.muted_foreground);
                                }
                                ui.spacer();
                                if ui.button("Delete").small().danger().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::DeleteTag(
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
