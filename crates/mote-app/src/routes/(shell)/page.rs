// SPDX-License-Identifier: GPL-3.0-or-later

//! Home route (`/`).

use cpui::Ui;

use super::Params;

/// Renders the Home dashboard.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::home::home_view(ui, app);
}
