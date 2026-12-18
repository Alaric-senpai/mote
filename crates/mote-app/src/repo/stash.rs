// SPDX-License-Identifier: GPL-3.0-or-later

//! Stash and saved patch manager with diff preview.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::components::{self, Colour};
use crate::theme;

/// The stash and patch manager screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        sidebar(ui);
        ui.column().w_fill().h_fill().children(|ui| {
            toolbar(ui);
            ui.container(Style::grid_cols(12).w_fill().h_fill().gap(0.0))
                .children(|ui| {
                    list_panel(ui);
                    detail_panel(ui);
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
                            ui.text("Filter stashes, patches…")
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
                            nav_section(ui, "Tags", "14", false);
                            nav_section(ui, "Stashes & Patches", "5", true);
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
                        ui.text("Stash working tree")
                            .font_semibold()
                            .text_size(12.0)
                            .text_color(palette.on_accent);
                    });
                outline(
                    ui,
                    "Apply .patch file…",
                    theme.muted,
                    theme.border,
                    theme.foreground,
                );
            });
            ui.text("3 stashes · 2 saved patches")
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
    ui.column()
        .col_span(5)
        .h_fill()
        .p(12.0)
        .gap(12.0)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.column().w_fill().gap(4.0).children(|ui| {
                ui.container(Style::row()).px(8.0).py(4.0).children(|ui| {
                    ui.text("Git stashes (3)")
                        .font_semibold()
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
                stash_card(
                    ui,
                    "stash@{0}",
                    "28m ago",
                    "WIP on feat/auth: PKCE state cache experiment",
                    "3 files · +64 −12",
                    true,
                );
                stash_card(
                    ui,
                    "stash@{1}",
                    "Yesterday",
                    "On main: temporary TLS 1.3 cipher suite test",
                    "1 file · +18 −4",
                    false,
                );
                stash_card(
                    ui,
                    "stash@{2}",
                    "3d ago",
                    "On fix/rate-limit: redis sliding window draft",
                    "2 files · +42 −19",
                    false,
                );
            });
            ui.column()
                .w_fill()
                .gap(4.0)
                .pt(12.0)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.container(Style::row()).px(8.0).py(4.0).children(|ui| {
                        ui.text("Saved patches (2)")
                            .font_semibold()
                            .text_size(11.0)
                            .text_color(theme.muted_foreground);
                    });
                    patch_card(ui, "0001-ntfs-lock-normalization.patch", "1 file · +24 −6");
                    patch_card(ui, "0002-codeberg-pkce-refresh.patch", "4 files · +84 −12");
                });
        });
}

fn stash_card(ui: &mut Ui<'_>, name: &str, age: &str, title: &str, meta: &str, selected: bool) {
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
                        ui.text(name)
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
            if selected {
                ui.text(title)
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(theme.foreground);
            } else {
                ui.text(title).text_size(12.0).text_color(theme.foreground);
            }
            ui.text(meta)
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn patch_card(ui: &mut Ui<'_>, name: &str, meta: &str) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .p(8.0)
        .rounded(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.column().gap(2.0).children(|ui| {
                ui.text(name)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.foreground);
                ui.text(meta)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
            ui.text("Patch").text_size(11.0).text_color(palette.info);
        });
}

fn detail_panel(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column().col_span(7).h_fill().bg(theme.background).children(|ui| {
        ui.row().w_fill().p(12.0).bg(theme.surface).border(1.0, theme.border).items_center().justify_between().children(|ui| {
            ui.column().gap(4.0).children(|ui| {
                ui.row().gap(4.0).items_center().children(|ui| {
                    ui.text("stash@{0}").mono().text_size(11.0).text_color(theme.accent);
                    ui.text("base a94f2c1").text_size(11.0).text_color(theme.muted_foreground);
                });
                ui.text("WIP on feat/auth: PKCE state cache experiment").font_semibold().text_size(13.0).text_color(theme.foreground);
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                outline(ui, "Drop", palette.diff_removed_bg, theme.border, theme.danger);
                outline(ui, "Export .patch", theme.muted, theme.border, theme.foreground);
                outline(ui, "Pop", theme.muted, theme.border, theme.foreground);
                ui.container(Style::row()).h(28.0).px(12.0).rounded(4.0).bg(theme.accent).items_center().children(|ui| {
                    ui.text("Apply stash").font_semibold().text_size(12.0).text_color(palette.on_accent);
                });
            });
        });
        ui.row().w_fill().px(12.0).py(8.0).gap(4.0).bg(theme.surface).border(1.0, theme.border).items_center().children(|ui| {
            chip(ui, "src/auth/state_cache.rs (+48 −4)", palette.accent_subtle, theme.accent, theme.accent);
            chip(ui, "src/auth/pkce.rs (+16 −8)", theme.muted, theme.border, theme.muted_foreground);
        });
        ui.column().w_fill().h_fill().p(12.0).gap(2.0).children(|ui| {
            ui.container(Style::row()).w_fill().px(8.0).py(4.0).rounded(4.0).bg(theme.muted).children(|ui| {
                ui.text("@@ -24,9 +24,14 @@ impl StateCache {").mono().text_size(11.0).text_color(palette.info);
            });
            diff_line(ui, "pub fn insert(&mut self, state: String, verifier: String) {", theme.background, theme.muted_foreground);
            diff_line(ui, "-        self.entries.insert(state, verifier);", palette.diff_removed_bg, theme.danger);
            diff_line(ui, "+        let expires_at = Instant::now() + Duration::from_secs(300);", palette.diff_added_bg, theme.success);
            diff_line(ui, "+        self.entries.insert(state, CachedEntry { verifier, expires_at });", palette.diff_added_bg, theme.success);
            diff_line(ui, "+        self.evict_expired();", palette.diff_added_bg, theme.success);
            diff_line(ui, "}", theme.background, theme.muted_foreground);
            diff_line(ui, "", theme.background, theme.muted_foreground);
            diff_line(ui, "+    fn evict_expired(&mut self) {", palette.diff_added_bg, theme.success);
            diff_line(ui, "+        let now = Instant::now();", palette.diff_added_bg, theme.success);
            diff_line(ui, "+        self.entries.retain(|_, v| v.expires_at > now);", palette.diff_added_bg, theme.success);
            diff_line(ui, "+    }", palette.diff_added_bg, theme.success);
            diff_line(ui, "}", theme.background, theme.muted_foreground);
        });
    });
}

fn chip(ui: &mut Ui<'_>, label: &str, bg: Color, border: Color, fg: Color) {
    ui.container(Style::row())
        .px(8.0)
        .py(2.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, border)
        .children(|ui| {
            ui.text(label).mono().text_size(11.0).text_color(fg);
        });
}

fn diff_line(ui: &mut Ui<'_>, text: &str, bg: Color, fg: Color) {
    ui.container(Style::row())
        .w_fill()
        .px(8.0)
        .py(2.0)
        .bg(bg)
        .children(|ui| {
            ui.text(text).mono().text_size(11.0).text_color(fg);
        });
}

/// The stash manager, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let stash = snapshot.stash.clone();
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
                    ui.text("Stashes")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    if ui.button("Stash changes").small().primary().clicked() {
                        app.dispatch_action(crate::worker::RepoAction::StashSave(
                            "WIP from Mote".to_owned(),
                        ));
                    }
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    if stash.is_empty() {
                        ui.text("No stashes.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                    for entry in &stash {
                        let index = entry.index;
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(format!("stash@{{{index}}}"))
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.text(entry.message.clone())
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.text(entry.oid.chars().take(7).collect::<String>())
                                    .mono()
                                    .text_size(11.0)
                                    .text_color(theme.muted_foreground);
                                ui.spacer();
                                if ui.button("Apply").small().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::StashApply(
                                        index,
                                    ));
                                }
                                if ui.button("Pop").small().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::StashPop(index));
                                }
                                if ui.button("Drop").small().danger().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::StashDrop(
                                        index,
                                    ));
                                }
                            });
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
