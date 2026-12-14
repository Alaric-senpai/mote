// SPDX-License-Identifier: GPL-3.0-or-later

//! The built-in terminal.
//!
//! This crate integrates `cpui-ghostty` and its pseudo-terminal sessions into
//! Mote. The integration is behind the `terminal` feature because its native
//! engine is built with Zig 0.17 and the Ghostty sources. It is the only crate
//! permitted to contain `unsafe` code, and every `unsafe` block there must
//! carry a `// SAFETY:` comment describing why it is sound.

// `unsafe` is permitted only at the FFI boundary in this crate. Do not add
// `#![forbid(unsafe_code)]` here.

/// The terminal engine used by the application.
pub const ENGINE: &str = "libghostty-vt";
