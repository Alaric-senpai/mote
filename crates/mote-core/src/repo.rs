// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening, discovering, creating and cloning repositories.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use git2::{Cred, RemoteCallbacks};

use crate::error::CoreResult;
use crate::graph::GraphCache;
use crate::remotes::CredentialProvider;

/// A repository handle. One handle belongs to one worker thread; handles
/// are never shared across threads.
pub struct Repo {
    inner: git2::Repository,
    path: PathBuf,
    graph: RefCell<GraphCache>,
}

impl Repo {
    /// Wraps an opened libgit2 repository.
    pub fn new(inner: git2::Repository) -> Self {
        let path = inner
            .workdir()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| inner.path().to_path_buf());
        Self {
            inner,
            path,
            graph: RefCell::new(GraphCache::default()),
        }
    }

    /// The underlying libgit2 handle.
    pub fn inner(&self) -> &git2::Repository {
        &self.inner
    }

    /// The underlying libgit2 handle, mutably.
    pub fn inner_mut(&mut self) -> &mut git2::Repository {
        &mut self.inner
    }

    /// The working directory, or the repository directory for a bare
    /// repository.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The incremental commit graph walk cached for the current HEAD.
    pub(crate) fn graph_cache(&self) -> &RefCell<GraphCache> {
        &self.graph
    }

    /// The `.git` directory of this repository.
    pub fn gitdir(&self) -> PathBuf {
        self.inner.path().to_path_buf()
    }

    /// The signature from the repository configuration, for commits.
    pub fn signature(&self) -> CoreResult<git2::Signature<'static>> {
        let config = self.inner.config()?;
        let name = config.get_string("user.name")?;
        let email = config.get_string("user.email")?;
        Ok(git2::Signature::now(&name, &email)?)
    }

    /// The identifier of the current HEAD commit.
    pub fn head_oid(&self) -> CoreResult<git2::Oid> {
        Ok(self.inner.head()?.peel_to_commit()?.id())
    }

    /// The name of the checked-out branch, when HEAD is attached to one.
    pub fn head_branch(&self) -> Option<String> {
        let head = self.inner.head().ok()?;
        if head.is_branch() {
            head.shorthand().ok().map(str::to_owned)
        } else {
            None
        }
    }
}

/// Opens the repository at the given path.
pub fn open(path: &Path) -> CoreResult<Repo> {
    Ok(Repo::new(git2::Repository::open(path)?))
}

/// Finds the repository containing the given path.
pub fn discover(path: &Path) -> CoreResult<Repo> {
    Ok(Repo::new(git2::Repository::discover(path)?))
}

/// Creates a new repository at the given path.
pub fn init(path: &Path) -> CoreResult<Repo> {
    std::fs::create_dir_all(path)?;
    let repository = Repo::new(git2::Repository::init(path)?);
    // A new repository always starts on `main`, independent of the user's
    // global Git configuration.
    repository.inner().set_head("refs/heads/main")?;
    Ok(repository)
}

/// Clones a repository, asking the credential provider when the remote
/// requires authentication.
pub fn clone_repo(
    url: &str,
    path: &Path,
    provider: Option<&std::sync::Arc<dyn CredentialProvider>>,
) -> CoreResult<Repo> {
    let mut callbacks = RemoteCallbacks::new();
    if let Some(provider) = provider {
        let shared = std::sync::Arc::clone(provider);
        callbacks.credentials(move |remote_url, username, allowed| {
            credential_for(&shared, remote_url, username, allowed)
        });
    }
    let mut options = git2::FetchOptions::new();
    options.remote_callbacks(callbacks);
    let mut builder = git2::build::RepoBuilder::new();
    builder.fetch_options(options);
    Ok(Repo::new(builder.clone(url, path)?))
}

pub(crate) fn credential_for(
    provider: &std::sync::Arc<dyn CredentialProvider>,
    url: &str,
    username: Option<&str>,
    allowed: git2::CredentialType,
) -> Result<Cred, git2::Error> {
    let kind = if allowed.contains(git2::CredentialType::SSH_KEY) {
        "ssh"
    } else if allowed.contains(git2::CredentialType::USER_PASS_PLAINTEXT) {
        "userpass"
    } else {
        "default"
    };
    match provider.credential(url, username, kind) {
        Ok((user, password)) => Cred::userpass_plaintext(&user, &password),
        Err(_) => Err(git2::Error::from_str("credentials were not supplied")),
    }
}
