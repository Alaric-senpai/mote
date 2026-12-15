// SPDX-License-Identifier: GPL-3.0-or-later

//! Git LFS, driven through the `git lfs` command.

use std::path::Path;

use crate::error::{CliError, CliResult};
use crate::progress::Progress;
use crate::runner::GitCommand;

/// One file tracked by Git LFS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LfsFile {
    /// The object identifier of the stored content.
    pub oid: String,
    /// The path inside the repository.
    pub path: String,
}

/// Whether the installed Git provides the LFS command.
pub fn available(dir: &Path) -> bool {
    GitCommand::new(dir)
        .args(["lfs", "version"])
        .run()
        .map(|output| output.success())
        .unwrap_or(false)
}

/// Lists the files tracked by LFS in the index.
pub fn list(repo: &Path) -> CliResult<Vec<LfsFile>> {
    let output = GitCommand::new(repo)
        .args(["lfs", "ls-files", "--long"])
        .run()?
        .ensure_success()?;
    let mut files = Vec::new();
    for line in output.lines() {
        let mut parts = line.trim().splitn(3, ' ');
        let Some(oid) = parts.next() else {
            continue;
        };
        let Some(_marker) = parts.next() else {
            continue;
        };
        let Some(path) = parts.next() else {
            continue;
        };
        if oid.is_empty() {
            continue;
        }
        files.push(LfsFile {
            oid: oid.to_owned(),
            path: path.to_owned(),
        });
    }
    Ok(files)
}

/// Starts tracking a pattern, usually a file extension. The change is
/// written to `.gitattributes` and is not staged.
pub fn track(repo: &Path, pattern: &str) -> CliResult<()> {
    GitCommand::new(repo)
        .args(["lfs", "track", "--"])
        .arg(pattern)
        .run()?
        .ensure_success()?;
    Ok(())
}

/// Stops tracking a pattern.
pub fn untrack(repo: &Path, pattern: &str) -> CliResult<()> {
    GitCommand::new(repo)
        .args(["lfs", "untrack", "--"])
        .arg(pattern)
        .run()?
        .ensure_success()?;
    Ok(())
}

/// Downloads the LFS objects the working tree needs.
pub fn fetch<P>(repo: &Path, on_progress: P) -> CliResult<()>
where
    P: FnMut(&Progress),
{
    GitCommand::new(repo)
        .args(["lfs", "fetch"])
        .run_with_progress(on_progress)?
        .ensure_success()?;
    Ok(())
}

/// Downloads LFS objects and checks them out.
pub fn pull<P>(repo: &Path, on_progress: P) -> CliResult<()>
where
    P: FnMut(&Progress),
{
    GitCommand::new(repo)
        .args(["lfs", "pull"])
        .run_with_progress(on_progress)?
        .ensure_success()?;
    Ok(())
}

/// Uploads the LFS objects the remote does not have yet.
pub fn push<P>(repo: &Path, remote: &str, on_progress: P) -> CliResult<()>
where
    P: FnMut(&Progress),
{
    GitCommand::new(repo)
        .args(["lfs", "push", remote])
        .run_with_progress(on_progress)?
        .ensure_success()?;
    Ok(())
}

/// Installs the LFS filters for this repository by writing the local Git
/// configuration entries the filters need.
pub fn install(repo: &Path) -> CliResult<()> {
    let output = GitCommand::new(repo)
        .args(["lfs", "install", "--local"])
        .run()?;
    if output.success() {
        return Ok(());
    }
    if output.stderr.contains("Unknown command") || output.stderr.contains("not a git command") {
        return Err(CliError::Unavailable {
            feature: "Git LFS".to_owned(),
        });
    }
    Err(CliError::Failed {
        command: output.command,
        status: output.status.unwrap_or(-1),
        stderr: output.stderr.trim().to_owned(),
    })
}
