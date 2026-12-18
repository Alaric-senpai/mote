// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for multi-repository workspaces, run against
//! temporary repositories.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use mote_core::commit::CommitOptions;
use mote_core::repo::Repo;
use mote_workspace::{
    RepositoryState, Workspace, WorkspaceRegistry, bulk_fetch, bulk_status, search, status_all,
    status_for,
};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A repository in a temporary directory, removed when the test ends.
struct Fixture {
    root: PathBuf,
    repo: Repo,
}

impl Fixture {
    fn new(label: &str) -> Self {
        let name = format!(
            "mote-workspace-{label}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        );
        let root = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&root);
        let repo = mote_core::repo::init(&root).expect("repository created");
        let mut config = repo.inner().config().expect("configuration");
        config.set_str("user.name", "Mote Test").expect("name");
        config
            .set_str("user.email", "test@mote.invalid")
            .expect("email");
        config.set_str("commit.gpgsign", "false").expect("signing");
        config
            .set_str("core.autocrlf", "false")
            .expect("line endings");
        config.set_str("core.eol", "lf").expect("line endings");
        Self { root, repo }
    }

    fn write(&self, path: &str, content: &str) {
        let absolute = self.root.join(path);
        if let Some(parent) = absolute.parent() {
            std::fs::create_dir_all(parent).expect("directory");
        }
        std::fs::write(&absolute, content).expect("file written");
    }

    fn commit_all(&self, message: &str) {
        let mut index = self.repo.inner().index().expect("index");
        index
            .add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)
            .expect("staging");
        index.write().expect("index written");
        mote_core::commit::commit(&self.repo, message, &CommitOptions { amend: false })
            .expect("commit created");
    }

    fn path(&self) -> &Path {
        &self.root
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn registry_dedupes_repositories_and_removes_them() {
    let alpha = Fixture::new("alpha");
    alpha.write("README.md", "alpha\n");
    alpha.commit_all("Initial alpha commit");

    let mut workspace = Workspace::new("Client work");
    assert!(workspace.add_repository(alpha.path()));
    assert!(
        !workspace.add_repository(alpha.path()),
        "duplicate paths are ignored"
    );
    assert_eq!(workspace.len(), 1);
    assert!(workspace.contains(alpha.path()));

    assert!(workspace.remove_repository(alpha.path()));
    assert!(!workspace.contains(alpha.path()));
    assert!(workspace.is_empty());
}

#[test]
fn registry_holds_named_workspaces() {
    let alpha = Fixture::new("named");
    alpha.write("README.md", "alpha\n");
    alpha.commit_all("Initial commit");

    let mut registry = WorkspaceRegistry::new();
    assert!(registry.create_workspace("Client work"));
    assert!(
        !registry.create_workspace("Client work"),
        "duplicate names are rejected"
    );
    assert!(registry.add_repository("Client work", alpha.path()));
    assert!(!registry.add_repository("Missing workspace", alpha.path()));
    assert_eq!(
        registry.workspace("Client work").expect("workspace").len(),
        1
    );
    assert_eq!(registry.workspaces().len(), 1);
}

#[test]
fn status_reports_branch_dirty_and_conflicts() {
    let alpha = Fixture::new("dirty");
    alpha.write("src/lib.rs", "pub fn alpha() {}\n");
    alpha.commit_all("Add token refresh");
    alpha.write("notes.txt", "uncommitted\n");

    let status = status_for(alpha.path());
    assert_eq!(
        status.state,
        RepositoryState::Ready,
        "error: {:?}",
        status.error
    );
    assert_eq!(status.head_branch.as_deref(), Some("main"));
    assert!(!status.head_oid.is_empty());
    assert!(
        status.dirty_count >= 1,
        "untracked file should count as dirty"
    );
    assert_eq!(status.conflict_count, 0);
    assert!(status.worktree_count >= 1);
}

#[test]
fn search_finds_commits_files_and_names_across_repositories() {
    let alpha = Fixture::new("search-alpha");
    alpha.write("src/refresh.rs", "pub fn refresh() {}\n");
    alpha.commit_all("Add token refresh rotation");
    alpha.write("draft.md", "draft\n");

    let beta = Fixture::new("search-beta");
    beta.write("Cargo.toml", "[package]\n");
    beta.commit_all("Bump dependency versions");

    let mut workspace = Workspace::new("Search");
    workspace.add_repository(alpha.path());
    workspace.add_repository(beta.path());

    let token_hits = search(&workspace, "token", 20);
    assert!(
        token_hits
            .iter()
            .any(|hit| hit.text.contains("token") && hit.repo_path == canonical(alpha.path())),
        "expected a commit hit for token, got {token_hits:?}"
    );

    let file_hits = search(&workspace, "draft", 20);
    assert!(
        file_hits.iter().any(|hit| hit.text == "draft.md"),
        "expected a changed-file hit, got {file_hits:?}"
    );

    let bump_hits = search(&workspace, "BUMP", 20);
    assert!(
        bump_hits
            .iter()
            .any(|hit| hit.repo_path == canonical(beta.path())),
        "expected a case-insensitive hit in the second repository, got {bump_hits:?}"
    );

    assert!(
        search(&workspace, "", 20).is_empty(),
        "empty queries return no hits"
    );
    assert!(
        search(&workspace, "token", 0).is_empty(),
        "a zero limit returns no hits"
    );
}

#[test]
fn bulk_status_reports_a_result_for_each_repository() {
    let alpha = Fixture::new("bulk-alpha");
    alpha.write("README.md", "alpha\n");
    alpha.commit_all("Initial alpha");

    let beta = Fixture::new("bulk-beta");
    beta.write("README.md", "beta\n");
    beta.commit_all("Initial beta");
    beta.write("local.txt", "dirty\n");

    let mut workspace = Workspace::new("Bulk");
    workspace.add_repository(alpha.path());
    workspace.add_repository(beta.path());

    let results = bulk_status(&workspace);
    assert_eq!(results.len(), 2);
    assert!(
        results.iter().all(|result| result.ok),
        "all results succeed: {results:?}"
    );
    assert!(
        results
            .iter()
            .any(|result| result.detail.contains("1 dirty")),
        "the dirty repository reports its count: {results:?}"
    );

    let statuses = status_all(&workspace);
    assert_eq!(statuses.len(), 2);
    assert!(
        statuses
            .iter()
            .all(|status| status.state == RepositoryState::Ready)
    );
}

#[test]
fn bulk_fetch_without_remotes_succeeds_with_a_note() {
    let alpha = Fixture::new("fetch");
    alpha.write("README.md", "alpha\n");
    alpha.commit_all("Initial commit");

    let mut workspace = Workspace::new("Fetch");
    workspace.add_repository(alpha.path());

    let results = bulk_fetch(&workspace);
    assert_eq!(results.len(), 1);
    assert!(
        results[0].ok,
        "fetch without remotes succeeds: {:?}",
        results[0].detail
    );
    assert!(results[0].detail.contains("No remotes"));
}

#[test]
fn status_for_a_missing_path_is_failed_not_a_panic() {
    let missing =
        std::env::temp_dir().join(format!("mote-workspace-missing-{}", std::process::id()));
    let status = status_for(&missing);
    assert_eq!(status.state, RepositoryState::Failed);
    assert!(status.error.is_some());
}

fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}
