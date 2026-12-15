// SPDX-License-Identifier: GPL-3.0-or-later

//! Browsing the file tree at any reference.

use std::path::Path;

use crate::error::CoreResult;
use crate::repo::Repo;

/// One entry in a directory listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    /// The entry name within its directory.
    pub name: String,
    /// Whether the entry is a directory.
    pub is_dir: bool,
    /// The entry identifier.
    pub oid: String,
    /// The size in bytes, for files.
    pub size: Option<u64>,
}

/// Lists a directory at a reference. An empty path lists the root.
pub fn list_tree(repo: &Repo, reference: &str, path: &str) -> CoreResult<Vec<TreeEntry>> {
    let tree = repo.inner().revparse_single(reference)?.peel_to_tree()?;
    let subtree = if path.is_empty() {
        tree
    } else {
        tree.get_path(Path::new(path))?
            .to_object(repo.inner())?
            .peel_to_tree()?
    };
    let mut out = Vec::new();
    for entry in subtree.iter() {
        let name = entry.name().unwrap_or_default().to_owned();
        let is_dir = entry.kind() == Some(git2::ObjectType::Tree);
        let size = if is_dir {
            None
        } else {
            entry
                .to_object(repo.inner())
                .ok()
                .and_then(|object| object.as_blob().map(|blob| blob.size() as u64))
        };
        out.push(TreeEntry {
            name,
            is_dir,
            oid: entry.id().to_string(),
            size,
        });
    }
    out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    Ok(out)
}

/// Reads a file's contents at a reference.
pub fn read_file(repo: &Repo, reference: &str, path: &str) -> CoreResult<Vec<u8>> {
    let tree = repo.inner().revparse_single(reference)?.peel_to_tree()?;
    let entry = tree.get_path(Path::new(path))?;
    let object = entry.to_object(repo.inner())?;
    let blob = object
        .as_blob()
        .ok_or_else(|| crate::error::CoreError::InvalidRef(format!("{path} is not a file")))?;
    Ok(blob.content().to_owned())
}
