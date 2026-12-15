// SPDX-License-Identifier: GPL-3.0-or-later

//! Supervision of the system Git command line.
//!
//! Interactive rebase, hooks, Git LFS and submodules are performed by the
//! `git` executable. This crate spawns and supervises those processes, parses
//! their output and supports cancellation and progress reporting.
//!
//! Every command runs on a worker thread. A [`Cancellation`] handle stops a
//! long transfer without waiting for it to finish, and [`Progress`] reports
//! the percentages Git prints while it works.

#![forbid(unsafe_code)]

pub mod error;
pub mod hooks;
pub mod lfs;
pub mod progress;
pub mod rebase;
pub mod runner;
pub mod submodule;
pub mod version;

pub use error::{CliError, CliResult};
pub use progress::Progress;
pub use rebase::{TodoAction, TodoEntry};
pub use runner::{Cancellation, CommandOutput, GitCommand};
pub use version::{GitVersion, is_available, parse_version, version, version_in};

/// The executable invoked for operations that libgit2 does not provide.
pub const GIT_PROGRAM: &str = "git";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_git_executable() {
        assert_eq!(GIT_PROGRAM, "git");
    }

    #[test]
    fn reports_its_own_version() {
        let parsed = parse_version("git version 2.43.1").expect("a version");
        assert_eq!(parsed.to_string(), "2.43.1");
    }
}
