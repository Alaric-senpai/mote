// SPDX-License-Identifier: GPL-3.0-or-later

//! The hooks installed in a repository.

use std::path::{Path, PathBuf};

use crate::error::{CliError, CliResult};
use crate::runner::GitCommand;

/// One hook installed in the hooks directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hook {
    /// The file name, which is the hook name.
    pub name: String,
    /// The full path to the hook.
    pub path: PathBuf,
    /// Whether the file can be executed.
    pub executable: bool,
}

/// Resolves the hooks directory, honouring `core.hooksPath` and link files
/// used by worktrees.
pub fn directory(repo: &Path) -> CliResult<PathBuf> {
    let output = GitCommand::new(repo)
        .args(["rev-parse", "--git-path", "hooks"])
        .run()?
        .ensure_success()?;
    let text = output.stdout.trim();
    if text.is_empty() {
        return Err(CliError::Unavailable {
            feature: "The hooks directory".to_owned(),
        });
    }
    let path = PathBuf::from(text);
    Ok(if path.is_absolute() {
        path
    } else {
        repo.join(path)
    })
}

/// Lists the hooks that are installed. Sample files are excluded, because
/// Git installs them for reference and never runs them.
pub fn list(repo: &Path) -> CliResult<Vec<Hook>> {
    let directory = directory(repo)?;
    let mut hooks = Vec::new();
    let entries = match std::fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(hooks),
        Err(error) => return Err(error.into()),
    };
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".sample") {
            continue;
        }
        let executable = is_executable(&path);
        hooks.push(Hook {
            name,
            path,
            executable,
        });
    }
    hooks.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(hooks)
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    std::fs::metadata(path)
        .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}
