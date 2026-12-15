// SPDX-License-Identifier: GPL-3.0-or-later

//! Branches, tags, the stash list and the reflog.

use crate::diff::{FileDiff, file_diffs};
use crate::error::{CoreError, CoreResult};
use crate::repo::Repo;

/// One branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchInfo {
    /// The short name, without `refs/heads/` or `refs/remotes/`.
    pub name: String,
    /// Whether HEAD points at this branch.
    pub is_head: bool,
    /// Whether this is a remote-tracking branch.
    pub is_remote: bool,
    /// The commit the branch points at.
    pub target: String,
    /// The configured upstream, for a local branch.
    pub upstream: Option<String>,
}

/// Lists local branches, then remote-tracking branches.
pub fn branches(repo: &Repo) -> CoreResult<Vec<BranchInfo>> {
    let mut out = Vec::new();
    for item in repo.inner().branches(None)? {
        let (branch, kind) = item?;
        let name = branch.name().ok().flatten().unwrap_or_default().to_owned();
        let is_remote = kind == git2::BranchType::Remote;
        let upstream = if is_remote {
            None
        } else {
            branch
                .upstream()
                .ok()
                .and_then(|upstream| upstream.name().ok().flatten().map(str::to_owned))
        };
        out.push(BranchInfo {
            name,
            is_head: branch.is_head(),
            is_remote,
            target: branch
                .get()
                .target()
                .map(|oid| oid.to_string())
                .unwrap_or_default(),
            upstream,
        });
    }
    out.sort_by(|a, b| {
        a.is_remote
            .cmp(&b.is_remote)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

/// Creates a local branch at `start` without switching to it.
pub fn create_branch(repo: &Repo, name: &str, start: &str) -> CoreResult<()> {
    let commit = repo.inner().revparse_single(start)?.peel_to_commit()?;
    repo.inner().branch(name, &commit, false)?;
    Ok(())
}

/// Switches to a local branch and updates the working tree.
pub fn checkout_branch(repo: &Repo, name: &str) -> CoreResult<()> {
    let branch = repo.inner().find_branch(name, git2::BranchType::Local)?;
    let reference = branch
        .get()
        .name()
        .ok()
        .ok_or_else(|| CoreError::InvalidRef(name.to_owned()))?
        .to_owned();
    let tree = branch.get().peel_to_commit()?.tree()?;
    // Check out the branch tree before moving HEAD: checking out HEAD after it
    // has moved leaves files from the previous branch behind.
    let mut options = git2::build::CheckoutBuilder::new();
    // A safe checkout refuses to discard uncommitted work and reports the
    // paths it would overwrite instead.
    options.safe();
    repo.inner()
        .checkout_tree(tree.as_object(), Some(&mut options))?;
    repo.inner().set_head(&reference)?;
    Ok(())
}

/// Deletes a local branch. This is destructive and must be confirmed first.
pub fn delete_branch(repo: &Repo, name: &str) -> CoreResult<()> {
    let mut branch = repo.inner().find_branch(name, git2::BranchType::Local)?;
    if branch.is_head() {
        return Err(CoreError::InvalidState(
            "the checked-out branch cannot be deleted".to_owned(),
        ));
    }
    branch.delete()?;
    Ok(())
}

/// One tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagInfo {
    /// The tag name.
    pub name: String,
    /// The commit the tag points at.
    pub target: String,
    /// The annotation message, for an annotated tag.
    pub message: Option<String>,
}

/// Lists tags, newest name order.
pub fn tags(repo: &Repo) -> CoreResult<Vec<TagInfo>> {
    let mut out = Vec::new();
    let names = repo.inner().tag_names(None)?;
    for name in names.iter().filter_map(|name| name.ok().flatten()) {
        let reference = format!("refs/tags/{name}");
        let object = match repo.inner().revparse_single(&reference) {
            Ok(object) => object,
            Err(_) => continue,
        };
        let message = object
            .as_tag()
            .and_then(|tag| tag.message().ok().flatten().map(str::to_owned));
        let target = object
            .peel_to_commit()
            .map(|commit| commit.id().to_string())
            .unwrap_or_default();
        out.push(TagInfo {
            name: name.to_owned(),
            target,
            message,
        });
    }
    Ok(out)
}

/// Creates a tag, annotated when a message is supplied.
pub fn create_tag(repo: &Repo, name: &str, target: &str, message: Option<&str>) -> CoreResult<()> {
    let object = repo
        .inner()
        .revparse_single(target)?
        .peel(git2::ObjectType::Commit)?;
    match message {
        Some(message) if !message.trim().is_empty() => {
            let signature = repo.signature()?;
            repo.inner()
                .tag(name, &object, &signature, message, false)?;
        }
        _ => {
            repo.inner().tag_lightweight(name, &object, false)?;
        }
    }
    Ok(())
}

/// Deletes a tag. This is destructive and must be confirmed first.
pub fn delete_tag(repo: &Repo, name: &str) -> CoreResult<()> {
    repo.inner().tag_delete(name)?;
    Ok(())
}

/// One entry of the stash list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StashEntry {
    /// The index used by `stash@​{index}`.
    pub index: usize,
    /// The message the entry was saved with.
    pub message: String,
    /// The stash commit.
    pub oid: String,
}

/// Lists stashes, newest first.
pub fn stash_list(repo: &mut Repo) -> CoreResult<Vec<StashEntry>> {
    let mut out = Vec::new();
    repo.inner_mut().stash_foreach(|index, message, oid| {
        out.push(StashEntry {
            index,
            message: message.to_owned(),
            oid: oid.to_string(),
        });
        true
    })?;
    Ok(out)
}

/// Saves the working tree and index to a new stash entry.
pub fn stash_save(repo: &mut Repo, message: &str) -> CoreResult<String> {
    let signature = repo.signature()?;
    let oid = repo.inner_mut().stash_save(&signature, message, None)?;
    Ok(oid.to_string())
}

/// Applies a stash entry without removing it from the list.
pub fn stash_apply(repo: &mut Repo, index: usize) -> CoreResult<()> {
    repo.inner_mut().stash_apply(index, None)?;
    Ok(())
}

/// Applies a stash entry and removes it from the list.
pub fn stash_pop(repo: &mut Repo, index: usize) -> CoreResult<()> {
    repo.inner_mut().stash_pop(index, None)?;
    Ok(())
}

/// Drops a stash entry. This is destructive and must be confirmed first.
pub fn stash_drop(repo: &mut Repo, index: usize) -> CoreResult<()> {
    repo.inner_mut().stash_drop(index)?;
    Ok(())
}

/// The changes a stash entry holds, for a preview before applying it.
pub fn stash_preview(repo: &Repo, index: usize) -> CoreResult<Vec<FileDiff>> {
    let reference = format!("stash@{{{index}}}");
    let commit = repo.inner().revparse_single(&reference)?.peel_to_commit()?;
    let parent = commit.parent(0)?;
    let diff =
        repo.inner()
            .diff_tree_to_tree(Some(&parent.tree()?), Some(&commit.tree()?), None)?;
    file_diffs(&diff)
}

/// One reflog entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReflogEntry {
    /// The previous commit.
    pub old_id: String,
    /// The new commit.
    pub new_id: String,
    /// The message recorded with the move.
    pub message: String,
    /// Who moved the reference.
    pub committer: String,
    /// When the reference moved, as a Unix timestamp.
    pub time: i64,
}

/// Reads the reflog of a reference, newest first. An empty name reads the
/// reflog of HEAD.
pub fn reflog(repo: &Repo, name: &str) -> CoreResult<Vec<ReflogEntry>> {
    let name = if name.is_empty() { "HEAD" } else { name };
    let mut out = Vec::new();
    let log = repo
        .inner()
        .reflog(name)
        .map_err(|_| CoreError::NotFound(format!("reflog for {name}")))?;
    for index in 0..log.len() {
        if let Some(entry) = log.get(index) {
            out.push(ReflogEntry {
                old_id: entry.id_old().to_string(),
                new_id: entry.id_new().to_string(),
                message: entry
                    .message()
                    .ok()
                    .flatten()
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
                committer: entry.committer().name().unwrap_or_default().to_owned(),
                time: entry.committer().when().seconds(),
            });
        }
    }
    Ok(out)
}

/// The paths changed between a commit and its first parent.
pub fn commit_paths(repo: &Repo, oid: &str) -> CoreResult<Vec<String>> {
    let commit = repo.inner().revparse_single(oid)?.peel_to_commit()?;
    let tree = commit.tree()?;
    let parent_tree = match commit.parent(0) {
        Ok(parent) => Some(parent.tree()?),
        Err(_) => None,
    };
    let diff = repo
        .inner()
        .diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)?;
    Ok(file_diffs(&diff)?
        .into_iter()
        .filter_map(|file| file.new_path.or(file.old_path))
        .collect())
}
