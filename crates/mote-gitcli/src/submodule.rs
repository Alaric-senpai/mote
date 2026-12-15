// SPDX-License-Identifier: GPL-3.0-or-later

//! Submodules, driven through the `git submodule` command.

use std::path::Path;

use crate::error::CliResult;
use crate::runner::GitCommand;

/// How far a submodule differs from the commit the parent records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmoduleState {
    /// The checked-out commit is the one the parent records.
    InSync,
    /// The submodule has not been initialized.
    Uninitialized,
    /// The checked-out commit differs from the recorded one.
    Modified,
    /// The submodule has conflicts.
    Conflicted,
    /// A state the installed Git reported that is not otherwise known.
    Other(char),
}

impl SubmoduleState {
    /// Reads the state marker Git writes at the start of a status line.
    pub fn from_marker(marker: char) -> Self {
        match marker {
            ' ' => Self::InSync,
            '-' => Self::Uninitialized,
            '+' => Self::Modified,
            'U' => Self::Conflicted,
            other => Self::Other(other),
        }
    }

    /// A short, user-facing description.
    pub fn label(self) -> &'static str {
        match self {
            Self::InSync => "Up to date",
            Self::Uninitialized => "Not initialized",
            Self::Modified => "Different commit",
            Self::Conflicted => "Conflicted",
            Self::Other(_) => "Unknown state",
        }
    }
}

/// One submodule and the commit it is at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmoduleStatus {
    /// How the submodule compares with the recorded commit.
    pub state: SubmoduleState,
    /// The commit the submodule has checked out.
    pub oid: String,
    /// The path inside the parent repository.
    pub path: String,
    /// The description Git reported, such as a tag name.
    pub describe: Option<String>,
}

/// Lists the submodules and their state.
pub fn status(repo: &Path) -> CliResult<Vec<SubmoduleStatus>> {
    let output = GitCommand::new(repo)
        .args(["submodule", "status"])
        .run()?
        .ensure_success()?;
    let mut modules = Vec::new();
    for line in output.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let marker = line.chars().next().unwrap_or(' ');
        let state = SubmoduleState::from_marker(marker);
        let rest = match marker {
            ' ' | '-' | '+' | 'U' => &line[marker.len_utf8()..],
            _ => line,
        };
        let mut parts = rest.trim_start().splitn(2, ' ');
        let oid = parts.next().unwrap_or_default().trim().to_owned();
        let remainder = parts.next().unwrap_or_default().trim();
        let (path, describe) = match remainder.rfind(" (") {
            Some(index) if remainder.ends_with(')') => (
                remainder[..index].trim().to_owned(),
                Some(remainder[index + 2..remainder.len() - 1].to_owned()),
            ),
            _ => (remainder.to_owned(), None),
        };
        modules.push(SubmoduleStatus {
            state,
            oid,
            path,
            describe,
        });
    }
    Ok(modules)
}

/// Registers the submodules recorded in `.gitmodules`.
pub fn init(repo: &Path) -> CliResult<()> {
    GitCommand::new(repo)
        .args(["submodule", "init"])
        .run()?
        .ensure_success()?;
    Ok(())
}

/// Checks out the recorded commit in every submodule, optionally initializing
/// and recursing into nested submodules.
pub fn update(repo: &Path, initialize: bool, recursive: bool) -> CliResult<()> {
    let mut command = GitCommand::new(repo).args(["submodule", "update"]);
    if initialize {
        command = command.arg("--init");
    }
    if recursive {
        command = command.arg("--recursive");
    }
    command.run()?.ensure_success()?;
    Ok(())
}

/// Rewrites the recorded remote URLs from `.gitmodules`.
pub fn sync(repo: &Path) -> CliResult<()> {
    GitCommand::new(repo)
        .args(["submodule", "sync", "--recursive"])
        .run()?
        .ensure_success()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_marker() {
        assert_eq!(SubmoduleState::from_marker(' '), SubmoduleState::InSync);
        assert_eq!(
            SubmoduleState::from_marker('-'),
            SubmoduleState::Uninitialized
        );
        assert_eq!(SubmoduleState::from_marker('+'), SubmoduleState::Modified);
        assert_eq!(SubmoduleState::from_marker('U'), SubmoduleState::Conflicted);
        assert_eq!(SubmoduleState::from_marker('?'), SubmoduleState::Other('?'));
    }

    #[test]
    fn describes_each_state() {
        assert_eq!(SubmoduleState::Uninitialized.label(), "Not initialized");
        assert_eq!(SubmoduleState::Modified.label(), "Different commit");
    }
}
