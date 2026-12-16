// SPDX-License-Identifier: GPL-3.0-or-later

//! The built-in terminal.
//!
//! This crate integrates `cpui-ghostty` and its pseudo-terminal sessions into
//! Mote. The drawing integration is behind the `terminal` feature because its
//! native engine is built with Zig 0.17 and the Ghostty sources; the session
//! model, the shell, the appearance settings and the pseudo-terminal itself
//! build without it.
//!
//! It is the only crate permitted to contain `unsafe` code, and every `unsafe`
//! block there must carry a `// SAFETY:` comment describing why it is sound.
//! The blocks all live in [`pty`], the system-call boundary that starts a shell
//! on a pseudo-terminal.

mod hex;

pub mod manager;
pub mod pty;
pub mod session;
pub mod shell;
pub mod style;

pub use manager::{MAX_SESSIONS, SessionLimit, Sessions};
pub use pty::{Pty, PtyError};
pub use session::{
    MAX_COLUMNS, MAX_ROWS, MIN_COLUMNS, MIN_ROWS, ScopeKind, Session, SessionId, SessionScope,
    SessionState, Size,
};
pub use shell::Shell;
pub use style::{
    CursorStyle, Import, MAX_FONT_SIZE, MAX_SCROLLBACK, MIN_FONT_SIZE, MIN_SCROLLBACK, Rgba,
    SCROLLBACK_BYTES_PER_LINE, TerminalStyle,
};

/// The virtual terminal engine the built-in terminal draws with.
pub const ENGINE: &str = "libghostty-vt";
