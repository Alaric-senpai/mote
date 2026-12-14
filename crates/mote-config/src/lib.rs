// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings, state and portable mode.
//!
//! Settings and state live in the platform configuration and data
//! directories. When a `data` folder exists beside the executable, the
//! application runs in portable mode and keeps everything there instead.

#![forbid(unsafe_code)]

/// The name of the folder that activates portable mode beside the executable.
pub const PORTABLE_DATA_DIRECTORY: &str = "data";
