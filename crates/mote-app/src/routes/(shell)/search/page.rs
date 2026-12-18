// SPDX-License-Identifier: GPL-3.0-or-later

//! Cross-repository search route (`/search`).

use cpui::Ui;

use super::Params;

/// Renders the cross-repository search screen.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::multi::search::view(ui, app);
}
