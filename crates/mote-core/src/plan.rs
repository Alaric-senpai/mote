// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmable plans for destructive operations. Every function that can
//! lose work returns a plan; nothing is discarded until the caller has
//! confirmed it and called [`OperationPlan::execute`].

use std::path::PathBuf;
use std::sync::Arc;

use crate::error::CoreResult;
use crate::ops::{self, ResetKind};
use crate::refs;
use crate::remotes::{self, CredentialProvider};
use crate::repo::Repo;
use crate::staging;
use crate::worktree;

/// A destructive operation that must be confirmed before it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationPlan {
    /// Move the current branch, optionally rewriting the working tree.
    Reset {
        /// The revision to move to.
        target: String,
        /// How much of the working tree to rewrite.
        kind: ResetKind,
    },
    /// Throw away uncommitted changes in these paths.
    DiscardPaths {
        /// The paths to restore from the last commit.
        paths: Vec<String>,
    },
    /// Delete a local branch.
    DeleteBranch {
        /// The branch name.
        name: String,
    },
    /// Delete a tag.
    DeleteTag {
        /// The tag name.
        name: String,
    },
    /// Delete a worktree and its directory.
    DeleteWorktree {
        /// The worktree name.
        name: String,
        /// The directory it occupies.
        path: PathBuf,
    },
    /// Replace a remote branch with the local one.
    ForcePush {
        /// The remote name.
        remote: String,
        /// The branch name.
        branch: String,
    },
    /// Drop a stash entry.
    DropStash {
        /// The stash entry index.
        index: usize,
    },
}

impl OperationPlan {
    /// Every plan in this set can lose work, so every one needs
    /// confirmation. The method exists so the interface can ask without
    /// knowing the variant.
    pub fn requires_confirmation(&self) -> bool {
        true
    }

    /// A short, user-facing description of what the plan will do.
    pub fn describe(&self) -> String {
        match self {
            Self::Reset { target, kind } => {
                format!("Reset the current branch to {target} ({})", kind.label())
            }
            Self::DiscardPaths { paths } => match paths.len() {
                1 => format!("Discard changes in {}", paths[0]),
                count => format!("Discard changes in {count} paths"),
            },
            Self::DeleteBranch { name } => format!("Delete the branch {name}"),
            Self::DeleteTag { name } => format!("Delete the tag {name}"),
            Self::DeleteWorktree { name, path } => {
                format!("Delete the worktree {name} at {}", path.display())
            }
            Self::ForcePush { remote, branch } => {
                format!("Replace {branch} on {remote} with the local branch")
            }
            Self::DropStash { index } => format!("Drop stash entry {index}"),
        }
    }

    /// Runs the plan. The caller confirms the plan before calling this.
    pub fn execute(
        &self,
        repo: &mut Repo,
        provider: Option<&Arc<dyn CredentialProvider>>,
    ) -> CoreResult<()> {
        match self {
            Self::Reset { target, kind } => ops::reset(repo, target, *kind),
            Self::DiscardPaths { paths } => discard_paths(repo, paths),
            Self::DeleteBranch { name } => refs::delete_branch(repo, name),
            Self::DeleteTag { name } => refs::delete_tag(repo, name),
            Self::DeleteWorktree { name, path } => worktree::remove(repo, name, path),
            Self::ForcePush { remote, branch } => {
                remotes::push(repo, remote, branch, true, provider)
            }
            Self::DropStash { index } => refs::stash_drop(repo, *index),
        }
    }
}

fn discard_paths(repo: &Repo, paths: &[String]) -> CoreResult<()> {
    let mut checkout = git2::build::CheckoutBuilder::new();
    checkout.force();
    for path in paths {
        checkout.path(path);
    }
    repo.inner().checkout_index(None, Some(&mut checkout))?;
    for path in paths {
        staging::unstage_file(repo, path)?;
    }
    Ok(())
}
