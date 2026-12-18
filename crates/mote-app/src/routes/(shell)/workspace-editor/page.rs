// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace editor route (`/workspace-editor`).

use cpui::Ui;

use super::Params;

/// Renders the workspace editor.
pub fn page(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    crate::multi::editor::view(ui, app);
}
