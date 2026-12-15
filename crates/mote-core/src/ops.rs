// SPDX-License-Identifier: GPL-3.0-or-later

//! History-changing operations: reset, merge, cherry-pick and revert. Each
//! one either completes or reports the paths that need conflict resolution;
//! none of them runs without an explicit request from the caller.

use git2::Index;
use git2::build::CheckoutBuilder;

use crate::error::{CoreError, CoreResult};
use crate::repo::Repo;

/// How much of the working tree a reset rewrites.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetKind {
    /// Move the branch only.
    Soft,
    /// Move the branch and reset the index.
    Mixed,
    /// Move the branch, reset the index and overwrite the working tree.
    Hard,
}

impl ResetKind {
    /// The name used in messages and in a plan description.
    pub fn label(self) -> &'static str {
        match self {
            Self::Soft => "soft",
            Self::Mixed => "mixed",
            Self::Hard => "hard",
        }
    }

    fn to_git2(self) -> git2::ResetType {
        match self {
            Self::Soft => git2::ResetType::Soft,
            Self::Mixed => git2::ResetType::Mixed,
            Self::Hard => git2::ResetType::Hard,
        }
    }
}

/// Moves the current branch to `target`.
pub fn reset(repo: &Repo, target: &str, kind: ResetKind) -> CoreResult<()> {
    let object = repo
        .inner()
        .revparse_single(target)?
        .peel(git2::ObjectType::Commit)?;
    repo.inner().reset(&object, kind.to_git2(), None)?;
    Ok(())
}

/// The paths held by an index that has conflicts.
pub fn conflict_paths(index: &Index) -> CoreResult<Vec<String>> {
    let mut paths = Vec::new();
    for conflict in index.conflicts()? {
        let conflict = conflict?;
        let entry = conflict.our.or(conflict.their).or(conflict.ancestor);
        if let Some(entry) = entry {
            paths.push(String::from_utf8_lossy(&entry.path).into_owned());
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

/// The outcome of integrating another branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeOutcome {
    /// The branch already contains the target.
    UpToDate,
    /// The branch was fast-forwarded to this commit.
    FastForwarded(String),
    /// A merge commit was created.
    Merged(String),
    /// The merge stopped on these conflicted paths.
    Conflicts(Vec<String>),
}

/// Merges `target` into the current branch: fast-forward when possible,
/// otherwise a merge commit, otherwise a conflict report.
pub fn merge(repo: &Repo, target: &str) -> CoreResult<MergeOutcome> {
    let local = repo.inner().head()?.peel_to_commit()?;
    let theirs = repo.inner().revparse_single(target)?.peel_to_commit()?;
    if local.id() == theirs.id() {
        return Ok(MergeOutcome::UpToDate);
    }
    let base = repo.inner().merge_base(local.id(), theirs.id())?;
    if base == theirs.id() {
        return Ok(MergeOutcome::UpToDate);
    }
    if base == local.id() {
        let object = repo
            .inner()
            .find_object(theirs.id(), Some(git2::ObjectType::Commit))?;
        repo.inner().reset(&object, git2::ResetType::Hard, None)?;
        return Ok(MergeOutcome::FastForwarded(theirs.id().to_string()));
    }
    let mut index = repo.inner().merge_commits(&local, &theirs, None)?;
    if index.has_conflicts() {
        return Ok(MergeOutcome::Conflicts(conflict_paths(&index)?));
    }
    let message = format!(
        "Merge {} into {}",
        theirs
            .summary()
            .ok()
            .flatten()
            .unwrap_or("the target branch"),
        local
            .summary()
            .ok()
            .flatten()
            .unwrap_or("the current branch")
    );
    Ok(MergeOutcome::Merged(commit_index(
        repo,
        &mut index,
        &message,
        &[&local, &theirs],
        "commit: merge",
    )?))
}

/// The outcome of applying one commit onto the current branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyOutcome {
    /// The commit was applied and committed.
    Applied(String),
    /// The change stopped on these conflicted paths.
    Conflicts(Vec<String>),
}

fn commit_index(
    repo: &Repo,
    index: &mut Index,
    message: &str,
    parents: &[&git2::Commit<'_>],
    reflog: &str,
) -> CoreResult<String> {
    let tree_oid = index.write_tree_to(repo.inner())?;
    let tree = repo.inner().find_tree(tree_oid)?;
    let signature = repo.signature()?;
    // Create the commit without moving a reference first so the checkout below
    // diffs the new tree against the commit that is still current.
    let oid = repo
        .inner()
        .commit(None, &signature, &signature, message, &tree, parents)?;
    let mut options = CheckoutBuilder::new();
    // A safe checkout refuses to discard uncommitted work and reports the
    // paths it would overwrite instead.
    options.safe();
    repo.inner()
        .checkout_tree(tree.as_object(), Some(&mut options))?;
    // The index built by `apply_to_tree` and `revert_commit` lives only in
    // memory, so the branch's index is rebuilt from the committed tree.
    let mut disk_index = repo.inner().index()?;
    disk_index.read_tree(&tree)?;
    disk_index.write()?;
    repo.inner().head()?.set_target(oid, reflog)?;
    Ok(oid.to_string())
}

/// Applies the change introduced by `target` onto the current branch and
/// commits it, leaving the original commit untouched.
pub fn cherry_pick(repo: &Repo, target: &str) -> CoreResult<ApplyOutcome> {
    let commit = repo.inner().revparse_single(target)?.peel_to_commit()?;
    let parent = commit
        .parent(0)
        .map_err(|_| CoreError::InvalidState("a root commit cannot be cherry-picked".to_owned()))?;
    let diff =
        repo.inner()
            .diff_tree_to_tree(Some(&parent.tree()?), Some(&commit.tree()?), None)?;
    let head = repo.inner().head()?.peel_to_commit()?;
    let mut index = repo.inner().apply_to_tree(&head.tree()?, &diff, None)?;
    if index.has_conflicts() {
        return Ok(ApplyOutcome::Conflicts(conflict_paths(&index)?));
    }
    let message = commit
        .message()
        .ok()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Apply {}", commit.id()));
    Ok(ApplyOutcome::Applied(commit_index(
        repo,
        &mut index,
        &message,
        &[&head],
        "commit: cherry-pick",
    )?))
}

/// Reverts the change introduced by `target` on the current branch and
/// commits the result.
pub fn revert(repo: &Repo, target: &str) -> CoreResult<ApplyOutcome> {
    let commit = repo.inner().revparse_single(target)?.peel_to_commit()?;
    let head = repo.inner().head()?.peel_to_commit()?;
    // The mainline selects which parent of a merge commit is kept. A commit
    // with one parent has no choice to make, and libgit2 rejects a mainline
    // for it.
    let mainline = if commit.parent_count() > 1 { 1 } else { 0 };
    let mut index = repo.inner().revert_commit(&commit, &head, mainline, None)?;
    if index.has_conflicts() {
        return Ok(ApplyOutcome::Conflicts(conflict_paths(&index)?));
    }
    let message = format!(
        "Revert \"{}\"",
        commit.summary().ok().flatten().unwrap_or("the change")
    );
    Ok(ApplyOutcome::Applied(commit_index(
        repo,
        &mut index,
        &message,
        &[&head],
        "commit: revert",
    )?))
}
