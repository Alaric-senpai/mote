// SPDX-License-Identifier: GPL-3.0-or-later

//! The session state kept between runs.
//!
//! State is separate from settings because it is written on every start and
//! every close, and because losing it costs nothing but a moment. A session
//! that did not close cleanly leaves the marker in place, which is what the
//! recovery screen reads to offer the previous repositories again.

use std::path::Path;

use crate::format::Table;

/// The section that holds the recovery marker.
const SESSION: &str = "session";

/// The section that holds the window geometry.
const WINDOW: &str = "window";

/// The section that holds the recent lists.
const RECENT: &str = "recent";

/// How many entries a recent list keeps when no limit is given.
pub const DEFAULT_RECENT_LIMIT: usize = 20;

/// The size and placement of the main window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowState {
    /// The width in logical pixels.
    pub width: u32,
    /// The height in logical pixels.
    pub height: u32,
    /// Whether the window was maximised.
    pub maximized: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 800,
            maximized: false,
        }
    }
}

/// The state kept between runs.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct State {
    /// The repositories opened last, most recent first.
    pub recent_repositories: Vec<String>,
    /// The workspaces opened last, most recent first.
    pub recent_workspaces: Vec<String>,
    /// The repositories that were open when the application closed.
    pub open_repositories: Vec<String>,
    /// The workspace that was open when the application closed.
    pub workspace: Option<String>,
    /// The window geometry.
    pub window: WindowState,
    /// Whether a session is open.
    ///
    /// A state file that still reports an open session is the mark of a run
    /// that did not close cleanly.
    pub session_open: bool,
}

impl State {
    /// Reads state from a document.
    #[must_use]
    pub fn from_table(table: &Table) -> Self {
        let defaults = Self::default();
        Self {
            recent_repositories: table.list(RECENT, "repositories"),
            recent_workspaces: table.list(RECENT, "workspaces"),
            open_repositories: table.list(SESSION, "open-repositories"),
            workspace: table
                .get(SESSION, "workspace")
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            window: WindowState {
                width: table.u64_or(WINDOW, "width", u64::from(defaults.window.width)) as u32,
                height: table.u64_or(WINDOW, "height", u64::from(defaults.window.height)) as u32,
                maximized: table.bool_or(WINDOW, "maximized", defaults.window.maximized),
            },
            session_open: table.bool_or(SESSION, "open", false),
        }
    }

    /// Writes the state into a document.
    #[must_use]
    pub fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.set_list(RECENT, "repositories", &self.recent_repositories);
        table.set_list(RECENT, "workspaces", &self.recent_workspaces);
        table.set_list(SESSION, "open-repositories", &self.open_repositories);
        if let Some(workspace) = &self.workspace {
            table.set(SESSION, "workspace", workspace.clone());
        }
        table.set(
            SESSION,
            "open",
            if self.session_open { "true" } else { "false" },
        );
        table.set(WINDOW, "width", self.window.width.to_string());
        table.set(WINDOW, "height", self.window.height.to_string());
        table.set(
            WINDOW,
            "maximized",
            if self.window.maximized {
                "true"
            } else {
                "false"
            },
        );
        table
    }

    /// Whether the previous run ended without closing cleanly.
    #[must_use]
    pub const fn interrupted(&self) -> bool {
        self.session_open
    }

    /// Marks a session as started.
    pub fn mark_open(&mut self) {
        self.session_open = true;
    }

    /// Marks a session as closed.
    pub fn mark_closed(&mut self) {
        self.session_open = false;
        self.open_repositories.clear();
        self.workspace = None;
    }

    /// Records a repository as the most recently used.
    ///
    /// The entry moves to the front, duplicates are dropped and the list is
    /// cut to `limit` entries.
    pub fn remember_repository(&mut self, path: impl AsRef<Path>, limit: usize) {
        push_recent(&mut self.recent_repositories, path, limit);
    }

    /// Records a workspace as the most recently used.
    pub fn remember_workspace(&mut self, path: impl AsRef<Path>, limit: usize) {
        push_recent(&mut self.recent_workspaces, path, limit);
    }

    /// Forgets a repository from the recent list.
    pub fn forget_repository(&mut self, path: &str) -> bool {
        remove(&mut self.recent_repositories, path)
    }

    /// Forgets a workspace from the recent list.
    pub fn forget_workspace(&mut self, path: &str) -> bool {
        remove(&mut self.recent_workspaces, path)
    }

    /// The repositories to reopen after an interrupted run.
    ///
    /// The list is empty when the previous run closed cleanly, so the caller
    /// can offer recovery only when there is something to recover.
    #[must_use]
    pub fn recoverable(&self) -> &[String] {
        if self.interrupted() {
            &self.open_repositories
        } else {
            &[]
        }
    }
}

fn push_recent(list: &mut Vec<String>, path: impl AsRef<Path>, limit: usize) {
    let path = path.as_ref().to_string_lossy().into_owned();
    if path.is_empty() {
        return;
    }
    list.retain(|entry| entry != &path);
    list.insert(0, path);
    let limit = limit.max(1);
    list.truncate(limit);
}

fn remove(list: &mut Vec<String>, path: &str) -> bool {
    let before = list.len();
    list.retain(|entry| entry != path);
    list.len() != before
}
