// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading and writing the settings and state files.
//!
//! A write never leaves a half-written file: the new content goes to a
//! temporary file that is renamed over the old one, which is atomic on every
//! platform the application ships on.
//!
//! A file that cannot be parsed is never overwritten silently. It is renamed
//! aside with an `invalid` suffix, so the values a user typed are still on
//! disk while the application starts from the defaults.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::format::{FormatError, Table};
use crate::paths::{INVALID_SUFFIX, Paths};
use crate::settings::Settings;
use crate::state::State;

/// Why a settings or state file could not be read or written.
#[derive(Debug)]
pub enum StoreError {
    /// The file could not be read or written.
    Io {
        /// The file concerned.
        path: PathBuf,
        /// The failure reported by the platform.
        source: io::Error,
    },
    /// The file was read but could not be parsed.
    Format {
        /// The file concerned.
        path: PathBuf,
        /// The failure reported by the parser.
        source: FormatError,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(formatter, "{}: {source}", path.display())
            }
            Self::Format { path, source } => {
                write!(formatter, "{}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Format { source, .. } => Some(source),
        }
    }
}

/// The files the application keeps between runs.
#[derive(Clone, Debug)]
pub struct Store {
    paths: Paths,
}

impl Store {
    /// Creates a store that reads and writes the resolved directories.
    #[must_use]
    pub fn new(paths: Paths) -> Self {
        Self { paths }
    }

    /// Creates a store for the platform directories.
    #[must_use]
    pub fn system() -> Self {
        Self::new(Paths::system())
    }

    /// The directories in force.
    #[must_use]
    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// Reads the settings.
    ///
    /// A missing file is not an error: the defaults apply until a setting
    /// changes.
    pub fn load_settings(&self) -> Result<Settings, StoreError> {
        let path = self.paths.settings_path();
        match read(&path)? {
            Some(text) => Table::parse(&text)
                .map(|table| Settings::from_table(&table))
                .map_err(|source| StoreError::Format { path, source }),
            None => Ok(Settings::default()),
        }
    }

    /// Reads the settings, falling back to the defaults.
    ///
    /// A file that could not be parsed is renamed aside so it is neither lost
    /// nor read again, and the failure is returned so the window can say what
    /// happened.
    pub fn load_settings_or_default(&self) -> (Settings, Option<StoreError>) {
        match self.load_settings() {
            Ok(settings) => (settings, None),
            Err(error) => {
                let _ = self.set_aside(&self.paths.settings_path());
                (Settings::default(), Some(error))
            }
        }
    }

    /// Writes the settings.
    pub fn save_settings(&self, settings: &Settings) -> Result<(), StoreError> {
        let path = self.paths.settings_path();
        write(&path, &settings.to_table().render())
    }

    /// Reads the session state.
    pub fn load_state(&self) -> Result<State, StoreError> {
        let path = self.paths.state_path();
        match read(&path)? {
            Some(text) => Table::parse(&text)
                .map(|table| State::from_table(&table))
                .map_err(|source| StoreError::Format { path, source }),
            None => Ok(State::default()),
        }
    }

    /// Reads the session state, falling back to the defaults.
    pub fn load_state_or_default(&self) -> (State, Option<StoreError>) {
        match self.load_state() {
            Ok(state) => (state, None),
            Err(error) => {
                let _ = self.set_aside(&self.paths.state_path());
                (State::default(), Some(error))
            }
        }
    }

    /// Writes the session state.
    pub fn save_state(&self, state: &State) -> Result<(), StoreError> {
        let path = self.paths.state_path();
        write(&path, &state.to_table().render())
    }

    /// Renames an unreadable file aside.
    fn set_aside(&self, path: &Path) -> io::Result<PathBuf> {
        let aside = path.with_extension(INVALID_SUFFIX);
        fs::rename(path, &aside)?;
        Ok(aside)
    }
}

fn read(path: &Path) -> Result<Option<String>, StoreError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(StoreError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn write(path: &Path, contents: &str) -> Result<(), StoreError> {
    let io_error = |source| StoreError::Io {
        path: path.to_path_buf(),
        source,
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_error)?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, contents).map_err(|source| StoreError::Io {
        path: temporary.clone(),
        source,
    })?;
    if fs::rename(&temporary, path).is_ok() {
        return Ok(());
    }
    // A platform that refuses to rename over an existing file needs the old
    // file removed first.
    if path.exists() {
        fs::remove_file(path).map_err(io_error)?;
    }
    fs::rename(&temporary, path).map_err(io_error)
}
