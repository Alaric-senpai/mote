// SPDX-License-Identifier: GPL-3.0-or-later

//! The shell a session starts.
//!
//! Mote starts the shell the operating system reports and lets the user
//! replace it in Settings, where the value is stored as a command line such as
//! `zsh -l` or `C:\Program Files\Git\bin\bash.exe --login`.

use std::env;
use std::path::{Path, PathBuf};

/// The shell a terminal session starts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Shell {
    program: PathBuf,
    args: Vec<String>,
}

impl Shell {
    /// Builds a shell from a program and its arguments.
    #[must_use]
    pub fn new(program: impl Into<PathBuf>, args: impl IntoIterator<Item = String>) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().collect(),
        }
    }

    /// Reads the shell the operating system reports.
    ///
    /// On Linux and the other Unix systems this is `$SHELL`, started as a login
    /// shell so it reads the user's profile. When `$SHELL` is unset the
    /// standard `/bin/sh` is used. On Windows the command interpreter from
    /// `%COMSPEC%` is used.
    #[must_use]
    pub fn detect() -> Self {
        if cfg!(windows) {
            let program = env::var_os("COMSPEC")
                .filter(|value| !value.is_empty())
                .map_or_else(|| PathBuf::from("cmd.exe"), PathBuf::from);
            return Self::new(program, Vec::new());
        }
        let program = env::var_os("SHELL")
            .filter(|value| !value.is_empty())
            .map_or_else(|| PathBuf::from("/bin/sh"), PathBuf::from);
        Self::new(program, vec!["-l".to_owned()])
    }

    /// Reads a shell from a command line, returning `None` when it is blank.
    ///
    /// Arguments are separated by whitespace. A path that contains spaces is
    /// therefore not accepted here; the settings field offers the login shell
    /// and the system shells, which live in paths without spaces.
    #[must_use]
    pub fn from_setting(value: &str) -> Option<Self> {
        let mut parts = value.split_whitespace();
        let program = parts.next()?;
        Some(Self::new(
            program,
            parts
                .map(std::borrow::ToOwned::to_owned)
                .collect::<Vec<_>>(),
        ))
    }

    /// Returns the program that is started.
    #[must_use]
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// Returns the arguments passed to the program.
    #[must_use]
    pub fn args(&self) -> &[String] {
        &self.args
    }

    /// Returns the command line as the settings field shows it.
    #[must_use]
    pub fn command_line(&self) -> String {
        let mut line = self.program.display().to_string();
        for argument in &self.args {
            line.push(' ');
            line.push_str(argument);
        }
        line
    }

    /// Finds the program on disk, searching `PATH` when the setting is a bare
    /// program name.
    ///
    /// Returns `None` when the program is not there, which the session list
    /// reports as a shell that could not be started.
    #[must_use]
    pub fn resolve(&self) -> Option<PathBuf> {
        if self.program.components().count() > 1 {
            return self.program.is_file().then(|| self.program.clone());
        }
        let path = env::var_os("PATH")?;
        for directory in env::split_paths(&path) {
            let candidate = directory.join(&self.program);
            if candidate.is_file() {
                return Some(candidate);
            }
            #[cfg(windows)]
            {
                let with_extension = candidate.with_extension("exe");
                if with_extension.is_file() {
                    return Some(with_extension);
                }
            }
        }
        None
    }
}

impl Default for Shell {
    fn default() -> Self {
        Self::detect()
    }
}
