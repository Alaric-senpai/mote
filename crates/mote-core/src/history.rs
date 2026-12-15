// SPDX-License-Identifier: GPL-3.0-or-later

//! The history of a single file.

use std::collections::HashMap;

use git2::{DiffOptions, Sort};

use crate::error::CoreResult;
use crate::graph::commit_info;
use crate::repo::Repo;

/// Commits that touched a path, newest first, up to `limit`.
pub fn file_history(
    repo: &Repo,
    path: &str,
    limit: usize,
) -> CoreResult<Vec<crate::graph::CommitInfo>> {
    let refs: HashMap<String, Vec<String>> = HashMap::new();
    let mut walk = repo.inner().revwalk()?;
    walk.set_sorting(Sort::TIME)?;
    walk.push_head()?;
    let mut options = DiffOptions::new();
    options.pathspec(path);
    let mut out = Vec::new();
    for oid in walk {
        if out.len() >= limit {
            break;
        }
        let oid = oid?;
        let commit = repo.inner().find_commit(oid)?;
        let touched = if commit.parent_count() == 0 {
            let tree = commit.tree()?;
            repo.inner()
                .diff_tree_to_workdir_with_index(Some(&tree), None)?
                .deltas()
                .len()
                > 0
                && tree.get_path(std::path::Path::new(path)).is_ok()
        } else {
            let parent_tree = commit.parent(0)?.tree()?;
            let tree = commit.tree()?;
            let diff = repo.inner().diff_tree_to_tree(
                Some(&parent_tree),
                Some(&tree),
                Some(&mut options),
            )?;
            diff.deltas().len() > 0
        };
        if touched {
            out.push(commit_info(&commit, &refs));
        }
    }
    Ok(out)
}
