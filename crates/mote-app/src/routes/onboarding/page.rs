// SPDX-License-Identifier: GPL-3.0-or-later

//! First-time setup route, rendered with its own window chrome.

use cpui::Ui;

use super::Params;

/// Renders the onboarding flow.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::onboarding::view(ui, app);
}
