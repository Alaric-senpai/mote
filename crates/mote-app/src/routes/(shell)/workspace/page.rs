// SPDX-License-Identifier: GPL-3.0-or-later

//! Repository workspace route (`/workspace`).

use cpui::Ui;

use super::Params;

/// Renders the open repository details.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::repo::workspace::render_page(ui, app);
}
