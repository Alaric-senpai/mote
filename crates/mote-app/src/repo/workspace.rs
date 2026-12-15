// SPDX-License-Identifier: GPL-3.0-or-later

//! Repository workspace: toolbar, commit graph and commit inspector.

use cpui::{Color, IconName, Rect, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;
use crate::worker::RepoSnapshot;

/// The repository workspace screen.
pub fn render(ui: &mut Ui<'_>, snapshot: Option<&crate::worker::RepoSnapshot>) {
    if let Some(snapshot) = snapshot {
        real_workspace(ui, snapshot);
        return;
    }
    shell::frame(ui, |ui| {
        shell::refs_sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                graph(ui);
                inspector(ui);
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
                let _ = ui
                    .button("Fetch")
                    .small()
                    .icon_end(IconName::ChevronDown)
                    .clicked();
                let _ = ui.button("Pull").small().clicked();
                accent_button(ui, "Push ↑2");
                shell::vline(ui, 16.0);
                let _ = ui.button("Branch").small().clicked();
                let _ = ui.button("Stash").small().clicked();
                ui.container(Style::row())
                    .h(28.0)
                    .px(8.0)
                    .rounded(4.0)
                    .items_center()
                    .children(|ui| {
                        ui.text("Undo")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    });
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                // Segmented control.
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
                            .bg(palette.accent_subtle)
                            .items_center()
                            .children(|ui| {
                                ui.text("Commit graph")
                                    .font_semibold()
                                    .text_size(11.0)
                                    .text_color(theme.accent);
                            });
                        ui.container(Style::row())
                            .h(24.0)
                            .px(8.0)
                            .rounded(4.0)
                            .items_center()
                            .children(|ui| {
                                ui.text("Changes (3)")
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                    });
                ui.container(Style::row())
                    .w(192.0)
                    .h(28.0)
                    .px(8.0)
                    .rounded(4.0)
                    .bg(theme.muted)
                    .border(1.0, theme.border)
                    .items_center()
                    .children(|ui| {
                        ui.text("Search commits…")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    });
            });
        });
}

fn accent_button(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    let on_accent = theme::palette_for(&theme).on_accent;
    ui.container(Style::row())
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(theme.accent)
        .items_center()
        .children(|ui| {
            ui.text(label)
                .font_semibold()
                .text_size(12.0)
                .text_color(on_accent);
        });
}

struct Row {
    message: &'static str,
    refs: &'static [(&'static str, RefKind)],
    author: &'static str,
    initials: &'static str,
    time: &'static str,
    hash: &'static str,
}

#[derive(Clone, Copy)]
enum RefKind {
    Head,
    Remote,
    Branch,
    Tag,
}

const ROWS: &[Row] = &[
    Row {
        message: "Add PKCE token refresh for Codeberg OAuth",
        refs: &[("HEAD → feat/auth", RefKind::Head)],
        author: "Elena",
        initials: "EV",
        time: "14m",
        hash: "a94f2c1",
    },
    Row {
        message: "Wire keyring fallback when libsecret is unavailable",
        refs: &[("origin/feat/auth", RefKind::Remote)],
        author: "Elena",
        initials: "EV",
        time: "1h",
        hash: "3d81a04",
    },
    Row {
        message: "Fix worktree lock detection on Windows NTFS",
        refs: &[("origin/main", RefKind::Remote)],
        author: "Marcus",
        initials: "MK",
        time: "2h",
        hash: "7b1e09d",
    },
    Row {
        message: "Merge PR #409: Rate limit webhook retries",
        refs: &[("main", RefKind::Branch)],
        author: "Elena",
        initials: "EV",
        time: "4h",
        hash: "e20c44b",
    },
    Row {
        message: "Add exponential backoff jitter to webhook queue",
        refs: &[],
        author: "Sora",
        initials: "SR",
        time: "5h",
        hash: "91a4d72",
    },
    Row {
        message: "Release v2.4.1 — bump TLS min version to 1.3",
        refs: &[("v2.4.1", RefKind::Tag)],
        author: "Marcus",
        initials: "MK",
        time: "Yesterday",
        hash: "55f981e",
    },
    Row {
        message: "Streamline gRPC health check responses",
        refs: &[],
        author: "Elena",
        initials: "EV",
        time: "2d",
        hash: "18c3b90",
    },
];

fn graph(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .h_fill()
        .bg(theme.background)
        .children(|ui| {
            // Graph header.
            ui.container(
                Style::grid_cols(12)
                    .w_fill()
                    .h(28.0)
                    .px(12.0)
                    .items_center()
                    .bg(theme.surface)
                    .border(1.0, theme.border),
            )
            .children(|ui| {
                header_cell(ui, 2, "Graph", false);
                header_cell(ui, 7, "Commit message & refs", false);
                header_cell(ui, 2, "Author", false);
                header_cell(ui, 1, "Hash", true);
            });
            // Uncommitted changes row.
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
                ui.container(Style::row())
                    .col_span(2)
                    .items_center()
                    .children(|ui| {
                        ui.canvas(48.0, 32.0).paint(|p| {
                            let warn = theme::palette_for(&theme).modified;
                            for i in 0..8 {
                                let a = i as f32 * std::f32::consts::TAU / 8.0;
                                let b = a + 0.45;
                                p.line(
                                    (24.0 + 5.0 * a.cos(), 16.0 + 5.0 * a.sin()),
                                    (24.0 + 5.0 * b.cos(), 16.0 + 5.0 * b.sin()),
                                    2.0,
                                    warn,
                                );
                            }
                        });
                    });
                ui.container(Style::row())
                    .col_span(7)
                    .gap(8.0)
                    .items_center()
                    .children(|ui| {
                        pill(
                            ui,
                            "WIP · 3 files",
                            theme::palette_for(&theme).accent_subtle,
                            theme::palette_for(&theme).modified,
                            false,
                        );
                        ui.text("Uncommitted changes in working tree")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground)
                            .truncate();
                    });
                ui.container(Style::row()).col_span(2).children(|ui| {
                    ui.text("Stage & commit →")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
                ui.container(Style::row())
                    .col_span(1)
                    .justify_end()
                    .children(|ui| {
                        ui.text("—")
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
            });
            for (index, row) in ROWS.iter().enumerate() {
                let selected = index == 0;
                let bg = if selected {
                    theme::palette_for(&theme).accent_subtle
                } else {
                    theme.background
                };
                ui.container(
                    Style::grid_cols(12)
                        .w_fill()
                        .h(32.0)
                        .px(12.0)
                        .items_center()
                        .bg(bg)
                        .border(1.0, if selected { bg } else { theme.border }),
                )
                .children(|ui| {
                    ui.container(Style::row())
                        .col_span(2)
                        .items_center()
                        .children(|ui| {
                            lane_canvas(ui, index, &theme);
                        });
                    ui.container(Style::row())
                        .col_span(7)
                        .gap(4.0)
                        .items_center()
                        .children(|ui| {
                            for (label, kind) in row.refs {
                                ref_pill(ui, label, *kind);
                            }
                            let msg = ui
                                .text(row.message)
                                .text_size(12.0)
                                .text_color(theme.foreground)
                                .truncate();
                            let _msg = if selected { msg.font_semibold() } else { msg };
                        });
                    ui.container(Style::row())
                        .col_span(2)
                        .gap(4.0)
                        .items_center()
                        .children(|ui| {
                            avatar(ui, row.initials);
                            ui.text(format!("{} · {}", row.author, row.time))
                                .text_size(11.0)
                                .text_color(theme.muted_foreground)
                                .truncate();
                        });
                    ui.container(Style::row())
                        .col_span(1)
                        .justify_end()
                        .children(|ui| {
                            ui.text(row.hash)
                                .mono()
                                .text_size(11.0)
                                .text_color(if selected {
                                    theme.accent
                                } else {
                                    theme.muted_foreground
                                });
                        });
                });
            }
        });
}

fn header_cell(ui: &mut Ui<'_>, span: u32, label: &str, right: bool) {
    let theme = ui.theme();
    let mut cell = ui.container(Style::row()).col_span(span);
    if right {
        cell = cell.justify_end();
    }
    cell.children(|ui| {
        ui.text(label)
            .text_size(11.0)
            .text_color(theme.muted_foreground);
    });
}

fn lane_canvas(ui: &mut Ui<'_>, index: usize, theme: &cpui::Theme) {
    let palette = theme::palette_for(theme);
    let l1 = palette.lanes[0];
    let l2 = palette.lanes[1];
    let l3 = palette.lanes[2];
    let l4 = palette.lanes[3];
    let bg = theme.background;
    ui.canvas(48.0, 32.0).paint(move |p| {
        let line = |p: &mut cpui::Painter<'_>, x: f32, y0: f32, y1: f32, c: Color| {
            p.rect(Rect::new(x - 1.0, y0, 2.0, y1 - y0), c);
        };
        let ring = |p: &mut cpui::Painter<'_>, x: f32, y: f32, c: Color| {
            p.rounded(Rect::new(x - 5.0, y - 5.0, 10.0, 10.0), 5.0, c);
            p.rounded(Rect::new(x - 3.0, y - 3.0, 6.0, 6.0), 3.0, bg);
        };
        match index {
            0 => {
                line(p, 22.0, 16.0, 32.0, l2);
                p.rounded(
                    Rect::new(15.0, 9.0, 14.0, 14.0),
                    7.0,
                    theme.accent.alpha(0.25),
                );
                p.rounded(Rect::new(17.0, 11.0, 10.0, 10.0), 5.0, theme.accent);
            }
            1 => {
                line(p, 22.0, 0.0, 32.0, l2);
                ring(p, 22.0, 16.0, l2);
            }
            2 => {
                line(p, 10.0, 0.0, 32.0, l1);
                line(p, 22.0, 0.0, 16.0, l2);
                ring(p, 10.0, 16.0, l1);
            }
            3 => {
                line(p, 10.0, 0.0, 32.0, l1);
                line(p, 34.0, 16.0, 32.0, l3);
                ring(p, 10.0, 16.0, l1);
            }
            4 => {
                line(p, 10.0, 0.0, 32.0, l1);
                line(p, 34.0, 0.0, 32.0, l3);
                ring(p, 34.0, 16.0, l3);
            }
            5 => {
                line(p, 10.0, 0.0, 32.0, l1);
                ring(p, 10.0, 16.0, l4);
            }
            _ => {
                line(p, 10.0, 0.0, 32.0, l1);
                ring(p, 10.0, 16.0, l1);
            }
        }
    });
}

fn pill(ui: &mut Ui<'_>, label: &str, bg: Color, fg: Color, bordered: bool) {
    let mut c = ui
        .container(Style::row())
        .px(4.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg);
    if bordered {
        c = c.border(1.0, fg);
    }
    c.children(|ui| {
        ui.text(label).mono().text_size(11.0).text_color(fg);
    });
}

fn ref_pill(ui: &mut Ui<'_>, label: &str, kind: RefKind) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let (bg, border, fg) = match kind {
        RefKind::Head => (theme.surface, theme.accent, theme.accent),
        RefKind::Remote => (theme.muted, theme.border, theme.muted_foreground),
        RefKind::Branch => (theme.muted, theme.border, theme.foreground),
        RefKind::Tag => (palette.diff_added_bg, palette.diff_added_bg, theme.success),
    };
    ui.container(Style::row())
        .px(4.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.text(label).mono().text_size(11.0).text_color(fg);
        });
}

fn avatar(ui: &mut Ui<'_>, initials: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .size(16.0, 16.0)
        .rounded(8.0)
        .bg(theme.secondary)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(initials)
                .text_size(9.0)
                .text_color(theme.foreground);
        });
}

fn inspector(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w(320.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            // Header.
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
                            ui.row().gap(4.0).items_center().children(|ui| {
                                components::dot(ui, Colour(theme.accent), 8.0);
                                ui.text("a94f2c1")
                                    .mono()
                                    .text_size(12.0)
                                    .text_color(theme.accent);
                            });
                            small_button(ui, "Copy SHA");
                        });
                    ui.text("Add PKCE token refresh for Codeberg OAuth")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text("Stores refresh tokens per-account in the OS keychain and retries expired requests once before prompting re-authentication.")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                    ui.row().gap(4.0).items_center().children(|ui| {
                        tag_pill(ui, "HEAD", theme::palette_for(&theme).accent_subtle, theme.accent, theme.accent);
                        tag_pill(ui, "feat/auth", theme.muted, theme.border, theme.foreground);
                    });
                });
            // Metadata.
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(4.0)
                .border(1.0, theme.border)
                .children(|ui| {
                    meta_row(ui, "Author", "Elena Vance <elena@acme.dev>", false);
                    meta_row(ui, "Date", "Dec 12, 2026 · 05:52", false);
                    meta_row(ui, "Parent", "3d81a04", true);
                });
            // Action grid.
            ui.container(Style::grid_cols(4).w_fill().p(8.0).gap(4.0).border(1.0, theme.border))
                .children(|ui| {
                    action_cell(ui, "Cherry-pick");
                    action_cell(ui, "Revert");
                    action_cell(ui, "Branch");
                    action_cell(ui, "Tag");
                });
            // Changed files.
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(4.0)
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            ui.text("Changed files (4)")
                                .font_semibold()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                            ui.row().gap(4.0).children(|ui| {
                                ui.text("+142")
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.success);
                                ui.text("−38")
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.danger);
                            });
                        });
                    changed_file(ui, "A", "src/auth/pkce.rs", "+84", theme.success, true);
                    changed_file(ui, "M", "src/auth/oauth.rs", "+41 −22", theme.muted_foreground, false);
                    changed_file(ui, "M", "src/providers/codeberg.rs", "+17 −4", theme.muted_foreground, false);
                    changed_file(ui, "D", "src/auth/legacy_pat.rs", "−12", theme.danger, false);
                });
        });
    let _ = palette;
}

fn small_button(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .px(4.0)
        .py(2.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.text(label)
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn tag_pill(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.container(Style::row())
        .px(4.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.text(label).mono().text_size(11.0).text_color(fg);
        });
}

fn meta_row(ui: &mut Ui<'_>, label: &str, value: &str, mono: bool) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(label)
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            let mut t = ui.text(value).text_size(11.0).text_color(if mono {
                theme
                    .muted_foreground
                    .mix(theme::palette_for(&theme).info, 0.8)
            } else {
                theme.foreground
            });
            if mono {
                t = t.mono();
            }
            let _ = t;
        });
}

fn action_cell(ui: &mut Ui<'_>, label: &str) {
    let theme = ui.theme();
    ui.container(Style::row())
        .h(28.0)
        .rounded(4.0)
        .bg(theme.muted)
        .border(1.0, theme.border)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(label)
                .text_size(11.0)
                .text_color(theme.foreground)
                .truncate();
        });
}

fn changed_file(
    ui: &mut Ui<'_>,
    status: &str,
    path: &str,
    counts: &str,
    count_colour: Color,
    selected: bool,
) {
    let theme = ui.theme();
    let (bg, border) = if selected {
        (theme.muted, theme.border)
    } else {
        (
            Color::hex(0x000000).alpha(0.0),
            Color::hex(0x000000).alpha(0.0),
        )
    };
    let status_colour = match status {
        "A" => theme.success,
        "M" => theme::palette_for(&theme).modified,
        "D" => theme.danger,
        _ => theme::palette_for(&theme).conflict,
    };
    ui.container(Style::row())
        .w_fill()
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(4.0).items_center().children(|ui| {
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

fn real_workspace(ui: &mut Ui<'_>, snapshot: &RepoSnapshot) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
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
                                ui.text("Commit graph")
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                if let Some(branch) = &snapshot.head_branch {
                                    ui.text(branch)
                                        .mono()
                                        .text_size(11.0)
                                        .text_color(theme.accent);
                                }
                                ui.text(&snapshot.head_oid)
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.text(format!("{} commits loaded", snapshot.graph.len()))
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                            });
                        ui.scroll().w_fill().h_fill().children(|ui| {
                            if snapshot.graph.is_empty() {
                                ui.container(Style::row()).p(16.0).children(|ui| {
                                    ui.text("No commits yet.")
                                        .text_size(12.0)
                                        .text_color(theme.muted_foreground);
                                });
                            }
                            for commit in &snapshot.graph {
                                let lane = palette
                                    .lanes
                                    .get(commit.lane)
                                    .copied()
                                    .unwrap_or(theme.accent);
                                ui.row()
                                    .w_fill()
                                    .h(28.0)
                                    .px(12.0)
                                    .gap(8.0)
                                    .items_center()
                                    .border(1.0, theme.border)
                                    .children(|ui| {
                                        components::dot(ui, Colour(lane), 8.0);
                                        ui.text(&commit.commit.short_id)
                                            .mono()
                                            .text_size(11.0)
                                            .text_color(theme.accent);
                                        ui.text(&commit.commit.summary)
                                            .text_size(12.0)
                                            .text_color(theme.foreground);
                                        ui.text(&commit.commit.author)
                                            .text_size(11.0)
                                            .text_color(theme.muted_foreground);
                                        if !commit.commit.refs.is_empty() {
                                            ui.text(commit.commit.refs.join(" "))
                                                .mono()
                                                .text_size(11.0)
                                                .text_color(theme.muted_foreground);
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
                        ui.text("Inspector")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(theme.foreground);
                        ui.text(format!("{} changed file(s)", snapshot.status.len()))
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        ui.text(format!("{} branch(es)", snapshot.branches.len()))
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        ui.text(format!("{} tag(s)", snapshot.tags.len()))
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        ui.text(format!("{} stash entr(y/ies)", snapshot.stash.len()))
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                        ui.text(snapshot.path.display().to_string())
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
            });
            shell::terminal_handle(ui);
        });
    });
}
