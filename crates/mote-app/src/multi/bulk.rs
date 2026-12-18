// SPDX-License-Identifier: GPL-3.0-or-later

//! The bulk operation results screen: overview counts, per-repository outcome
//! rows, expandable error log, and export/retry actions.

use cpui::{Style, Ui};

use crate::app::{MoteApp, Screen};
use crate::components::{self, Tone};
use crate::theme;

/// Renders the screen.
pub fn view(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .h_fill()
        .p(16.0)
        .gap(12.0)
        .children(|ui| {
            header(ui, app);
            ui.row()
                .w_fill()
                .justify_between()
                .items_center()
                .children(|ui| {
                    let outcomes = app.bulk_outcomes.clone().unwrap_or_default();
                    let total = outcomes.len();
                    let succeeded = outcomes.iter().filter(|o| o.ok).count();
                    let failed = total - succeeded;
                    ui.row().gap(6.0).items_center().children(|ui| {
                        for (index, (label, active)) in [
                            (format!("All ({total})"), app.bulk_filter == 0),
                            (format!("Succeeded ({succeeded})"), app.bulk_filter == 1),
                            (format!("Failed ({failed})"), app.bulk_filter == 2),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let (_, chip) = ui
                                .container(Style::row())
                                .rounded(12.0)
                                .px(10.0)
                                .py(3.0)
                                .border(1.0, if active { theme.accent } else { theme.border })
                                .bg(if active {
                                    theme.accent.alpha(0.12)
                                } else {
                                    theme.surface
                                })
                                .children_with_response(|ui| {
                                    ui.text(label).text_size(10.5).text_color(if active {
                                        theme.accent
                                    } else {
                                        theme.muted_foreground
                                    });
                                });
                            if chip.clicked() {
                                app.bulk_filter = index as u8;
                            }
                        }
                    });
                    let operation = app
                        .bulk_operation
                        .clone()
                        .unwrap_or_else(|| "Bulk".to_owned());
                    ui.text(format!("{} · {operation} Results", app.workspace_name))
                        .mono()
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                });
            let outcomes = app.bulk_outcomes.clone().unwrap_or_default();
            if outcomes.is_empty() {
                ui.text("No bulk operation has run in this workspace yet.")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            }
            for outcome in &outcomes {
                let show = match app.bulk_filter {
                    1 => outcome.ok,
                    2 => !outcome.ok,
                    _ => true,
                };
                if !show {
                    continue;
                }
                result_row(ui, outcome, app);
            }
            ui.container(Style::row()).w_fill().h(1.0).bg(theme.border);
            ui.row()
                .w_fill()
                .items_center()
                .justify_end()
                .gap(8.0)
                .children(|ui| {
                    // Phase 8 (Global experience and settings): store the
                    // "don't show again" preference in settings.
                    components::disabled_small(ui, "Don't show again for successful runs");
                    // Phase 8 (Global experience and settings): write the
                    // result table to a user-chosen file.
                    components::disabled_small(ui, "Export results");
                    // Phase 5 (Accounts and onboarding): let the user choose a
                    // different account for failed repositories.
                    components::disabled_small(ui, "Retry with different account");
                    if ui.button("Retry failed").small().clicked() {
                        let failed: Vec<std::path::PathBuf> = outcomes
                            .iter()
                            .filter(|outcome| !outcome.ok)
                            .map(|outcome| outcome.path.clone())
                            .collect();
                        if !failed.is_empty() {
                            app.selected_repositories = failed;
                            app.run_bulk(true);
                            app.navigate(crate::Route::Workspaces);
                        }
                    }
                    if ui.button("Close").small().primary().clicked() {
                        app.navigate(crate::Route::Workspaces);
                    }
                });
        });
}

fn header(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let outcomes = app.bulk_outcomes.as_deref().unwrap_or(&[]);
    let total = outcomes.len();
    let succeeded = outcomes.iter().filter(|o| o.ok).count();
    let failed = total - succeeded;
    let operation = app.bulk_operation.as_deref().unwrap_or("Bulk");
    ui.row()
        .w_fill()
        .items_center()
        .justify_between()
        .children(|ui| {
            ui.row().gap(10.0).items_center().children(|ui| {
                ui.text(format!("{operation} — {total} repositories"))
                    .font_semibold()
                    .text_size(18.0)
                    .text_color(theme.foreground);
                components::mono_pill(ui, &app.workspace_name);
                components::status_pill(ui, &format!("{succeeded} succeeded"), Tone::Success);
                components::status_pill(ui, &format!("{failed} failed"), Tone::Danger);
                if app.bulk_rx.is_some() {
                    components::status_pill(ui, "in progress", Tone::Accent);
                }
            });
            ui.row().gap(8.0).items_center().children(|ui| {
                let percent = (succeeded * 100).checked_div(total).unwrap_or(0);
                ui.text(format!("{percent}%"))
                    .mono()
                    .font_semibold()
                    .text_size(11.0)
                    .text_color(palette.added);
                ui.text("·")
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
                ui.text(format!("{succeeded}/{total}"))
                    .mono()
                    .text_size(11.0)
                    .text_color(theme.muted_foreground);
            });
        });
}

fn result_row(ui: &mut Ui<'_>, outcome: &mote_workspace::BulkOutcome, app: &mut MoteApp) {
    let theme = ui.theme();
    let palette = theme::palette_for(&theme);
    let tone = if outcome.ok {
        Tone::Success
    } else {
        Tone::Danger
    };
    let glyph = if outcome.ok { "✓" } else { "✕" };
    let tone_colour = match tone {
        Tone::Success => palette.added,
        Tone::Danger => palette.removed,
        _ => theme.muted_foreground,
    };
    ui.container(Style::column())
        .w_fill()
        .rounded(8.0)
        .bg(theme.surface)
        .border(1.0, theme.border)
        .p(10.0)
        .gap(8.0)
        .children(|ui| {
            ui.row().w_fill().items_center().gap(10.0).children(|ui| {
                ui.text(glyph)
                    .mono()
                    .font_semibold()
                    .text_size(12.0)
                    .text_color(tone_colour);
                ui.column().w(190.0).gap(2.0).children(|ui| {
                    ui.text(&outcome.name)
                        .font_medium()
                        .text_size(12.0)
                        .text_color(theme.foreground);
                    ui.text(outcome.path.display().to_string())
                        .text_size(10.0)
                        .text_color(theme.muted_foreground);
                });
                ui.text(&outcome.detail)
                    .text_size(11.0)
                    .text_color(if outcome.ok {
                        theme.muted_foreground
                    } else {
                        tone_colour
                    });
                ui.row()
                    .w_fill()
                    .justify_end()
                    .gap(6.0)
                    .items_center()
                    .children(|ui| {
                        if !outcome.ok && ui.button("Retry").small().clicked() {
                            app.selected_repositories = vec![outcome.path.clone()];
                            app.run_bulk(true);
                        }
                        if ui.button("Open repo").small().clicked() {
                            app.open_repository(outcome.path.clone());
                            app.screen = Screen::Home;
                            app.navigate(crate::Route::Workspace);
                        }
                    });
            });
            if !outcome.ok && !outcome.detail.is_empty() {
                ui.container(Style::column())
                    .w_fill()
                    .rounded(6.0)
                    .bg(theme.background)
                    .border(1.0, theme.border)
                    .p(8.0)
                    .gap(3.0)
                    .children(|ui| {
                        ui.text(&outcome.detail)
                            .mono()
                            .text_size(10.0)
                            .text_color(theme.muted_foreground);
                    });
            }
        });
}
