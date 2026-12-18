// SPDX-License-Identifier: GPL-3.0-or-later

//! Repositories route (`/repositories`).

use cpui::Ui;

use super::Params;

/// Renders the repositories overview.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::multi::repositories::view(ui, app);
}
