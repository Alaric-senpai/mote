// SPDX-License-Identifier: GPL-3.0-or-later

//! Version numbers as the update check compares them.
//!
//! A version is `major.minor.patch`, optionally followed by a pre-release
//! suffix such as `-rc.1`. Build metadata after `+` is accepted and ignored.
//! The ordering follows semantic versioning precedence, so `0.2.0-rc.1` sorts
//! below `0.2.0` and `0.10.0` sorts above `0.9.0`.

use std::cmp::Ordering;
use std::fmt;

/// A version number with semantic versioning precedence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Option<String>,
}

impl Version {
    /// Builds a version number without a pre-release suffix.
    #[must_use]
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
            pre: None,
        }
    }

    /// Reads a version number, with an optional leading `v`.
    ///
    /// # Errors
    ///
    /// Returns [`VersionError`] when the text is not a version number.
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let text = text.split_once('+').map_or(text, |(head, _build)| head);
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (text, None),
        };

        let mut numbers = core.split('.');
        let major = parse_number(numbers.next())?;
        let minor = parse_number(numbers.next())?;
        let patch = parse_number(numbers.next())?;
        if numbers.next().is_some() {
            return Err(VersionError::malformed(
                "a version needs exactly three numbers",
            ));
        }

        let pre = match pre {
            Some(pre) => Some(check_pre_release(pre)?),
            None => None,
        };
        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }

    /// The major number.
    #[must_use]
    pub const fn major(&self) -> u64 {
        self.major
    }

    /// The minor number.
    #[must_use]
    pub const fn minor(&self) -> u64 {
        self.minor
    }

    /// The patch number.
    #[must_use]
    pub const fn patch(&self) -> u64 {
        self.patch
    }

    /// The pre-release suffix without its leading hyphen, for example `rc.1`.
    #[must_use]
    pub fn pre(&self) -> Option<&str> {
        self.pre.as_deref()
    }

    /// Whether the version carries a pre-release suffix.
    #[must_use]
    pub fn is_pre_release(&self) -> bool {
        self.pre.is_some()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(formatter, "-{pre}")?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| compare_pre_release(self.pre.as_deref(), other.pre.as_deref()))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A version number that could not be read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VersionError {
    reason: &'static str,
}

impl VersionError {
    const fn malformed(reason: &'static str) -> Self {
        Self { reason }
    }

    /// Why the text is not a version number.
    #[must_use]
    pub const fn reason(self) -> &'static str {
        self.reason
    }
}

impl fmt::Display for VersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The version number is not valid: {}.",
            self.reason
        )
    }
}

impl std::error::Error for VersionError {}

fn parse_number(part: Option<&str>) -> Result<u64, VersionError> {
    let part = part.ok_or_else(|| {
        VersionError::malformed("a version needs a major, minor and patch number")
    })?;
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(VersionError::malformed(
            "a version number contains digits only",
        ));
    }
    part.parse()
        .map_err(|_| VersionError::malformed("a version number is too large"))
}

fn check_pre_release(pre: &str) -> Result<String, VersionError> {
    for identifier in pre.split('.') {
        if identifier.is_empty() {
            return Err(VersionError::malformed(
                "a pre-release suffix has an empty part",
            ));
        }
        if !identifier
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(VersionError::malformed(
                "a pre-release suffix uses letters, digits, dots and hyphens",
            ));
        }
        if identifier.len() > 1
            && identifier.starts_with('0')
            && identifier.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(VersionError::malformed(
                "a numeric pre-release part has no leading zero",
            ));
        }
    }
    Ok(pre.to_owned())
}

fn compare_pre_release(left: Option<&str>, right: Option<&str>) -> Ordering {
    match (left, right) {
        (None, None) => Ordering::Equal,
        // A pre-release sorts below the release it leads to.
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (Some(left), Some(right)) => {
            let mut left = left.split('.');
            let mut right = right.split('.');
            loop {
                match (left.next(), right.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(left), Some(right)) => {
                        let ordering = compare_identifier(left, right);
                        if ordering != Ordering::Equal {
                            return ordering;
                        }
                    }
                }
            }
        }
    }
}

fn compare_identifier(left: &str, right: &str) -> Ordering {
    let left_number = left.parse::<u64>().ok();
    let right_number = right.parse::<u64>().ok();
    match (left_number, right_number) {
        (Some(left), Some(right)) => left.cmp(&right),
        // Numeric identifiers sort below alphanumeric ones.
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.cmp(right),
    }
}

#[cfg(test)]
mod tests {
    use super::Version;

    fn version(text: &str) -> Version {
        Version::parse(text).expect("the version should parse")
    }

    #[test]
    fn numbers_are_read_and_written_back() {
        let release = version("1.2.3");
        assert_eq!(release.major(), 1);
        assert_eq!(release.minor(), 2);
        assert_eq!(release.patch(), 3);
        assert_eq!(release.to_string(), "1.2.3");
        assert!(!release.is_pre_release());

        assert_eq!(version("v0.1.0").to_string(), "0.1.0");
        assert_eq!(version(" 0.2.0-rc.1 ").to_string(), "0.2.0-rc.1");
        assert_eq!(version("0.2.0-beta.2+build.7").to_string(), "0.2.0-beta.2");
        assert_eq!(version("0.2.0-rc.1").pre(), Some("rc.1"));
    }

    #[test]
    fn precedence_follows_semantic_versioning() {
        assert!(version("0.1.0") < version("0.2.0"));
        assert!(version("0.9.0") < version("0.10.0"));
        assert!(version("0.2.0-rc.1") < version("0.2.0"));
        assert!(version("0.2.0-rc.1") < version("0.2.0-rc.2"));
        assert!(version("0.2.0-alpha") < version("0.2.0-alpha.1"));
        assert!(version("0.2.0-alpha.2") < version("0.2.0-alpha.10"));
        assert!(version("0.2.0-alpha.1") < version("0.2.0-beta"));
        assert!(version("0.2.0-1") < version("0.2.0-alpha"));
        assert_eq!(version("1.0.0"), version("1.0.0+build"));
    }

    #[test]
    fn damaged_versions_are_rejected() {
        for text in ["", "1", "1.2", "1.2.3.4", "1.2.x", "1..2", "-1.2.3"] {
            assert!(Version::parse(text).is_err(), "{text} should be rejected");
        }
        for text in ["1.2.3-", "1.2.3-rc..1", "1.2.3-rc_1", "1.2.3-01"] {
            assert!(Version::parse(text).is_err(), "{text} should be rejected");
        }
    }
}
