// SPDX-License-Identifier: GPL-3.0-or-later

//! Mote's Git engine.
//!
//! The engine opens, creates and clones repositories, reads status, the
//! commit graph, diffs, blame, file history and trees, stages changes at
//! file, hunk and line level, creates commits, manages branches, tags,
//! stashes and worktrees, and performs merge, cherry-pick, revert, reset,
//! patch and bisect operations. It knows nothing about the interface: any
//! crate can drive it without a window, and it depends only on `git2`.
//!
//! A [`Repo`] handle belongs to one worker thread and is never shared
//! between threads. Destructive operations return an [`OperationPlan`] that
//! the caller confirms before it runs.

#![forbid(unsafe_code)]

pub mod bisect;
pub mod blame;
pub mod commit;
pub mod diff;
pub mod error;
pub mod graph;
pub mod history;
pub mod ops;
pub mod patch;
pub mod plan;
pub mod refs;
pub mod remotes;
pub mod repo;
pub mod staging;
pub mod status;
pub mod tree;
pub mod worktree;

pub use error::{CoreError, CoreResult};
pub use plan::OperationPlan;
pub use remotes::{CredentialProvider, NoCredentials};
pub use repo::Repo;

/// The Git implementation the engine is built on.
pub const ENGINE: &str = "libgit2";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_the_engine_and_its_types() {
        assert_eq!(ENGINE, "libgit2");
        let plan = OperationPlan::DeleteBranch {
            name: "topic".to_owned(),
        };
        assert!(plan.requires_confirmation());
        assert!(plan.describe().contains("topic"));
    }
}
