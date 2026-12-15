// SPDX-License-Identifier: GPL-3.0-or-later

//! Errors returned by the Git engine.

use std::fmt;

/// An error from a Git operation, with the underlying message preserved.
#[derive(Debug)]
pub enum CoreError {
    /// An error reported by libgit2.
    Git(git2::Error),
    /// A filesystem error.
    Io(std::io::Error),
    /// A reference, revision or path could not be resolved.
    InvalidRef(String),
    /// Something required was not found.
    NotFound(String),
    /// The operation needs credentials the caller did not supply.
    Credentials(String),
    /// The request itself is not valid for the current state.
    InvalidState(String),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => write!(f, "{error}"),
            Self::Io(error) => write!(f, "{error}"),
            Self::InvalidRef(message) => write!(f, "invalid reference: {message}"),
            Self::NotFound(message) => write!(f, "not found: {message}"),
            Self::Credentials(message) => write!(f, "credentials: {message}"),
            Self::InvalidState(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Git(error) => Some(error),
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<git2::Error> for CoreError {
    fn from(error: git2::Error) -> Self {
        Self::Git(error)
    }
}

impl From<std::io::Error> for CoreError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// The result type used throughout the engine.
pub type CoreResult<T> = Result<T, CoreError>;
