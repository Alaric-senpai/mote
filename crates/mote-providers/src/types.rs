// SPDX-License-Identifier: GPL-3.0-or-later

//! Provider-neutral data.
//!
//! Every type here is what the user interface renders. An adapter converts one
//! host's response into these types, so a view never sees a GitHub, Forgejo or
//! GitLab payload.

use std::fmt;

/// A capability that a provider may or may not support.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    /// Listing and reading repositories.
    Repositories,
    /// Listing the organisations an account belongs to.
    Organisations,
    /// Listing and reading pull requests.
    PullRequests,
    /// Listing and reading issues.
    Issues,
    /// Reading continuous-integration checks.
    Checks,
    /// Reading notifications.
    Notifications,
    /// Reading the remaining request allowance.
    RateLimit,
}

impl Capability {
    /// Every capability, in the order a provider reports them.
    pub const ALL: [Self; 7] = [
        Self::Repositories,
        Self::Organisations,
        Self::PullRequests,
        Self::Issues,
        Self::Checks,
        Self::Notifications,
        Self::RateLimit,
    ];

    /// The name shown to a user.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Repositories => "Repositories",
            Self::Organisations => "Organisations",
            Self::PullRequests => "Pull requests",
            Self::Issues => "Issues",
            Self::Checks => "Checks",
            Self::Notifications => "Notifications",
            Self::RateLimit => "Rate limits",
        }
    }

    /// The identifier used in settings and rule patterns.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Repositories => "repositories",
            Self::Organisations => "organisations",
            Self::PullRequests => "pull-requests",
            Self::Issues => "issues",
            Self::Checks => "checks",
            Self::Notifications => "notifications",
            Self::RateLimit => "rate-limit",
        }
    }
}

/// The host family an adapter speaks to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Adapter {
    /// GitHub and GitHub Enterprise.
    GitHub,
    /// Forgejo, Gitea and Codeberg.
    Forgejo,
    /// GitLab and self-hosted GitLab.
    GitLab,
    /// Any host over Git only, with no collaboration interface.
    Generic,
}

impl Adapter {
    /// Every adapter.
    pub const ALL: [Self; 4] = [Self::GitHub, Self::Forgejo, Self::GitLab, Self::Generic];

    /// The adapter for an account provider key, such as `github`.
    ///
    /// The keys match the account store, so a stored account selects its
    /// adapter without a translation table.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "github" => Some(Self::GitHub),
            "forgejo" => Some(Self::Forgejo),
            "gitlab" => Some(Self::GitLab),
            "generic" => Some(Self::Generic),
            _ => None,
        }
    }

    /// The identifier used in settings and diagnostic reports.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::Forgejo => "forgejo",
            Self::GitLab => "gitlab",
            Self::Generic => "generic",
        }
    }

    /// The name shown to a user.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::Forgejo => "Forgejo",
            Self::GitLab => "GitLab",
            Self::Generic => "Any Git host",
        }
    }

    /// The host an account uses when the user does not name one.
    #[must_use]
    pub const fn default_host(&self) -> &'static str {
        match self {
            Self::GitHub => "github.com",
            Self::Forgejo => "codeberg.org",
            Self::GitLab => "gitlab.com",
            Self::Generic => "",
        }
    }

    /// Whether the adapter offers a capability.
    ///
    /// The generic adapter speaks Git only, so it offers none.
    #[must_use]
    pub const fn supports(&self, capability: Capability) -> bool {
        match self {
            Self::GitHub | Self::GitLab => true,
            Self::Forgejo => matches!(
                capability,
                Capability::Repositories
                    | Capability::Organisations
                    | Capability::PullRequests
                    | Capability::Issues
                    | Capability::Checks
                    | Capability::Notifications
            ),
            Self::Generic => false,
        }
    }

    /// The API root for a host, when the adapter has one.
    #[must_use]
    pub fn api_root(&self, host: &str) -> Option<String> {
        let suffix = match self {
            Self::GitHub => "/api/v3",
            Self::Forgejo => "/api/v1",
            Self::GitLab => "/api/v4",
            Self::Generic => return None,
        };
        let host = if host.is_empty() {
            self.default_host()
        } else {
            host
        };
        Some(format!("https://{host}{suffix}"))
    }
}

impl fmt::Display for Adapter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

/// A repository as the host describes it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Repository {
    /// Identifier at the host.
    pub id: String,
    /// Repository name without its owner.
    pub name: String,
    /// `owner/name`, which is unique within a host.
    pub full_name: String,
    /// The user or organisation that owns the repository.
    pub owner: String,
    /// Whether the repository is private.
    pub private: bool,
    /// Whether the repository is archived and therefore read-only.
    pub archived: bool,
    /// The branch the host shows by default.
    pub default_branch: Option<String>,
    /// The repository description.
    pub description: Option<String>,
    /// The repository page on the host.
    pub web_url: Option<String>,
    /// The HTTPS clone URL.
    pub clone_url: Option<String>,
    /// The SSH clone URL.
    pub ssh_url: Option<String>,
    /// When the repository last changed.
    pub updated_at: Option<String>,
}

impl Repository {
    /// The owner and name as one label.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.full_name
    }
}

/// An organisation or group an account belongs to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Organisation {
    /// Identifier at the host.
    pub id: String,
    /// The short name used in a repository path.
    pub login: String,
    /// The display name.
    pub name: String,
    /// The organisation page on the host.
    pub web_url: Option<String>,
}

/// The state of a pull request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PullState {
    /// Open and ready for review.
    Open,
    /// Open but not yet ready for review.
    Draft,
    /// Merged into its target branch.
    Merged,
    /// Closed without merging.
    Closed,
}

impl PullState {
    /// The name shown to a user.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Draft => "Draft",
            Self::Merged => "Merged",
            Self::Closed => "Closed",
        }
    }

    /// Whether the pull request still accepts work.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        matches!(self, Self::Open | Self::Draft)
    }
}

/// A pull request or merge request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PullRequest {
    /// Identifier at the host, when the host exposes one.
    pub id: String,
    /// The number shown in the list and in references.
    pub number: u64,
    /// The pull request title.
    pub title: String,
    /// The state of the pull request.
    pub state: PullState,
    /// The user who opened it.
    pub author: String,
    /// The branch that holds the changes.
    pub source_branch: String,
    /// The branch the changes would merge into.
    pub target_branch: String,
    /// The head commit.
    pub head_sha: Option<String>,
    /// The pull request page on the host.
    pub web_url: Option<String>,
    /// Labels attached to the pull request.
    pub labels: Vec<String>,
    /// Whether the host can merge it right now.
    pub mergeable: Option<bool>,
    /// Lines added, when the host reports them.
    pub additions: Option<u64>,
    /// Lines removed, when the host reports them.
    pub deletions: Option<u64>,
    /// Files changed, when the host reports them.
    pub changed_files: Option<u64>,
    /// When it was opened.
    pub created_at: Option<String>,
    /// When it last changed.
    pub updated_at: Option<String>,
}

impl PullRequest {
    /// The reference shown in a list, such as `#42`.
    #[must_use]
    pub fn reference(&self) -> String {
        format!("#{}", self.number)
    }
}

/// The state of an issue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IssueState {
    /// Open and awaiting work.
    Open,
    /// Closed.
    Closed,
}

impl IssueState {
    /// The name shown to a user.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Closed => "Closed",
        }
    }
}

/// An issue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Issue {
    /// Identifier at the host, when the host exposes one.
    pub id: String,
    /// The number shown in the list and in references.
    pub number: u64,
    /// The issue title.
    pub title: String,
    /// The state of the issue.
    pub state: IssueState,
    /// The user who opened it.
    pub author: String,
    /// Labels attached to the issue.
    pub labels: Vec<String>,
    /// How many comments it holds.
    pub comments: u64,
    /// The issue page on the host.
    pub web_url: Option<String>,
    /// When it was opened.
    pub created_at: Option<String>,
    /// When it last changed.
    pub updated_at: Option<String>,
}

/// The progress of a check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckStatus {
    /// Waiting for a runner.
    Queued,
    /// Running.
    InProgress,
    /// Finished, with an outcome in its conclusion.
    Completed,
    /// A state the adapter does not recognise.
    Unknown,
}

impl CheckStatus {
    /// Maps a host state name onto the neutral status.
    #[must_use]
    pub fn from_key(key: &str) -> Self {
        match key {
            "queued" | "pending" | "created" | "waiting" | "scheduled" | "manual" => Self::Queued,
            "in_progress" | "running" | "preparing" => Self::InProgress,
            "completed" | "success" | "failure" | "failed" | "error" | "warning" | "skipped"
            | "canceled" | "cancelled" | "timed_out" | "action_required" => Self::Completed,
            _ => Self::Unknown,
        }
    }
}

/// The outcome of a finished check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckConclusion {
    /// The check passed.
    Success,
    /// The check failed.
    Failure,
    /// The check passed without a result.
    Neutral,
    /// The check did not run.
    Skipped,
    /// The check was stopped.
    Cancelled,
    /// The check exceeded its time limit.
    TimedOut,
    /// The check needs a person to act.
    ActionRequired,
}

impl CheckConclusion {
    /// Maps a host conclusion name onto the neutral conclusion.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "success" => Some(Self::Success),
            "failure" | "failed" | "error" => Some(Self::Failure),
            "neutral" | "warning" => Some(Self::Neutral),
            "skipped" => Some(Self::Skipped),
            "cancelled" | "canceled" => Some(Self::Cancelled),
            "timed_out" => Some(Self::TimedOut),
            "action_required" => Some(Self::ActionRequired),
            _ => None,
        }
    }

    /// The name shown to a user.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Success => "Passed",
            Self::Failure => "Failed",
            Self::Neutral => "Neutral",
            Self::Skipped => "Skipped",
            Self::Cancelled => "Cancelled",
            Self::TimedOut => "Timed out",
            Self::ActionRequired => "Action required",
        }
    }

    /// Whether the conclusion blocks a merge.
    #[must_use]
    pub const fn is_failing(&self) -> bool {
        matches!(
            self,
            Self::Failure | Self::TimedOut | Self::ActionRequired | Self::Cancelled
        )
    }
}

/// One continuous-integration check.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Check {
    /// Identifier at the host, when the host exposes one.
    pub id: String,
    /// The check name, such as a workflow job.
    pub name: String,
    /// How far the check has progressed.
    pub status: CheckStatus,
    /// The outcome once the check finished.
    pub conclusion: Option<CheckConclusion>,
    /// The log or job page on the host.
    pub web_url: Option<String>,
}

impl Check {
    /// Whether the check finished and failed.
    #[must_use]
    pub fn is_failing(&self) -> bool {
        self.conclusion
            .is_some_and(|conclusion| conclusion.is_failing())
    }

    /// Whether the check still has work to do.
    #[must_use]
    pub fn is_pending(&self) -> bool {
        matches!(self.status, CheckStatus::Queued | CheckStatus::InProgress)
    }
}

/// A notification from a host.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Notification {
    /// Identifier at the host.
    pub id: String,
    /// The title of the subject.
    pub title: String,
    /// Why the host raised it, such as `review_requested`.
    pub reason: String,
    /// What the notification is about, such as `PullRequest`.
    pub subject_kind: String,
    /// Whether it has been read.
    pub unread: bool,
    /// The subject page on the host.
    pub web_url: Option<String>,
    /// When it was raised or last changed.
    pub updated_at: Option<String>,
}

/// The request allowance a host reports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RateLimit {
    /// Requests allowed in the window.
    pub limit: u64,
    /// Requests still allowed in the window.
    pub remaining: u64,
    /// When the window resets, in seconds since the Unix epoch.
    pub reset: Option<u64>,
}

impl RateLimit {
    /// Requests already spent in the window.
    #[must_use]
    pub const fn used(&self) -> u64 {
        self.limit.saturating_sub(self.remaining)
    }

    /// How much of the window remains, from zero to one.
    #[must_use]
    pub fn fraction_remaining(&self) -> f32 {
        if self.limit == 0 {
            return 0.0;
        }
        self.remaining as f32 / self.limit as f32
    }
}

/// The result of probing a host.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Health {
    /// Whether the host answered as expected.
    pub ok: bool,
    /// A sentence describing the result.
    pub message: String,
}

impl Health {
    /// A successful probe.
    #[must_use]
    pub fn ok() -> Self {
        Self {
            ok: true,
            message: "Connected".to_owned(),
        }
    }

    /// A failed probe with the reason the host gave.
    #[must_use]
    pub fn failed(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: message.into(),
        }
    }
}
