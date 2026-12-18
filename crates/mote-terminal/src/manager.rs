// SPDX-License-Identifier: GPL-3.0-or-later

//! The set of open terminal sessions.
//!
//! Sessions are kept in the order their tabs appear. Closing a session moves
//! the focus to its neighbour so the dock never shows an empty tab bar while
//! another session is open.

use std::fmt;

use crate::session::{Session, SessionId, SessionScope, SessionState, Size};

/// The largest number of sessions Mote keeps open at once.
pub const MAX_SESSIONS: usize = 32;

/// Why a session could not be opened.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SessionLimit;

impl fmt::Display for SessionLimit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Mote keeps at most {MAX_SESSIONS} terminal sessions open at once. Close one to open another."
        )
    }
}

impl std::error::Error for SessionLimit {}

/// The open terminal sessions and which one is in front.
#[derive(Debug, Default)]
pub struct Sessions {
    next: u64,
    open: Vec<Session>,
    active: Option<SessionId>,
}

impl Sessions {
    /// Builds an empty set of sessions.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens a session in a scope and puts it in front.
    ///
    /// The new session starts at [`Size::DEFAULT`]; the terminal view resizes
    /// it as soon as it knows how much room the dock has.
    ///
    /// # Errors
    ///
    /// Returns [`SessionLimit`] when [`MAX_SESSIONS`] are already open.
    pub fn open(&mut self, scope: SessionScope, title: &str) -> Result<SessionId, SessionLimit> {
        self.open_with_size(scope, title, Size::DEFAULT)
    }

    /// Opens a session of a known size and puts it in front.
    ///
    /// # Errors
    ///
    /// Returns [`SessionLimit`] when [`MAX_SESSIONS`] are already open.
    pub fn open_with_size(
        &mut self,
        scope: SessionScope,
        title: &str,
        size: Size,
    ) -> Result<SessionId, SessionLimit> {
        if self.open.len() >= MAX_SESSIONS {
            return Err(SessionLimit);
        }
        let id = SessionId::new(self.next);
        self.next += 1;
        let mut session = Session::new(id, scope, title);
        session.set_size(size);
        self.open.push(session);
        self.active = Some(id);
        Ok(id)
    }

    /// Returns the session already open in a scope, or opens one.
    ///
    /// This is what the "open terminal" action on a repository or worktree
    /// row uses, so pressing it twice focuses the existing shell instead of
    /// starting a second one.
    ///
    /// # Errors
    ///
    /// Returns [`SessionLimit`] when no session exists in the scope and
    /// [`MAX_SESSIONS`] are already open.
    pub fn ensure(&mut self, scope: &SessionScope, title: &str) -> Result<SessionId, SessionLimit> {
        if let Some(existing) = self.open.iter().find(|session| session.scope() == scope) {
            let id = existing.id();
            self.active = Some(id);
            return Ok(id);
        }
        self.open(scope.clone(), title)
    }

    /// Closes a session.
    ///
    /// When the closed session was in front, the session that took its place
    /// in the tab order comes forward.
    ///
    /// Returns whether the session existed.
    pub fn close(&mut self, id: SessionId) -> bool {
        let Some(index) = self.open.iter().position(|session| session.id() == id) else {
            return false;
        };
        self.open.remove(index);
        if self.active == Some(id) {
            self.active = self
                .open
                .get(index)
                .or_else(|| self.open.last())
                .map(Session::id);
        }
        true
    }

    /// Closes every session in a scope, for when a repository is removed from
    /// the workspace. Returns how many sessions were closed.
    pub fn close_all_in(&mut self, scope: &SessionScope) -> usize {
        let before = self.open.len();
        self.open.retain(|session| session.scope() != scope);
        if self
            .active
            .is_some_and(|id| !self.open.iter().any(|session| session.id() == id))
        {
            self.active = self.open.last().map(Session::id);
        }
        before - self.open.len()
    }

    /// Puts a session in front.
    ///
    /// Returns whether the session exists.
    pub fn focus(&mut self, id: SessionId) -> bool {
        if self.open.iter().any(|session| session.id() == id) {
            self.active = Some(id);
            true
        } else {
            false
        }
    }

    /// Moves the focus to the next or previous session in tab order.
    ///
    /// Returns the session that came forward, or `None` when no session is open.
    pub fn cycle(&mut self, forward: bool) -> Option<SessionId> {
        let count = self.open.len();
        if count == 0 {
            self.active = None;
            return None;
        }
        let current = self
            .active
            .and_then(|id| self.open.iter().position(|session| session.id() == id))
            .unwrap_or(0);
        let next = if forward {
            (current + 1) % count
        } else {
            (current + count - 1) % count
        };
        let id = self.open[next].id();
        self.active = Some(id);
        Some(id)
    }

    /// Returns the session in front.
    #[must_use]
    pub fn active(&self) -> Option<&Session> {
        let id = self.active?;
        self.get(id)
    }

    /// Returns the identifier of the session in front.
    #[must_use]
    pub const fn active_id(&self) -> Option<SessionId> {
        self.active
    }

    /// Returns a session by identifier.
    #[must_use]
    pub fn get(&self, id: SessionId) -> Option<&Session> {
        self.open.iter().find(|session| session.id() == id)
    }

    /// Returns a session by identifier for editing.
    #[must_use]
    pub fn get_mut(&mut self, id: SessionId) -> Option<&mut Session> {
        self.open.iter_mut().find(|session| session.id() == id)
    }

    /// Returns every session in tab order.
    #[must_use]
    pub fn list(&self) -> &[Session] {
        &self.open
    }

    /// Returns the open sessions in a scope, in tab order.
    pub fn in_scope<'a>(&'a self, scope: &'a SessionScope) -> impl Iterator<Item = &'a Session> {
        self.open
            .iter()
            .filter(move |session| session.scope() == scope)
    }

    /// Returns the number of open sessions.
    #[must_use]
    pub fn len(&self) -> usize {
        self.open.len()
    }

    /// Returns whether no session is open.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.open.is_empty()
    }

    /// Records a new size for a session.
    ///
    /// Returns whether the session exists.
    pub fn resize(&mut self, id: SessionId, size: Size) -> bool {
        match self.get_mut(id) {
            Some(session) => {
                session.set_size(size);
                true
            }
            None => false,
        }
    }

    /// Records that a session's shell is running.
    ///
    /// Returns whether the session exists.
    pub fn mark_running(&mut self, id: SessionId) -> bool {
        self.set_state(id, SessionState::Running)
    }

    /// Records that a session's shell ended.
    ///
    /// Returns whether the session exists.
    pub fn mark_exited(&mut self, id: SessionId, code: Option<i32>) -> bool {
        self.set_state(id, SessionState::Exited(code))
    }

    /// Records that a session's shell could not be started.
    ///
    /// Returns whether the session exists.
    pub fn mark_failed(&mut self, id: SessionId, reason: &str) -> bool {
        self.set_state(id, SessionState::Failed(reason.to_owned()))
    }

    fn set_state(&mut self, id: SessionId, state: SessionState) -> bool {
        match self.get_mut(id) {
            Some(session) => {
                session.set_state(state);
                true
            }
            None => false,
        }
    }
}
