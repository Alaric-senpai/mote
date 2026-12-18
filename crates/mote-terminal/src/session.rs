// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal session identity.
//!
//! A session belongs to a workspace, a repository or one of its worktrees. The
//! scope records where the shell starts and which repository the session is
//! reported under in the sidebar and the status bar.

use std::fmt;
use std::path::{Path, PathBuf};

/// Identifier of a terminal session.
///
/// Identifiers are allocated by [`crate::Sessions`] and are never reused, so a
/// closed session is never confused with a newly opened one.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SessionId(u64);

impl SessionId {
    /// Wraps a stored identifier.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "terminal-{}", self.0)
    }
}

/// What a session is attached to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeKind {
    /// A shell that is not tied to a repository.
    Workspace,
    /// A shell that starts in the repository root.
    Repository,
    /// A shell that starts in one worktree of a repository.
    Worktree,
}

impl ScopeKind {
    /// Returns the stable spelling used in configuration files.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Repository => "repository",
            Self::Worktree => "worktree",
        }
    }

    /// Returns the label shown in the session list.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Workspace => "Workspace",
            Self::Repository => "Repository",
            Self::Worktree => "Worktree",
        }
    }
}

/// Where a session belongs and where its shell starts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionScope {
    kind: ScopeKind,
    directory: PathBuf,
    repository: Option<PathBuf>,
}

impl SessionScope {
    /// A shell that is not tied to a repository.
    #[must_use]
    pub fn workspace(directory: impl Into<PathBuf>) -> Self {
        Self {
            kind: ScopeKind::Workspace,
            directory: directory.into(),
            repository: None,
        }
    }

    /// A shell that starts in the repository root.
    #[must_use]
    pub fn repository(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            kind: ScopeKind::Repository,
            directory: root.clone(),
            repository: Some(root),
        }
    }

    /// A shell that starts in a worktree of a repository.
    #[must_use]
    pub fn worktree(repository: impl Into<PathBuf>, directory: impl Into<PathBuf>) -> Self {
        Self {
            kind: ScopeKind::Worktree,
            directory: directory.into(),
            repository: Some(repository.into()),
        }
    }

    /// Returns what the session is attached to.
    #[must_use]
    pub const fn kind(&self) -> ScopeKind {
        self.kind
    }

    /// Returns the directory the shell starts in.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns the repository the session is reported under, when there is one.
    #[must_use]
    pub fn repository_root(&self) -> Option<&Path> {
        self.repository.as_deref()
    }

    /// Returns a spelling that identifies the scope across restarts.
    #[must_use]
    pub fn identity(&self) -> String {
        match (&self.repository, self.kind) {
            (Some(repository), ScopeKind::Worktree) => format!(
                "worktree:{}:{}",
                repository.display(),
                self.directory.display()
            ),
            (Some(repository), _) => format!("repository:{}", repository.display()),
            (None, _) => format!("workspace:{}", self.directory.display()),
        }
    }
}

/// The smallest number of columns a session accepts.
pub const MIN_COLUMNS: u16 = 10;

/// The largest number of columns a session accepts.
pub const MAX_COLUMNS: u16 = 500;

/// The smallest number of rows a session accepts.
pub const MIN_ROWS: u16 = 2;

/// The largest number of rows a session accepts.
pub const MAX_ROWS: u16 = 200;

/// The size of a terminal in character cells.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Size {
    columns: u16,
    rows: u16,
}

impl Size {
    /// The size used when a session is opened from the session list.
    pub const DEFAULT: Self = Self {
        columns: 120,
        rows: 32,
    };

    /// Builds a size, keeping both values inside the supported range.
    #[must_use]
    pub const fn new(columns: u16, rows: u16) -> Self {
        Self {
            columns: if columns < MIN_COLUMNS {
                MIN_COLUMNS
            } else if columns > MAX_COLUMNS {
                MAX_COLUMNS
            } else {
                columns
            },
            rows: if rows < MIN_ROWS {
                MIN_ROWS
            } else if rows > MAX_ROWS {
                MAX_ROWS
            } else {
                rows
            },
        }
    }

    /// Returns the number of columns.
    #[must_use]
    pub const fn columns(self) -> u16 {
        self.columns
    }

    /// Returns the number of rows.
    #[must_use]
    pub const fn rows(self) -> u16 {
        self.rows
    }
}

impl Default for Size {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How far a session has come.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SessionState {
    /// The shell has been asked for and the terminal is being prepared.
    Starting,
    /// The shell is running.
    Running,
    /// The shell ended, with its exit code when the platform reports one.
    Exited(Option<i32>),
    /// The shell could not be started, with the reason for the session list.
    Failed(String),
}

impl SessionState {
    /// Returns whether the shell is still running.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        matches!(self, Self::Running)
    }

    /// Returns whether the session has ended, successfully or not.
    #[must_use]
    pub const fn is_finished(&self) -> bool {
        matches!(self, Self::Exited(_) | Self::Failed(_))
    }

    /// Returns the exit code when the shell ended on its own.
    #[must_use]
    pub const fn code(&self) -> Option<i32> {
        match self {
            Self::Exited(code) => *code,
            _ => None,
        }
    }

    /// Returns the reason when the shell could not be started.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        match self {
            Self::Failed(reason) => Some(reason),
            _ => None,
        }
    }
}

/// One open terminal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Session {
    id: SessionId,
    scope: SessionScope,
    title: String,
    state: SessionState,
    size: Size,
}

impl Session {
    /// Builds a session that is waiting for its shell.
    #[must_use]
    pub fn new(id: SessionId, scope: SessionScope, title: impl Into<String>) -> Self {
        Self {
            id,
            scope,
            title: title.into(),
            state: SessionState::Starting,
            size: Size::DEFAULT,
        }
    }

    /// Returns the session identifier.
    #[must_use]
    pub const fn id(&self) -> SessionId {
        self.id
    }

    /// Returns where the session belongs.
    #[must_use]
    pub const fn scope(&self) -> &SessionScope {
        &self.scope
    }

    /// Returns the title shown on the session's tab.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Replaces the title shown on the session's tab.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Returns how far the session has come.
    #[must_use]
    pub const fn state(&self) -> &SessionState {
        &self.state
    }

    /// Records how far the session has come.
    pub fn set_state(&mut self, state: SessionState) {
        self.state = state;
    }

    /// Returns the size of the terminal in character cells.
    #[must_use]
    pub const fn size(&self) -> Size {
        self.size
    }

    /// Records the size of the terminal in character cells.
    pub fn set_size(&mut self, size: Size) {
        self.size = size;
    }
}
