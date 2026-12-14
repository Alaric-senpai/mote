// SPDX-License-Identifier: GPL-3.0-or-later

//! Mote's user interface, rendered by CPUI.
//!
//! This crate owns the window shell, every view, the theme tokens, the command
//! palette, keyboard shortcuts and the user-facing strings. It reaches the Git
//! engine only through the other crates in the workspace.

#![forbid(unsafe_code)]

/// The user-facing name of the application.
pub const NAME: &str = "Mote";
