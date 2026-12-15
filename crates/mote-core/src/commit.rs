// SPDX-License-Identifier: GPL-3.0-or-later

//! Creating and amending commits, with optional signing.

use crate::error::{CoreError, CoreResult};
use crate::repo::Repo;

/// How a commit should be created.
///
/// Signed commits are produced through the Git command line, which holds the
/// signing configuration and the key material.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommitOptions {
    /// Replace the current commit instead of adding one.
    pub amend: bool,
}

/// Commits the current index. Returns the new commit identifier.
pub fn commit(repo: &Repo, message: &str, options: &CommitOptions) -> CoreResult<String> {
    if message.trim().is_empty() {
        return Err(CoreError::InvalidState(
            "a commit message is required".to_owned(),
        ));
    }
    let mut index = repo.inner().index()?;
    if index.has_conflicts() {
        return Err(CoreError::InvalidState(
            "conflicted paths must be resolved before committing".to_owned(),
        ));
    }
    let tree_oid = index.write_tree()?;
    let tree = repo.inner().find_tree(tree_oid)?;
    let signature = repo.signature()?;
    let head = repo
        .inner()
        .head()
        .ok()
        .and_then(|head| head.peel_to_commit().ok());
    let parents: Vec<git2::Commit<'_>> = match (&head, options.amend) {
        (Some(head), true) => head.parents().collect(),
        (Some(head), false) => vec![head.clone()],
        (None, _) => Vec::new(),
    };
    let parent_refs: Vec<&git2::Commit<'_>> = parents.iter().collect();
    let oid = if options.amend {
        // libgit2 refuses to update a reference when the reference's current
        // tip is not the first parent, which is exactly the case when the
        // commit being amended is the only one. Create the commit without
        // touching a reference, then move HEAD onto it.
        let oid =
            repo.inner()
                .commit(None, &signature, &signature, message, &tree, &parent_refs)?;
        repo.inner().head()?.set_target(oid, "commit: amend")?;
        oid
    } else {
        repo.inner().commit(
            Some("HEAD"),
            &signature,
            &signature,
            message,
            &tree,
            &parent_refs,
        )?
    };
    Ok(oid.to_string())
}

/// Amends the current commit with the staged changes.
pub fn amend(repo: &Repo, message: &str) -> CoreResult<String> {
    commit(repo, message, &CommitOptions { amend: true })
}

/// The message and body of the current commit, for an amend form.
pub fn head_message(repo: &Repo) -> CoreResult<String> {
    let commit = repo.inner().head()?.peel_to_commit()?;
    Ok(commit.message().unwrap_or_default().to_owned())
}
