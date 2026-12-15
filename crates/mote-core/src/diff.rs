// SPDX-License-Identifier: GPL-3.0-or-later

//! File diffs: hunks and lines, word-level refinement, and guards for
//! binary or very large files.

use git2::{Diff, DiffOptions};

use crate::error::CoreResult;
use crate::repo::Repo;

/// Files larger than this are reported without hunks.
pub const MAX_DIFF_FILE_BYTES: u64 = 1024 * 1024;

/// One line of a diff hunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    /// `+` added, `-` removed, anything else context.
    pub origin: char,
    /// Line number in the old file.
    pub old_lineno: Option<u32>,
    /// Line number in the new file.
    pub new_lineno: Option<u32>,
    /// The line content, without its trailing newline.
    pub content: String,
}

/// One hunk of a file diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    /// First old-file line of the hunk (1-based).
    pub old_start: u32,
    /// Number of old-file lines in the hunk.
    pub old_lines: u32,
    /// First new-file line of the hunk (1-based).
    pub new_start: u32,
    /// Number of new-file lines in the hunk.
    pub new_lines: u32,
    /// The hunk header line.
    pub header: String,
    /// The hunk lines.
    pub lines: Vec<DiffLine>,
}

/// The diff of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    /// The previous path, when the file was renamed or deleted.
    pub old_path: Option<String>,
    /// The current path, when the file was added or renamed.
    pub new_path: Option<String>,
    /// One of: added, modified, deleted, renamed, typechange.
    pub status: String,
    /// Whether the file was treated as binary.
    pub is_binary: bool,
    /// Whether hunks were omitted because the file is very large.
    pub too_large: bool,
    /// The hunks.
    pub hunks: Vec<Hunk>,
}

fn delta_status(status: git2::Delta) -> &'static str {
    match status {
        git2::Delta::Added => "added",
        git2::Delta::Deleted => "deleted",
        git2::Delta::Modified => "modified",
        git2::Delta::Renamed => "renamed",
        git2::Delta::Copied => "copied",
        git2::Delta::Typechange => "typechange",
        _ => "modified",
    }
}

/// Converts a libgit2 diff into structured per-file hunks.
pub fn file_diffs(diff: &Diff<'_>) -> CoreResult<Vec<FileDiff>> {
    let mut out = Vec::with_capacity(diff.deltas().len());
    for index in 0..diff.deltas().len() {
        let delta = match diff.get_delta(index) {
            Some(delta) => delta,
            None => continue,
        };
        let old_path = delta
            .old_file()
            .path()
            .map(|p| p.to_string_lossy().into_owned());
        let new_path = delta
            .new_file()
            .path()
            .map(|p| p.to_string_lossy().into_owned());
        let too_large = delta.new_file().size().max(delta.old_file().size()) > MAX_DIFF_FILE_BYTES;
        let mut file = FileDiff {
            old_path,
            new_path,
            status: delta_status(delta.status()).to_owned(),
            is_binary: delta.new_file().is_binary() || delta.old_file().is_binary(),
            too_large,
            hunks: Vec::new(),
        };
        if file.is_binary || too_large {
            out.push(file);
            continue;
        }
        if let Ok(Some(patch)) = git2::Patch::from_diff(diff, index) {
            for hunk_index in 0..patch.num_hunks() {
                let (hunk_header, hunk_count) = match patch.hunk(hunk_index) {
                    Ok(value) => value,
                    Err(_) => continue,
                };
                let mut hunk = Hunk {
                    old_start: hunk_header.old_start(),
                    old_lines: hunk_header.old_lines(),
                    new_start: hunk_header.new_start(),
                    new_lines: hunk_header.new_lines(),
                    header: String::from_utf8_lossy(hunk_header.header())
                        .trim_end()
                        .to_owned(),
                    lines: Vec::with_capacity(hunk_count),
                };
                for line_index in 0..hunk_count {
                    if let Ok(line) = patch.line_in_hunk(hunk_index, line_index) {
                        hunk.lines.push(DiffLine {
                            origin: line.origin(),
                            old_lineno: line.old_lineno(),
                            new_lineno: line.new_lineno(),
                            content: String::from_utf8_lossy(line.content())
                                .trim_end_matches(['\n', '\r'])
                                .to_owned(),
                        });
                    }
                }
                file.hunks.push(hunk);
            }
        }
        out.push(file);
    }
    Ok(out)
}

fn path_options(path: &str) -> DiffOptions {
    let mut options = DiffOptions::new();
    options.pathspec(path);
    options
}

/// The unstaged diff of one file (index to working tree).
pub fn diff_workdir_file(repo: &Repo, path: &str) -> CoreResult<FileDiff> {
    let diff = repo
        .inner()
        .diff_index_to_workdir(None, Some(&mut path_options(path)))?;
    let mut files = file_diffs(&diff)?;
    if files.is_empty() {
        return Ok(FileDiff {
            old_path: Some(path.to_owned()),
            new_path: Some(path.to_owned()),
            status: "clean".to_owned(),
            is_binary: false,
            too_large: false,
            hunks: Vec::new(),
        });
    }
    Ok(files.remove(0))
}

/// The staged diff of one file (HEAD to index).
pub fn diff_staged_file(repo: &Repo, path: &str) -> CoreResult<FileDiff> {
    let head_tree = repo.inner().head()?.peel_to_tree()?;
    let diff =
        repo.inner()
            .diff_tree_to_index(Some(&head_tree), None, Some(&mut path_options(path)))?;
    let mut files = file_diffs(&diff)?;
    if files.is_empty() {
        return Ok(FileDiff {
            old_path: Some(path.to_owned()),
            new_path: Some(path.to_owned()),
            status: "clean".to_owned(),
            is_binary: false,
            too_large: false,
            hunks: Vec::new(),
        });
    }
    Ok(files.remove(0))
}

/// The diff of one file between two trees or commits, by reference name.
pub fn diff_refs_file(
    repo: &Repo,
    old_ref: &str,
    new_ref: &str,
    path: &str,
) -> CoreResult<FileDiff> {
    let old_tree = repo.inner().revparse_single(old_ref)?.peel_to_tree()?;
    let new_tree = repo.inner().revparse_single(new_ref)?.peel_to_tree()?;
    let diff = repo.inner().diff_tree_to_tree(
        Some(&old_tree),
        Some(&new_tree),
        Some(&mut path_options(path)),
    )?;
    let mut files = file_diffs(&diff)?;
    if files.is_empty() {
        return Ok(FileDiff {
            old_path: Some(path.to_owned()),
            new_path: Some(path.to_owned()),
            status: "clean".to_owned(),
            is_binary: false,
            too_large: false,
            hunks: Vec::new(),
        });
    }
    Ok(files.remove(0))
}

/// Tokenizes text into words and the spaces between them, keeping the
/// separators so a reconstruction is exact.
fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut current_is_word = false;
    for ch in text.chars() {
        let is_word = ch.is_alphanumeric() || ch == '_';
        if !current.is_empty() && is_word != current_is_word {
            tokens.push(std::mem::take(&mut current));
        }
        current_is_word = is_word;
        current.push(ch);
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// A word-level diff: `(is_addition, text)` segments reconstructing the
/// old text (removals) and the new text (additions). Very long inputs fall
/// back to whole-line segments to bound the cost.
/// One segment of a word-level diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordSegment {
    /// Present unchanged in both versions.
    Common(String),
    /// Present only in the old version.
    Removed(String),
    /// Present only in the new version.
    Added(String),
}

/// Word-level diff of two texts, as common, removed and added segments.
pub fn word_diff(old: &str, new: &str) -> Vec<WordSegment> {
    const MAX_TOKENS: usize = 4000;
    let old_tokens = tokenize(old);
    let new_tokens = tokenize(new);
    if old_tokens.len() + new_tokens.len() > MAX_TOKENS {
        let mut out = Vec::new();
        if !old.is_empty() {
            out.push(WordSegment::Removed(old.to_owned()));
        }
        if !new.is_empty() {
            out.push(WordSegment::Added(new.to_owned()));
        }
        return out;
    }
    // Longest common subsequence over tokens.
    let rows = old_tokens.len() + 1;
    let cols = new_tokens.len() + 1;
    let mut table = vec![vec![0u32; cols]; rows];
    for i in (0..old_tokens.len()).rev() {
        for j in (0..new_tokens.len()).rev() {
            table[i][j] = if old_tokens[i] == new_tokens[j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    let mut out: Vec<WordSegment> = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < old_tokens.len() && j < new_tokens.len() {
        if old_tokens[i] == new_tokens[j] {
            out.push(WordSegment::Common(old_tokens[i].clone()));
            i += 1;
            j += 1;
        } else if table[i + 1][j] >= table[i][j + 1] {
            out.push(WordSegment::Removed(old_tokens[i].clone()));
            i += 1;
        } else {
            out.push(WordSegment::Added(new_tokens[j].clone()));
            j += 1;
        }
    }
    while i < old_tokens.len() {
        out.push(WordSegment::Removed(old_tokens[i].clone()));
        i += 1;
    }
    while j < new_tokens.len() {
        out.push(WordSegment::Added(new_tokens[j].clone()));
        j += 1;
    }
    out
}
