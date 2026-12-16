// SPDX-License-Identifier: GPL-3.0-or-later

//! Where settings, state and caches live.
//!
//! Two modes exist. In portable mode, activated by a `data` folder beside the
//! executable, everything is kept in that folder, so the application can run
//! from a removable drive without leaving anything behind on the machine. In
//! system mode the platform configuration, data and cache directories are
//! used instead.

use std::path::{Path, PathBuf};

/// The name of the folder that activates portable mode beside the executable.
pub const PORTABLE_DATA_DIRECTORY: &str = "data";

/// The file that holds the settings.
pub const SETTINGS_FILE: &str = "settings.conf";

/// The file that holds the session state.
pub const STATE_FILE: &str = "state.conf";

/// The suffix appended to a file that could not be read.
pub const INVALID_SUFFIX: &str = "invalid";

/// Where the application keeps its files.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    /// Files live in the platform configuration, data and cache directories.
    System,
    /// Files live in the `data` folder beside the executable.
    Portable,
}

impl Mode {
    /// The name shown in the About page.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Portable => "Portable",
        }
    }
}

/// The resolved directories the application writes to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Paths {
    mode: Mode,
    config: PathBuf,
    data: PathBuf,
    cache: PathBuf,
}

impl Paths {
    /// Resolves the directories for an installation.
    ///
    /// A `data` folder beside the executable selects portable mode; otherwise
    /// the platform directories are used.
    #[must_use]
    pub fn discover(executable_directory: &Path) -> Self {
        let portable = executable_directory.join(PORTABLE_DATA_DIRECTORY);
        if portable.is_dir() {
            Self::portable(executable_directory)
        } else {
            Self::system()
        }
    }

    /// Resolves the platform directories.
    ///
    /// The platform may not report a configuration directory, in which case a
    /// folder in the current working directory is used so the application
    /// still starts. The folder names follow the platform convention for an
    /// application called Mote.
    #[must_use]
    pub fn system() -> Self {
        let config = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        let data = dirs::data_dir().unwrap_or_else(|| config.clone());
        let cache = dirs::cache_dir().unwrap_or_else(|| data.clone());
        Self {
            mode: Mode::System,
            config: config.join("mote"),
            data: data.join("mote"),
            cache: cache.join("mote"),
        }
    }

    /// Resolves portable directories rooted at an installation folder.
    ///
    /// Configuration, state and caches all live in the `data` folder, which is
    /// what makes the installation self-contained.
    #[must_use]
    pub fn portable(root: &Path) -> Self {
        let data = root.join(PORTABLE_DATA_DIRECTORY);
        Self {
            mode: Mode::Portable,
            config: data.clone(),
            data,
            cache: root.join(PORTABLE_DATA_DIRECTORY).join("cache"),
        }
    }

    /// The mode in force.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// Whether portable mode is in force.
    #[must_use]
    pub const fn is_portable(&self) -> bool {
        matches!(self.mode, Mode::Portable)
    }

    /// The configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.config
    }

    /// The data directory.
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.data
    }

    /// The cache directory.
    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        &self.cache
    }

    /// The settings file.
    #[must_use]
    pub fn settings_path(&self) -> PathBuf {
        self.config.join(SETTINGS_FILE)
    }

    /// The session state file.
    #[must_use]
    pub fn state_path(&self) -> PathBuf {
        self.data.join(STATE_FILE)
    }

    /// The directory that holds logs.
    #[must_use]
    pub fn logs_dir(&self) -> PathBuf {
        self.cache.join("logs")
    }

    /// Creates the directories the application writes to.
    pub fn ensure(&self) -> std::io::Result<()> {
        for directory in [&self.config, &self.data, &self.cache] {
            std::fs::create_dir_all(directory)?;
        }
        Ok(())
    }
}
