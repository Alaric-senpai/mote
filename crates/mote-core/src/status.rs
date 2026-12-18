// SPDX-License-Identifier: GPL-3.0-or-later

//! Working tree status, with rename detection.

use git2::{Status, StatusOptions};

use crate::error::CoreResult;
use crate::repo::Repo;

/// One path in the working tree status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusEntry {
    /// The path, relative to the repository root. For a rename this is the
    /// new path.
    pub path: String,
    /// The previous path, when this entry is a rename.
    pub renamed_from: Option<String>,
    /// State against the index (staged).
    pub index_status: String,
    /// State against the working tree.
    pub worktree_status: String,
    /// Whether the path is untracked.
    pub untracked: bool,
}

fn status_name(flags: Status) -> String {
    let mut names = Vec::new();
    let table: [(Status, &str); 12] = [
        (Status::INDEX_NEW, "added"),
        (Status::INDEX_MODIFIED, "modified"),
        (Status::INDEX_DELETED, "deleted"),
        (Status::INDEX_RENAMED, "renamed"),
        (Status::INDEX_TYPECHANGE, "typechange"),
        (Status::WT_NEW, "untracked"),
        (Status::WT_MODIFIED, "modified"),
        (Status::WT_DELETED, "deleted"),
        (Status::WT_TYPECHANGE, "typechange"),
        (Status::WT_RENAMED, "renamed"),
        (Status::IGNORED, "ignored"),
        (Status::CONFLICTED, "conflicted"),
    ];
    for (flag, name) in table {
        if flags.contains(flag) {
            names.push(name);
        }
    }
    if names.is_empty() {
        "clean".to_owned()
    } else {
        names.join("+")
    }
}

/// The full working tree status. Renames are detected between HEAD and the
/// index always, and between the index and the working tree when a deletion
/// and an addition could pair up.
pub fn status(repo: &Repo) -> CoreResult<Vec<StatusEntry>> {
    let mut options = StatusOptions::new();
    options
        .include_untracked(true)
        // A directory of untracked files is reported as a single entry (a
        // trailing-slash path), exactly as `git status` reports it. Recursing
        // into such directories makes inspection walk every file of a huge
        // untracked tree (build output, vendored dependencies, `node_modules`)
        // and can stall a repository for minutes, so the walk stays bounded.
        .recurse_untracked_dirs(false)
        .renames_head_to_index(true);
    let statuses = repo.inner().statuses(Some(&mut options))?;
    // Comparing contents to pair a deletion with an addition costs as much as
    // reading every changed file, so it only runs when such a pair exists.
    let pairing_possible = statuses
        .iter()
        .any(|item| item.status().contains(Status::WT_DELETED))
        && statuses
            .iter()
            .any(|item| item.status().contains(Status::WT_NEW));
    if pairing_possible {
        options.renames_index_to_workdir(true);
        let renamed = repo.inner().statuses(Some(&mut options))?;
        return Ok(collect(&renamed));
    }
    Ok(collect(&statuses))
}

fn collect(statuses: &git2::Statuses<'_>) -> Vec<StatusEntry> {
    let mut entries = Vec::with_capacity(statuses.len());
    for item in statuses.iter() {
        let flags = item.status();
        let path = item.path().unwrap_or_default().to_owned();
        let renamed_from =
            if flags.contains(Status::INDEX_RENAMED) || flags.contains(Status::WT_RENAMED) {
                item.head_to_index()
                    .and_then(|diff| diff.old_file().path())
                    .or_else(|| {
                        item.index_to_workdir()
                            .and_then(|diff| diff.old_file().path())
                    })
                    .map(|p| p.to_string_lossy().into_owned())
            } else {
                None
            };
        // Split the combined flags into their staged and unstaged halves.
        let index_flags = flags
            & (Status::INDEX_NEW
                | Status::INDEX_MODIFIED
                | Status::INDEX_DELETED
                | Status::INDEX_RENAMED
                | Status::INDEX_TYPECHANGE);
        let worktree_flags = flags
            & (Status::WT_NEW
                | Status::WT_MODIFIED
                | Status::WT_DELETED
                | Status::WT_TYPECHANGE
                | Status::WT_RENAMED);
        entries.push(StatusEntry {
            path,
            renamed_from,
            index_status: status_name(index_flags),
            worktree_status: status_name(worktree_flags),
            untracked: flags.contains(Status::WT_NEW),
        });
    }
    entries
}

/// Counts by category, for a compact summary line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatusSummary {
    /// Paths with staged changes.
    pub staged: usize,
    /// Paths with unstaged changes.
    pub unstaged: usize,
    /// Untracked paths.
    pub untracked: usize,
    /// Conflicted paths.
    pub conflicted: usize,
}

/// Summarizes a status listing.
pub fn summary(entries: &[StatusEntry]) -> StatusSummary {
    let mut out = StatusSummary::default();
    for entry in entries {
        if entry.index_status != "clean" {
            out.staged += 1;
        }
        if entry.worktree_status != "clean" && !entry.untracked {
            out.unstaged += 1;
        }
        if entry.untracked {
            out.untracked += 1;
        }
        if entry.index_status.contains("conflicted") || entry.worktree_status.contains("conflicted")
        {
            out.conflicted += 1;
        }
    }
    out
}
