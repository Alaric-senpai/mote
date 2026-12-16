// SPDX-License-Identifier: GPL-3.0-or-later

//! Behaviour of the update check.
//!
//! The manifests below are signed with a key that exists for the tests only, so
//! the checks run against real signatures rather than a stand-in.

use mote_update::{
    Manifest, PUBLIC_KEY_LENGTH, Target, UpdateError, Version, check, public_key, verify_manifest,
};

/// The test public key, the counterpart of the seed that signed the manifests.
const TEST_KEY: &str = "03a107bff3ce10be1d70dd18e74bc09967e4d6309ba50d5f1ddc8664125531b8";

/// The signature of [`MANIFEST`], written by the test key.
const SIGNATURE: &str = "fcebb99d2c7d0a5cbf12a7c88ec2a45b062b471becb64bbd6fd3344cab4ec559ffb558cfdea688e7772d4d058fd642b5191547641c5cc727e15aa50706749502";

/// A release that is newer than `0.1.0`.
const MANIFEST: &str = r#"{
  "version": "0.2.0",
  "date": "2026-01-15",
  "notes": "https://github.com/Alaric-senpai/mote/releases/tag/v0.2.0",
  "artifacts": [
    {
      "target": "linux-x86_64-appimage",
      "url": "https://github.com/Alaric-senpai/mote/releases/download/v0.2.0/mote-0.2.0-x86_64.AppImage",
      "size": 26,
      "sha256": "02bdb11e4fced7613757840178d9c8ca313af3570b5ac2eb38a3a71c2af84205"
    },
    {
      "target": "windows-x86_64-installer",
      "url": "https://github.com/Alaric-senpai/mote/releases/download/v0.2.0/mote-0.2.0-x86_64-setup.exe",
      "size": 3,
      "sha256": "9095bdb859308b62acf04036ffd4adfe366d7f737d276eb6c46ae434f3816c9b"
    }
  ]
}"#;

/// The signature of [`SAME_MANIFEST`], written by the same test key.
const SAME_SIGNATURE: &str = "33a112de72b19cacb7614f5b4f2dd69618d3503d164204b6faf9a4cf79ae6bf608802a8b43e1fd48e369e8ff5240b4abd639c44f2609a076d3d902f810d6fd01";

/// A release that is the version already installed.
const SAME_MANIFEST: &str = r#"{
  "version": "0.1.0",
  "date": "2026-01-10",
  "artifacts": [
    {
      "target": "linux-x86_64-appimage",
      "url": "https://github.com/Alaric-senpai/mote/releases/download/v0.1.0/mote-0.1.0-x86_64.AppImage",
      "size": 26,
      "sha256": "02bdb11e4fced7613757840178d9c8ca313af3570b5ac2eb38a3a71c2af84205"
    }
  ]
}"#;

/// The bytes the AppImage package in both manifests records.
const APPIMAGE: &[u8] = b"mote update artifact bytes";

fn key() -> [u8; PUBLIC_KEY_LENGTH] {
    mote_update::from_hex(TEST_KEY)
        .expect("the test key is hexadecimal")
        .try_into()
        .expect("the test key is 32 bytes")
}

fn installed(text: &str) -> Version {
    Version::parse(text).expect("the installed version should parse")
}

#[test]
fn a_signed_manifest_is_accepted() {
    let update = verify_manifest(MANIFEST, SIGNATURE, &key(), &installed("0.1.0"))
        .expect("the signed manifest should be accepted");
    assert_eq!(update.version().to_string(), "0.2.0");
    assert_eq!(update.date(), "2026-01-15");
    assert_eq!(
        update.notes(),
        Some("https://github.com/Alaric-senpai/mote/releases/tag/v0.2.0")
    );

    let appimage = update
        .artifact(Target::LinuxAppImage)
        .expect("the release publishes an AppImage");
    assert_eq!(appimage.size(), APPIMAGE.len() as u64);
    assert!(appimage.url().ends_with("mote-0.2.0-x86_64.AppImage"));
    appimage
        .verify(APPIMAGE)
        .expect("the published bytes should match");

    assert!(update.artifact(Target::LinuxDeb).is_none());
    let installer = update
        .artifact(Target::WindowsInstaller)
        .expect("the release publishes a Windows installer");
    assert_eq!(installer.size(), 3);
    assert_eq!(
        update
            .artifact_for_current_platform()
            .map(|artifact| artifact.target()),
        Some(if cfg!(target_os = "windows") {
            Target::WindowsInstaller
        } else {
            Target::LinuxAppImage
        })
    );
}

#[test]
fn an_edited_manifest_is_rejected() {
    let edits = [
        MANIFEST.replace("\"0.2.0\"", "\"0.2.1\""),
        MANIFEST.replace("Alaric-senpai", "someone-else"),
        MANIFEST.replace("  \"date\": \"2026-01-15\",\n", ""),
        MANIFEST.to_owned() + "\n",
    ];
    for edited in edits {
        assert_ne!(edited, MANIFEST, "an edit should change the document");
        assert!(
            matches!(
                verify_manifest(&edited, SIGNATURE, &key(), &installed("0.1.0")),
                Err(UpdateError::InvalidSignature)
            ),
            "an edited document should be rejected as an invalid signature"
        );
    }
}

#[test]
fn a_damaged_signature_is_rejected() {
    let oversized = format!("{SIGNATURE}00");
    let zeros = "0".repeat(128);
    for damaged in [
        "",
        "abc",
        "zz",
        SIGNATURE.trim_end_matches('2'),
        oversized.as_str(),
        zeros.as_str(),
    ] {
        let outcome = verify_manifest(MANIFEST, damaged, &key(), &installed("0.1.0"));
        assert!(
            matches!(
                outcome,
                Err(UpdateError::MalformedSignature | UpdateError::InvalidSignature)
            ),
            "{damaged} should be rejected"
        );
    }
}

#[test]
fn an_installed_version_is_not_an_update() {
    let outcome = verify_manifest(SAME_MANIFEST, SAME_SIGNATURE, &key(), &installed("0.1.0"));
    assert_eq!(
        outcome,
        Err(UpdateError::NotNewer {
            current: installed("0.1.0"),
            offered: installed("0.1.0"),
        })
    );

    let older = verify_manifest(SAME_MANIFEST, SAME_SIGNATURE, &key(), &installed("0.2.0"));
    assert!(matches!(older, Err(UpdateError::NotNewer { .. })));

    verify_manifest(SAME_MANIFEST, SAME_SIGNATURE, &key(), &installed("0.0.9"))
        .expect("an older installation should accept the release");
}

#[test]
fn downloaded_bytes_are_checked_against_the_manifest() {
    let manifest = Manifest::parse(MANIFEST).expect("the manifest should parse");
    let appimage = manifest
        .artifact(Target::LinuxAppImage)
        .expect("the release publishes an AppImage");

    appimage.verify(APPIMAGE).expect("the bytes should match");
    assert_eq!(
        appimage.verify(b"short"),
        Err(UpdateError::SizeMismatch {
            expected: APPIMAGE.len() as u64,
            actual: 5,
        })
    );
    assert_eq!(
        appimage.verify(b"mote update artifact bytez"),
        Err(UpdateError::HashMismatch)
    );
}

#[test]
fn the_build_reports_whether_it_carries_a_key() {
    match public_key() {
        Ok(key) => assert_eq!(key.len(), PUBLIC_KEY_LENGTH),
        Err(error) => assert_eq!(error, UpdateError::NoSigningKey),
    }
}

#[test]
fn the_convenience_check_uses_the_embedded_key() {
    match check(MANIFEST, SIGNATURE, &installed("0.1.0")) {
        Ok(update) => assert_eq!(update.version().to_string(), "0.2.0"),
        Err(error) => assert!(
            matches!(
                error,
                UpdateError::NoSigningKey | UpdateError::InvalidSignature
            ),
            "unexpected outcome: {error}"
        ),
    }
}

#[test]
fn failures_read_as_sentences() {
    let messages = [
        UpdateError::NoSigningKey,
        UpdateError::MalformedSignature,
        UpdateError::InvalidSignature,
        UpdateError::MalformedManifest("it names no version"),
        UpdateError::NotNewer {
            current: installed("0.1.0"),
            offered: installed("0.2.0"),
        },
        UpdateError::SizeMismatch {
            expected: 26,
            actual: 5,
        },
        UpdateError::HashMismatch,
    ];
    for error in messages {
        let text = error.to_string();
        assert!(text.ends_with('.'), "{text} should end with a full stop");
        assert!(text.len() > 20, "{text} should explain itself");
    }
}
