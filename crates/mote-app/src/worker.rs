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

use mote_core::bisect::BisectState;
use mote_core::blame::BlameHunk;
use mote_core::graph::{CommitInfo, LanedCommit};
use mote_core::refs::{BranchInfo, ReflogEntry, StashEntry, TagInfo};
use mote_core::status::StatusEntry;
use mote_core::tree::TreeEntry;
use mote_core::worktree::WorktreeInfo;
use std::sync::mpsc::Sender;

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
    /// Linked worktrees of the repository.
    pub worktrees: Vec<WorktreeInfo>,
    /// Current bisect session state.
    pub bisect: BisectState,
    /// Root tree entries at HEAD.
    pub tree: Vec<TreeEntry>,
    /// Remote names and their fetch URLs.
    pub remotes: Vec<(String, String)>,
    /// File whose history and blame are loaded, when one is known.
    pub history_path: Option<String>,
    /// Recent commits touching `history_path`.
    pub history: Vec<CommitInfo>,
    /// Blame hunks for `history_path` at HEAD.
    pub blame: Vec<BlameHunk>,
    /// Installed client hooks.
    pub hooks: Vec<mote_gitcli::hooks::Hook>,
    /// Submodules registered in the repository.
    pub submodules: Vec<mote_gitcli::submodule::SubmoduleStatus>,
    /// Files tracked by Git LFS in the index.
    pub lfs_files: Vec<mote_gitcli::lfs::LfsFile>,
    /// Paths with unresolved index conflicts.
    pub conflicts: Vec<String>,
    /// Whether a rebase, merge, cherry-pick or revert is in progress, with its todo lines.
    pub rebase_todo: Vec<String>,
    /// Whether an operation is waiting to be resolved.
    pub rebase_in_progress: bool,
}

/// Loads one owned snapshot from `path` on a worker thread.
pub fn load_snapshot(path: PathBuf) -> Result<RepoSnapshot, String> {
    let mut repo = mote_core::repo::open(&path).map_err(|e| e.to_string())?;
    Ok(snapshot_from(&mut repo, path))
}

/// Loads cheap repository metadata without expensive working-tree/history scans.
pub fn load_quick_snapshot(path: PathBuf) -> Result<RepoSnapshot, String> {
    let mut repo = mote_core::repo::open(&path).map_err(|e| e.to_string())?;
    let head_branch = repo.head_branch();
    let head_oid = repo
        .head_oid()
        .map(|oid| {
            let text = oid.to_string();
            text.chars().take(7).collect()
        })
        .unwrap_or_default();
    let branches = mote_core::refs::branches(&repo).unwrap_or_default();
    let tags = mote_core::refs::tags(&repo).unwrap_or_default();
    let stash = mote_core::refs::stash_list(&mut repo).unwrap_or_default();
    let reflog = mote_core::refs::reflog(&repo, "HEAD").unwrap_or_default();
    let worktrees = mote_core::worktree::list(&repo).unwrap_or_default();
    let bisect = mote_core::bisect::state(&repo).unwrap_or(BisectState {
        active: false,
        original_head: None,
        bad: None,
        good: Vec::new(),
    });
    let remotes: Vec<(String, String)> = repo
        .inner()
        .remotes()
        .ok()
        .map(|names| {
            names
                .iter()
                .flatten()
                .flatten()
                .map(|name| {
                    let url = repo
                        .inner()
                        .find_remote(name)
                        .ok()
                        .and_then(|remote| remote.url().ok().map(str::to_owned))
                        .unwrap_or_default();
                    (name.to_owned(), url)
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(RepoSnapshot {
        path,
        head_branch,
        head_oid,
        graph: Vec::new(),
        status: Vec::new(),
        branches,
        tags,
        stash,
        reflog,
        worktrees,
        bisect,
        tree: Vec::new(),
        remotes,
        history_path: None,
        history: Vec::new(),
        blame: Vec::new(),
        hooks: Vec::new(),
        submodules: Vec::new(),
        lfs_files: Vec::new(),
        conflicts: Vec::new(),
        rebase_todo: Vec::new(),
        rebase_in_progress: false,
    })
}

fn snapshot_from(repo: &mut mote_core::Repo, path: PathBuf) -> RepoSnapshot {
    let head_branch = repo.head_branch();
    let head_oid = repo
        .head_oid()
        .map(|oid| {
            let text = oid.to_string();
            text.chars().take(7).collect()
        })
        .unwrap_or_default();
    let graph = mote_core::graph::load_chunk(repo, 0, 200).unwrap_or_default();
    let status = mote_core::status::status(repo).unwrap_or_default();
    let branches = mote_core::refs::branches(repo).unwrap_or_default();
    let tags = mote_core::refs::tags(repo).unwrap_or_default();
    let stash = mote_core::refs::stash_list(repo).unwrap_or_default();
    let reflog = mote_core::refs::reflog(&*repo, "HEAD").unwrap_or_default();
    let worktrees = mote_core::worktree::list(repo).unwrap_or_default();
    let bisect = mote_core::bisect::state(repo).unwrap_or(BisectState {
        active: false,
        original_head: None,
        bad: None,
        good: Vec::new(),
    });
    let tree = mote_core::tree::list_tree(repo, "HEAD", "").unwrap_or_default();
    let remotes: Vec<(String, String)> = repo
        .inner()
        .remotes()
        .ok()
        .map(|names| {
            names
                .iter()
                .filter_map(|name| {
                    let name = name.ok()??;
                    let url = repo
                        .inner()
                        .find_remote(name)
                        .ok()
                        .and_then(|remote| remote.url().ok().map(str::to_owned))
                        .unwrap_or_default();
                    Some((name.to_owned(), url))
                })
                .collect()
        })
        .unwrap_or_default();
    let history_path = status.first().map(|entry| entry.path.clone()).or_else(|| {
        tree.iter()
            .find(|entry| !entry.is_dir)
            .map(|entry| entry.name.clone())
    });
    let (history, blame) = match &history_path {
        Some(file) => (
            mote_core::history::file_history(repo, file, 50).unwrap_or_default(),
            mote_core::blame::blame_file(repo, file).unwrap_or_default(),
        ),
        None => (Vec::new(), Vec::new()),
    };
    let conflicts = repo
        .inner()
        .index()
        .ok()
        .and_then(|index| mote_core::ops::conflict_paths(&index).ok())
        .unwrap_or_default();
    let rebase_in_progress = mote_gitcli::rebase::in_progress(&path);
    let rebase_todo = if rebase_in_progress {
        let gitdir = repo.inner().path().to_path_buf();
        [
            "rebase-merge/git-rebase-todo",
            "rebase-apply/git-rebase-todo",
        ]
        .iter()
        .find_map(|name| {
            mote_gitcli::rebase::read_todo(&gitdir.join(name))
                .ok()
                .map(|entries| entries.iter().map(|e| e.line()).collect::<Vec<_>>())
        })
        .unwrap_or_default()
    } else {
        Vec::new()
    };
    let hooks = mote_gitcli::hooks::list(&path).unwrap_or_default();
    let submodules = mote_gitcli::submodule::status(&path).unwrap_or_default();
    let lfs_files = mote_gitcli::lfs::list(&path).unwrap_or_default();
    RepoSnapshot {
        path,
        head_branch,
        head_oid,
        graph,
        status,
        branches,
        tags,
        stash,
        reflog,
        worktrees,
        bisect,
        tree,
        remotes,
        history_path,
        history,
        blame,
        hooks,
        submodules,
        lfs_files,
        conflicts,
        rebase_todo,
        rebase_in_progress,
    }
}

/// One mutating repository operation, applied on a worker thread.
#[derive(Debug, Clone)]
pub enum RepoAction {
    /// Stage one file from the working tree into the index.
    StageFile(String),
    /// Remove one file from the index, keeping the working-tree copy.
    UnstageFile(String),
    /// Switch HEAD to an existing local branch.
    CheckoutBranch(String),
    /// Create a branch at a start revision.
    CreateBranch(String, String),
    /// Delete a local branch.
    DeleteBranch(String),
    /// Create a lightweight or annotated tag.
    CreateTag(String, String, Option<String>),
    /// Delete a tag.
    DeleteTag(String),
    /// Save the current working-tree changes as a stash entry.
    StashSave(String),
    /// Apply a stash entry without dropping it.
    StashApply(usize),
    /// Apply a stash entry and drop it.
    StashPop(usize),
    /// Drop a stash entry without applying it.
    StashDrop(usize),
    /// Start a bisect session between a bad and a good revision.
    BisectStart(String, String),
    /// Mark the current bisect candidate as good or bad.
    BisectMark(bool),
    /// End the current bisect session.
    BisectReset,
    /// Fetch one remote without supplying credentials.
    FetchRemote(String),
    /// Merge a branch into HEAD.
    MergeBranch(String),
    /// Cherry-pick one commit onto HEAD.
    CherryPick(String),
    /// Revert one commit with a new commit.
    RevertCommit(String),
    /// Reset HEAD to a target revision, discarding local changes.
    ResetHard(String),
    /// Create a linked worktree at a path on a new branch.
    CreateWorktree(String, String),
    /// Remove a linked worktree by name.
    RemoveWorktree(String),
    /// Abort the rebase waiting to be resolved.
    RebaseAbort,
    /// Continue the rebase after resolving a conflict.
    RebaseContinue,
    /// Skip the commit that stopped the rebase.
    RebaseSkip,
}

/// Applies one action inside a worker and returns the refreshed snapshot.
pub fn apply_action(path: PathBuf, action: RepoAction) -> Result<RepoSnapshot, String> {
    let mut repo = mote_core::repo::open(&path).map_err(|e| e.to_string())?;
    let result: Result<(), String> = match &action {
        RepoAction::StageFile(file) => {
            mote_core::staging::stage_file(&repo, file).map_err(|e| e.to_string())
        }
        RepoAction::UnstageFile(file) => {
            mote_core::staging::unstage_file(&repo, file).map_err(|e| e.to_string())
        }
        RepoAction::CheckoutBranch(name) => {
            mote_core::refs::checkout_branch(&repo, name).map_err(|e| e.to_string())
        }
        RepoAction::CreateBranch(name, start) => mote_core::refs::create_branch(&repo, name, start)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        RepoAction::DeleteBranch(name) => {
            mote_core::refs::delete_branch(&repo, name).map_err(|e| e.to_string())
        }
        RepoAction::CreateTag(name, target, message) => {
            mote_core::refs::create_tag(&repo, name, target, message.as_deref())
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        RepoAction::DeleteTag(name) => {
            mote_core::refs::delete_tag(&repo, name).map_err(|e| e.to_string())
        }
        RepoAction::StashSave(message) => mote_core::refs::stash_save(&mut repo, message)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        RepoAction::StashApply(index) => {
            mote_core::refs::stash_apply(&mut repo, *index).map_err(|e| e.to_string())
        }
        RepoAction::StashPop(index) => {
            mote_core::refs::stash_pop(&mut repo, *index).map_err(|e| e.to_string())
        }
        RepoAction::StashDrop(index) => {
            mote_core::refs::stash_drop(&mut repo, *index).map_err(|e| e.to_string())
        }
        RepoAction::BisectStart(bad, good) => mote_core::bisect::start(&repo, bad, good)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        RepoAction::BisectMark(good) => mote_core::bisect::mark(&repo, *good, None)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        RepoAction::BisectReset => mote_core::bisect::reset(&repo).map_err(|e| e.to_string()),
        RepoAction::FetchRemote(name) => {
            mote_core::remotes::fetch(&repo, name, None).map_err(|e| e.to_string())
        }
        RepoAction::MergeBranch(name) => mote_core::ops::merge(&repo, name)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        RepoAction::CherryPick(target) => mote_core::ops::cherry_pick(&repo, target)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        RepoAction::RevertCommit(target) => mote_core::ops::revert(&repo, target)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        RepoAction::ResetHard(target) => {
            mote_core::ops::reset(&repo, target, mote_core::ops::ResetKind::Hard)
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        RepoAction::CreateWorktree(name, dir) => {
            mote_core::worktree::create(&repo, name, std::path::Path::new(dir), None)
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        RepoAction::RebaseAbort => mote_gitcli::rebase::abort(&path).map_err(|e| e.to_string()),
        RepoAction::RebaseContinue => mote_gitcli::rebase::resume(&path).map_err(|e| e.to_string()),
        RepoAction::RebaseSkip => mote_gitcli::rebase::skip(&path).map_err(|e| e.to_string()),
        RepoAction::RemoveWorktree(name) => {
            let listed = mote_core::worktree::list(&repo).unwrap_or_default();
            match listed.iter().find(|entry| &entry.name == name) {
                Some(entry) => {
                    mote_core::worktree::remove(&repo, name, &entry.path).map_err(|e| e.to_string())
                }
                None => Err(format!("worktree not found: {name}")),
            }
        }
    };
    result?;
    Ok(snapshot_from(&mut repo, path))
}

/// Spawns an action thread and returns its result channel.
pub fn spawn_action(path: PathBuf, action: RepoAction) -> Receiver<Result<RepoSnapshot, String>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let _ = tx.send(apply_action(path, action));
    });
    rx
}

/// Spawns the loader thread and returns its result channel.
pub fn spawn_load(path: PathBuf) -> Receiver<Result<RepoSnapshot, String>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        // Send cheap metadata first so the repository view renders immediately.
        if let Ok(quick) = load_quick_snapshot(path.clone())
            && tx.send(Ok(quick)).is_err()
        {
            return;
        }
        let _ = tx.send(load_snapshot(path));
    });
    rx
}

/// Spawns a worker that inspects every repository in a workspace.
///
/// Each repository is opened and read inside this worker thread and sent
/// back over the channel as it completes, one entry per path in input order.
/// A repository that cannot be read reports a failed state instead of failing
/// the whole workspace, and one slow repository does not block the others from
/// appearing in the interface.
pub fn spawn_workspace_status(paths: Vec<PathBuf>) -> Receiver<mote_workspace::RepositoryStatus> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        // First pass: quick metadata so branch/remote/sync/worktrees appear fast.
        for path in &paths {
            let status = match mote_workspace::quick_status(path) {
                Ok(status) => status,
                Err(error) => mote_workspace::RepositoryStatus {
                    name: path
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string()),
                    path: path.clone(),
                    state: mote_workspace::RepositoryState::Failed,
                    error: Some(error.to_string()),
                    ..mote_workspace::RepositoryStatus::default()
                },
            };
            if tx.send(status).is_err() {
                return;
            }
        }
        // Second pass: full status (working tree changes/conflicts) which can be slower.
        for path in &paths {
            let status = mote_workspace::status_for(path);
            if tx.send(status).is_err() {
                return;
            }
        }
    });
    rx
}

/// Runs a cross-repository search over `paths` on a worker thread.
pub fn spawn_workspace_search(
    paths: Vec<PathBuf>,
    query: String,
    limit: usize,
) -> Receiver<Vec<mote_workspace::SearchHit>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let workspace = mote_workspace::Workspace::from_paths("search", paths);
        let _ = tx.send(mote_workspace::search(&workspace, &query, limit));
    });
    rx
}

/// Runs a bulk fetch or status pass over `paths` on a worker thread.
pub fn spawn_workspace_bulk(
    paths: Vec<PathBuf>,
    fetch: bool,
) -> Receiver<Vec<mote_workspace::BulkOutcome>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let workspace = mote_workspace::Workspace::from_paths("bulk", paths);
        let outcomes = if fetch {
            mote_workspace::bulk_fetch(&workspace)
        } else {
            mote_workspace::bulk_status(&workspace)
        };
        let _ = tx.send(outcomes);
    });
    rx
}

/// Kept private so worker helpers share the channel type without importing it twice.
#[allow(dead_code)]
fn report<T>(tx: &Sender<T>, value: T) {
    let _ = tx.send(value);
}
