// SPDX-License-Identifier: GPL-3.0-or-later

//! Route guard shared by the shell.

use leaf_router::{GuardDecision, Location};

/// Decides whether a navigation is allowed for the current onboarding state.
pub fn guard(app: &mut crate::AppState, to: &Location) -> GuardDecision {
    crate::app::route_guard(app.onboarding_completed, to)
}
