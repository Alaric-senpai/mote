// SPDX-License-Identifier: GPL-3.0-or-later

//! The fallback route for unknown paths.

use cpui::Ui;

use super::Params;

/// Renders the not-found state with a way back to Home.
pub fn not_found(
    _app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .h_fill()
        .bg(theme.background)
        .items_center()
        .justify_center()
        .gap(12.0)
        .children(|ui| {
            ui.text("Page not found")
                .font_semibold()
                .text_size(18.0)
                .text_color(theme.foreground);
            ui.text("The page you requested does not exist.")
                .text_size(13.0)
                .text_color(theme.muted_foreground);
            if ui.button("Go home").clicked() {
                nav.push(&crate::Route::Home);
            }
        });
}
