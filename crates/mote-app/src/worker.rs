// SPDX-License-Identifier: GPL-3.0-or-later

//! Background repository loading.
//!
//! A `mote_core::Repo` wraps a `git2::Repository`, which is not `Sync`, so
//! the repository is opened, read and dropped inside a single worker
//! thread. Only owned report data crosses back to the user-interface
//! thread over a channel.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use mote_core::graph::LanedCommit;
use mote_core::refs::{BranchInfo, ReflogEntry, StashEntry, TagInfo};
use mote_core::status::StatusEntry;

/// Owned snapshot of one repository, loaded off the user-interface thread.
#[derive(Debug, Clone)]
pub struct RepoSnapshot {
    /// Path of the repository working tree.
    pub path: PathBuf,
    /// Current branch name, when HEAD is attached to a branch.
    pub head_branch: Option<String>,
    /// Short identifier of the HEAD commit.
    pub head_oid: String,
    /// Recent commits with lane assignment for the graph.
    pub graph: Vec<LanedCommit>,
    /// Working-tree and index status entries.
    pub status: Vec<StatusEntry>,
    /// Local and remote-tracking branches.
    pub branches: Vec<BranchInfo>,
    /// Tags in the repository.
    pub tags: Vec<TagInfo>,
    /// Stash entries, newest first.
    pub stash: Vec<StashEntry>,
    /// Recent HEAD reflog entries, newest first.
    pub reflog: Vec<ReflogEntry>,
}

/// Loads one owned snapshot from `path` on a worker thread.
pub fn load_snapshot(path: PathBuf) -> Result<RepoSnapshot, String> {
    let mut repo = mote_core::repo::open(&path).map_err(|e| e.to_string())?;
    let head_branch = repo.head_branch();
    let head_oid = repo
        .head_oid()
        .map(|oid| {
            let text = oid.to_string();
            text.chars().take(7).collect()
        })
        .unwrap_or_default();
    let graph = mote_core::graph::load_chunk(&repo, 0, 200).unwrap_or_default();
    let status = mote_core::status::status(&repo).unwrap_or_default();
    let branches = mote_core::refs::branches(&repo).unwrap_or_default();
    let tags = mote_core::refs::tags(&repo).unwrap_or_default();
    let stash = mote_core::refs::stash_list(&mut repo).unwrap_or_default();
    let reflog = mote_core::refs::reflog(&repo, "HEAD").unwrap_or_default();
    Ok(RepoSnapshot {
        path,
        head_branch,
        head_oid,
        graph,
        status,
        branches,
        tags,
        stash,
        reflog,
    })
}

/// Spawns the loader thread and returns its result channel.
pub fn spawn_load(path: PathBuf) -> Receiver<Result<RepoSnapshot, String>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let _ = tx.send(load_snapshot(path));
    });
    rx
}
