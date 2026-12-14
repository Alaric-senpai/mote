// SPDX-License-Identifier: GPL-3.0-or-later

//! Supervision of the system Git command line.
//!
//! Interactive rebase, hooks, Git LFS and submodules are performed by the
//! `git` executable. This crate spawns and supervises those processes, parses
//! their output and supports cancellation and progress reporting.

#![forbid(unsafe_code)]

/// The executable invoked for operations that libgit2 does not provide.
pub const GIT_PROGRAM: &str = "git";
