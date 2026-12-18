// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for the Git engine, run against temporary repositories.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use mote_core::{OperationPlan, Repo};
use mote_core::{
    bisect, commit, diff, graph, history, ops, patch, refs, remotes, repo, staging, status, tree,
    worktree,
};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A repository in a temporary directory, removed when the test ends.
struct Fixture {
    root: PathBuf,
    repo: Repo,
    clock: i64,
    name: String,
}

impl Fixture {
    fn new() -> Self {
        let base = std::env::var_os("MOTE_TEST_TMP")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let name = format!(
            "mote-core-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        );
        let root = base.join(&name);
        let _ = std::fs::remove_dir_all(&root);
        let repo = repo::init(&root).expect("the repository should be created");
        let config = repo.inner().config().expect("configuration");
        let mut config = config;
        config.set_str("user.name", "Mote Test").expect("name");
        config
            .set_str("user.email", "test@mote.invalid")
            .expect("email");
        config.set_str("commit.gpgsign", "false").expect("signing");
        config
            .set_str("core.autocrlf", "false")
            .expect("line endings");
        config.set_str("core.eol", "lf").expect("line endings");
        Self {
            root,
            repo,
            clock: 1_700_000_000,
            name,
        }
    }

    fn signature(&mut self) -> git2::Signature<'static> {
        let time = git2::Time::new(self.clock, 0);
        self.clock += 60;
        git2::Signature::new("Mote Test", "test@mote.invalid", &time).expect("signature")
    }

    fn write(&self, path: &str, content: &str) {
        let absolute = self.root.join(path);
        if let Some(parent) = absolute.parent() {
            std::fs::create_dir_all(parent).expect("directory");
        }
        std::fs::write(&absolute, content).expect("file");
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.root.join(path)).expect("file")
    }

    /// Stages every tracked change and commits it.
    fn commit(&mut self, message: &str) -> String {
        let signature = self.signature();
        let mut index = self.repo.inner().index().expect("index");
        index
            .add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)
            .expect("staging");
        index.write().expect("index write");
        let tree_oid = index.write_tree().expect("tree");
        let tree = self.repo.inner().find_tree(tree_oid).expect("tree lookup");
        let parents: Vec<git2::Commit<'_>> = match self.repo.inner().head() {
            Ok(head) => vec![head.peel_to_commit().expect("commit")],
            Err(_) => Vec::new(),
        };
        let parent_refs: Vec<&git2::Commit<'_>> = parents.iter().collect();
        self.repo
            .inner()
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                message,
                &tree,
                &parent_refs,
            )
            .expect("commit")
            .to_string()
    }

    fn commit_file(&mut self, path: &str, content: &str, message: &str) -> String {
        self.write(path, content);
        self.commit(message)
    }

    fn sibling(&self, suffix: &str) -> PathBuf {
        let parent = self.root.parent().expect("parent directory");
        parent.join(format!("{}-{suffix}", self.name))
    }

    fn head(&self) -> String {
        self.repo.head_oid().expect("head").to_string()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn creates_a_repository_and_commits() {
    let mut fixture = Fixture::new();
    let first = fixture.commit_file("readme.md", "hello\n", "Add the readme");
    assert_eq!(fixture.head(), first);
    assert!(fixture.repo.head_branch().is_some());
    assert!(status::status(&fixture.repo).expect("status").is_empty());
    assert_eq!(
        commit::head_message(&fixture.repo).expect("message"),
        "Add the readme"
    );
}

#[test]
fn reports_unstaged_and_untracked_paths() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "Add a");
    fixture.write("a.txt", "two\n");
    fixture.write("b.txt", "new\n");

    let entries = status::status(&fixture.repo).expect("status");
    let a = entries
        .iter()
        .find(|entry| entry.path == "a.txt")
        .expect("a.txt should be listed");
    assert_eq!(a.worktree_status, "modified");
    assert_eq!(a.index_status, "clean");
    let b = entries
        .iter()
        .find(|entry| entry.path == "b.txt")
        .expect("b.txt should be listed");
    assert!(b.untracked);

    let summary = status::summary(&entries);
    assert_eq!(summary.unstaged, 1);
    assert_eq!(summary.untracked, 1);
}

#[test]
fn flattens_untracked_directories_into_single_entries() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "Add a");
    fixture.write("vendor/pkg/deep/lib.rs", "fn main() {}\n");
    fixture.write("vendor/pkg/readme.md", "docs\n");

    let entries = status::status(&fixture.repo).expect("status");
    let untracked: Vec<&status::StatusEntry> =
        entries.iter().filter(|entry| entry.untracked).collect();
    // The nested untracked tree collapses into one directory entry rather
    // than one entry per file, so a huge build or vendor tree stays cheap.
    assert_eq!(untracked.len(), 1);
    assert!(untracked[0].path.starts_with("vendor"));
}

#[test]
fn detects_renames_in_the_index() {
    let mut fixture = Fixture::new();
    fixture.commit_file(
        "old.txt",
        "a line long enough that Git treats the move as a rename\n",
        "Add the file",
    );
    std::fs::rename(fixture.root.join("old.txt"), fixture.root.join("new.txt")).expect("rename");
    let mut index = fixture.repo.inner().index().expect("index");
    index.remove_path(Path::new("old.txt")).expect("remove");
    index.add_path(Path::new("new.txt")).expect("add");
    index.write().expect("index write");

    let entries = status::status(&fixture.repo).expect("status");
    let entry = entries
        .iter()
        .find(|entry| entry.index_status == "renamed")
        .unwrap_or_else(|| panic!("expected a rename, got {entries:?}"));
    assert_eq!(entry.renamed_from.as_deref(), Some("old.txt"));
    assert!(entry.path == "new.txt" || entry.path == "old.txt");
}

#[test]
fn walks_the_commit_graph() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "First");
    fixture.commit_file("b.txt", "two\n", "Second");
    fixture.commit_file("c.txt", "three\n", "Third");

    let commits = graph::load_range(&fixture.repo, 0, 10).expect("graph");
    assert_eq!(commits.len(), 3);
    assert_eq!(commits[0].summary, "Third");
    assert_eq!(commits[2].summary, "First");
    assert!(commits[0].refs.iter().any(|name| name == "main"));

    let laned = graph::assign_lanes(&commits);
    assert!(laned.iter().all(|entry| entry.lane == 0));

    let chunk = graph::load_chunk(&fixture.repo, 1, 2).expect("chunk");
    assert_eq!(chunk.len(), 2);
    assert_eq!(chunk[0].commit.summary, "Second");
}

#[test]
fn diffs_the_working_tree() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\ntwo\n", "Add a");
    fixture.write("a.txt", "one\nthree\n");

    let file = diff::diff_workdir_file(&fixture.repo, "a.txt").expect("diff");
    assert_eq!(file.status, "modified");
    assert!(!file.is_binary);
    let hunk = file.hunks.first().expect("one hunk");
    assert!(
        hunk.lines
            .iter()
            .any(|line| line.origin == '-' && line.content == "two")
    );
    assert!(
        hunk.lines
            .iter()
            .any(|line| line.origin == '+' && line.content == "three")
    );

    let segments = diff::word_diff("one two", "one three");
    assert!(segments.iter().any(
        |segment| matches!(segment, diff::WordSegment::Added(text) if text.contains("three"))
    ));
}

#[test]
fn stages_one_hunk_at_a_time() {
    let mut fixture = Fixture::new();
    let original: String = (1..=20).map(|line| format!("line {line}\n")).collect();
    fixture.commit_file("a.txt", &original, "Add a");
    let mut changed: Vec<String> = (1..=20).map(|line| format!("line {line}\n")).collect();
    changed[1] = "line 2 changed\n".to_owned();
    changed[18] = "line 19 changed\n".to_owned();
    fixture.write("a.txt", &changed.concat());

    let file = diff::diff_workdir_file(&fixture.repo, "a.txt").expect("diff");
    assert_eq!(file.hunks.len(), 2);

    staging::stage_hunk(&fixture.repo, "a.txt", 0).expect("stage the first hunk");
    let staged = staging::index_content(&fixture.repo, "a.txt").expect("staged content");
    assert!(staged.contains("line 2 changed"));
    assert!(staged.contains("line 19\n"));
    // The working tree is untouched.
    assert!(fixture.read("a.txt").contains("line 19 changed"));
}

#[test]
fn stages_individual_lines() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "Add a");
    fixture.write("a.txt", "one\ntwo\nthree\n");

    staging::stage_lines(&fixture.repo, "a.txt", 0, &[1]).expect("stage one line");
    let staged = staging::index_content(&fixture.repo, "a.txt").expect("staged content");
    assert_eq!(staged, "one\ntwo\n");
}

#[test]
fn unstages_a_file() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "Add a");
    fixture.write("a.txt", "two\n");
    staging::stage_file(&fixture.repo, "a.txt").expect("stage");
    assert_eq!(
        staging::index_content(&fixture.repo, "a.txt").expect("staged"),
        "two\n"
    );
    staging::unstage_file(&fixture.repo, "a.txt").expect("unstage");
    assert_eq!(
        staging::index_content(&fixture.repo, "a.txt").expect("staged"),
        "one\n"
    );
}

#[test]
fn amends_the_current_commit() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "First message");
    let before = fixture.head();

    fixture.write("a.txt", "two\n");
    staging::stage_file(&fixture.repo, "a.txt").expect("stage");
    let after = commit::amend(&fixture.repo, "Corrected message").expect("amend");

    assert_ne!(before, after);
    assert_eq!(fixture.head(), after);
    assert_eq!(
        commit::head_message(&fixture.repo).expect("message"),
        "Corrected message"
    );
    let commits = graph::load_range(&fixture.repo, 0, 10).expect("graph");
    assert_eq!(commits.len(), 1);
}

#[test]
fn manages_branches_and_tags() {
    let mut fixture = Fixture::new();
    let first = fixture.commit_file("a.txt", "one\n", "First");
    fixture.commit("Second");

    refs::create_branch(&fixture.repo, "topic", &first).expect("create branch");
    let branches = refs::branches(&fixture.repo).expect("branches");
    let topic = branches
        .iter()
        .find(|branch| branch.name == "topic")
        .expect("topic should be listed");
    assert_eq!(topic.target, first);

    refs::checkout_branch(&fixture.repo, "topic").expect("checkout");
    assert_eq!(fixture.repo.head_branch().as_deref(), Some("topic"));
    assert_eq!(fixture.read("a.txt"), "one\n");

    refs::create_tag(&fixture.repo, "v1", &first, Some("First release")).expect("annotated tag");
    refs::create_tag(&fixture.repo, "quick", &first, None).expect("lightweight tag");
    let tags = refs::tags(&fixture.repo).expect("tags");
    assert_eq!(tags.len(), 2);
    let annotated = tags.iter().find(|tag| tag.name == "v1").expect("v1");
    assert_eq!(annotated.message.as_deref(), Some("First release"));

    refs::delete_tag(&fixture.repo, "quick").expect("delete tag");
    assert_eq!(refs::tags(&fixture.repo).expect("tags").len(), 1);

    refs::checkout_branch(&fixture.repo, "main").expect("checkout the default branch");
    refs::delete_branch(&fixture.repo, "topic").expect("delete branch");
    assert!(
        refs::branches(&fixture.repo)
            .expect("branches")
            .iter()
            .all(|branch| branch.name != "topic")
    );
}

#[test]
fn stashes_and_restores_work() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "First");
    fixture.write("a.txt", "two\n");

    refs::stash_save(&mut fixture.repo, "work in progress").expect("stash");
    assert_eq!(fixture.read("a.txt"), "one\n");
    let entries = refs::stash_list(&mut fixture.repo).expect("stash list");
    assert_eq!(entries.len(), 1);
    assert!(entries[0].message.contains("work in progress"));

    let preview = refs::stash_preview(&fixture.repo, 0).expect("preview");
    assert!(
        preview
            .iter()
            .any(|file| file.new_path.as_deref() == Some("a.txt"))
    );

    refs::stash_pop(&mut fixture.repo, 0).expect("pop");
    assert_eq!(fixture.read("a.txt"), "two\n");
    assert!(
        refs::stash_list(&mut fixture.repo)
            .expect("stash list")
            .is_empty()
    );
}

#[test]
fn reads_the_reflog() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "First");
    fixture.commit("Second");

    let entries = refs::reflog(&fixture.repo, "").expect("reflog");
    assert!(entries.len() >= 2);
    assert!(entries[0].message.contains("Second"));
    assert_ne!(entries[0].old_id, entries[0].new_id);
}

#[test]
fn resets_the_branch() {
    let mut fixture = Fixture::new();
    let first = fixture.commit_file("a.txt", "one\n", "First");
    fixture.commit_file("a.txt", "two\n", "Second");

    ops::reset(&fixture.repo, &first, ops::ResetKind::Mixed).expect("reset");
    assert_eq!(fixture.head(), first);
    let entries = status::status(&fixture.repo).expect("status");
    assert!(entries.iter().any(|entry| entry.path == "a.txt"));

    ops::reset(&fixture.repo, &first, ops::ResetKind::Hard).expect("hard reset");
    assert!(status::status(&fixture.repo).expect("status").is_empty());
    assert_eq!(fixture.read("a.txt"), "one\n");
}

#[test]
fn merges_and_reports_conflicts() {
    let mut fixture = Fixture::new();
    let base = fixture.commit_file("a.txt", "base\n", "First");

    refs::create_branch(&fixture.repo, "topic", &base).expect("create branch");
    refs::checkout_branch(&fixture.repo, "topic").expect("checkout");
    fixture.commit_file("topic.txt", "topic\n", "Add a topic file");
    let topic_head = fixture.head();

    refs::checkout_branch(&fixture.repo, "main").expect("back to main");
    fixture.commit_file("main.txt", "main\n", "Add a main file");

    let outcome = ops::merge(&fixture.repo, &topic_head).expect("merge");
    assert!(matches!(outcome, ops::MergeOutcome::Merged(_)));
    assert!(fixture.read("topic.txt").contains("topic"));

    refs::create_branch(&fixture.repo, "conflict", &topic_head).expect("create branch");
    refs::checkout_branch(&fixture.repo, "conflict").expect("checkout");
    fixture.commit_file("a.txt", "theirs\n", "Change a on the branch");
    refs::checkout_branch(&fixture.repo, "main").expect("back to main");
    fixture.commit_file("a.txt", "ours\n", "Change a on master");

    let outcome = ops::merge(&fixture.repo, "conflict").expect("merge");
    match outcome {
        ops::MergeOutcome::Conflicts(paths) => assert_eq!(paths, vec!["a.txt".to_owned()]),
        other => panic!("expected a conflict, got {other:?}"),
    }
}

#[test]
fn cherry_picks_and_reverts() {
    let mut fixture = Fixture::new();
    let base = fixture.commit_file("a.txt", "one\n", "First");

    refs::create_branch(&fixture.repo, "topic", &base).expect("create branch");
    refs::checkout_branch(&fixture.repo, "topic").expect("checkout");
    fixture.commit_file("b.txt", "two\n", "Add b");
    let picked = fixture.head();

    refs::checkout_branch(&fixture.repo, "main").expect("back to main");
    let outcome = ops::cherry_pick(&fixture.repo, &picked).expect("cherry-pick");
    assert!(matches!(outcome, ops::ApplyOutcome::Applied(_)));
    assert_eq!(fixture.read("b.txt"), "two\n");

    let applied = fixture.head();
    let outcome = ops::revert(&fixture.repo, &applied).expect("revert");
    assert!(matches!(outcome, ops::ApplyOutcome::Applied(_)));
    assert!(!fixture.root.join("b.txt").exists());
}

#[test]
fn exports_and_applies_a_patch() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "First");
    fixture.write("a.txt", "two\n");

    let exported = patch::export(&fixture.repo, None, "HEAD").expect("export");
    let text = String::from_utf8_lossy(&exported);
    assert!(text.contains("-one"));
    assert!(text.contains("+two"));

    let single = patch::export_commit(&fixture.repo, &fixture.head()).expect("export commit");
    assert!(String::from_utf8_lossy(&single).contains("+one"));

    ops::reset(&fixture.repo, "HEAD", ops::ResetKind::Hard).expect("discard");
    assert_eq!(fixture.read("a.txt"), "one\n");

    let paths = patch::check(&fixture.repo, &exported).expect("check");
    assert_eq!(paths, vec!["a.txt".to_owned()]);
    patch::apply(&fixture.repo, &exported).expect("apply");
    assert_eq!(fixture.read("a.txt"), "two\n");
}

#[test]
fn tracks_bisect_state() {
    let mut fixture = Fixture::new();
    let first = fixture.commit_file("a.txt", "one\n", "First");
    let second = fixture.commit_file("a.txt", "two\n", "Second");
    let third = fixture.commit_file("a.txt", "three\n", "Third");

    let state = bisect::start(&fixture.repo, &third, &first).expect("start");
    assert!(state.active);
    assert_eq!(state.bad.as_deref(), Some(third.as_str()));
    assert_eq!(state.good.len(), 1);
    assert_eq!(fixture.head(), third);

    let state = bisect::mark(&fixture.repo, true, Some(&second)).expect("mark good");
    assert_eq!(state.good.len(), 2);

    bisect::reset(&fixture.repo).expect("reset");
    let state = bisect::state(&fixture.repo).expect("state");
    assert!(!state.active);
    assert_eq!(fixture.repo.head_branch().as_deref(), Some("main"));
    assert_eq!(fixture.head(), third);
}

#[test]
fn executes_confirmed_plans() {
    let mut fixture = Fixture::new();
    let first = fixture.commit_file("a.txt", "one\n", "First");
    fixture.commit("Second");

    let reset = OperationPlan::Reset {
        target: first.clone(),
        kind: ops::ResetKind::Hard,
    };
    assert!(reset.requires_confirmation());
    assert!(reset.describe().contains("hard"));
    reset.execute(&mut fixture.repo, None).expect("reset");
    assert_eq!(fixture.head(), first);

    refs::create_branch(&fixture.repo, "doomed", &first).expect("create branch");
    let delete = OperationPlan::DeleteBranch {
        name: "doomed".to_owned(),
    };
    assert!(delete.describe().contains("doomed"));
    delete.execute(&mut fixture.repo, None).expect("delete");
    assert!(
        refs::branches(&fixture.repo)
            .expect("branches")
            .iter()
            .all(|branch| branch.name != "doomed")
    );
}

#[test]
fn lists_and_reads_the_tree() {
    let mut fixture = Fixture::new();
    fixture.write("src/main.rs", "fn main() {}\n");
    fixture.commit_file("readme.md", "hello\n", "Add files");

    let root = tree::list_tree(&fixture.repo, "HEAD", "").expect("root");
    assert!(root.iter().any(|entry| entry.name == "src" && entry.is_dir));
    let src = tree::list_tree(&fixture.repo, "HEAD", "src").expect("src");
    assert!(
        src.iter()
            .any(|entry| entry.name == "main.rs" && !entry.is_dir)
    );

    let content = tree::read_file(&fixture.repo, "HEAD", "src/main.rs").expect("read");
    assert_eq!(String::from_utf8_lossy(&content), "fn main() {}\n");
}

#[test]
fn blames_and_histories_a_file() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\ntwo\n", "First");
    fixture.commit_file("a.txt", "one\nchanged\n", "Second");

    let hunks = mote_core::blame::blame_file(&fixture.repo, "a.txt").expect("blame");
    assert!(!hunks.is_empty());
    assert_eq!(hunks.iter().map(|hunk| hunk.num_lines).sum::<u32>(), 2);
    assert!(hunks.iter().any(|hunk| hunk.summary == "Second"));

    let history = history::file_history(&fixture.repo, "a.txt", 10).expect("history");
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].summary, "Second");
}

#[test]
fn manages_worktrees() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "First");
    refs::create_branch(&fixture.repo, "topic", "HEAD").expect("create branch");

    let path = fixture.sibling("wt");
    let _ = std::fs::remove_dir_all(&path);
    worktree::create(
        &fixture.repo,
        "topic-worktree",
        &path,
        Some("refs/heads/topic"),
    )
    .expect("create");

    let listed = worktree::list(&fixture.repo).expect("list");
    assert!(listed.iter().any(|entry| entry.name == "topic-worktree"));
    worktree::lock(&fixture.repo, "topic-worktree", Some("in use")).expect("lock");
    let listed = worktree::list(&fixture.repo).expect("list");
    assert!(
        listed
            .iter()
            .find(|entry| entry.name == "topic-worktree")
            .expect("entry")
            .is_locked
    );
    worktree::unlock(&fixture.repo, "topic-worktree").expect("unlock");

    worktree::remove(&fixture.repo, "topic-worktree", &path).expect("remove");
    assert!(!path.exists());
    assert!(
        worktree::list(&fixture.repo)
            .expect("list")
            .iter()
            .all(|entry| entry.name != "topic-worktree")
    );
}

#[test]
fn reports_remote_upstream_and_missing_credentials() {
    let mut fixture = Fixture::new();
    fixture.commit_file("a.txt", "one\n", "First");
    fixture
        .repo
        .inner()
        .remote("origin", "https://example.invalid/mote.git")
        .expect("remote");

    assert_eq!(
        remotes::upstream(&fixture.repo, "main").expect("upstream"),
        None
    );

    let error = remotes::fetch(&fixture.repo, "missing", None).expect_err("fetch should fail");
    assert!(!error.to_string().is_empty());
}
