// SPDX-License-Identifier: GPL-3.0-or-later

//! Bisect state: the marks recorded so far and the references they produce.

use std::path::PathBuf;

use crate::error::{CoreError, CoreResult};
use crate::repo::Repo;

/// The recorded state of a bisect session.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BisectState {
    /// Whether a session is in progress.
    pub active: bool,
    /// The branch or commit checked out before the session started.
    pub original_head: Option<String>,
    /// The commit marked as containing the problem.
    pub bad: Option<String>,
    /// The commits marked as free of the problem.
    pub good: Vec<String>,
}

fn start_path(repo: &Repo) -> PathBuf {
    repo.gitdir().join("BISECT_START")
}

fn log_path(repo: &Repo) -> PathBuf {
    repo.gitdir().join("BISECT_LOG")
}

/// Reads the recorded state.
pub fn state(repo: &Repo) -> CoreResult<BisectState> {
    let start = start_path(repo);
    let mut state = BisectState::default();
    if !start.exists() {
        return Ok(state);
    }
    state.active = true;
    state.original_head = std::fs::read_to_string(&start)
        .ok()
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    let log = std::fs::read_to_string(log_path(repo)).unwrap_or_default();
    for line in log.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() != Some("git") {
            continue;
        }
        if parts.next() != Some("bisect") {
            continue;
        }
        match parts.next() {
            Some("good") => {
                if let Some(oid) = parts.next() {
                    state.good.push(oid.to_owned());
                }
            }
            Some("bad") => {
                if let Some(oid) = parts.next() {
                    state.bad = Some(oid.to_owned());
                }
            }
            _ => {}
        }
    }
    Ok(state)
}

fn mark_ref(repo: &Repo, name: &str, oid: &str) -> CoreResult<()> {
    let oid = git2::Oid::from_str(oid)?;
    repo.inner().reference(name, oid, true, "bisect")?;
    Ok(())
}

/// Starts a session with one known-bad and one known-good commit, and
/// detaches HEAD at the bad commit.
pub fn start(repo: &Repo, bad: &str, good: &str) -> CoreResult<BisectState> {
    let bad_oid = repo.inner().revparse_single(bad)?.peel_to_commit()?.id();
    let good_oid = repo.inner().revparse_single(good)?.peel_to_commit()?.id();
    let original = repo.head_branch().unwrap_or_else(|| bad_oid.to_string());
    std::fs::write(start_path(repo), format!("{original}\n"))?;
    let short = |oid: &git2::Oid| oid.to_string()[..7.min(oid.to_string().len())].to_owned();
    let log = format!(
        "git bisect start\n# bad: [{}] good: [{}]\ngit bisect bad {bad_oid}\ngit bisect good {good_oid}\n",
        bad_oid, good_oid
    );
    std::fs::write(log_path(repo), log)?;
    mark_ref(repo, "refs/bisect/bad", &bad_oid.to_string())?;
    mark_ref(
        repo,
        &format!("refs/bisect/good-{}", short(&good_oid)),
        &good_oid.to_string(),
    )?;
    repo.inner().set_head_detached(bad_oid)?;
    state(repo)
}

/// Records a mark for a commit, defaulting to the current HEAD.
pub fn mark(repo: &Repo, good: bool, target: Option<&str>) -> CoreResult<BisectState> {
    if !start_path(repo).exists() {
        return Err(CoreError::InvalidState(
            "no bisect session is in progress".to_owned(),
        ));
    }
    let oid = match target {
        Some(target) => repo.inner().revparse_single(target)?.peel_to_commit()?.id(),
        None => repo.head_oid()?,
    };
    let name = if good {
        let short = oid.to_string();
        format!("refs/bisect/good-{}", &short[..7.min(short.len())])
    } else {
        "refs/bisect/bad".to_owned()
    };
    mark_ref(repo, &name, &oid.to_string())?;
    let mut log = std::fs::read_to_string(log_path(repo)).unwrap_or_default();
    log.push_str(&format!(
        "git bisect {}\n",
        if good {
            format!("good {oid}")
        } else {
            format!("bad {oid}")
        }
    ));
    std::fs::write(log_path(repo), log)?;
    state(repo)
}

/// Ends the session and restores the branch that was checked out before it.
pub fn reset(repo: &Repo) -> CoreResult<()> {
    let original = std::fs::read_to_string(start_path(repo))
        .ok()
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    let mut marks: Vec<String> = Vec::new();
    if let Ok(references) = repo.inner().references_glob("refs/bisect/*") {
        for reference in references.flatten() {
            if let Ok(name) = reference.name() {
                marks.push(name.to_owned());
            }
        }
    }
    for name in marks {
        if let Ok(mut reference) = repo.inner().find_reference(&name) {
            let _ = reference.delete();
        }
    }
    let _ = std::fs::remove_file(start_path(repo));
    let _ = std::fs::remove_file(log_path(repo));
    if let Some(original) = original {
        if repo
            .inner()
            .find_branch(&original, git2::BranchType::Local)
            .is_ok()
        {
            crate::refs::checkout_branch(repo, &original)?;
        } else if let Ok(oid) = git2::Oid::from_str(&original) {
            // Check out the commit before detaching HEAD so the working tree
            // matches the commit that was checked out when bisect started.
            let tree = repo.inner().find_commit(oid)?.tree()?;
            let mut options = git2::build::CheckoutBuilder::new();
            options.safe();
            repo.inner()
                .checkout_tree(tree.as_object(), Some(&mut options))?;
            repo.inner().set_head_detached(oid)?;
        }
    }
    Ok(())
}
