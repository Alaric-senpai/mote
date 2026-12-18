// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspaces route (`/workspaces`).

use cpui::Ui;

use super::Params;

/// Renders the multi-repository workspaces screen.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::multi::workspaces::view(ui, app);
}
