// SPDX-License-Identifier: GPL-3.0-or-later

//! Line attribution for a file at HEAD.

use std::path::Path;

use git2::BlameOptions;

use crate::error::CoreResult;
use crate::repo::Repo;

/// One blamed range of lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlameHunk {
    /// The commit that last touched these lines.
    pub commit: String,
    /// The path in that commit.
    pub orig_path: String,
    /// The first line number in the file at HEAD (1-based).
    pub final_start_line: u32,
    /// How many lines the range covers.
    pub num_lines: u32,
    /// The author of the commit.
    pub author: String,
    /// The commit summary.
    pub summary: String,
}

/// Attributes every line of a file at HEAD to its last-touching commit.
pub fn blame_file(repo: &Repo, path: &str) -> CoreResult<Vec<BlameHunk>> {
    let blame = repo
        .inner()
        .blame_file(Path::new(path), Some(&mut BlameOptions::new()))?;
    let mut out = Vec::with_capacity(blame.len());
    for hunk in blame.iter() {
        let oid = hunk.final_commit_id();
        let author = hunk
            .final_signature()
            .and_then(|signature| signature.name().ok().map(|name| name.to_owned()))
            .unwrap_or_default();
        let summary = hunk.summary().ok().flatten().unwrap_or_default().to_owned();
        out.push(BlameHunk {
            commit: oid.to_string(),
            orig_path: hunk
                .path()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.to_owned()),
            final_start_line: hunk.final_start_line() as u32,
            num_lines: hunk.lines_in_hunk() as u32,
            author,
            summary,
        });
    }
    Ok(out)
}
