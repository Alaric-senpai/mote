// SPDX-License-Identifier: GPL-3.0-or-later

//! Staging at file, hunk and line level. Hunk and line staging rebuilds the
//! staged content from the index blob, so the working tree is never rewritten.

use std::path::Path;

use crate::diff::{Hunk, diff_workdir_file};
use crate::error::{CoreError, CoreResult};
use crate::repo::Repo;

/// The content currently recorded in the index for a path.
pub fn index_content(repo: &Repo, path: &str) -> CoreResult<String> {
    let index = repo.inner().index()?;
    match index.get_path(Path::new(path), 0) {
        Some(entry) => {
            let blob = repo.inner().find_blob(entry.id)?;
            Ok(String::from_utf8_lossy(blob.content()).into_owned())
        }
        None => Ok(String::new()),
    }
}

fn split_lines(text: &str) -> (Vec<String>, bool) {
    let trailing = text.ends_with('\n');
    let body = if trailing {
        &text[..text.len() - 1]
    } else {
        text
    };
    if body.is_empty() {
        return (Vec::new(), trailing && !text.is_empty());
    }
    (body.split('\n').map(str::to_owned).collect(), trailing)
}

fn replacement(hunk: &Hunk, selected: Option<&[usize]>) -> Vec<String> {
    let mut out = Vec::new();
    for (position, line) in hunk.lines.iter().enumerate() {
        let chosen = selected.is_none_or(|indices| indices.contains(&position));
        match line.origin {
            '+' => {
                if chosen {
                    out.push(line.content.clone());
                }
            }
            '-' => {
                // An unselected removal stays in the file as it was.
                if !chosen {
                    out.push(line.content.clone());
                }
            }
            _ => out.push(line.content.clone()),
        }
    }
    out
}

/// Applies the given hunks to `base`, newest hunk first so earlier line
/// numbers stay valid.
pub fn apply_hunks(base: &str, hunks: &[(Hunk, Option<Vec<usize>>)]) -> String {
    let (mut lines, trailing) = split_lines(base);
    let mut ordered: Vec<&(Hunk, Option<Vec<usize>>)> = hunks.iter().collect();
    ordered.sort_by_key(|(hunk, _)| std::cmp::Reverse(hunk.old_start));
    for (hunk, selected) in ordered {
        let start = (hunk.old_start as usize).saturating_sub(1);
        let start = start.min(lines.len());
        let end = (start + hunk.old_lines as usize).min(lines.len());
        let replacement = replacement(hunk, selected.as_deref());
        lines.splice(start..end, replacement);
    }
    if lines.is_empty() {
        return String::new();
    }
    let mut out = lines.join("\n");
    if trailing || !base.is_empty() {
        out.push('\n');
    }
    out
}

fn write_index_content(repo: &Repo, path: &str, content: &str, mode: u32) -> CoreResult<()> {
    let mut index = repo.inner().index()?;
    let entry = git2::IndexEntry {
        ctime: git2::IndexTime::new(0, 0),
        mtime: git2::IndexTime::new(0, 0),
        dev: 0,
        ino: 0,
        mode,
        uid: 0,
        gid: 0,
        file_size: content.len() as u32,
        id: git2::Oid::ZERO_SHA1,
        flags: 0,
        flags_extended: 0,
        path: path.as_bytes().to_vec(),
    };
    index.add_frombuffer(&entry, content.as_bytes())?;
    index.write()?;
    Ok(())
}

fn existing_mode(repo: &Repo, path: &str) -> u32 {
    repo.inner()
        .index()
        .ok()
        .and_then(|index| index.get_path(Path::new(path), 0).map(|entry| entry.mode))
        .unwrap_or(0o100_644)
}

/// Stages the current working tree state of one path, including deletions.
pub fn stage_file(repo: &Repo, path: &str) -> CoreResult<()> {
    let mut index = repo.inner().index()?;
    let absolute = repo.path().join(path);
    if absolute.exists() {
        index.add_path(Path::new(path))?;
    } else if index.get_path(Path::new(path), 0).is_some() {
        index.remove_path(Path::new(path))?;
    }
    index.write()?;
    Ok(())
}

/// Stages several paths.
pub fn stage_files(repo: &Repo, paths: &[String]) -> CoreResult<()> {
    for path in paths {
        stage_file(repo, path)?;
    }
    Ok(())
}

/// Removes one path from the index, returning it to the staged state of the
/// last commit.
pub fn unstage_file(repo: &Repo, path: &str) -> CoreResult<()> {
    match repo.inner().head() {
        Ok(head) => {
            let object = head.peel(git2::ObjectType::Commit)?;
            repo.inner()
                .reset_default(Some(&object), [Path::new(path)])?;
        }
        Err(_) => {
            let mut index = repo.inner().index()?;
            index.remove_path(Path::new(path))?;
            index.write()?;
        }
    }
    Ok(())
}

/// Stages one hunk of a file.
pub fn stage_hunk(repo: &Repo, path: &str, hunk_index: usize) -> CoreResult<()> {
    let file = diff_workdir_file(repo, path)?;
    let hunk = file
        .hunks
        .get(hunk_index)
        .ok_or_else(|| CoreError::NotFound(format!("hunk {hunk_index} of {path}")))?;
    let base = index_content(repo, path)?;
    let content = apply_hunks(&base, &[(hunk.clone(), None)]);
    write_index_content(repo, path, &content, existing_mode(repo, path))
}

/// Stages individual lines of one hunk. `selected` holds positions within
/// the hunk's line list.
pub fn stage_lines(
    repo: &Repo,
    path: &str,
    hunk_index: usize,
    selected: &[usize],
) -> CoreResult<()> {
    let file = diff_workdir_file(repo, path)?;
    let hunk = file
        .hunks
        .get(hunk_index)
        .ok_or_else(|| CoreError::NotFound(format!("hunk {hunk_index} of {path}")))?;
    let base = index_content(repo, path)?;
    let content = apply_hunks(&base, &[(hunk.clone(), Some(selected.to_vec()))]);
    write_index_content(repo, path, &content, existing_mode(repo, path))
}

/// Unstages one hunk of a file, leaving the working tree untouched.
pub fn unstage_hunk(repo: &Repo, path: &str, hunk_index: usize) -> CoreResult<()> {
    let file = crate::diff::diff_staged_file(repo, path)?;
    let hunk = file
        .hunks
        .get(hunk_index)
        .ok_or_else(|| CoreError::NotFound(format!("staged hunk {hunk_index} of {path}")))?;
    // The staged diff runs from the commit to the index, so undoing it means
    // swapping the sides and reversing the added and removed lines.
    let mut reversed = Hunk {
        old_start: hunk.new_start,
        old_lines: hunk.new_lines,
        new_start: hunk.old_start,
        new_lines: hunk.old_lines,
        header: hunk.header.clone(),
        lines: hunk.lines.clone(),
    };
    for line in reversed.lines.iter_mut() {
        line.origin = match line.origin {
            '+' => '-',
            '-' => '+',
            other => other,
        };
    }
    let base = index_content(repo, path)?;
    let content = apply_hunks(&base, &[(reversed, None)]);
    write_index_content(repo, path, &content, existing_mode(repo, path))
}
