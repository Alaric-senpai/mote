// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for the system Git command line wrapper.
//!
//! Tests that need Git return early when it is not installed, so the suite
//! still passes on a machine without it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(unix)]
use mote_gitcli::Cancellation;
use mote_gitcli::{
    CliError, GitCommand, TodoAction, TodoEntry, hooks, is_available, lfs, rebase, submodule,
    version,
};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A directory that is removed when the test ends.
struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn empty() -> Self {
        let base = std::env::var_os("MOTE_TEST_TMP")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let root = base.join(format!(
            "mote-gitcli-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("the scratch directory should be created");
        Self { root }
    }

    /// A scratch directory holding an initialised repository with two commits.
    fn repository() -> Self {
        let scratch = Self::empty();
        scratch.git(&["init", "-b", "main"]);
        scratch.git(&["config", "user.name", "Mote Test"]);
        scratch.git(&["config", "user.email", "test@mote.invalid"]);
        scratch.git(&["config", "commit.gpgsign", "false"]);
        scratch.git(&["config", "core.autocrlf", "false"]);
        scratch.git(&["config", "core.eol", "lf"]);
        scratch.write("a.txt", "one\n");
        scratch.git(&["add", "a.txt"]);
        scratch.git(&["commit", "-m", "First"]);
        scratch.write("a.txt", "two\n");
        scratch.git(&["add", "a.txt"]);
        scratch.git(&["commit", "-m", "Second"]);
        scratch
    }

    fn git(&self, args: &[&str]) -> String {
        GitCommand::new(&self.root)
            .args(args.iter().copied())
            .run()
            .expect("the command should start")
            .ensure_success()
            .expect("the command should succeed")
            .stdout
    }

    fn write(&self, path: &str, content: &str) {
        std::fs::write(self.root.join(path), content).expect("the file should be written");
    }

    fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"]).trim().to_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn skip() -> bool {
    if is_available() {
        false
    } else {
        eprintln!("skipping: Git is not installed");
        true
    }
}

#[test]
fn detects_the_installed_version() {
    if skip() {
        return;
    }
    let reported = version::version().expect("Git should report its version");
    assert!(reported.major >= 2);
    assert!(reported.at_least(2, 0));
}

#[test]
fn round_trips_the_instruction_list() {
    let scratch = Scratch::empty();
    let path = scratch.root.join("git-rebase-todo");
    let entries = vec![
        TodoEntry {
            action: TodoAction::Pick,
            oid: "1111111".to_owned(),
            subject: "First".to_owned(),
        },
        TodoEntry {
            action: TodoAction::Drop,
            oid: "2222222".to_owned(),
            subject: "Second".to_owned(),
        },
    ];
    rebase::write_todo(&path, &entries).expect("the list should be written");
    let read = rebase::read_todo(&path).expect("the list should be read");
    assert_eq!(read.len(), 2);
    assert_eq!(read[0].action, TodoAction::Pick);
    assert_eq!(read[0].subject, "First");
    assert_eq!(read[1].action, TodoAction::Drop);
    assert_eq!(read[1].oid, "2222222");
}

#[test]
fn drops_a_commit_during_an_interactive_rebase() {
    if skip() {
        return;
    }
    let scratch = Scratch::repository();
    scratch.write("b.txt", "topic\n");
    scratch.git(&["add", "b.txt"]);
    scratch.git(&["commit", "-m", "Third"]);

    let second = scratch.git(&["rev-parse", "HEAD~1"]).trim().to_owned();
    let third = scratch.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let entries = vec![
        TodoEntry {
            action: TodoAction::Pick,
            oid: second,
            subject: "Second".to_owned(),
        },
        TodoEntry {
            action: TodoAction::Drop,
            oid: third,
            subject: "Third".to_owned(),
        },
    ];

    let output =
        rebase::interactive(&scratch.root, Some("HEAD~2"), &entries, None).expect("the rebase");
    assert!(output.success(), "{}", output.stderr);
    assert!(!rebase::in_progress(&scratch.root));

    let log = scratch.git(&["log", "--format=%s"]);
    let subjects: Vec<&str> = log.lines().collect();
    assert_eq!(subjects, vec!["Second", "First"]);
    assert!(!scratch.root.join("b.txt").exists());
}

#[test]
fn reports_and_aborts_a_conflicting_rebase() {
    if skip() {
        return;
    }
    let scratch = Scratch::repository();
    let original = scratch.head();

    scratch.git(&["checkout", "-b", "topic", "HEAD~1"]);
    scratch.write("a.txt", "theirs\n");
    scratch.git(&["commit", "-am", "Change on the topic branch"]);
    scratch.git(&["checkout", "main"]);
    scratch.write("a.txt", "ours\n");
    scratch.git(&["commit", "-am", "Change on main"]);

    let output = GitCommand::new(&scratch.root)
        .args(["rebase", "topic"])
        .run()
        .expect("the rebase should start");
    assert!(!output.success());
    assert!(rebase::in_progress(&scratch.root));

    rebase::abort(&scratch.root).expect("the rebase should abort");
    assert!(!rebase::in_progress(&scratch.root));
    assert_ne!(scratch.head(), original);
    assert_eq!(
        std::fs::read_to_string(scratch.root.join("a.txt")).expect("the file"),
        "ours\n"
    );
}

#[test]
fn lists_the_repository_hooks() {
    if skip() {
        return;
    }
    let scratch = Scratch::repository();
    let directory = hooks::directory(&scratch.root).expect("the hooks directory");
    std::fs::create_dir_all(&directory).expect("the hooks directory should exist");
    std::fs::write(directory.join("pre-commit"), "#!/bin/sh\n").expect("the hook");
    std::fs::write(directory.join("post-commit.sample"), "#!/bin/sh\n").expect("the sample");

    let listed = hooks::list(&scratch.root).expect("the hooks should be listed");
    assert!(listed.iter().any(|hook| hook.name == "pre-commit"));
    assert!(listed.iter().all(|hook| !hook.name.ends_with(".sample")));
}

#[test]
fn reports_no_submodules_in_a_plain_repository() {
    if skip() {
        return;
    }
    let scratch = Scratch::repository();
    let status = submodule::status(&scratch.root).expect("the status");
    assert!(status.is_empty());
    submodule::sync(&scratch.root).expect("the synchronisation should succeed");
}

#[test]
fn reports_large_file_storage_availability() {
    if skip() {
        return;
    }
    let scratch = Scratch::repository();
    if lfs::available(&scratch.root) {
        let listed = lfs::list(&scratch.root).expect("the tracked files should be listed");
        assert!(listed.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn cancels_a_running_command() {
    if skip() {
        return;
    }
    let scratch = Scratch::repository();
    let cancellation = Cancellation::new();
    let signal = cancellation.clone();
    let canceller = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(200));
        signal.cancel();
    });

    // The editor never returns on its own, so only cancellation can end the
    // commit, which is what a long operation looks like to the caller.
    let outcome = GitCommand::new(&scratch.root)
        .args(["commit", "--allow-empty", "--edit"])
        .env("GIT_EDITOR", "sh -c 'sleep 5'")
        .cancellation(cancellation)
        .run();
    canceller.join().expect("the canceller should finish");
    match outcome {
        Err(CliError::Cancelled { .. }) => {}
        other => panic!("expected a cancelled command, got {other:?}"),
    }
}

#[test]
fn reports_a_missing_program() {
    let scratch = Scratch::empty();
    let error = GitCommand::new(&scratch.root)
        .program("mote-missing-git-program")
        .run()
        .expect_err("the command should not start");
    assert!(matches!(error, CliError::NotInstalled { .. }));
}

#[test]
fn reports_a_failing_command_with_its_message() {
    if skip() {
        return;
    }
    let scratch = Scratch::repository();
    let error = GitCommand::new(&scratch.root)
        .args(["rev-parse", "does-not-exist"])
        .run()
        .expect("the command should start")
        .ensure_success()
        .expect_err("the command should fail");
    match error {
        CliError::Failed { status, stderr, .. } => {
            assert_ne!(status, 0);
            assert!(!stderr.is_empty());
        }
        other => panic!("expected a failed command, got {other:?}"),
    }
}

#[test]
fn finds_the_repository_root() {
    if skip() {
        return;
    }
    let scratch = Scratch::repository();
    std::fs::create_dir_all(scratch.root.join("nested/deeper")).expect("the directory");
    let output = GitCommand::new(scratch.root.join("nested/deeper"))
        .args(["rev-parse", "--show-toplevel"])
        .run()
        .expect("the command should start")
        .ensure_success()
        .expect("the command should succeed");
    let root = Path::new(output.stdout.trim());
    assert_eq!(
        root.canonicalize().expect("a real path"),
        scratch.root.canonicalize().expect("a real path")
    );
}
