// SPDX-License-Identifier: GPL-3.0-or-later

//! Detecting the installed Git and reading its version.

use std::fmt;
use std::path::Path;

use crate::error::{CliError, CliResult};
use crate::runner::GitCommand;

/// The version of the installed Git.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct GitVersion {
    /// The major version.
    pub major: u32,
    /// The minor version.
    pub minor: u32,
    /// The patch version.
    pub patch: u32,
}

impl GitVersion {
    /// Whether this version is at least `major.minor`.
    pub fn at_least(&self, major: u32, minor: u32) -> bool {
        (self.major, self.minor) >= (major, minor)
    }
}

impl fmt::Display for GitVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Reads a version out of the text `git --version` prints. Trailing build
/// tags such as `.windows.1` are ignored.
pub fn parse_version(text: &str) -> Option<GitVersion> {
    let start = text.find(|character: char| character.is_ascii_digit())?;
    let numbers: Vec<u32> = text[start..]
        .split(|character: char| !character.is_ascii_digit())
        .take(3)
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    match numbers.as_slice() {
        [major, minor, patch] => Some(GitVersion {
            major: *major,
            minor: *minor,
            patch: *patch,
        }),
        [major, minor] => Some(GitVersion {
            major: *major,
            minor: *minor,
            patch: 0,
        }),
        _ => None,
    }
}

/// Reads the version of the Git that runs in `dir`.
pub fn version_in(dir: &Path) -> CliResult<GitVersion> {
    let output = GitCommand::new(dir)
        .arg("--version")
        .run()?
        .ensure_success()?;
    parse_version(&output.stdout).ok_or_else(|| CliError::Unavailable {
        feature: format!("a readable Git version in {}", output.stdout.trim()),
    })
}

/// Reads the version of the Git that runs in the current directory.
pub fn version() -> CliResult<GitVersion> {
    version_in(Path::new("."))
}

/// Whether a Git executable is available.
pub fn is_available() -> bool {
    version().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_plain_version() {
        let version = parse_version("git version 2.43.0").expect("a version");
        assert_eq!(version.to_string(), "2.43.0");
    }

    #[test]
    fn ignores_a_platform_suffix() {
        let version = parse_version("git version 2.43.0.windows.1").expect("a version");
        assert_eq!((version.major, version.minor, version.patch), (2, 43, 0));
    }

    #[test]
    fn ignores_a_vendor_suffix() {
        let version = parse_version("git version 2.39.3 (Apple Git-145)").expect("a version");
        assert_eq!(version.to_string(), "2.39.3");
    }

    #[test]
    fn compares_minor_versions() {
        let version = parse_version("git version 2.43.0").expect("a version");
        assert!(version.at_least(2, 43));
        assert!(!version.at_least(2, 44));
    }

    #[test]
    fn rejects_text_without_a_version() {
        assert!(parse_version("git: command not found").is_none());
    }
}
