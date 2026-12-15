// SPDX-License-Identifier: GPL-3.0-or-later

//! Remotes: fetch, pull, push and pruning, with credentials supplied by
//! the caller through [`CredentialProvider`]. Secrets never pass through
//! this crate's own storage; they exist only for the duration of a call.

use std::sync::Arc;

use git2::RemoteCallbacks;

use crate::error::{CoreError, CoreResult};
use crate::repo::{Repo, credential_for};

/// Supplies credentials for a remote operation. Implementations look the
/// secret up in the operating system keychain (or the encrypted fallback)
/// using the account selected by the repository-to-account mapping rules;
/// they must never store it anywhere else.
pub trait CredentialProvider: Send + Sync {
    /// Returns a username and secret for the remote at `url`, or an error
    /// when no credential is available for it. `kind` is `userpass`,
    /// `ssh` or `default`.
    fn credential(
        &self,
        url: &str,
        username: Option<&str>,
        kind: &str,
    ) -> CoreResult<(String, String)>;
}

/// A provider that never supplies credentials.
pub struct NoCredentials;

impl CredentialProvider for NoCredentials {
    fn credential(
        &self,
        _url: &str,
        _username: Option<&str>,
        _kind: &str,
    ) -> CoreResult<(String, String)> {
        Err(CoreError::Credentials(
            "no credential provider was supplied".to_owned(),
        ))
    }
}

fn callbacks(provider: Option<&Arc<dyn CredentialProvider>>) -> RemoteCallbacks<'static> {
    let mut callbacks = RemoteCallbacks::new();
    if let Some(provider) = provider {
        let shared = Arc::clone(provider);
        callbacks.credentials(move |url, username, allowed| {
            credential_for(&shared, url, username, allowed)
        });
    }
    callbacks
}

/// Fetches from a remote.
pub fn fetch(
    repo: &Repo,
    remote: &str,
    provider: Option<&Arc<dyn CredentialProvider>>,
) -> CoreResult<()> {
    let mut remote = repo.inner().find_remote(remote)?;
    let mut options = git2::FetchOptions::new();
    options.remote_callbacks(callbacks(provider));
    remote.fetch(&["refs/heads/*:refs/remotes/*"], Some(&mut options), None)?;
    Ok(())
}

/// Prunes stale remote-tracking branches for a remote.
pub fn prune(
    repo: &Repo,
    remote: &str,
    provider: Option<&Arc<dyn CredentialProvider>>,
) -> CoreResult<()> {
    let mut remote = repo.inner().find_remote(remote)?;
    remote.prune(Some(callbacks(provider)))?;
    Ok(())
}

/// The outcome of a pull.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PullOutcome {
    /// The branch was already up to date.
    UpToDate,
    /// The branch fast-forwarded to this commit.
    FastForwarded(String),
    /// Local and remote have diverged; a merge plan should be confirmed.
    Diverged,
}

/// Fetches and integrates the remote branch: fast-forward when possible,
/// otherwise reports divergence for a confirmed merge.
pub fn pull(
    repo: &Repo,
    remote: &str,
    branch: &str,
    provider: Option<&Arc<dyn CredentialProvider>>,
) -> CoreResult<PullOutcome> {
    fetch(repo, remote, provider)?;
    let local = repo.head_oid()?;
    let tracking = format!("refs/remotes/{remote}/{branch}");
    let remote_oid = repo
        .inner()
        .revparse_single(&tracking)
        .map_err(|_| CoreError::NotFound(format!("remote branch {tracking}")))?
        .peel_to_commit()?
        .id();
    if local == remote_oid {
        return Ok(PullOutcome::UpToDate);
    }
    let base = repo.inner().merge_base(local, remote_oid)?;
    if base == remote_oid {
        return Ok(PullOutcome::UpToDate);
    }
    if base != local {
        return Ok(PullOutcome::Diverged);
    }
    let object = repo
        .inner()
        .find_object(remote_oid, Some(git2::ObjectType::Commit))?;
    repo.inner().reset(&object, git2::ResetType::Hard, None)?;
    Ok(PullOutcome::FastForwarded(remote_oid.to_string()))
}

/// Pushes a branch to a remote. A confirmed forced push uses a forced
/// refspec; the caller is responsible for offering `--force-with-lease`
/// semantics in the interface and confirming through a plan.
pub fn push(
    repo: &Repo,
    remote: &str,
    branch: &str,
    force: bool,
    provider: Option<&Arc<dyn CredentialProvider>>,
) -> CoreResult<()> {
    let mut remote = repo.inner().find_remote(remote)?;
    let prefix = if force { "+" } else { "" };
    let refspec = format!("{prefix}refs/heads/{branch}:refs/heads/{branch}");
    let mut options = git2::PushOptions::new();
    options.remote_callbacks(callbacks(provider));
    remote.push(&[refspec.as_str()], Some(&mut options))?;
    Ok(())
}

/// The upstream name of a local branch, when one is configured.
pub fn upstream(repo: &Repo, branch: &str) -> CoreResult<Option<String>> {
    let branch = match repo.inner().find_branch(branch, git2::BranchType::Local) {
        Ok(branch) => branch,
        Err(_) => return Ok(None),
    };
    match branch.upstream() {
        Ok(upstream) => Ok(upstream
            .get()
            .shorthand()
            .ok()
            .map(str::to_owned)
            .or_else(|| upstream.name().ok().flatten().map(str::to_owned))),
        Err(_) => Ok(None),
    }
}
