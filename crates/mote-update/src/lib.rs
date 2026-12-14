// SPDX-License-Identifier: GPL-3.0-or-later

//! Signed in-app updates.
//!
//! An update is accepted only after its manifest signature is verified with
//! the embedded public key, its artifact hash matches, and the version is not
//! a downgrade. A failed installation keeps the previous version available.

#![forbid(unsafe_code)]

/// The name of the update manifest published with each release.
pub const MANIFEST_FILE: &str = "latest.json";
