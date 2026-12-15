// SPDX-License-Identifier: GPL-3.0-or-later

//! Errors raised while running the system Git command line.

use std::fmt;
use std::io;

/// Something that prevented a Git command from completing.
#[derive(Debug)]
pub enum CliError {
    /// The `git` executable was not found.
    NotInstalled {
        /// The program that could not be found.
        program: String,
    },
    /// The command could not be started.
    Spawn {
        /// The program that could not be started.
        program: String,
        /// The underlying failure.
        source: io::Error,
    },
    /// A file or stream operation failed.
    Io(io::Error),
    /// The command ran but reported failure.
    Failed {
        /// The command that ran.
        command: String,
        /// Its exit code, or `-1` when it was terminated by a signal.
        status: i32,
        /// The captured standard error.
        stderr: String,
    },
    /// The command was cancelled before it finished.
    Cancelled {
        /// The command that was stopped.
        command: String,
    },
    /// The installed Git does not provide the requested capability.
    Unavailable {
        /// The capability that is missing.
        feature: String,
    },
}

impl CliError {
    /// A message suitable for showing to the user.
    pub fn message(&self) -> String {
        match self {
            Self::NotInstalled { program } => {
                format!("The {program} executable could not be found. Install Git and try again.")
            }
            Self::Spawn { program, source } => {
                format!("The {program} executable could not be started: {source}")
            }
            Self::Io(error) => error.to_string(),
            Self::Failed {
                command,
                status,
                stderr,
            } => {
                if stderr.is_empty() {
                    format!("{command} failed with exit code {status}.")
                } else {
                    stderr.to_owned()
                }
            }
            Self::Cancelled { command } => format!("{command} was cancelled."),
            Self::Unavailable { feature } => format!("{feature} is not available with this Git."),
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl std::error::Error for CliError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Spawn { source, .. } => Some(source),
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for CliError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// The result of a Git command line operation.
pub type CliResult<T> = Result<T, CliError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_captured_error_text() {
        let error = CliError::Failed {
            command: "git status".to_owned(),
            status: 128,
            stderr: "fatal: not a git repository".to_owned(),
        };
        assert_eq!(error.message(), "fatal: not a git repository");
    }

    #[test]
    fn falls_back_to_the_exit_code() {
        let error = CliError::Failed {
            command: "git status".to_owned(),
            status: 1,
            stderr: String::new(),
        };
        assert!(error.message().contains("exit code 1"));
    }

    #[test]
    fn names_a_missing_executable() {
        let error = CliError::NotInstalled {
            program: "git".to_owned(),
        };
        assert!(error.message().contains("could not be found"));
    }
}
