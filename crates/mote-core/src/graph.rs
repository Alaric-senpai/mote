// SPDX-License-Identifier: GPL-3.0-or-later

//! The commit graph: chunked loading with lane assignment for drawing.

use std::collections::{HashMap, HashSet};

use git2::{Commit, Oid, Repository};

use crate::error::CoreResult;
use crate::repo::Repo;

/// One commit in the graph.
#[derive(Debug, Clone)]
pub struct CommitInfo {
    /// The full identifier.
    pub oid: String,
    /// The short identifier.
    pub short_id: String,
    /// The first line of the message.
    pub summary: String,
    /// The author name.
    pub author: String,
    /// The author email.
    pub author_email: String,
    /// The commit time as a Unix timestamp.
    pub time: i64,
    /// Parent identifiers, first parent first.
    pub parents: Vec<String>,
    /// Reference names pointing at this commit (branches and tags).
    pub refs: Vec<String>,
}

/// A commit with its assigned drawing lane.
#[derive(Debug, Clone)]
pub struct LanedCommit {
    /// The commit itself.
    pub commit: CommitInfo,
    /// The lane this commit sits in.
    pub lane: usize,
    /// The lanes its parents continue into, in parent order.
    pub parent_lanes: Vec<usize>,
}

/// Reads the display metadata for one commit.
pub fn commit_info(commit: &Commit<'_>, refs: &HashMap<String, Vec<String>>) -> CommitInfo {
    let mut info = basic_info(commit);
    info.parents = commit.parent_ids().map(|id| id.to_string()).collect();
    info.refs = refs.get(&info.oid).cloned().unwrap_or_default();
    info
}

/// Reads the commit's own metadata, before parents and references are attached.
fn basic_info(commit: &Commit<'_>) -> CommitInfo {
    let oid = commit.id();
    let oid_text = oid.to_string();
    let author = commit.author();
    CommitInfo {
        short_id: oid_text[..7.min(oid_text.len())].to_owned(),
        oid: oid_text,
        summary: commit
            .summary()
            .ok()
            .flatten()
            .unwrap_or_default()
            .to_owned(),
        author: author.name().unwrap_or_default().to_owned(),
        author_email: author.email().unwrap_or_default().to_owned(),
        time: author.when().seconds(),
        parents: Vec::new(),
        refs: Vec::new(),
    }
}

/// Maps commit identifiers to the reference names pointing at them.
pub fn reference_map(repo: &Repository) -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    let mut add = |name: String, target: Option<Oid>| {
        if let Some(oid) = target {
            map.entry(oid.to_string()).or_default().push(name);
        }
    };
    if let Ok(branches) = repo.branches(None) {
        for branch in branches.flatten() {
            let (branch, _kind) = branch;
            if let Ok(Some(name)) = branch.name() {
                add(name.to_owned(), branch.get().target());
            }
        }
    }
    if let Ok(tags) = repo.tag_names(None) {
        for tag in tags.iter().filter_map(|name| name.ok().flatten()) {
            if let Ok(obj) = repo.revparse_single(&format!("refs/tags/{tag}")) {
                let target = match obj.kind() {
                    Some(git2::ObjectType::Tag) => obj.peel_to_commit().ok().map(|c| c.id()),
                    _ => obj.peel_to_commit().ok().map(|c| c.id()),
                };
                add(tag.to_owned(), target);
            }
        }
    }
    map
}

/// The next commit to visit while walking history in date order.
struct Pending {
    oid: Oid,
    /// The commit time, looked up only when the walk has to compare
    /// candidates. A single pending commit needs no comparison.
    time: Option<i64>,
}

/// A history walk that can be extended one commit at a time.
///
/// Rebuilding a walk for every page costs the whole skipped prefix, so the
/// walk lives with the repository handle and resumes where the previous
/// page stopped. It restarts whenever HEAD moves.
#[derive(Default)]
pub(crate) struct GraphCache {
    head: Option<Oid>,
    entries: Vec<CommitInfo>,
    frontier: Vec<Pending>,
    seen: HashSet<Oid>,
}

impl GraphCache {
    fn reset(&mut self, repository: &Repository, head: Oid) -> CoreResult<()> {
        self.entries.clear();
        self.frontier.clear();
        self.seen.clear();
        self.head = Some(head);
        let _ = repository.find_commit(head)?;
        self.seen.insert(head);
        self.frontier.push(Pending {
            oid: head,
            time: None,
        });
        Ok(())
    }

    /// Extends the walk by one commit. Returns `false` at the root.
    fn step(&mut self, repository: &Repository) -> CoreResult<bool> {
        if self.frontier.is_empty() {
            return Ok(false);
        }
        let index = self.next_index(repository)?;
        let next = self.frontier.swap_remove(index);
        let commit = repository.find_commit(next.oid)?;
        let mut info = basic_info(&commit);
        for parent in commit.parent_ids() {
            info.parents.push(parent.to_string());
            if self.seen.insert(parent) {
                self.frontier.push(Pending {
                    oid: parent,
                    time: None,
                });
            }
        }
        self.entries.push(info);
        Ok(true)
    }

    /// Picks the newest pending commit, with the lowest identifier first on a
    /// tie. Times are only read when more than one commit competes.
    fn next_index(&mut self, repository: &Repository) -> CoreResult<usize> {
        if self.frontier.len() == 1 {
            return Ok(0);
        }
        for pending in &mut self.frontier {
            if pending.time.is_none() {
                pending.time = Some(repository.find_commit(pending.oid)?.time().seconds());
            }
        }
        let mut best = 0;
        for index in 1..self.frontier.len() {
            let candidate = &self.frontier[index];
            let current = &self.frontier[best];
            let newer = match (candidate.time, current.time) {
                (Some(a), Some(b)) => {
                    a > b || (a == b && candidate.oid.as_bytes() < current.oid.as_bytes())
                }
                _ => false,
            };
            if newer {
                best = index;
            }
        }
        Ok(best)
    }
}

/// Loads a range of commits from HEAD, newest first. Loading is chunked:
/// callers request successive ranges with `skip` and `limit`.
pub fn load_range(repo: &Repo, skip: usize, limit: usize) -> CoreResult<Vec<CommitInfo>> {
    if limit == 0 {
        return Ok(Vec::new());
    }
    let head = repo.head_oid()?;
    let refs = reference_map(repo.inner());
    let cache = repo.graph_cache();
    let mut cache = cache.borrow_mut();
    if cache.head != Some(head) {
        cache.reset(repo.inner(), head)?;
    }
    let wanted = skip.saturating_add(limit);
    while cache.entries.len() < wanted && cache.step(repo.inner())? {}
    let start = skip.min(cache.entries.len());
    let end = wanted.min(cache.entries.len());
    let mut out = Vec::with_capacity(end - start);
    for cached in &cache.entries[start..end] {
        let mut info = cached.clone();
        info.refs = refs.get(&info.oid).cloned().unwrap_or_default();
        out.push(info);
    }
    Ok(out)
}

/// Assigns drawing lanes to a chunk of commits.
///
/// Lanes are slots waiting for a particular commit. A commit continues the
/// lane that was expecting it (or takes the first free lane); its first
/// parent inherits the lane, further parents take the lane already waiting
/// for them or a new lane. Chunked calls assign from the chunk start;
/// carrying lane state between chunks is left to the caller.
pub fn assign_lanes(commits: &[CommitInfo]) -> Vec<LanedCommit> {
    lanes_for(commits)
        .into_iter()
        .zip(commits)
        .map(|((lane, parent_lanes), commit)| LanedCommit {
            commit: commit.clone(),
            lane,
            parent_lanes,
        })
        .collect()
}

/// Computes each commit's lane, borrowing the commits so no message or
/// author text is copied while the slots are updated.
fn lanes_for(commits: &[CommitInfo]) -> Vec<(usize, Vec<usize>)> {
    let mut slots: Vec<Option<&str>> = Vec::new();
    let mut out = Vec::with_capacity(commits.len());
    for commit in commits {
        let lane = match slots
            .iter()
            .position(|slot| *slot == Some(commit.oid.as_str()))
        {
            Some(index) => index,
            None => match slots.iter().position(Option::is_none) {
                Some(index) => index,
                None => {
                    slots.push(None);
                    slots.len() - 1
                }
            },
        };
        let mut parent_lanes = Vec::with_capacity(commit.parents.len());
        for (index, parent) in commit.parents.iter().enumerate() {
            let parent = parent.as_str();
            if index == 0 {
                slots[lane] = Some(parent);
                parent_lanes.push(lane);
                continue;
            }
            match slots.iter().position(|slot| *slot == Some(parent)) {
                Some(existing) => parent_lanes.push(existing),
                None => match slots.iter().position(Option::is_none) {
                    Some(free) => {
                        slots[free] = Some(parent);
                        parent_lanes.push(free);
                    }
                    None => {
                        slots.push(Some(parent));
                        parent_lanes.push(slots.len() - 1);
                    }
                },
            }
        }
        if commit.parents.is_empty() {
            slots[lane] = None;
        }
        out.push((lane, parent_lanes));
    }
    out
}

/// Assigns lanes to commits the caller already owns, moving them into place.
fn assign_lanes_owned(commits: Vec<CommitInfo>) -> Vec<LanedCommit> {
    let lanes = lanes_for(&commits);
    lanes
        .into_iter()
        .zip(commits)
        .map(|((lane, parent_lanes), commit)| LanedCommit {
            commit,
            lane,
            parent_lanes,
        })
        .collect()
}
/// Loads one chunk with lanes assigned.
pub fn load_chunk(repo: &Repo, skip: usize, limit: usize) -> CoreResult<Vec<LanedCommit>> {
    Ok(assign_lanes_owned(load_range(repo, skip, limit)?))
}
