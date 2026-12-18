// SPDX-License-Identifier: GPL-3.0-or-later

//! Bulk operation results route (`/bulk`).

use cpui::Ui;

use super::Params;

/// Renders the bulk operation results.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::multi::bulk::view(ui, app);
}
