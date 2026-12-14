// SPDX-License-Identifier: GPL-3.0-or-later

//! Provider abstraction and adapters.
//!
//! The user interface talks to the [`Provider`] trait and never to a
//! provider-specific type. Adapters cover GitHub, Forgejo (including Codeberg
//! and Gitea), GitLab including self-hosted instances, and a generic adapter
//! that supports Git over HTTPS and SSH only.

#![forbid(unsafe_code)]

/// A capability that a provider may or may not support.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    /// Listing and reading pull requests.
    PullRequests,
    /// Listing and reading issues.
    Issues,
    /// Reading continuous-integration checks.
    Checks,
    /// Reading notifications.
    Notifications,
}

/// A source of repositories and collaboration data.
pub trait Provider {
    /// Reports whether the provider supports a capability.
    fn supports(&self, capability: Capability) -> bool;
}
