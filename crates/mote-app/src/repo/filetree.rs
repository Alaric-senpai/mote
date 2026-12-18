// SPDX-License-Identifier: GPL-3.0-or-later

//! File tree browser at a historical ref with a read-only viewer.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::theme;

/// The file tree browser screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        ui.column().w_fill().h_fill().min_w(0.0).children(|ui| {
            top_bar(ui);
            banner(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    tree_panel(ui);
                    viewer_panel(ui);
                    inspector_panel(ui);
                });
            shell::terminal_handle(ui);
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

fn top_bar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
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
            ui.row().gap(8.0).items_center().children(|ui| {
                outline(ui, "main ▾", theme.muted, theme.border, theme.foreground);
                ui.row().gap(4.0).items_center().children(|ui| {
                    for (label, active) in [
                        ("api-gateway", false),
                        ("src", false),
                        ("handlers", false),
                        ("refresh.rs", true),
                    ] {
                        ui.text("/")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        ui.text(label).mono().text_size(12.0).text_color(if active {
                            theme.accent
                        } else {
                            theme.muted_foreground
                        });
                    }
                });
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                outline(
                    ui,
                    "Go to file",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                ui.text("Ctrl+T")
                    .mono()
                    .text_size(10.0)
                    .text_color(theme.muted_foreground);
                outline(
                    ui,
                    "Copy permalink",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                outline(
                    ui,
                    "Download zip",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                outline(
                    ui,
                    "Compare with HEAD",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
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
        .gap(8.0)
        .items_center()
        .justify_between()
        .bg(palette.accent_subtle)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("Viewing — read-only snapshot.")
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(theme.accent);
                ui.text("a1b2c3d")
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            outline(
                ui,
                "Checkout this commit?",
                theme.muted,
                theme.border,
                theme.foreground,
            );
        });
}

fn tree_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(3)
        .w(300.0)
        .h_fill()
        .border(1.0, theme.border)
        .children(|ui| {
            ui.column()
                .p(8.0)
                .gap(8.0)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.container(Style::row())
                        .w_fill()
                        .h(28.0)
                        .px(8.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center()
                        .children(|ui| {
                            ui.text("Filter tree…")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                        });
                    outline(ui, "Collapse", theme.muted, theme.border, theme.foreground);
                });
            ui.column().p(8.0).gap(2.0).children(|ui| {
                tree_row(ui, "▾ src/", "", false, false);
                tree_row(ui, "▾ handlers/", "", false, false);
                ui.row()
                    .w_fill()
                    .h(28.0)
                    .px(8.0)
                    .gap(8.0)
                    .rounded(4.0)
                    .bg(palette.accent_subtle)
                    .border(1.0, theme.accent)
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text("refresh.rs")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.accent);
                        ui.text("M")
                            .font_semibold()
                            .text_size(11.0)
                            .text_color(theme.accent);
                    });
                tree_row(ui, "session.rs", "", false, false);
                tree_row(ui, "▸ middleware/", "", false, false);
                tree_row(ui, "Cargo.toml", "", false, false);
                tree_row(ui, "README.md", "", false, false);
            });
        });
}

fn tree_row(ui: &mut Ui<'_>, label: &str, _badge: &str, _selected: bool, _indent: bool) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(28.0)
        .px(8.0)
        .items_center()
        .children(|ui| {
            ui.text(label)
                .mono()
                .text_size(11.0)
                .text_color(theme.foreground);
        });
}

fn viewer_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .col_span(6)
        .h_fill()
        .border(1.0, theme.border)
        .children(|ui| {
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
                    ui.row().gap(8.0).items_center().children(|ui| {
                        pill(ui, "Rust", theme.muted, theme.border, theme.foreground);
                        ui.text("142 lines · 4.1 KB")
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                    ui.row().gap(4.0).items_center().children(|ui| {
                        outline(ui, "Blame", theme.muted, theme.border, theme.foreground);
                        outline(ui, "History", theme.muted, theme.border, theme.foreground);
                        outline(ui, "Raw", theme.muted, theme.border, theme.foreground);
                        outline(
                            ui,
                            "Open in editor",
                            theme.muted,
                            theme.border,
                            theme.foreground,
                        );
                        outline(ui, "Copy path", theme.muted, theme.border, theme.foreground);
                    });
                });
            ui.column().w_fill().p(12.0).gap(2.0).children(|ui| {
                for (no, line) in [
                    (
                        "40",
                        "pub async fn rotate_token(store: &FamilyStore, token: &str) -> Result {",
                    ),
                    ("41", "let claims = decode_refresh(token)?;"),
                    ("42", "if store.was_rotated(&claims.jti).await? {"),
                    ("43", "store.revoke_family(&claims.family_id).await?;"),
                    ("44", "}"),
                ] {
                    ui.row().gap(12.0).items_center().children(|ui| {
                        ui.text(no)
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                        ui.text(line)
                            .mono()
                            .text_size(12.0)
                            .text_color(theme.foreground);
                    });
                }
            });
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(8.0)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Variants")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    variant_row(
                        ui,
                        "README.md (Rendered)",
                        "Edge auth proxy built with Axum and Tower.",
                        "",
                    );
                    variant_row(ui, "Binary file (logo.png)", "48.2 KB", "Open externally");
                    variant_row(ui, "Large file (12.4 MB)", "Preview skipped", "Load anyway");
                });
        });
}

fn variant_row(ui: &mut Ui<'_>, title: &str, detail: &str, action: &str) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(36.0)
        .px(8.0)
        .gap(8.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text(title)
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(theme.foreground);
                ui.text(detail)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            if !action.is_empty() {
                outline(ui, action, theme.surface, theme.border, theme.foreground);
            }
        });
}

fn inspector_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .col_span(3)
        .w(300.0)
        .h_fill()
        .p(12.0)
        .gap(8.0)
        .bg(theme.surface)
        .children(|ui| {
            ui.text("Last commit")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.row().gap(8.0).items_center().children(|ui| {
                ui.text("a4f91c2")
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.accent);
                ui.text("Rotate refresh tokens on 401")
                    .text_size(12.0)
                    .text_color(theme.foreground);
            });
            ui.text("Elena Vance · 14m ago")
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.text("Contributors (3)")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            for name in ["Elena Vance", "Marcus Kim", "Sora Sato"] {
                ui.text(name).text_size(12.0).text_color(theme.foreground);
            }
            ui.text("Recent changes")
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            for (hash, msg) in [
                ("a4f91c2", "Rotate refresh tokens"),
                ("88b31e0", "Add family store"),
                ("5c02d9a", "JWT clock skew leeway"),
            ] {
                ui.row().w_fill().gap(8.0).items_center().children(|ui| {
                    ui.text(hash)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.accent);
                    ui.text(msg).text_size(11.0).text_color(theme.foreground);
                });
            }
        });
}

/// The File Tree Browser view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let tree = snapshot.tree.clone();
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
                    ui.text("File Tree Browser")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text("HEAD".to_owned())
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    if tree.is_empty() {
                        ui.text("No files at HEAD.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for entry in &tree {
                        let label = if entry.is_dir {
                            format!("{}/", entry.name)
                        } else {
                            entry.name.clone()
                        };
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                if entry.is_dir {
                                    ui.text(label.clone())
                                        .mono()
                                        .font_semibold()
                                        .text_size(12.0)
                                        .text_color(theme.foreground);
                                } else {
                                    ui.text(label.clone())
                                        .mono()
                                        .text_size(12.0)
                                        .text_color(theme.foreground);
                                }
                                ui.spacer();
                                ui.text(entry.oid.chars().take(7).collect::<String>())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
