// SPDX-License-Identifier: GPL-3.0-or-later

//! Submodule and Git LFS inventory for the repository.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The submodules and LFS screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.column()
                .w_fill()
                .h_fill()
                .p(20.0)
                .gap(20.0)
                .children(|ui| {
                    submodules_section(ui);
                    lfs_section(ui);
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
                            pill(
                                ui,
                                "@acme-corp",
                                theme.muted,
                                theme.border,
                                theme.muted_foreground,
                            );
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
                            ui.text("Filter submodules, LFS…")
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
                            nav(ui, "Worktrees", "2", false);
                            nav(ui, "Submodules & LFS", "6", true);
                            nav(ui, "Tags & Releases", "14", false);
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

fn nav(ui: &mut Ui<'_>, label: &str, count: &str, active: bool) {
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
                        ui.text("+ Add submodule")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(palette.on_accent);
                    });
                outline(
                    ui,
                    "Update all submodules",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
                outline(
                    ui,
                    "Fetch LFS objects",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
            });
            ui.text("3 submodules · 3 LFS objects (142.8 MB)")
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

fn pill(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.container(Style::row())
        .px(6.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.text(label).text_size(11.0).text_color(fg);
        });
}

fn submodules_section(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column().w_fill().gap(12.0).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.column().gap(2.0).children(|ui| {
                    ui.text("Submodules")
                        .font_semibold()
                        .text_size(18.0)
                        .text_color(theme.foreground);
                    ui.text("Defined in .gitmodules")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
                ui.text("1 uninitialized · 1 ahead")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
        ui.column()
            .w_fill()
            .rounded(8.0)
            .bg(theme.surface)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.container(
                    Style::grid_cols(12)
                        .w_fill()
                        .h(32.0)
                        .px(12.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center(),
                )
                .children(|ui| {
                    th(ui, "Path & remote", 4);
                    th(ui, "Pinned SHA", 2);
                    th(ui, "Local HEAD", 2);
                    th(ui, "Status", 2);
                    th_right(ui, "Actions", 2);
                });
                submodule_row(
                    ui,
                    "vendor/proto-schemas",
                    "git@github.com:acme-corp/proto-schemas.git",
                    "8c14a90",
                    "8c14a90",
                    "Synced",
                    "sync",
                    false,
                );
                submodule_row(
                    ui,
                    "vendor/mote-ipc",
                    "https://codeberg.org/elena-dev/mote-ipc.git",
                    "44e01b2",
                    "9f22d10",
                    "2 ahead",
                    "ahead",
                    true,
                );
                submodule_row(
                    ui,
                    "vendor/tls-fixtures",
                    "git@github.com:acme-corp/tls-fixtures.git",
                    "19d4c08",
                    "—",
                    "Uninitialized",
                    "uninit",
                    false,
                );
                let _ = palette;
            });
    });
}

fn th(ui: &mut Ui<'_>, label: &str, span: u32) {
    let theme = ui.theme();
    ui.container(Style::row().col_span(span)).children(|ui| {
        ui.text(label)
            .font_semibold()
            .text_size(11.0)
            .text_color(theme.muted_foreground);
    });
}

fn th_right(ui: &mut Ui<'_>, label: &str, span: u32) {
    let theme = ui.theme();
    ui.container(Style::row().col_span(span))
        .justify_end()
        .children(|ui| {
            ui.text(label)
                .font_semibold()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

#[allow(clippy::too_many_arguments)]
fn submodule_row(
    ui: &mut Ui<'_>,
    path: &str,
    remote: &str,
    pinned: &str,
    head: &str,
    status: &str,
    kind: &str,
    selected: bool,
) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let bg = if selected {
        palette.accent_subtle
    } else {
        theme.surface
    };
    ui.container(
        Style::grid_cols(12)
            .w_fill()
            .h(52.0)
            .px(12.0)
            .bg(bg)
            .border(1.0, theme.border)
            .items_center(),
    )
    .children(|ui| {
        ui.container(Style::column().col_span(4))
            .gap(2.0)
            .children(|ui| {
                if selected {
                    ui.row().gap(4.0).items_center().children(|ui| {
                        components::dot(ui, Colour(theme.accent), 8.0);
                        ui.text(path)
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.accent);
                    });
                } else {
                    ui.text(path)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                }
                ui.text(remote)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
        cell(ui, pinned, 2, theme.muted_foreground);
        cell(
            ui,
            head,
            2,
            if selected {
                theme.accent
            } else {
                theme.foreground
            },
        );
        ui.container(Style::row().col_span(2))
            .children(|ui| match kind {
                "sync" => pill(
                    ui,
                    status,
                    palette.diff_added_bg,
                    theme.success,
                    theme.success,
                ),
                "ahead" => pill(ui, status, theme.surface, theme.accent, theme.accent),
                _ => pill(ui, status, theme.muted, theme.border, theme.warning),
            });
        ui.container(Style::row().col_span(2))
            .gap(4.0)
            .justify_end()
            .children(|ui| match kind {
                "sync" => {
                    small_button(
                        ui,
                        "Open",
                        theme.muted,
                        theme.border,
                        theme.foreground,
                        false,
                    );
                    small_button(
                        ui,
                        "Sync",
                        theme.muted,
                        theme.border,
                        theme.muted_foreground,
                        false,
                    );
                }
                "ahead" => small_button(
                    ui,
                    "Stage pointer",
                    theme.accent,
                    theme.accent,
                    palette.on_accent,
                    true,
                ),
                _ => small_button(
                    ui,
                    "Init & clone",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                    false,
                ),
            });
    });
}

fn cell(ui: &mut Ui<'_>, label: &str, span: u32, fg: Color) {
    ui.container(Style::row().col_span(span)).children(|ui| {
        ui.text(label).mono().text_size(11.0).text_color(fg);
    });
}

fn small_button(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color, bold: bool) {
    ui.container(Style::row())
        .h(24.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .children(|ui| {
            if bold {
                let _ = ui
                    .text(label)
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(fg);
            } else {
                let _ = ui.text(label).text_size(11.0).text_color(fg);
            }
        });
}

fn lfs_section(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column().w_fill().gap(12.0).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.row().gap(8.0).items_center().children(|ui| {
                    ui.text("Git LFS")
                        .font_semibold()
                        .text_size(18.0)
                        .text_color(theme.foreground);
                    for ext in ["*.bin", "*.wasm", "*.tar.gz"] {
                        pill(ui, ext, theme.muted, theme.border, theme.muted_foreground);
                    }
                });
                outline(
                    ui,
                    "Prune local cache",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
            });
        ui.column()
            .w_fill()
            .rounded(8.0)
            .bg(theme.surface)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.container(
                    Style::grid_cols(12)
                        .w_fill()
                        .h(32.0)
                        .px(12.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center(),
                )
                .children(|ui| {
                    th(ui, "Tracked file", 5);
                    th(ui, "OID", 3);
                    th(ui, "Size", 2);
                    th_right(ui, "State", 2);
                });
                lfs_row(
                    ui,
                    "fixtures/bench_payload.bin",
                    "sha256:4a91…e30c",
                    "68.4 MB",
                    "Downloaded",
                );
                lfs_row(
                    ui,
                    "assets/gateway_wasm_filter.wasm",
                    "sha256:9b12…a44f",
                    "12.1 MB",
                    "Downloaded",
                );
                lfs_row(
                    ui,
                    "fixtures/archive_snapshot_2025.tar.gz",
                    "sha256:7f03…118b",
                    "62.3 MB",
                    "Fetch pointer",
                );
            });
    });
}

fn lfs_row(ui: &mut Ui<'_>, name: &str, oid: &str, size: &str, state: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.container(
        Style::grid_cols(12)
            .w_fill()
            .h(40.0)
            .px(12.0)
            .border(1.0, theme.border)
            .items_center(),
    )
    .children(|ui| {
        ui.container(Style::row().col_span(5)).children(|ui| {
            ui.text(name)
                .mono()
                .text_size(11.0)
                .text_color(theme.foreground);
        });
        ui.container(Style::row().col_span(3)).children(|ui| {
            ui.text(oid)
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
        ui.container(Style::row().col_span(2)).children(|ui| {
            ui.text(size)
                .mono()
                .text_size(11.0)
                .text_color(if state == "Downloaded" {
                    theme.foreground
                } else {
                    theme.muted_foreground
                });
        });
        ui.container(Style::row().col_span(2))
            .justify_end()
            .children(|ui| {
                if state == "Downloaded" {
                    ui.text(state).text_size(11.0).text_color(theme.success);
                } else {
                    small_button(ui, state, theme.muted, theme.border, palette.info, false);
                }
            });
    });
}

/// The Submodules & LFS view, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let submodules = snapshot.submodules.clone();
    let lfs_files = snapshot.lfs_files.clone();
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
                    ui.text("Submodules & LFS")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text(format!("{} submodules", submodules.len()))
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    if submodules.is_empty() {
                        ui.text("No submodules.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for submodule in &submodules {
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(submodule.path.clone())
                                    .mono()
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.text(submodule.state.label().to_owned())
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.spacer();
                                ui.text(submodule.oid.chars().take(7).collect::<String>())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                    }
                    ui.text("Git LFS objects")
                        .font_semibold()
                        .text_size(13.0)
                        .text_color(theme.foreground);
                    if lfs_files.is_empty() {
                        ui.text("No LFS objects.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for file in &lfs_files {
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(file.path.clone())
                                    .mono()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.spacer();
                                ui.text(file.oid.chars().take(7).collect::<String>())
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
