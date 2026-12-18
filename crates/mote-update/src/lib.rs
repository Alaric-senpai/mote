// SPDX-License-Identifier: GPL-3.0-or-later

//! Signed in-app updates.
//!
//! A release is described by one manifest, [`MANIFEST_FILE`], published beside
//! its signature, [`SIGNATURE_FILE`]. The manifest records the release version
//! and, for every package built for that release, its HTTPS address, its length
//! and its SHA-256 digest.
//!
//! The crate holds the pieces of that check and nothing that touches the
//! network or the filesystem:
//!
//! - an Ed25519 verifier and the SHA-256 and SHA-512 implementations it needs,
//!   both written into the crate so the update path adds no dependency;
//! - [`Manifest::parse`], a bounded reader for the manifest document;
//! - [`verify_manifest`], which checks the signature first, reads the manifest
//!   second and accepts it only when the version is newer than the installed
//!   one, so an older signed release cannot be replayed; and
//! - [`Artifact::verify`], which checks downloaded bytes against their
//!   recorded length and digest.
//!
//! A failed check leaves the installation untouched: nothing is replaced until
//! the bytes match the release the signature vouched for.

#![forbid(unsafe_code)]

mod ed25519;
mod error;
mod json;
mod manifest;
mod sha2;
mod update;
mod version;

pub use ed25519::{
    PUBLIC_KEY_LENGTH, SIGNATURE_LENGTH, public_key_from_seed, verify as verify_signature,
};
pub use error::UpdateError;
pub use manifest::{Artifact, Manifest, Target};
pub use sha2::{SHA256_LENGTH, SHA512_LENGTH, from_hex, sha256, sha512, to_hex};
pub use update::{Update, verify_manifest};
pub use version::{Version, VersionError};

/// The name of the update manifest published with each release.
pub const MANIFEST_FILE: &str = "latest.json";

/// The name of the signature published beside the update manifest.
pub const SIGNATURE_FILE: &str = "latest.json.sig";

/// The update signing key as it ships with this build.
///
/// The file holds the public half of the release key. A line that starts with
/// `#` is a comment.
pub const PUBLIC_KEY_TEXT: &str = include_str!("../keys/update-public-key.txt");

/// Reads the update signing key embedded in this build.
///
/// # Errors
///
/// Returns [`UpdateError::NoSigningKey`] when the build carries no usable key,
/// which is the case for a development build whose key has not been generated
/// yet. Such a build checks for updates but accepts none.
pub fn public_key() -> Result<[u8; PUBLIC_KEY_LENGTH], UpdateError> {
    let text = PUBLIC_KEY_TEXT
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .ok_or(UpdateError::NoSigningKey)?;
    let bytes = from_hex(text).ok_or(UpdateError::NoSigningKey)?;
    bytes
        .try_into()
        .map_err(|_bytes: Vec<u8>| UpdateError::NoSigningKey)
}

/// Checks a manifest that was fetched with the embedded signing key.
///
/// # Errors
///
/// Returns every failure of [`verify_manifest`], plus
/// [`UpdateError::NoSigningKey`] when this build carries no key.
pub fn check(manifest: &str, signature: &str, installed: &Version) -> Result<Update, UpdateError> {
    let key = public_key()?;
    verify_manifest(manifest, signature, &key, installed)
}
