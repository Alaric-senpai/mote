// SPDX-License-Identifier: GPL-3.0-or-later

//! Accepting an update only after its signature and version are checked.
//!
//! The order matters. The signature is checked before the manifest is read,
//! so a hostile document is never handed to the decoder, and the version is
//! compared after the manifest is authenticated, so an attacker cannot replay
//! an older signed release to move the installation backwards.

use crate::ed25519::{PUBLIC_KEY_LENGTH, SIGNATURE_LENGTH, verify};
use crate::error::UpdateError;
use crate::manifest::{Artifact, Manifest, Target};
use crate::sha2::from_hex;
use crate::version::Version;

/// A verified release that is newer than the installed one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Update {
    manifest: Manifest,
}

impl Update {
    /// The version the release publishes.
    #[must_use]
    pub const fn version(&self) -> &Version {
        self.manifest.version()
    }

    /// The release date as published, written as year-month-day.
    #[must_use]
    pub fn date(&self) -> &str {
        self.manifest.date()
    }

    /// The address of the release notes, when the release names one.
    #[must_use]
    pub fn notes(&self) -> Option<&str> {
        self.manifest.notes()
    }

    /// The package built for a target, when the release published one.
    #[must_use]
    pub fn artifact(&self, target: Target) -> Option<&Artifact> {
        self.manifest.artifact(target)
    }

    /// The package that fits this build's platform, when there is one.
    #[must_use]
    pub fn artifact_for_current_platform(&self) -> Option<&Artifact> {
        self.manifest.artifact_for_current_platform()
    }
}

/// Checks a manifest against a signature and the installed version.
///
/// # Errors
///
/// Returns [`UpdateError::InvalidSignature`] when the signature does not
/// belong to the manifest, [`UpdateError::MalformedSignature`] when it is not
/// a signature at all, [`UpdateError::MalformedManifest`] when the signed
/// document is not a manifest, and [`UpdateError::NotNewer`] when the release
/// is not newer than the installed version.
pub fn verify_manifest(
    manifest: &str,
    signature: &str,
    public_key: &[u8; PUBLIC_KEY_LENGTH],
    installed: &Version,
) -> Result<Update, UpdateError> {
    let signature = decode_signature(signature)?;
    if !verify(public_key, manifest.as_bytes(), &signature) {
        return Err(UpdateError::InvalidSignature);
    }
    let manifest = Manifest::parse(manifest)?;
    if manifest.version() <= installed {
        return Err(UpdateError::NotNewer {
            current: installed.clone(),
            offered: manifest.version().clone(),
        });
    }
    Ok(Update { manifest })
}

fn decode_signature(text: &str) -> Result<[u8; SIGNATURE_LENGTH], UpdateError> {
    let bytes = from_hex(text).ok_or(UpdateError::MalformedSignature)?;
    bytes
        .try_into()
        .map_err(|_bytes: Vec<u8>| UpdateError::MalformedSignature)
}
