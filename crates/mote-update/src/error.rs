// SPDX-License-Identifier: GPL-3.0-or-later

//! The failures an update check can report.

use std::fmt;

use crate::version::Version;

/// Why an update was not accepted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UpdateError {
    /// The build carries no update signing key.
    NoSigningKey,
    /// The signature is not 128 hexadecimal characters.
    MalformedSignature,
    /// The signature does not belong to the manifest.
    InvalidSignature,
    /// The manifest is not a valid update document.
    MalformedManifest(&'static str),
    /// The offered version is not newer than the installed version.
    NotNewer {
        /// The version that is installed.
        current: Version,
        /// The version the manifest offers.
        offered: Version,
    },
    /// The downloaded file does not have the recorded length.
    SizeMismatch {
        /// The length the manifest records.
        expected: u64,
        /// The length of the downloaded file.
        actual: u64,
    },
    /// The downloaded file does not have the recorded checksum.
    HashMismatch,
}

impl fmt::Display for UpdateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSigningKey => {
                write!(formatter, "This build carries no update signing key.")
            }
            Self::MalformedSignature => write!(formatter, "The update signature is damaged."),
            Self::InvalidSignature => {
                write!(
                    formatter,
                    "The update signature does not match its manifest."
                )
            }
            Self::MalformedManifest(reason) => {
                write!(formatter, "The update manifest is not valid: {reason}.")
            }
            Self::NotNewer { current, offered } => write!(
                formatter,
                "Version {offered} is not newer than the installed version {current}."
            ),
            Self::SizeMismatch { expected, actual } => write!(
                formatter,
                "The downloaded file holds {actual} bytes where {expected} were recorded."
            ),
            Self::HashMismatch => write!(
                formatter,
                "The downloaded file does not match the checksum in its manifest."
            ),
        }
    }
}

impl std::error::Error for UpdateError {}
