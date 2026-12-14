// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspaces and multi-repository state.
//!
//! A workspace groups repositories and coordinates their status, search index
//! and bulk operations. Every bulk operation reports a result for each
//! repository it touches.

#![forbid(unsafe_code)]

/// The state of one repository within a workspace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RepositoryState {
    /// The repository has not been opened yet.
    Unopened,
    /// The repository is open and available.
    Ready,
    /// The repository could not be opened.
    Failed,
}
