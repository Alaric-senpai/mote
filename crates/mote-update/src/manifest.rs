// SPDX-License-Identifier: GPL-3.0-or-later

//! The update manifest and the packages it describes.
//!
//! A manifest names one release, links its notes and lists the packages built
//! for it. Every package is fetched over HTTPS and carries its own length and
//! SHA-256 digest, so a download is accepted only when the bytes are exactly
//! the ones the release published.

use crate::error::UpdateError;
use crate::json::Json;
use crate::sha2::{SHA256_LENGTH, from_hex, sha256};
use crate::version::Version;

/// A platform and package format an update can be offered for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    /// The Linux AppImage.
    LinuxAppImage,
    /// The Debian package.
    LinuxDeb,
    /// The RPM package.
    LinuxRpm,
    /// The Linux archive.
    LinuxArchive,
    /// The Windows installer.
    WindowsInstaller,
    /// The Windows MSI package.
    WindowsMsi,
    /// The Windows portable archive.
    WindowsPortable,
}

impl Target {
    /// Every target the updater knows.
    pub const ALL: &'static [Self] = &[
        Self::LinuxAppImage,
        Self::LinuxDeb,
        Self::LinuxRpm,
        Self::LinuxArchive,
        Self::WindowsInstaller,
        Self::WindowsMsi,
        Self::WindowsPortable,
    ];

    /// How the manifest spells the target.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::LinuxAppImage => "linux-x86_64-appimage",
            Self::LinuxDeb => "linux-x86_64-deb",
            Self::LinuxRpm => "linux-x86_64-rpm",
            Self::LinuxArchive => "linux-x86_64-archive",
            Self::WindowsInstaller => "windows-x86_64-installer",
            Self::WindowsMsi => "windows-x86_64-msi",
            Self::WindowsPortable => "windows-x86_64-portable",
        }
    }

    /// Reads a manifest spelling.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|target| target.key() == key)
    }

    /// The targets that fit the platform this build runs on, best first.
    #[must_use]
    pub fn for_current_platform() -> &'static [Self] {
        if cfg!(target_os = "windows") {
            &[
                Self::WindowsInstaller,
                Self::WindowsMsi,
                Self::WindowsPortable,
            ]
        } else {
            &[
                Self::LinuxAppImage,
                Self::LinuxDeb,
                Self::LinuxRpm,
                Self::LinuxArchive,
            ]
        }
    }
}

/// One package of a release.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Artifact {
    target: Target,
    url: String,
    size: u64,
    sha256: [u8; SHA256_LENGTH],
}

impl Artifact {
    /// The platform and format the package is built for.
    #[must_use]
    pub const fn target(&self) -> Target {
        self.target
    }

    /// The HTTPS address the package is downloaded from.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The length of the package in bytes.
    #[must_use]
    pub const fn size(&self) -> u64 {
        self.size
    }

    /// The SHA-256 digest of the package.
    #[must_use]
    pub const fn sha256(&self) -> &[u8; SHA256_LENGTH] {
        &self.sha256
    }

    /// Checks downloaded bytes against the recorded length and digest.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateError::SizeMismatch`] or [`UpdateError::HashMismatch`]
    /// when the bytes are not the published package.
    pub fn verify(&self, content: &[u8]) -> Result<(), UpdateError> {
        let actual = content.len() as u64;
        if actual != self.size {
            return Err(UpdateError::SizeMismatch {
                expected: self.size,
                actual,
            });
        }
        if sha256(content) != self.sha256 {
            return Err(UpdateError::HashMismatch);
        }
        Ok(())
    }
}

/// The document that describes one release.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Manifest {
    version: Version,
    date: String,
    notes: Option<String>,
    artifacts: Vec<Artifact>,
}

impl Manifest {
    /// Reads a manifest document.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateError::MalformedManifest`] when the document is not a
    /// manifest, names an unknown target, offers a package over plain HTTP,
    /// repeats a target or carries an unusable checksum.
    pub fn parse(text: &str) -> Result<Self, UpdateError> {
        let document =
            Json::parse(text).map_err(|error| UpdateError::MalformedManifest(error.reason()))?;

        let version = document
            .get("version")
            .and_then(Json::as_str)
            .ok_or(UpdateError::MalformedManifest("it names no version"))?;
        let version = Version::parse(version)
            .map_err(|_| UpdateError::MalformedManifest("the version is not a version number"))?;

        let date = document
            .get("date")
            .and_then(Json::as_str)
            .ok_or(UpdateError::MalformedManifest("it names no release date"))?;
        if !is_release_date(date) {
            return Err(UpdateError::MalformedManifest(
                "the release date is not written as year-month-day",
            ));
        }

        let notes = match document.get("notes") {
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or(UpdateError::MalformedManifest(
                        "the release notes address is not text",
                    ))?
                    .to_owned(),
            ),
            None => None,
        };

        let entries = document
            .get("artifacts")
            .and_then(Json::as_array)
            .ok_or(UpdateError::MalformedManifest("it lists no packages"))?;
        if entries.is_empty() {
            return Err(UpdateError::MalformedManifest("it lists no packages"));
        }

        let mut artifacts: Vec<Artifact> = Vec::with_capacity(entries.len());
        for entry in entries {
            let target = entry
                .get("target")
                .and_then(Json::as_str)
                .and_then(Target::from_key)
                .ok_or(UpdateError::MalformedManifest(
                    "a package names a platform this build does not know",
                ))?;
            if artifacts.iter().any(|artifact| artifact.target == target) {
                return Err(UpdateError::MalformedManifest(
                    "two packages are built for the same platform",
                ));
            }

            let url = entry
                .get("url")
                .and_then(Json::as_str)
                .ok_or(UpdateError::MalformedManifest("a package has no address"))?;
            if !url.starts_with("https://") {
                return Err(UpdateError::MalformedManifest(
                    "a package is not offered over HTTPS",
                ));
            }

            let size = entry
                .get("size")
                .and_then(Json::as_u64)
                .ok_or(UpdateError::MalformedManifest("a package has no length"))?;
            if size == 0 {
                return Err(UpdateError::MalformedManifest("a package is empty"));
            }

            let digest = entry
                .get("sha256")
                .and_then(Json::as_str)
                .ok_or(UpdateError::MalformedManifest("a package has no checksum"))?;
            let digest = from_hex(digest).ok_or(UpdateError::MalformedManifest(
                "a package checksum is not hexadecimal",
            ))?;
            let sha256: [u8; SHA256_LENGTH] = digest.try_into().map_err(|_digest: Vec<u8>| {
                UpdateError::MalformedManifest("a package checksum is not a SHA-256 digest")
            })?;

            artifacts.push(Artifact {
                target,
                url: url.to_owned(),
                size,
                sha256,
            });
        }

        Ok(Self {
            version,
            date: date.to_owned(),
            notes,
            artifacts,
        })
    }

    /// The version the manifest offers.
    #[must_use]
    pub const fn version(&self) -> &Version {
        &self.version
    }

    /// The release date as published, written as year-month-day.
    #[must_use]
    pub fn date(&self) -> &str {
        &self.date
    }

    /// The address of the release notes, when the manifest names one.
    #[must_use]
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }

    /// Every package the release published.
    #[must_use]
    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    /// The package built for a target, when the release published one.
    #[must_use]
    pub fn artifact(&self, target: Target) -> Option<&Artifact> {
        self.artifacts
            .iter()
            .find(|artifact| artifact.target == target)
    }

    /// The package that fits this build's platform, when there is one.
    #[must_use]
    pub fn artifact_for_current_platform(&self) -> Option<&Artifact> {
        Target::for_current_platform()
            .iter()
            .find_map(|target| self.artifact(*target))
    }
}

fn is_release_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && [0, 1, 2, 3, 5, 6, 8, 9]
            .iter()
            .all(|index| bytes[*index].is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::{Manifest, Target};

    const DIGEST: &str = "02bdb11e4fced7613757840178d9c8ca313af3570b5ac2eb38a3a71c2af84205";

    fn document(body: &str) -> String {
        format!(r#"{{"version": "0.2.0", "date": "2026-01-15", "artifacts": [{body}]}}"#)
    }

    fn package(target: &str, url: &str, size: &str, digest: &str) -> String {
        format!(r#"{{"target": "{target}", "url": "{url}", "size": {size}, "sha256": "{digest}"}}"#)
    }

    const PACKAGE: &str = "https://example.invalid/mote-0.2.0-x86_64.AppImage";

    #[test]
    fn a_manifest_names_its_release_and_packages() {
        let text = document(&package("linux-x86_64-appimage", PACKAGE, "26", DIGEST));
        let manifest = Manifest::parse(&text).expect("the manifest should parse");
        assert_eq!(manifest.version().to_string(), "0.2.0");
        assert_eq!(manifest.date(), "2026-01-15");
        assert_eq!(manifest.notes(), None);
        assert_eq!(manifest.artifacts().len(), 1);

        let artifact = manifest
            .artifact(Target::LinuxAppImage)
            .expect("the AppImage should be listed");
        assert_eq!(artifact.url(), PACKAGE);
        assert_eq!(artifact.size(), 26);
        assert_eq!(artifact.target().key(), "linux-x86_64-appimage");
        assert_eq!(crate::sha2::to_hex(artifact.sha256()), DIGEST);
    }

    #[test]
    fn targets_round_trip_through_their_manifest_spelling() {
        for target in Target::ALL {
            assert_eq!(Target::from_key(target.key()), Some(*target));
        }
        assert_eq!(Target::from_key("solaris-sparc"), None);
        assert!(!Target::for_current_platform().is_empty());
    }

    #[test]
    fn damaged_manifests_are_rejected() {
        let cases = [
            document(&package(
                "linux-x86_64-appimage",
                "http://example.invalid/mote.AppImage",
                "26",
                DIGEST,
            )),
            document(&package("solaris-sparc", PACKAGE, "26", DIGEST)),
            document(&package("linux-x86_64-appimage", PACKAGE, "26", "abc")),
            document(&package("linux-x86_64-appimage", PACKAGE, "0", DIGEST)),
            document(&package("linux-x86_64-appimage", PACKAGE, "26", DIGEST))
                .replace("\"version\": \"0.2.0\", ", ""),
            document(&format!(
                "{},{}",
                package("linux-x86_64-appimage", PACKAGE, "26", DIGEST),
                package("linux-x86_64-appimage", PACKAGE, "26", DIGEST)
            )),
            document(""),
        ];
        for text in cases {
            assert!(Manifest::parse(&text).is_err(), "{text} should be rejected");
        }
    }

    #[test]
    fn the_release_date_is_checked() {
        let text = document(&package("linux-x86_64-appimage", PACKAGE, "26", DIGEST))
            .replace("2026-01-15", "15.01.2026");
        assert!(Manifest::parse(&text).is_err());
    }
}
