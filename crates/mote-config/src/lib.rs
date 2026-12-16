// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings, state and portable mode.
//!
//! Settings and state live in the platform configuration and data
//! directories. When a `data` folder exists beside the executable, the
//! application runs in portable mode and keeps everything there instead.
//!
//! Three behaviours keep a user's configuration safe:
//!
//! - A file is written to a temporary file and renamed into place, so a crash
//!   during a write cannot leave a half-written file.
//! - A file that cannot be parsed is renamed aside rather than overwritten, so
//!   the values it held are still on disk.
//! - Settings and state are separate files, so losing the session state never
//!   costs a user their configuration.

#![forbid(unsafe_code)]

pub mod format;
pub mod paths;
pub mod settings;
pub mod state;
pub mod store;

pub use format::{FormatError, Section, Table};
pub use paths::{INVALID_SUFFIX, Mode, PORTABLE_DATA_DIRECTORY, Paths, SETTINGS_FILE, STATE_FILE};
pub use settings::{
    Accounts, Advanced, Appearance, Density, General, Git, GitBinary, Integrations, Notifications,
    Performance, Privacy, Protocol, SCHEMA_VERSION, Settings, Ssh, Terminal, Theme, Workspaces,
};
pub use state::{DEFAULT_RECENT_LIMIT, State, WindowState};
pub use store::{Store, StoreError};
