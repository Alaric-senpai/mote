// SPDX-License-Identifier: GPL-3.0-or-later

//! Root layout shared by every routed screen. It adds no styling of its own;
//! screens and nested layouts (such as the shell and settings sidebars) supply
//! their own chrome inside it.

use cpui::Ui;

use super::Params;

/// Passes every routed screen through unchanged.
pub fn layout(
    app: &mut crate::AppState,
    ui: &mut Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(&mut crate::AppState, &mut Ui<'_>, &leaf_router::Nav),
) {
    children(app, ui, nav);
}
