// SPDX-License-Identifier: GPL-3.0-or-later

//! Patch export and application.

use crate::error::{CoreError, CoreResult};
use crate::repo::Repo;

fn collect(diff: &git2::Diff<'_>) -> CoreResult<Vec<u8>> {
    let mut buffer: Vec<u8> = Vec::new();
    let mut failure: Option<git2::Error> = None;
    diff.print(git2::DiffFormat::Patch, |_delta, _hunk, line| {
        let origin = line.origin();
        if origin == 'F' || origin == 'H' {
            buffer.extend_from_slice(line.content());
            return true;
        }
        buffer.push(origin as u8);
        buffer.extend_from_slice(line.content());
        true
    })
    .map_err(|error| {
        failure = Some(error);
        CoreError::InvalidState("the patch could not be written".to_owned())
    })?;
    let _ = failure;
    Ok(buffer)
}

/// Exports the diff between two revisions as a patch. When `from` is not
/// given, the diff runs from the last commit through the index and the
/// working tree.
pub fn export(repo: &Repo, from: Option<&str>, to: &str) -> CoreResult<Vec<u8>> {
    let diff = match from {
        Some(from) => {
            let old = repo.inner().revparse_single(from)?.peel_to_tree()?;
            let new = repo.inner().revparse_single(to)?.peel_to_tree()?;
            repo.inner()
                .diff_tree_to_tree(Some(&old), Some(&new), None)?
        }
        None => {
            let tree = repo.inner().revparse_single(to)?.peel_to_tree()?;
            repo.inner()
                .diff_tree_to_workdir_with_index(Some(&tree), None)?
        }
    };
    collect(&diff)
}

/// Exports one commit as a patch against its first parent.
pub fn export_commit(repo: &Repo, oid: &str) -> CoreResult<Vec<u8>> {
    let commit = repo.inner().revparse_single(oid)?.peel_to_commit()?;
    let tree = commit.tree()?;
    let parent_tree = commit
        .parent(0)
        .ok()
        .map(|parent| parent.tree())
        .transpose()?;
    let diff = repo
        .inner()
        .diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)?;
    collect(&diff)
}

/// Applies a patch to the working tree and the index.
pub fn apply(repo: &Repo, patch: &[u8]) -> CoreResult<()> {
    let diff = git2::Diff::from_buffer(patch)?;
    repo.inner().apply(&diff, git2::ApplyLocation::Both, None)?;
    Ok(())
}

/// Checks whether a patch applies cleanly without changing anything.
pub fn check(repo: &Repo, patch: &[u8]) -> CoreResult<Vec<String>> {
    let diff = git2::Diff::from_buffer(patch)?;
    let mut options = git2::ApplyOptions::new();
    options.check(true);
    repo.inner()
        .apply(&diff, git2::ApplyLocation::WorkDir, Some(&mut options))?;
    Ok(diff
        .deltas()
        .map(|delta| {
            delta
                .new_file()
                .path()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
        .filter(|path| !path.is_empty())
        .collect())
}

/// Reads a patch file from disk.
pub fn read_patch(path: &std::path::Path) -> CoreResult<Vec<u8>> {
    std::fs::read(path).map_err(CoreError::from)
}
