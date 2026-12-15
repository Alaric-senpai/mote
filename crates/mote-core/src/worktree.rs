// SPDX-License-Identifier: GPL-3.0-or-later

//! Worktrees attached to a repository.

use std::path::{Path, PathBuf};

use crate::error::{CoreError, CoreResult};
use crate::repo::Repo;

/// One attached worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeInfo {
    /// The worktree name, as used by `git worktree` commands.
    pub name: String,
    /// The directory the worktree occupies.
    pub path: PathBuf,
    /// Whether the worktree is locked.
    pub is_locked: bool,
    /// The reason given when the worktree was locked.
    pub lock_reason: Option<String>,
    /// The commit the worktree has checked out, when it can be read.
    pub head: Option<String>,
}

/// Lists the worktrees attached to a repository, including the main one.
pub fn list(repo: &Repo) -> CoreResult<Vec<WorktreeInfo>> {
    let mut out = Vec::new();
    let names = repo.inner().worktrees()?;
    for name in names.iter().filter_map(|name| name.ok().flatten()) {
        let worktree = match repo.inner().find_worktree(name) {
            Ok(worktree) => worktree,
            Err(_) => continue,
        };
        let (is_locked, lock_reason) = match worktree.is_locked() {
            Ok(git2::WorktreeLockStatus::Locked(reason)) => (true, reason),
            _ => (false, None),
        };
        let head = match git2::Repository::open(worktree.path()) {
            Ok(repository) => repository
                .head()
                .ok()
                .and_then(|head| head.target())
                .map(|oid| oid.to_string()),
            Err(_) => None,
        };
        out.push(WorktreeInfo {
            name: worktree
                .name()
                .ok()
                .flatten()
                .unwrap_or_default()
                .to_owned(),
            path: worktree.path().to_path_buf(),
            is_locked,
            lock_reason,
            head,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// Creates a worktree at `path` for `reference`, or for HEAD when none is
/// given.
pub fn create(repo: &Repo, name: &str, path: &Path, reference: Option<&str>) -> CoreResult<()> {
    let reference = match reference {
        Some(reference) => Some(repo.inner().find_reference(reference)?),
        None => None,
    };
    let mut options = git2::WorktreeAddOptions::new();
    if let Some(reference) = &reference {
        options.reference(Some(reference));
    }
    repo.inner().worktree(name, path, Some(&options))?;
    Ok(())
}

/// Locks a worktree so it is not pruned.
pub fn lock(repo: &Repo, name: &str, reason: Option<&str>) -> CoreResult<()> {
    let worktree = repo.inner().find_worktree(name)?;
    worktree.lock(reason)?;
    Ok(())
}

/// Unlocks a worktree.
pub fn unlock(repo: &Repo, name: &str) -> CoreResult<()> {
    let worktree = repo.inner().find_worktree(name)?;
    worktree.unlock()?;
    Ok(())
}

/// Prunes worktree metadata whose directory no longer exists.
pub fn prune(repo: &Repo) -> CoreResult<()> {
    let names = repo.inner().worktrees()?;
    for name in names.iter().filter_map(|name| name.ok().flatten()) {
        if let Ok(worktree) = repo.inner().find_worktree(name)
            && !worktree.path().exists()
        {
            let mut options = git2::WorktreePruneOptions::new();
            options.valid(true).working_tree(true);
            let _ = worktree.prune(Some(&mut options));
        }
    }
    Ok(())
}

/// Removes a worktree. libgit2 exposes no removal call, so the directory is
/// removed and the metadata is pruned; a locked worktree is unlocked first.
pub fn remove(repo: &Repo, name: &str, path: &Path) -> CoreResult<()> {
    let worktree = repo
        .inner()
        .find_worktree(name)
        .map_err(|_| CoreError::NotFound(format!("worktree {name}")))?;
    if let Ok(git2::WorktreeLockStatus::Locked(_)) = worktree.is_locked() {
        worktree.unlock()?;
    }
    let directory = if path.as_os_str().is_empty() {
        worktree.path().to_path_buf()
    } else {
        path.to_path_buf()
    };
    if directory.exists() {
        std::fs::remove_dir_all(&directory)?;
    }
    let mut options = git2::WorktreePruneOptions::new();
    options.valid(true).working_tree(true);
    let _ = worktree.prune(Some(&mut options));
    Ok(())
}
