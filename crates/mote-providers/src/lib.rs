// SPDX-License-Identifier: GPL-3.0-or-later

//! Provider abstraction and adapters.
//!
//! The user interface talks to the [`Provider`] trait and never to a
//! provider-specific type. Adapters cover GitHub, Forgejo (including Codeberg
//! and Gitea), GitLab including self-hosted instances, and a generic adapter
//! that supports Git over HTTPS and SSH only.
//!
//! The crate holds no HTTP client. An adapter is handed the response body that
//! a caller already fetched and turns it into the shared [`types`] model, so
//! the decoding rules can be tested against recorded payloads without a live
//! account and without a network stack in the engine.
//!
//! Capabilities are discoverable through [`Provider::supports`], which lets the
//! interface show a designed "not available for this provider" state instead of
//! an empty list.

#![forbid(unsafe_code)]

mod forgejo;
mod github;
mod gitlab;
mod support;

pub mod error;
pub mod json;
pub mod types;

pub use error::ProviderError;
pub use json::{JsonError, Value};
pub use types::{
    Adapter, Capability, Check, CheckConclusion, CheckStatus, Health, Issue, IssueState,
    Notification, Organisation, PullRequest, PullState, RateLimit, Repository,
};

/// A source of repositories and collaboration data.
///
/// Every method takes the response body of the matching API call. Parsing is
/// pure, which keeps the trait testable offline and lets a caller decide when
/// and how to fetch.
pub trait Provider: std::fmt::Debug + Send + Sync {
    /// The adapter this provider decodes responses for.
    fn kind(&self) -> Adapter;

    /// Whether the provider supports a capability.
    fn supports(&self, capability: Capability) -> bool {
        self.kind().supports(capability)
    }

    /// Decodes a repository list.
    fn list_repos(&self, payload: &str) -> Result<Vec<Repository>, ProviderError>;

    /// Decodes an organisation or group list.
    fn list_orgs(&self, payload: &str) -> Result<Vec<Organisation>, ProviderError>;

    /// Decodes a pull request list.
    fn list_prs(&self, payload: &str) -> Result<Vec<PullRequest>, ProviderError>;

    /// Decodes an issue list.
    fn list_issues(&self, payload: &str) -> Result<Vec<Issue>, ProviderError>;

    /// Decodes a checks response.
    fn list_checks(&self, payload: &str) -> Result<Vec<Check>, ProviderError>;

    /// Decodes a notification list.
    fn list_notifications(&self, payload: &str) -> Result<Vec<Notification>, ProviderError>;

    /// Decodes a rate limit response, when the provider reports one.
    fn rate_limit(&self, payload: &str) -> Result<Option<RateLimit>, ProviderError>;

    /// Interprets the status and body of a connection test.
    fn health(&self, status: u16, payload: &str) -> Health {
        support::health(status, payload)
    }
}

impl Provider for Adapter {
    fn kind(&self) -> Self {
        *self
    }

    fn list_repos(&self, payload: &str) -> Result<Vec<Repository>, ProviderError> {
        match self {
            Self::GitHub => github::repositories(payload),
            Self::Forgejo => forgejo::repositories(payload),
            Self::GitLab => gitlab::repositories(payload),
            Self::Generic => Err(ProviderError::unsupported(
                self.label(),
                Capability::Repositories,
            )),
        }
    }

    fn list_orgs(&self, payload: &str) -> Result<Vec<Organisation>, ProviderError> {
        match self {
            Self::GitHub => github::organisations(payload),
            Self::Forgejo => forgejo::organisations(payload),
            Self::GitLab => gitlab::organisations(payload),
            Self::Generic => Err(ProviderError::unsupported(
                self.label(),
                Capability::Organisations,
            )),
        }
    }

    fn list_prs(&self, payload: &str) -> Result<Vec<PullRequest>, ProviderError> {
        self.supported(Capability::PullRequests)?;
        match self {
            Self::GitHub => github::pull_requests(payload),
            Self::Forgejo => forgejo::pull_requests(payload),
            Self::GitLab => gitlab::pull_requests(payload),
            Self::Generic => Err(ProviderError::unsupported(
                self.label(),
                Capability::PullRequests,
            )),
        }
    }

    fn list_issues(&self, payload: &str) -> Result<Vec<Issue>, ProviderError> {
        self.supported(Capability::Issues)?;
        match self {
            Self::GitHub => github::issues(payload),
            Self::Forgejo => forgejo::issues(payload),
            Self::GitLab => gitlab::issues(payload),
            Self::Generic => Err(ProviderError::unsupported(self.label(), Capability::Issues)),
        }
    }

    fn list_checks(&self, payload: &str) -> Result<Vec<Check>, ProviderError> {
        self.supported(Capability::Checks)?;
        match self {
            Self::GitHub => github::checks(payload),
            Self::Forgejo => forgejo::checks(payload),
            Self::GitLab => gitlab::checks(payload),
            Self::Generic => Err(ProviderError::unsupported(self.label(), Capability::Checks)),
        }
    }

    fn list_notifications(&self, payload: &str) -> Result<Vec<Notification>, ProviderError> {
        self.supported(Capability::Notifications)?;
        match self {
            Self::GitHub => github::notifications(payload),
            Self::Forgejo => forgejo::notifications(payload),
            Self::GitLab => gitlab::notifications(payload),
            Self::Generic => Err(ProviderError::unsupported(
                self.label(),
                Capability::Notifications,
            )),
        }
    }

    fn rate_limit(&self, payload: &str) -> Result<Option<RateLimit>, ProviderError> {
        match self {
            Self::GitHub => github::rate_limit(payload),
            Self::Forgejo => Err(ProviderError::unsupported(
                self.label(),
                Capability::RateLimit,
            )),
            Self::GitLab => Ok(None),
            Self::Generic => Err(ProviderError::unsupported(
                self.label(),
                Capability::RateLimit,
            )),
        }
    }
}

impl Adapter {
    fn supported(self, capability: Capability) -> Result<(), ProviderError> {
        if self.supports(capability) {
            return Ok(());
        }
        Err(ProviderError::unsupported(self.label(), capability))
    }
}
