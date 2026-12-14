// SPDX-License-Identifier: GPL-3.0-or-later

//! Mote's Git engine.
//!
//! This crate opens, clones and initializes repositories and provides status,
//! the commit graph, diffs, blame, branches, tags, stash, reflog, merges,
//! cherry-picks, reverts, resets and worktrees. It has no user-interface
//! dependency and is fully testable without a window.

#![forbid(unsafe_code)]

/// The name of the engine used for reads and standard writes.
pub const ENGINE: &str = "libgit2";
