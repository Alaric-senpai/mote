// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared chrome for repository screens: title bar, rail, refs sidebar,
//! terminal handle and status bar.

use cpui::{Color, IconName, Rect, Style, Ui};

use crate::components::{self, Colour};
use crate::theme;

/// A one-pixel horizontal rule spanning the available width.
pub fn hline(ui: &mut Ui<'_>) {
    let border = ui.theme().border;
    ui.container(Style::row()).w_fill().h(1.0).bg(border);
}

/// A one-pixel vertical rule of the requested height.
pub fn vline(ui: &mut Ui<'_>, height: f32) {
    let border = ui.theme().border;
    ui.container(Style::row()).w(1.0).h(height).bg(border);
}

/// The 36px repository title bar with open tabs and the global search.
pub fn title_bar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(36.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(12.0).items_center().children(|ui| {
                ui.row().gap(8.0).items_center().children(|ui| {
                    components::dot(ui, Colour(theme.accent), 10.0);
                    ui.text("Mote")
                        .font_semibold()
                        .text_size(14.0)
                        .text_color(theme.foreground);
                });
                vline(ui, 16.0);
                let _ = ui.button("Client work").small();
                ui.row().gap(4.0).items_center().children(|ui| {
                    // Active tab: api-gateway.
                    ui.container(Style::row())
                        .h(24.0)
                        .px(8.0)
                        .gap(4.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border_strong)
                        .items_center()
                        .children(|ui| {
                            components::dot(ui, Colour(theme.accent), 6.0);
                            ui.text("api-gateway")
                                .text_size(12.0)
                                .text_color(theme.foreground);
                            ui.text("×")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                        });
                    // Inactive tab: docs-site.
                    ui.container(Style::row())
                        .h(24.0)
                        .px(8.0)
                        .gap(4.0)
                        .rounded(4.0)
                        .bg(theme.surface)
                        .border(1.0, theme.border)
                        .items_center()
                        .children(|ui| {
                            ui.text("docs-site")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                            ui.text("×")
                                .text_size(12.0)
                                .text_color(theme.muted_foreground);
                        });
                    ui.container(Style::row())
                        .size(24.0, 24.0)
                        .rounded(4.0)
                        .bg(theme.muted)
                        .border(1.0, theme.border)
                        .items_center()
                        .justify_center()
                        .children(|ui| {
                            ui.icon(IconName::Plus)
                                .size(12.0)
                                .text_color(theme.muted_foreground);
                        });
                });
            });
            // Command search.
            ui.container(Style::row())
                .w(340.0)
                .h(24.0)
                .px(8.0)
                .rounded(4.0)
                .bg(theme.muted)
                .border(1.0, theme.border)
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text("Search or run a command…")
                        .text_size(12.0)
                        .text_color(theme.muted_foreground);
                    ui.container(Style::row())
                        .px(4.0)
                        .py(1.0)
                        .rounded(4.0)
                        .bg(theme.surface)
                        .border(1.0, theme.border)
                        .children(|ui| {
                            ui.text("Ctrl+K")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        });
                });
            ui.row().gap(12.0).items_center().children(|ui| {
                ui.row().gap(8.0).items_center().children(|ui| {
                    avatar_circle(ui, "EV", theme.secondary, theme.foreground, true);
                    avatar_circle(ui, "AC", theme.muted, theme.foreground, true);
                    avatar_circle(ui, "EO", theme.secondary, theme.accent, true);
                    components::dot(ui, Colour(theme.success), 8.0);
                });
                vline(ui, 16.0);
                let t = ui.theme();
                ui.row().gap(2.0).items_center().children(|ui| {
                    window_button(ui, IconName::Minus, t.muted_foreground);
                    window_button(ui, IconName::WindowMaximize, t.muted_foreground);
                    window_button(ui, IconName::Close, t.muted_foreground);
                });
            });
        });
}

fn avatar_circle(ui: &mut Ui<'_>, initials: &str, bg: Color, fg: Color, overlap: bool) {
    let theme = ui.theme();
    let mut row = ui.container(Style::row()).items_center();
    if overlap {
        row = row.ml(-6.0);
    }
    row.w(24.0)
        .h(24.0)
        .rounded(12.0)
        .border(1.0, theme.background)
        .bg(bg)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.text(initials)
                .text_size(11.0)
                .font_semibold()
                .text_color(fg);
        });
}

fn window_button(ui: &mut Ui<'_>, icon: IconName, colour: Color) {
    ui.container(Style::row())
        .size(24.0, 24.0)
        .rounded(4.0)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.icon(icon).size(14.0).text_color(colour);
        });
}

/// The 48px primary navigation rail, with Repositories active.
pub fn rail(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    ui.column()
        .w(48.0)
        .h_fill()
        .py(12.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.column().gap(8.0).items_center().children(|ui| {
                rail_icon(ui, IconName::Home, theme.muted_foreground, false);
                rail_icon(ui, IconName::Folder, theme.accent, true);
                // Workspaces grid glyph.
                ui.container(Style::row())
                    .size(32.0, 32.0)
                    .rounded(6.0)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        components::grid_icon(ui, theme.muted_foreground);
                    });
                // Inbox with unread dot.
                ui.container(Style::row())
                    .size(32.0, 32.0)
                    .rounded(6.0)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        ui.icon(IconName::Inbox)
                            .size(20.0)
                            .text_color(theme.muted_foreground);
                    });
                // Terminal glyph.
                ui.container(Style::row())
                    .size(32.0, 32.0)
                    .rounded(6.0)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        components::terminal_icon(ui, theme.muted_foreground);
                    });
            });
            ui.column().gap(8.0).items_center().children(|ui| {
                rail_icon(ui, IconName::Users, theme.muted_foreground, false);
                rail_icon(ui, IconName::Gear, theme.muted_foreground, false);
            });
        });
}

fn rail_icon(ui: &mut Ui<'_>, icon: IconName, colour: Color, active: bool) {
    let theme = ui.theme();
    let (bg, border) = if active {
        (theme::palette_for(&theme).accent_subtle, theme.accent)
    } else {
        (theme.surface, theme.surface)
    };
    ui.container(Style::row())
        .size(32.0, 32.0)
        .rounded(6.0)
        .bg(bg)
        .border(1.0, border)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.icon(icon).size(20.0).text_color(colour);
        });
}

/// The 260px refs sidebar used by the workspace and most repository screens.
pub fn refs_sidebar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.column()
        .w(260.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            // Repo identity header.
            ui.column()
                .w_fill()
                .p(12.0)
                .gap(4.0)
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
                                .px(4.0)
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
                            ui.text("Filter branches, tags, PRs…")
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
                    section_header(ui, "Local branches", "3");
                    nav_row(
                        ui,
                        false,
                        |ui| {
                            components::dot(ui, Colour(theme.accent), 8.0);
                            ui.text("feat/auth")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.accent);
                        },
                        Some(("↑2", palette.info)),
                        true,
                        true,
                    );

                    nav_row(
                        ui,
                        false,
                        |ui| {
                            ui.text("main")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                        },
                        Some(("↓1", theme.muted_foreground)),
                        false,
                        false,
                    );
                    nav_row(
                        ui,
                        false,
                        |ui| {
                            ui.text("fix/rate-limit")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        },
                        None,
                        false,
                        false,
                    );

                    section_header(ui, "Remotes (origin)", "2");
                    nav_row(
                        ui,
                        false,
                        |ui| {
                            components::dot(ui, Colour(palette.lanes[0]), 8.0);
                            ui.text("origin/main")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        },
                        None,
                        false,
                        false,
                    );
                    nav_row(
                        ui,
                        false,
                        |ui| {
                            components::dot(ui, Colour(palette.lanes[1]), 8.0);
                            ui.text("origin/feat/auth")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        },
                        None,
                        false,
                        false,
                    );

                    section_header(ui, "Worktrees", "2");
                    nav_row(
                        ui,
                        false,
                        |ui| {
                            ui.text("../api-gateway-auth")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.foreground);
                        },
                        Some(("3", palette.modified)),
                        false,
                        false,
                    );
                    nav_row(
                        ui,
                        false,
                        |ui| {
                            ui.text("../api-gateway-hotfix")
                                .mono()
                                .text_size(11.0)
                                .text_color(theme.muted_foreground);
                        },
                        None,
                        false,
                        false,
                    );

                    hline(ui);
                    simple_section_row(ui, "Tags", "14", false);
                    simple_section_row(ui, "Stashes", "1", false);
                    simple_section_row(ui, "Submodules", "1", false);
                    simple_section_row(ui, "Pull requests", "3", true);
                    simple_section_row(ui, "Issues", "5", false);
                });
        });
}

fn section_header(ui: &mut Ui<'_>, label: &str, count: &str) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .px(8.0)
        .py(4.0)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(label)
                .text_size(11.0)
                .font_semibold()
                .text_color(theme.muted_foreground);
            ui.text(count)
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

fn nav_row(
    ui: &mut Ui<'_>,
    selected: bool,
    content: impl FnOnce(&mut Ui<'_>),
    trailing: Option<(&str, Color)>,
    _is_branch: bool,
    active: bool,
) {
    let theme = ui.theme();
    let (bg, fg) = if active {
        (theme::palette_for(&theme).accent_subtle, theme.foreground)
    } else {
        (Color::hex(0x000000).alpha(0.0), theme.foreground)
    };
    let _ = selected;
    ui.container(Style::row())
        .w_fill()
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .bg(bg)
        .border(1.0, bg)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(content);
            if let Some((label, colour)) = trailing {
                ui.text(label).mono().text_size(11.0).text_color(colour);
            }
        });
    let _ = fg;
}

fn simple_section_row(ui: &mut Ui<'_>, label: &str, count: &str, accent_badge: bool) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.container(Style::row())
        .w_fill()
        .h(28.0)
        .px(8.0)
        .rounded(4.0)
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.text(label)
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            if accent_badge {
                ui.container(Style::row())
                    .px(4.0)
                    .rounded(4.0)
                    .bg(palette.accent_subtle)
                    .children(|ui| {
                        ui.text(count)
                            .mono()
                            .text_size(11.0)
                            .text_color(theme.accent);
                    });
            } else {
                ui.text(count)
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
        });
}

/// The collapsed terminal dock handle along the bottom of the main column.
pub fn terminal_handle(ui: &mut Ui<'_>) {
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
            ui.text("Terminal — 2 sessions")
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            ui.text("Ctrl+`")
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
        });
}

/// The 24px status bar shared by repository screens.
pub fn status_bar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    ui.row()
        .w_fill()
        .h(24.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(12.0).items_center().children(|ui| {
                ui.row().gap(4.0).items_center().children(|ui| {
                    components::dot(ui, Colour(theme.success), 6.0);
                    ui.text("Online").text_size(11.0).text_color(theme.success);
                });
                ui.row().gap(6.0).items_center().children(|ui| {
                    ui.canvas(12.0, 12.0).paint(move |p| {
                        p.rounded(
                            Rect::new(0.0, 0.0, 12.0, 12.0),
                            6.0,
                            Color::hex(0x000000).alpha(0.0),
                        );
                        p.rounded(Rect::new(0.0, 0.0, 12.0, 12.0), 6.0, theme.border);
                        p.rounded(Rect::new(5.0, 1.0, 3.0, 3.0), 1.5, theme.accent);
                    });
                    ui.text("Fetching 4 repos…")
                        .text_size(11.0)
                        .text_color(theme.foreground);
                });
            });
            ui.row().gap(12.0).items_center().children(|ui| {
                ui.row().gap(4.0).items_center().children(|ui| {
                    ui.text("Active:")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("· GitHub")
                        .text_size(11.0)
                        .text_color(theme.muted_foreground);
                    ui.text("@acme-corp")
                        .text_size(11.0)
                        .text_color(theme.foreground);
                });
                ui.row().gap(4.0).items_center().children(|ui| {
                    ui.text("v0.9.4")
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    components::dot(ui, Colour(theme.accent), 6.0);
                });
            });
        });
    let _ = palette;
}

/// The standard repository frame: title bar, rail + supplied content, and
/// status bar.
pub fn frame(ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .h_fill()
        .bg(theme.background)
        .children(|ui| {
            title_bar(ui);
            ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                rail(ui);
                content(ui);
            });
            status_bar(ui);
        });
}
