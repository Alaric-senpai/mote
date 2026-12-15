// SPDX-License-Identifier: GPL-3.0-or-later

//! Catalogue of the canonical context menus with shortcuts and submenus.

use cpui::{Color, Style, Ui};

use super::shell;
use crate::theme;

/// The context menus catalogue screen.
fn fixture_render(ui: &mut Ui<'_>) {
    shell::frame(ui, |ui| {
        ui.column()
            .w_fill()
            .h_fill()
            .min_w(0.0)
            .p(16.0)
            .gap(16.0)
            .children(|ui| {
                let theme = ui.theme();
                ui.column().gap(4.0).children(|ui| {
                    ui.text("Context Menus · Shortcuts, Submenus & Destructive Items")
                        .font_semibold()
                        .text_size(18.0)
                        .text_color(theme.foreground);
                    ui.text("7 canonical menus")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                    ui.text("Left Rail")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                });
                ui.container(Style::grid_cols(12).w_fill().gap(16.0))
                    .children(|ui| {
                        menu_card(
                            ui,
                            4,
                            "1 · Commit menu",
                            &[
                                ("Checkout commit", "C", false, false),
                                ("Create branch here", "B", false, false),
                                ("Create tag here", "T", false, false),
                                ("Cherry-pick", "P", false, false),
                                ("Revert", "", false, false),
                                ("Reset", "▸", false, false),
                                ("Amend (Not HEAD)", "", true, false),
                                ("Copy hash", "Ctrl+C", false, false),
                                ("Copy message", "", false, false),
                                ("Open in browser", "", false, false),
                            ],
                        );
                        submenu_card(ui);
                        menu_card(
                            ui,
                            4,
                            "2 · Branch menu",
                            &[
                                ("Checkout", "Enter", false, false),
                                ("Merge into current", "", false, false),
                                ("Rebase current onto this", "", false, false),
                                ("Compare", "", false, false),
                                ("Push", "Ctrl+P", false, false),
                                ("Pull", "", false, false),
                                ("Set upstream", "", false, false),
                                ("Rename", "F2", false, false),
                                ("Create PR", "", false, false),
                                ("Copy name", "", false, false),
                                ("Delete branch", "Del", false, true),
                            ],
                        );
                        menu_card(
                            ui,
                            4,
                            "3 · File menu",
                            &[
                                ("Stage file", "S", false, false),
                                ("Unstage (Not staged)", "", true, false),
                                ("Discard changes", "", false, false),
                                ("Open in editor", "E", false, false),
                                ("Show in folder", "", false, false),
                                ("File history", "", false, false),
                                ("Blame", "", false, false),
                                ("Add to .gitignore", "▸", false, false),
                                ("Copy path", "", false, false),
                            ],
                        );
                        menu_card(
                            ui,
                            4,
                            "4 · Hunk & line menu",
                            &[
                                ("Stage hunk", "Space", false, false),
                                ("Unstage hunk", "", false, false),
                                ("Discard hunk", "", false, false),
                                ("Stage selected lines", "", false, false),
                                ("Copy", "Ctrl+C", false, false),
                            ],
                        );
                        menu_card(
                            ui,
                            4,
                            "5 · Repo tab menu",
                            &[
                                ("Close", "Ctrl+W", false, false),
                                ("Close others", "", false, false),
                                ("Open in terminal", "", false, false),
                                ("Reveal in file manager", "", false, false),
                                ("Copy path", "", false, false),
                                ("Add to workspace", "", false, false),
                            ],
                        );
                        menu_card(
                            ui,
                            4,
                            "6 · Workspace card menu",
                            &[
                                ("Open all repositories", "", false, false),
                                ("Edit workspace", "", false, false),
                                ("Duplicate", "", false, false),
                                ("Delete workspace", "", false, true),
                            ],
                        );
                        menu_card(
                            ui,
                            4,
                            "7a · Stash menu",
                            &[
                                ("Apply stash", "", false, false),
                                ("Pop stash", "", false, false),
                                ("Drop stash", "", false, true),
                            ],
                        );
                        menu_card(
                            ui,
                            4,
                            "7b · Tag menu",
                            &[
                                ("Push tag to origin", "", false, false),
                                ("Delete tag", "", false, true),
                            ],
                        );
                    });
            });
    });
}

fn menu_card(ui: &mut Ui<'_>, span: u32, title: &str, items: &[(&str, &str, bool, bool)]) {
    let theme = ui.theme();
    ui.column()
        .col_span(span)
        .rounded(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.container(Style::row())
                .w_fill()
                .h(32.0)
                .px(12.0)
                .items_center()
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text(title)
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                });
            ui.column().p(4.0).gap(2.0).children(|ui| {
                for (label, shortcut, disabled, danger) in items.iter().copied() {
                    menu_item(ui, label, shortcut, disabled, danger);
                }
            });
        });
}

fn submenu_card(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .col_span(4)
        .rounded(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.container(Style::row())
                .w_fill()
                .h(32.0)
                .px(12.0)
                .items_center()
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.text("Submenu open")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.accent);
                });
            ui.column().p(4.0).gap(2.0).children(|ui| {
                for label in ["Soft (keep staged)", "Mixed (unstage)", "Hard (discard)"] {
                    ui.container(Style::row())
                        .w_fill()
                        .h(28.0)
                        .px(8.0)
                        .rounded(4.0)
                        .bg(if label.contains("Hard") {
                            palette.diff_removed_bg
                        } else {
                            Color::hex(0x000000).alpha(0.0)
                        })
                        .items_center()
                        .children(|ui| {
                            ui.text(label)
                                .text_size(12.0)
                                .text_color(if label.contains("Hard") {
                                    theme.danger
                                } else {
                                    theme.foreground
                                });
                        });
                }
            });
        });
}

fn menu_item(ui: &mut Ui<'_>, label: &str, shortcut: &str, disabled: bool, danger: bool) {
    let theme = ui.theme();
    let fg = if disabled {
        theme.muted_foreground
    } else if danger {
        theme.danger
    } else {
        theme.foreground
    };
    ui.row()
        .w_fill()
        .h(28.0)
        .px(8.0)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(label).text_size(12.0).text_color(fg);
            if !shortcut.is_empty() {
                ui.text(shortcut)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
        });
}

/// Repository actions menu, wired to the loaded repository when available.
pub fn render(ui: &mut Ui<'_>, app: &mut crate::MoteApp) {
    let Some(snapshot) = app.repo_snapshot.clone() else {
        fixture_render(ui);
        return;
    };
    let theme = ui.theme();
    let branches = snapshot.branches.clone();
    let graph = snapshot.graph.clone();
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
                    ui.text("Repository Actions")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                    ui.text("Actions operate on the loaded repository.")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                });
            ui.column()
                .w_fill()
                .h_fill()
                .p(12.0)
                .gap(6.0)
                .children(|ui| {
                    ui.text("Branch")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    for branch in &branches {
                        if branch.is_remote {
                            continue;
                        }
                        let name = branch.name.clone();
                        let target = branch.target.clone();
                        let is_head = branch.is_head;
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
                                ui.spacer();
                                if !is_head && ui.button("Checkout").small().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::CheckoutBranch(
                                        name.clone(),
                                    ));
                                }
                                if !is_head && ui.button("Merge").small().primary().clicked() {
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
                    ui.text("Commit")
                        .font_semibold()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    for item in graph.iter().take(5) {
                        let oid = item.commit.oid.clone();
                        ui.row()
                            .w_fill()
                            .h(36.0)
                            .px(8.0)
                            .gap(8.0)
                            .rounded(4.0)
                            .border(1.0, theme.border)
                            .items_center()
                            .children(|ui| {
                                ui.text(item.commit.short_id.clone())
                                    .mono()
                                    .font_semibold()
                                    .text_size(12.0)
                                    .text_color(theme.accent);
                                ui.text(item.commit.summary.clone())
                                    .text_size(12.0)
                                    .text_color(theme.foreground);
                                ui.spacer();
                                if ui.button("Revert").small().clicked() {
                                    app.dispatch_action(crate::worker::RepoAction::RevertCommit(
                                        oid.clone(),
                                    ));
                                }
                            });
                    }
                    if graph.is_empty() {
                        ui.text("No commits.")
                            .text_size(12.0)
                            .text_color(theme.muted_foreground);
                    }
                });
            shell::terminal_handle(ui);
        });
    });
}
