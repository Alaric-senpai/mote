// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell layout shared by every routed screen in the main window: custom
//! title bar, icon rail, scrolling content, terminal dock handle and status
//! bar.

use cpui::Ui;

use super::Params;

/// Renders the application shell around the active route.
pub fn layout(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut Ui<'_>, &leaf_router::Nav),
) {
    let theme = ui.theme();
    ui.column()
        .w_fill()
        .h_fill()
        .bg(theme.background)
        .children(|ui| {
            crate::app::title_bar(ui, app);
            ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                crate::app::icon_rail(ui, nav);
                // The content scrolls when the window is smaller than
                // the content; the rail, terminal handle and status bar
                // stay pinned and fully visible at any window size.
                ui.scroll().w_fill().h_fill().children(|ui| {
                    children(app, ui, nav);
                });
            });
            crate::app::terminal_handle(ui);
            crate::app::status_bar(ui, app);
        });
}
