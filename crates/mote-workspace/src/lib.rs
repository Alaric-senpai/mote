// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspaces and multi-repository state. A workspace groups repositories
//! and coordinates their status, search index and bulk operations. Every
//! bulk operation reports a result for each repository it touches.
#![forbid(unsafe_code)]

use std::fmt;
use std::path::{Path, PathBuf};

/// The state of one repository inside a workspace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RepositoryState {
    /// The repository has not been opened yet.
    Unopened,
    /// The repository was opened and inspected successfully.
    Ready,
    /// Opening or inspecting the repository failed.
    Failed,
}

/// An error reported by a workspace operation.
#[derive(Debug)]
pub enum WorkspaceError {
    /// The named workspace does not exist.
    WorkspaceNotFound(String),
    /// Opening or inspecting a repository failed.
    Core(mote_core::CoreError),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WorkspaceNotFound(name) => write!(formatter, "workspace not found: {name}"),
            Self::Core(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for WorkspaceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::WorkspaceNotFound(_) => None,
            Self::Core(error) => Some(error),
        }
    }
}

impl From<mote_core::CoreError> for WorkspaceError {
    fn from(error: mote_core::CoreError) -> Self {
        Self::Core(error)
    }
}

/// A repository registered in a workspace.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoRef {
    /// The directory that contains the repository.
    pub path: PathBuf,
    /// The name shown to the user, derived from the directory by default.
    pub display_name: String,
}

impl RepoRef {
    /// Registers the repository at `path`, naming it after its directory.
    pub fn new(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref().to_path_buf();
        let display_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        Self { path, display_name }
    }

    /// Registers the repository at `path` under an explicit display name.
    pub fn with_name(path: impl AsRef<Path>, display_name: impl Into<String>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            display_name: display_name.into(),
        }
    }
}

/// A named group of repositories.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Workspace {
    /// The workspace name.
    name: String,
    /// The registered repositories, in registration order.
    repositories: Vec<RepoRef>,
}

impl Workspace {
    /// Creates an empty workspace with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            repositories: Vec::new(),
        }
    }

    /// Creates a workspace prefilled with the repositories at `paths`.
    pub fn from_paths(
        name: impl Into<String>,
        paths: impl IntoIterator<Item = impl AsRef<Path>>,
    ) -> Self {
        let mut workspace = Self::new(name);
        for path in paths {
            workspace.add_repository(path);
        }
        workspace
    }

    /// The workspace name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The registered repositories.
    pub fn repositories(&self) -> &[RepoRef] {
        &self.repositories
    }

    /// How many repositories are registered.
    pub fn len(&self) -> usize {
        self.repositories.len()
    }

    /// Whether no repositories are registered.
    pub fn is_empty(&self) -> bool {
        self.repositories.is_empty()
    }

    /// Registers the repository at `path`. Returns `false` when an equal
    /// path (compared after resolving symlinks where possible) is already
    /// registered.
    pub fn add_repository(&mut self, path: impl AsRef<Path>) -> bool {
        let reference = RepoRef::new(path);
        if self.contains(&reference.path) {
            return false;
        }
        self.repositories.push(reference);
        true
    }

    /// Removes the repository at `path`. Returns whether one was removed.
    pub fn remove_repository(&mut self, path: impl AsRef<Path>) -> bool {
        let wanted = canonical(path.as_ref());
        let before = self.repositories.len();
        self.repositories
            .retain(|reference| canonical(&reference.path) != wanted);
        self.repositories.len() != before
    }

    /// Whether the repository at `path` is registered.
    pub fn contains(&self, path: impl AsRef<Path>) -> bool {
        let wanted = canonical(path.as_ref());
        self.repositories
            .iter()
            .any(|reference| canonical(&reference.path) == wanted)
    }
}

/// A collection of named workspaces.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WorkspaceRegistry {
    /// The registered workspaces, in creation order.
    workspaces: Vec<Workspace>,
}

impl WorkspaceRegistry {
    /// Creates an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Every registered workspace.
    pub fn workspaces(&self) -> &[Workspace] {
        &self.workspaces
    }

    /// Looks up a workspace by name.
    pub fn workspace(&self, name: &str) -> Option<&Workspace> {
        self.workspaces
            .iter()
            .find(|workspace| workspace.name() == name)
    }

    /// Creates an empty workspace. Returns `false` when the name is taken.
    pub fn create_workspace(&mut self, name: impl Into<String>) -> bool {
        let name = name.into();
        if self.workspace(&name).is_some() {
            return false;
        }
        self.workspaces.push(Workspace::new(name));
        true
    }

    /// Registers a repository in the named workspace.
    pub fn add_repository(&mut self, workspace: &str, path: impl AsRef<Path>) -> bool {
        match self
            .workspaces
            .iter_mut()
            .find(|candidate| candidate.name() == workspace)
        {
            Some(workspace) => workspace.add_repository(path),
            None => false,
        }
    }

    /// Removes a repository from the named workspace.
    pub fn remove_repository(&mut self, workspace: &str, path: impl AsRef<Path>) -> bool {
        match self
            .workspaces
            .iter_mut()
            .find(|candidate| candidate.name() == workspace)
        {
            Some(workspace) => workspace.remove_repository(path),
            None => false,
        }
    }
}

/// The inspected state of one repository.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryStatus {
    /// The repository directory.
    pub path: PathBuf,
    /// The display name of the repository.
    pub name: String,
    /// Whether the repository could be inspected.
    pub state: RepositoryState,
    /// Why inspection failed, when it did.
    pub error: Option<String>,
    /// The checked-out branch, when HEAD is attached to one.
    pub head_branch: Option<String>,
    /// The short identifier of HEAD, when readable.
    pub head_oid: String,
    /// How many files differ from HEAD (staged, unstaged or untracked).
    pub dirty_count: usize,
    /// How many paths carry unresolved conflicts.
    pub conflict_count: usize,
    /// How many worktrees the repository has.
    pub worktree_count: usize,
    /// The URL of the first configured remote, when one exists.
    pub remote_url: Option<String>,
    /// Commits on the current branch not on its upstream.
    pub ahead: usize,
    /// Commits on the upstream not on the current branch.
    pub behind: usize,
}

impl Default for RepositoryStatus {
    fn default() -> Self {
        Self {
            path: PathBuf::new(),
            name: String::new(),
            state: RepositoryState::Unopened,
            error: None,
            head_branch: None,
            head_oid: String::new(),
            dirty_count: 0,
            conflict_count: 0,
            worktree_count: 0,
            remote_url: None,
            ahead: 0,
            behind: 0,
        }
    }
}

/// What a search hit matched.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SearchKind {
    /// A repository name or path.
    Repository,
    /// A branch name.
    Branch,
    /// A commit summary.
    Commit,
    /// A changed file path.
    File,
}

/// One cross-repository search result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchHit {
    /// The repository the hit belongs to.
    pub repo_path: PathBuf,
    /// The display name of that repository.
    pub repo_name: String,
    /// What matched.
    pub kind: SearchKind,
    /// The matched text.
    pub text: String,
    /// Extra context, such as the commit author or short identifier.
    pub detail: String,
}

/// The result of running one bulk operation on one repository.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BulkOutcome {
    /// The repository the operation ran on.
    pub path: PathBuf,
    /// The display name of that repository.
    pub name: String,
    /// Whether the operation succeeded.
    pub ok: bool,
    /// A short human-readable summary of the result.
    pub detail: String,
}

/// Inspects the repository at `path`, reporting failure instead of
/// returning an error so bulk views can show every repository.
pub fn status_for(path: impl AsRef<Path>) -> RepositoryStatus {
    let path = path.as_ref();
    let name = RepoRef::new(path).display_name;
    match try_status(path) {
        Ok(mut status) => {
            status.name = name;
            status
        }
        Err(error) => RepositoryStatus {
            path: path.to_path_buf(),
            name,
            state: RepositoryState::Failed,
            error: Some(error.to_string()),
            ..RepositoryStatus::default()
        },
    }
}

/// Inspects quick repository metadata (branch, remote, sync, worktrees).
///
/// This avoids the expensive working-tree status scan so callers can show
/// useful information immediately.
pub fn quick_status(path: impl AsRef<Path>) -> Result<RepositoryStatus, WorkspaceError> {
    let path = path.as_ref();
    let repo = mote_core::repo::open(path)?;
    let head_oid = repo
        .head_oid()
        .map(|oid| {
            let full = oid.to_string();
            full.chars().take(7).collect()
        })
        .unwrap_or_default();
    // libgit2 lists only linked worktrees; the main worktree is implicit.
    let worktree_count = mote_core::worktree::list(&repo)
        .map(|worktrees| worktrees.len() + 1)
        .unwrap_or(1);
    let mut remote_url = None;
    if let Ok(names) = repo.inner().remotes() {
        for name in names.iter().flatten().flatten() {
            if let Ok(remote) = repo.inner().find_remote(name)
                && let Ok(url) = remote.url()
            {
                remote_url = Some(url.to_owned());
                break;
            }
        }
    }
    let (ahead, behind) = repo
        .inner()
        .head()
        .ok()
        .and_then(|head| {
            if !head.is_branch() {
                return None;
            }
            let branch = git2::Branch::wrap(head);
            let upstream = branch.upstream().ok()?;
            let local_oid = branch.get().target()?;
            let upstream_oid = upstream.get().target()?;
            repo.inner()
                .graph_ahead_behind(local_oid, upstream_oid)
                .ok()
        })
        .unwrap_or((0, 0));
    let head_branch = repo.head_branch();
    Ok(RepositoryStatus {
        path: path.to_path_buf(),
        name: RepoRef::new(path).display_name,
        state: RepositoryState::Ready,
        error: None,
        head_branch,
        head_oid,
        dirty_count: 0,
        conflict_count: 0,
        worktree_count,
        remote_url,
        ahead,
        behind,
    })
}

/// Inspects the repository at `path`, returning any error to the caller.
pub fn try_status(path: impl AsRef<Path>) -> Result<RepositoryStatus, WorkspaceError> {
    let path = path.as_ref();
    let mut status = quick_status(path)?;
    let repo = mote_core::repo::open(path)?;
    status.dirty_count = mote_core::status::status(&repo)
        .map(|entries| entries.len())
        .unwrap_or(0);
    status.conflict_count = repo
        .inner()
        .index()
        .ok()
        .and_then(|index| mote_core::ops::conflict_paths(&index).ok())
        .map(|paths| paths.len())
        .unwrap_or(0);
    Ok(status)
}

/// Inspects every repository in the workspace, in registration order.
#[must_use]
pub fn status_all(workspace: &Workspace) -> Vec<RepositoryStatus> {
    workspace
        .repositories()
        .iter()
        .map(|reference| status_for(&reference.path))
        .collect()
}

/// Runs a status inspection in every repository and reports one outcome
/// per repository.
#[must_use]
pub fn bulk_status(workspace: &Workspace) -> Vec<BulkOutcome> {
    status_all(workspace)
        .into_iter()
        .map(|status| {
            let ok = status.state == RepositoryState::Ready;
            let detail = match &status.error {
                Some(error) => error.clone(),
                None => format!(
                    "{} dirty · {} conflicts · {} worktrees",
                    status.dirty_count, status.conflict_count, status.worktree_count
                ),
            };
            BulkOutcome {
                path: status.path,
                name: status.name,
                ok,
                detail,
            }
        })
        .collect()
}

/// Fetches every remote of every repository and reports one outcome per
/// repository. Repositories without remotes succeed with a note.
#[must_use]
pub fn bulk_fetch(workspace: &Workspace) -> Vec<BulkOutcome> {
    workspace.repositories().iter().map(fetch_one).collect()
}

fn fetch_one(reference: &RepoRef) -> BulkOutcome {
    let outcome = |ok: bool, detail: String| BulkOutcome {
        path: reference.path.clone(),
        name: reference.display_name.clone(),
        ok,
        detail,
    };
    let repo = match mote_core::repo::open(&reference.path) {
        Ok(repo) => repo,
        Err(error) => return outcome(false, error.to_string()),
    };
    let remote_names: Vec<String> = repo
        .inner()
        .remotes()
        .ok()
        .map(|names| {
            names
                .iter()
                .filter_map(Result::ok)
                .filter_map(|name| name.map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    if remote_names.is_empty() {
        return outcome(true, "No remotes configured.".to_owned());
    }
    let fetched = remote_names.len();
    for name in &remote_names {
        if let Err(error) = mote_core::remotes::fetch(&repo, name, None) {
            return outcome(false, format!("{name}: {error}"));
        }
    }
    outcome(true, format!("Fetched {fetched} remote(s)."))
}

/// Searches repository names, branch names, recent commit summaries and
/// changed file paths across the workspace. Matching is case-insensitive
/// substring matching; an empty query or a zero limit returns no hits.
#[must_use]
pub fn search(workspace: &Workspace, query: &str, limit: usize) -> Vec<SearchHit> {
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    let needle = query.to_lowercase();
    let mut hits = Vec::new();
    for reference in workspace.repositories() {
        search_repository(reference, &needle, limit, &mut hits);
        if hits.len() >= limit {
            hits.truncate(limit);
            break;
        }
    }
    hits
}

fn search_repository(reference: &RepoRef, needle: &str, limit: usize, hits: &mut Vec<SearchHit>) {
    let mut push = |kind: SearchKind, text: String, detail: String| {
        if hits.len() < limit {
            hits.push(SearchHit {
                repo_path: reference.path.clone(),
                repo_name: reference.display_name.clone(),
                kind,
                text,
                detail,
            });
        }
    };
    if reference.display_name.to_lowercase().contains(needle)
        || reference
            .path
            .display()
            .to_string()
            .to_lowercase()
            .contains(needle)
    {
        push(
            SearchKind::Repository,
            reference.display_name.clone(),
            reference.path.display().to_string(),
        );
    }
    let Ok(repo) = mote_core::repo::open(&reference.path) else {
        return;
    };
    if let Ok(branches) = mote_core::refs::branches(&repo) {
        for branch in branches {
            if branch.name.to_lowercase().contains(needle) {
                push(
                    SearchKind::Branch,
                    branch.name.clone(),
                    branch.target.clone(),
                );
            }
        }
    }
    if let Ok(commits) = mote_core::graph::load_chunk(&repo, 0, 50) {
        for laned in &commits {
            if laned.commit.summary.to_lowercase().contains(needle) {
                push(
                    SearchKind::Commit,
                    laned.commit.summary.clone(),
                    format!("{} · {}", laned.commit.short_id, laned.commit.author),
                );
            }
        }
    }
    if let Ok(entries) = mote_core::status::status(&repo) {
        for entry in entries {
            if entry.path.to_lowercase().contains(needle) {
                push(
                    SearchKind::File,
                    entry.path.clone(),
                    format!(
                        "index {} · worktree {}",
                        entry.index_status, entry.worktree_status
                    ),
                );
            }
        }
    }
}

/// Resolves a path for comparison, falling back to the path itself when
/// it cannot be canonicalized (for example before it exists).
fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// A human-readable label for a repository state.
/// A repository discovered by scanning a folder.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiscoveredRepository {
    /// Display name for the repository.
    pub name: String,
    /// Absolute path to the repository working tree.
    pub path: PathBuf,
    /// Current branch name, or an empty string when unavailable.
    pub branch: String,
}

/// Expands a leading `~` in a folder path.
pub fn expand_folder_path(root: &str) -> Result<PathBuf, String> {
    let trimmed = root.trim();
    if trimmed.is_empty() {
        return Err("Enter a folder to scan.".to_owned());
    }
    if let Some(rest) = trimmed.strip_prefix("~/") {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .ok_or_else(|| "The home folder could not be resolved.".to_owned())?;
        Ok(PathBuf::from(home).join(rest))
    } else if trimmed == "~" {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .ok_or_else(|| "The home folder could not be resolved.".to_owned())
    } else {
        Ok(PathBuf::from(trimmed))
    }
}

/// Scans a folder for Git repositories up to two levels deep.
///
/// If the selected folder is itself a repository, it is returned directly.
pub fn scan_for_repositories(root: &str) -> Result<Vec<DiscoveredRepository>, String> {
    let base = expand_folder_path(root)?;
    if base.join(".git").exists() {
        let name = base
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| base.display().to_string());
        let branch = mote_core::repo::open(&base)
            .ok()
            .and_then(|repo| repo.head_branch())
            .unwrap_or_default();
        return Ok(vec![DiscoveredRepository {
            name,
            path: base,
            branch,
        }]);
    }
    let entries = std::fs::read_dir(&base)
        .map_err(|error| format!("Could not read {}: {error}", base.display()))?;
    let mut first_level: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    first_level.sort();
    let mut repos = Vec::new();
    for child in first_level {
        let mut candidates: Vec<(String, PathBuf)> = Vec::new();
        if child.join(".git").exists() {
            let name = child
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            candidates.push((name, child.clone()));
        } else if let Ok(grandchildren) = std::fs::read_dir(&child) {
            let mut nested: Vec<PathBuf> = grandchildren
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| path.is_dir() && path.join(".git").exists())
                .collect();
            nested.sort();
            let owner = child
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            for repo in nested {
                let repo_name = repo
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                candidates.push((format!("{owner}/{repo_name}"), repo));
            }
        }
        for (name, path) in candidates {
            let branch = mote_core::repo::open(&path)
                .ok()
                .and_then(|repo| repo.head_branch())
                .unwrap_or_default();
            repos.push(DiscoveredRepository { name, path, branch });
        }
    }
    Ok(repos)
}

impl RepositoryState {
    /// The short label shown in lists.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Unopened => "Not opened",
            Self::Ready => "Ready",
            Self::Failed => "Failed",
        }
    }
}

impl SearchKind {
    /// The short label shown next to a hit.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Repository => "Repository",
            Self::Branch => "Branch",
            Self::Commit => "Commit",
            Self::File => "Changed file",
        }
    }
}
