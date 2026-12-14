// SPDX-License-Identifier: GPL-3.0-or-later

//! The application version.
//!
//! `VERSION` at the repository root is the single source of the version
//! number. It is embedded at compile time so the running application reports
//! exactly the version it was built from.

#![forbid(unsafe_code)]

/// The version read from the repository's `VERSION` file.
pub fn version() -> &'static str {
    include_str!("../../../VERSION").trim()
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn version_is_not_empty() {
        assert!(!version().is_empty());
    }
}
