// SPDX-License-Identifier: GPL-3.0-or-later

//! The cross-repository search results screen with facets, grouped results and
//! a result preview panel.

use std::collections::BTreeMap;

use cpui::{IconName, Style, Ui};
use mote_workspace::{SearchHit, SearchKind};

use crate::app::{MoteApp, Screen};
use crate::components;
use crate::theme;

const TABS: &[(&str, u8)] = &[
    ("All", 0),
    ("Commits", 1),
    ("Files", 2),
    ("Branches", 3),
    ("Repositories", 4),
];

fn kind_filter(kind: &SearchKind) -> u8 {
    match kind {
        SearchKind::Commit => 1,
        SearchKind::File => 2,
        SearchKind::Branch => 3,
        SearchKind::Repository => 4,
    }
}

fn kind_label(kind: &SearchKind) -> &'static str {
    match kind {
        SearchKind::Repository => "Repository",
        SearchKind::Branch => "Branch",
        SearchKind::Commit => "Commit",
        SearchKind::File => "File",
    }
}

fn visible_indices(app: &MoteApp, hits: &[SearchHit]) -> Vec<usize> {
    hits.iter()
        .enumerate()
        .filter(|(_, hit)| app.search_filter == 0 || kind_filter(&hit.kind) == app.search_filter)
        .map(|(index, _)| index)
        .collect()
}

/// Renders the screen.
pub fn view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    ui.row().w_fill().h_fill().items_stretch().children(|ui| {
        facets(ui, app);
        results(ui, app);
        preview(ui, app);
    });
}

fn facets(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let hits = app.search_results.as_deref().unwrap_or(&[]);
    let mut by_repo: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
    for hit in hits {
        *by_repo.entry(hit.repo_name.as_str()).or_default() += 1;
        *by_kind.entry(kind_label(&hit.kind)).or_default() += 1;
    }
    ui.container(Style::column())
        .w(220.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(12.0)
        .gap(14.0)
        .children(|ui| {
            if hits.is_empty() {
                ui.text("Facets appear after a search.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            let repo_rows: Vec<(String, usize)> = by_repo
                .iter()
                .map(|(label, count)| ((*label).to_owned(), *count))
                .collect();
            facet_group(ui, "By repository", &repo_rows);
            let kind_rows: Vec<(String, usize)> = by_kind
                .iter()
                .map(|(label, count)| ((*label).to_owned(), *count))
                .collect();
            facet_group(ui, "By kind", &kind_rows);
            // Phase 6 (Providers and collaboration): add author facets once
            // commit metadata is included in the workspace search index.
            facet_group(ui, "By author", &[]);
        });
}

fn facet_group(ui: &mut Ui<'_>, title: &str, rows: &[(String, usize)]) {
    let theme = ui.theme();
    ui.column().w_fill().gap(4.0).children(|ui| {
        ui.text(title)
            .font_semibold()
            .text_size(10.0)
            .text_color(theme.muted_foreground);
        if rows.is_empty() {
            ui.text("No data yet")
                .text_size(10.5)
                .text_color(theme.muted_foreground);
        }
        for (label, count) in rows {
            ui.row()
                .w_fill()
                .h(24.0)
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text(label).text_size(11.0).text_color(theme.foreground);
                    ui.text(count.to_string())
                        .mono()
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                });
        }
    });
}

fn results(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let hits = app.search_results.clone().unwrap_or_default();
    let visible = visible_indices(app, &hits);
    let repo_count = app
        .search_results
        .as_ref()
        .map(|hits| {
            let mut names: Vec<&str> = hits.iter().map(|hit| hit.repo_name.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            names.len()
        })
        .unwrap_or(0);
    let scope_count = if app.selected_repositories.is_empty() {
        app.workspace_paths.len()
    } else {
        app.selected_repositories.len()
    };
    ui.scroll().w_fill().h_fill().children(|ui| {
        ui.column().w_fill().p(14.0).gap(10.0).children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text(format!(
                        "Scope: {} repositories ({scope_count})",
                        if app.selected_repositories.is_empty() {
                            "All"
                        } else {
                            "Selected"
                        }
                    ))
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                    ui.row().gap(6.0).items_center().children(|ui| {
                        components::shortcut_hint(ui, "Ctrl+Shift+F");
                        components::mono_pill(ui, &app.workspace_name);
                    });
                });
            ui.row().w_fill().gap(14.0).items_center().children(|ui| {
                for (label, filter) in TABS {
                    let active = app.search_filter == *filter;
                    let count = hits
                        .iter()
                        .filter(|hit| *filter == 0 || kind_filter(&hit.kind) == *filter)
                        .count();
                    let (_, response) =
                        ui.row()
                            .gap(4.0)
                            .items_center()
                            .children_with_response(|ui| {
                                ui.text(*label).font_medium().text_size(11.0).text_color(
                                    if active {
                                        theme.accent
                                    } else {
                                        theme.muted_foreground
                                    },
                                );
                                ui.text(count.to_string()).mono().text_size(9.5).text_color(
                                    if active {
                                        theme.accent
                                    } else {
                                        theme.muted_foreground
                                    },
                                );
                            });
                    if response.clicked() {
                        app.search_filter = *filter;
                    }
                }
            });
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            ui.row().w_fill().gap(6.0).items_center().children(|ui| {
                for chip in [
                    format!("Repos: {scope_count} ▾"),
                    format!(
                        "Query: {}",
                        if app.search_query.trim().is_empty() {
                            "—"
                        } else {
                            app.search_query.trim()
                        }
                    ),
                    format!("Matches: {}", hits.len()),
                ] {
                    ui.container(Style::row())
                        .rounded(12.0)
                        .border(1.0, theme.border)
                        .px(8.0)
                        .py(2.0)
                        .children(|ui| {
                            ui.text(chip)
                                .text_size(10.0)
                                .text_color(theme.muted_foreground);
                        });
                }
            });
            ui.row()
                .w_fill()
                .h(34.0)
                .px(10.0)
                .gap(8.0)
                .items_center()
                .rounded(8.0)
                .bg(theme.surface)
                .border(1.0, theme.border)
                .children(|ui| {
                    ui.icon(IconName::Search)
                        .size(13.0)
                        .text_color(theme.muted_foreground);
                    ui.text_input(&mut app.search_query)
                        .placeholder("Search repositories, branches, commits and files");
                    if ui.button("Search").small().primary().clicked() {
                        app.run_search();
                    }
                });
            if let Some(error) = &app.search_error {
                ui.text(error).text_size(11.0).text_color(theme.danger);
            }
            if app.search_rx.is_some() {
                ui.text("Searching repositories…")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            if hits.is_empty() && app.search_rx.is_none() {
                let empty = if app.search_query.trim().is_empty() {
                    "Type a query to search across every repository in the workspace."
                } else {
                    "No matches in the searched repositories."
                };
                ui.text(empty)
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            let mut open_path = None;
            let mut select_hit = None;
            let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
            for &index in &visible {
                let hit = &hits[index];
                if let Some((_, indices)) =
                    groups.iter_mut().find(|(name, _)| name == &hit.repo_name)
                {
                    indices.push(index);
                } else {
                    groups.push((hit.repo_name.clone(), vec![index]));
                }
            }
            for (repo_name, indices) in groups {
                ui.column()
                    .w_fill()
                    .rounded(8.0)
                    .bg(theme.surface)
                    .border(1.0, theme.border)
                    .p(10.0)
                    .gap(8.0)
                    .children(|ui| {
                        ui.row().gap(8.0).items_center().children(|ui| {
                            ui.text(&repo_name)
                                .font_semibold()
                                .text_size(12.0)
                                .text_color(theme.foreground);
                            ui.text(format!("{} matches", indices.len()))
                                .text_size(10.0)
                                .text_color(theme.muted_foreground);
                        });
                        for index in indices {
                            let hit = &hits[index];
                            let selected = app.search_selected == Some(index);
                            let (_, response) = ui
                                .container(Style::column())
                                .w_fill()
                                .rounded(6.0)
                                .bg(if selected {
                                    theme.accent.alpha(0.08)
                                } else {
                                    theme.background
                                })
                                .border(1.0, if selected { theme.accent } else { theme.border })
                                .p(8.0)
                                .gap(4.0)
                                .children_with_response(|ui| {
                                    ui.row().w_fill().items_center().justify_between().children(
                                        |ui| {
                                            ui.row().gap(8.0).items_center().children(|ui| {
                                                components::mono_pill(ui, kind_label(&hit.kind));
                                                ui.text(&hit.text)
                                                    .mono()
                                                    .text_size(11.0)
                                                    .text_color(theme.foreground);
                                            });
                                            if ui.button("Open in repo").small().clicked() {
                                                open_path = Some(hit.repo_path.clone());
                                            }
                                        },
                                    );
                                    if !hit.detail.is_empty() {
                                        ui.text(&hit.detail)
                                            .mono()
                                            .text_size(10.0)
                                            .text_color(theme.muted_foreground);
                                    }
                                });
                            if response.clicked() {
                                select_hit = Some(index);
                            }
                        }
                    });
            }
            if let Some(index) = select_hit {
                app.search_selected = Some(index);
            }
            if let Some(path) = open_path {
                app.open_repository(path);
                app.screen = Screen::Home;
                app.navigate(crate::Route::Workspace);
            }
            if !hits.is_empty() {
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text(format!("{} matches in {repo_count} repos", visible.len()))
                            .text_size(10.0)
                            .text_color(theme.muted_foreground);
                        ui.text(if app.search_rx.is_some() {
                            "Searching remaining repositories…"
                        } else {
                            "Search complete"
                        })
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                    });
            }
        });
    });
}

fn preview(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let hits = app.search_results.clone().unwrap_or_default();
    let visible = visible_indices(app, &hits);
    let selected = app
        .search_selected
        .filter(|index| visible.contains(index))
        .or_else(|| visible.first().copied())
        .and_then(|index| hits.get(index).cloned());
    ui.container(Style::column())
        .w(300.0)
        .h_fill()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(12.0)
        .gap(8.0)
        .children(|ui| {
            ui.text("Result preview")
                .font_semibold()
                .text_size(10.0)
                .text_color(theme.muted_foreground);
            let Some(hit) = selected else {
                ui.text("Select a result to preview it.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                return;
            };
            ui.text(&hit.repo_name)
                .font_medium()
                .text_size(12.0)
                .text_color(theme.foreground);
            ui.text(hit.repo_path.display().to_string())
                .mono()
                .text_size(10.0)
                .text_color(palette.text_tertiary);
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            components::mono_pill(ui, kind_label(&hit.kind));
            ui.container(Style::column())
                .w_fill()
                .rounded(6.0)
                .bg(theme.background)
                .p(8.0)
                .gap(4.0)
                .children(|ui| {
                    ui.text(&hit.text)
                        .mono()
                        .text_size(11.0)
                        .text_color(theme.foreground);
                    if !hit.detail.is_empty() {
                        ui.text(&hit.detail)
                            .mono()
                            .text_size(10.0)
                            .text_color(theme.muted_foreground);
                    }
                });
            ui.row().w_fill().gap(8.0).children(|ui| {
                if ui.button("Open in repo").small().primary().clicked() {
                    app.open_repository(hit.repo_path.clone());
                    app.screen = Screen::Home;
                    app.navigate(crate::Route::Workspace);
                }
            });
        });
}
