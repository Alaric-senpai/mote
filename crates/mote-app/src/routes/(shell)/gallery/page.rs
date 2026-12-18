// SPDX-License-Identifier: GPL-3.0-or-later

//! Design gallery route (`/gallery`).

use cpui::Ui;

use super::Params;

/// Renders the token and component gallery.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::gallery::gallery_view(ui, app);
}
