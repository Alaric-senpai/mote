// SPDX-License-Identifier: GPL-3.0-or-later

//! The settings every page of the settings window edits.
//!
//! Each section of this type maps to one settings page, and each field maps to
//! one control. Imports live in [`crate::state`] because losing them is not
//! worth a settings file that a user has to repair.

use std::fmt;

use crate::format::Table;

/// The current settings schema.
///
/// A file written by an older schema is upgraded by
/// [`Settings::from_table`]; a file from a newer schema keeps the values it
/// recognises so a downgrade does not destroy a user's configuration.
pub const SCHEMA_VERSION: u64 = 1;

/// The section that holds the schema marker.
const META: &str = "meta";

/// Which colour scheme to use.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Theme {
    /// Follow the operating system.
    #[default]
    System,
    /// Always use the dark scheme.
    Dark,
    /// Always use the light scheme.
    Light,
}

impl Theme {
    /// The stored key.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    /// The theme for a stored key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "system" => Some(Self::System),
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }

    /// The label shown in the settings window.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "Match system",
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

/// How much space the interface gives each row.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Density {
    /// Rows sized for comfortable reading.
    #[default]
    Comfortable,
    /// Rows sized to fit more of the interface on screen.
    Compact,
}

impl Density {
    /// The stored key.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Comfortable => "comfortable",
            Self::Compact => "compact",
        }
    }

    /// The density for a stored key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "comfortable" => Some(Self::Comfortable),
            "compact" => Some(Self::Compact),
            _ => None,
        }
    }

    /// The label shown in the settings window.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Comfortable => "Comfortable",
            Self::Compact => "Compact",
        }
    }
}

/// Which Git binary to run.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GitBinary {
    /// Use the Git installed on the machine.
    #[default]
    System,
    /// Use the Git shipped with the application, when one is present.
    Bundled,
}

impl GitBinary {
    /// The stored key.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Bundled => "bundled",
        }
    }

    /// The binary for a stored key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "system" => Some(Self::System),
            "bundled" => Some(Self::Bundled),
            _ => None,
        }
    }

    /// The label shown in the settings window.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System Git",
            Self::Bundled => "Bundled Git",
        }
    }
}

/// Which protocol a clone uses.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Protocol {
    /// Clone over HTTPS.
    #[default]
    Https,
    /// Clone over SSH.
    Ssh,
}

impl Protocol {
    /// The stored key.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Https => "https",
            Self::Ssh => "ssh",
        }
    }

    /// The protocol for a stored key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "https" => Some(Self::Https),
            "ssh" => Some(Self::Ssh),
            _ => None,
        }
    }

    /// The label shown in the settings window.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Https => "HTTPS",
            Self::Ssh => "SSH",
        }
    }
}

trait Choice: Copy {
    fn key(self) -> &'static str;
    fn from_key(key: &str) -> Option<Self>;
}

impl Choice for Theme {
    fn key(self) -> &'static str {
        Theme::key(self)
    }
    fn from_key(key: &str) -> Option<Self> {
        Theme::from_key(key)
    }
}

impl Choice for Density {
    fn key(self) -> &'static str {
        Density::key(self)
    }
    fn from_key(key: &str) -> Option<Self> {
        Density::from_key(key)
    }
}

impl Choice for GitBinary {
    fn key(self) -> &'static str {
        GitBinary::key(self)
    }
    fn from_key(key: &str) -> Option<Self> {
        GitBinary::from_key(key)
    }
}

impl Choice for Protocol {
    fn key(self) -> &'static str {
        Protocol::key(self)
    }
    fn from_key(key: &str) -> Option<Self> {
        Protocol::from_key(key)
    }
}

/// General behaviour.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct General {
    /// The interface language, or `system` to follow the operating system.
    pub language: String,
    /// Whether to reopen the previous repositories on start.
    pub restore_session: bool,
    /// Whether destructive operations ask for confirmation first.
    pub confirm_destructive: bool,
    /// Whether to check for a newer release on start.
    pub check_for_updates: bool,
    /// Whether the initial setup flow has been completed.
    pub onboarding_completed: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: "system".to_owned(),
            restore_session: true,
            confirm_destructive: true,
            check_for_updates: true,
            onboarding_completed: false,
        }
    }
}

/// Appearance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Appearance {
    /// The colour scheme.
    pub theme: Theme,
    /// The row density.
    pub density: Density,
    /// Whether to draw commit-graph lanes.
    pub graph_lanes: bool,
    /// Whether to reduce motion in the interface.
    pub reduced_motion: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            density: Density::Comfortable,
            graph_lanes: true,
            reduced_motion: false,
        }
    }
}

/// Git behaviour.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Git {
    /// Which binary to run.
    pub binary: GitBinary,
    /// Whether to sign commits that the user creates.
    pub sign_commits: bool,
    /// The branch name used for a new repository.
    pub default_branch: String,
    /// Whether to fetch in the background.
    pub auto_fetch: bool,
    /// Whether a force push uses the lease form.
    pub force_with_lease: bool,
    /// Whether a fetch prunes deleted remote branches.
    pub prune_on_fetch: bool,
}

impl Default for Git {
    fn default() -> Self {
        Self {
            binary: GitBinary::System,
            sign_commits: false,
            default_branch: "main".to_owned(),
            auto_fetch: false,
            force_with_lease: true,
            prune_on_fetch: true,
        }
    }
}

/// Accounts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Accounts {
    /// Whether a new account prefers SSH.
    pub default_use_ssh: bool,
    /// Whether the host may remember the account used last.
    pub remember_last: bool,
    /// The service name the credentials are stored under.
    pub keychain_service: String,
}

impl Default for Accounts {
    fn default() -> Self {
        Self {
            default_use_ssh: false,
            remember_last: true,
            keychain_service: "mote".to_owned(),
        }
    }
}

/// SSH and credentials.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ssh {
    /// An explicit configuration file, or the platform default when absent.
    pub config_path: Option<String>,
    /// Whether to offer only the keys the configuration names.
    pub identities_only: bool,
    /// Whether to forward the agent to the remote host.
    pub agent_forwarding: bool,
}

/// Integrations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Integrations {
    /// Whether links open in the default browser.
    pub open_links_in_browser: bool,
    /// The command that opens a repository in an editor, when set.
    pub editor_command: Option<String>,
    /// An external terminal command, when set.
    pub terminal_command: Option<String>,
    /// The protocol a clone uses.
    pub protocol: Protocol,
}

impl Default for Integrations {
    fn default() -> Self {
        Self {
            open_links_in_browser: true,
            editor_command: None,
            terminal_command: None,
            protocol: Protocol::Https,
        }
    }
}

/// The built-in terminal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Terminal {
    /// The monospace font family.
    pub font_family: String,
    /// The font size in points.
    pub font_size: u32,
    /// How many lines the scrollback keeps.
    pub scrollback: u64,
    /// Whether the cursor blinks.
    pub cursor_blink: bool,
    /// An explicit shell, or the platform default when absent.
    pub shell: Option<String>,
    /// Whether selecting text copies it.
    pub copy_on_select: bool,
}

impl Default for Terminal {
    fn default() -> Self {
        Self {
            font_family: "JetBrains Mono".to_owned(),
            font_size: 13,
            scrollback: 10_000,
            cursor_blink: true,
            shell: None,
            copy_on_select: false,
        }
    }
}

/// Workspaces.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Workspaces {
    /// Whether to reopen the previous workspace on start.
    pub restore_on_start: bool,
    /// Whether to fetch every repository in a workspace in the background.
    pub auto_fetch: bool,
    /// How often the cross-repository status refreshes, in seconds.
    pub status_interval_secs: u64,
    /// How many recent repositories to keep in the switcher.
    pub recent_limit: u64,
}

impl Default for Workspaces {
    fn default() -> Self {
        Self {
            restore_on_start: true,
            auto_fetch: false,
            status_interval_secs: 60,
            recent_limit: 20,
        }
    }
}

/// Notifications.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Notifications {
    /// Whether the operating system may show a notification.
    pub desktop: bool,
    /// Whether the inbox shows an unread count.
    pub inbox_badge: bool,
    /// Whether a review request notifies.
    pub review_requests: bool,
    /// Whether a failing check notifies.
    pub check_failures: bool,
    /// Whether an issue mention notifies.
    pub issue_mentions: bool,
    /// Whether a notification plays a sound.
    pub sound: bool,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            desktop: true,
            inbox_badge: true,
            review_requests: true,
            check_failures: true,
            issue_mentions: false,
            sound: false,
        }
    }
}

/// Performance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Performance {
    /// How many commits a graph page loads.
    pub graph_chunk: u64,
    /// The upper bound of the memory the caches may hold, in megabytes.
    pub cache_megabytes: u64,
    /// Whether to load the next graph page before it is needed.
    pub prefetch: bool,
    /// Whether to release caches when the window is hidden.
    pub release_when_hidden: bool,
}

impl Default for Performance {
    fn default() -> Self {
        Self {
            graph_chunk: 200,
            cache_megabytes: 128,
            prefetch: true,
            release_when_hidden: true,
        }
    }
}

/// Privacy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Privacy {
    /// Whether search terms are remembered for the history list.
    pub remember_search_history: bool,
    /// Whether log lines replace home directories with a placeholder.
    pub redact_paths_in_logs: bool,
    /// How many days of logs to keep.
    pub log_days: u64,
}

impl Default for Privacy {
    fn default() -> Self {
        Self {
            remember_search_history: true,
            redact_paths_in_logs: true,
            log_days: 7,
        }
    }
}

/// Advanced behaviour.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Advanced {
    /// The lowest severity that is written to the log.
    pub log_level: String,
    /// Whether update checks may offer a pre-release.
    pub allow_prerelease: bool,
    /// Whether a diagnostics report includes the environment.
    pub include_environment: bool,
}

impl Default for Advanced {
    fn default() -> Self {
        Self {
            log_level: "info".to_owned(),
            allow_prerelease: false,
            include_environment: true,
        }
    }
}

/// Every setting the application stores.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Settings {
    /// General behaviour.
    pub general: General,
    /// Appearance.
    pub appearance: Appearance,
    /// Git behaviour.
    pub git: Git,
    /// Accounts.
    pub accounts: Accounts,
    /// SSH and credentials.
    pub ssh: Ssh,
    /// Integrations.
    pub integrations: Integrations,
    /// The built-in terminal.
    pub terminal: Terminal,
    /// Workspaces.
    pub workspaces: Workspaces,
    /// Notifications.
    pub notifications: Notifications,
    /// Performance.
    pub performance: Performance,
    /// Privacy.
    pub privacy: Privacy,
    /// Advanced behaviour.
    pub advanced: Advanced,
    /// Keyboard shortcut overrides, as action and binding pairs.
    pub shortcuts: Vec<(String, String)>,
}

impl Settings {
    /// The shortcuts section.
    pub const SHORTCUTS: &'static str = "shortcuts";

    /// Reads settings from a document.
    ///
    /// A document without a schema marker is read as the current schema, and a
    /// document from a newer schema keeps every value this version recognises.
    #[must_use]
    pub fn from_table(table: &Table) -> Self {
        let defaults = Self::default();
        let general = Access::new(table, "general");
        let appearance = Access::new(table, "appearance");
        let git = Access::new(table, "git");
        let accounts = Access::new(table, "accounts");
        let ssh = Access::new(table, "ssh");
        let integrations = Access::new(table, "integrations");
        let terminal = Access::new(table, "terminal");
        let workspaces = Access::new(table, "workspaces");
        let notifications = Access::new(table, "notifications");
        let performance = Access::new(table, "performance");
        let privacy = Access::new(table, "privacy");
        let advanced = Access::new(table, "advanced");

        let default = &defaults;
        Self {
            general: General {
                language: general.text("language", &default.general.language),
                restore_session: general.flag("restore-session", default.general.restore_session),
                confirm_destructive: general
                    .flag("confirm-destructive", default.general.confirm_destructive),
                check_for_updates: general
                    .flag("check-for-updates", default.general.check_for_updates),
                onboarding_completed: general
                    .flag("onboarding-completed", default.general.onboarding_completed),
            },
            appearance: Appearance {
                theme: appearance.choice("theme", default.appearance.theme),
                density: appearance.choice("density", default.appearance.density),
                graph_lanes: appearance.flag("graph-lanes", default.appearance.graph_lanes),
                reduced_motion: appearance
                    .flag("reduced-motion", default.appearance.reduced_motion),
            },
            git: Git {
                binary: git.choice("binary", default.git.binary),
                sign_commits: git.flag("sign-commits", default.git.sign_commits),
                default_branch: git.text("default-branch", &default.git.default_branch),
                auto_fetch: git.flag("auto-fetch", default.git.auto_fetch),
                force_with_lease: git.flag("force-with-lease", default.git.force_with_lease),
                prune_on_fetch: git.flag("prune-on-fetch", default.git.prune_on_fetch),
            },
            accounts: Accounts {
                default_use_ssh: accounts.flag("default-use-ssh", default.accounts.default_use_ssh),
                remember_last: accounts.flag("remember-last", default.accounts.remember_last),
                keychain_service: accounts
                    .text("keychain-service", &default.accounts.keychain_service),
            },
            ssh: Ssh {
                config_path: ssh.optional("config-path"),
                identities_only: ssh.flag("identities-only", default.ssh.identities_only),
                agent_forwarding: ssh.flag("agent-forwarding", default.ssh.agent_forwarding),
            },
            integrations: Integrations {
                open_links_in_browser: integrations.flag(
                    "open-links-in-browser",
                    default.integrations.open_links_in_browser,
                ),
                editor_command: integrations.optional("editor-command"),
                terminal_command: integrations.optional("terminal-command"),
                protocol: integrations.choice("protocol", default.integrations.protocol),
            },
            terminal: Terminal {
                font_family: terminal.text("font-family", &default.terminal.font_family),
                font_size: terminal.count("font-size", u64::from(default.terminal.font_size))
                    as u32,
                scrollback: terminal.count("scrollback", default.terminal.scrollback),
                cursor_blink: terminal.flag("cursor-blink", default.terminal.cursor_blink),
                shell: terminal.optional("shell"),
                copy_on_select: terminal.flag("copy-on-select", default.terminal.copy_on_select),
            },
            workspaces: Workspaces {
                restore_on_start: workspaces
                    .flag("restore-on-start", default.workspaces.restore_on_start),
                auto_fetch: workspaces.flag("auto-fetch", default.workspaces.auto_fetch),
                status_interval_secs: workspaces
                    .count("status-interval", default.workspaces.status_interval_secs),
                recent_limit: workspaces.count("recent-limit", default.workspaces.recent_limit),
            },
            notifications: Notifications {
                desktop: notifications.flag("desktop", default.notifications.desktop),
                inbox_badge: notifications.flag("inbox-badge", default.notifications.inbox_badge),
                review_requests: notifications
                    .flag("review-requests", default.notifications.review_requests),
                check_failures: notifications
                    .flag("check-failures", default.notifications.check_failures),
                issue_mentions: notifications
                    .flag("issue-mentions", default.notifications.issue_mentions),
                sound: notifications.flag("sound", default.notifications.sound),
            },
            performance: Performance {
                graph_chunk: performance.count("graph-chunk", default.performance.graph_chunk),
                cache_megabytes: performance
                    .count("cache-megabytes", default.performance.cache_megabytes),
                prefetch: performance.flag("prefetch", default.performance.prefetch),
                release_when_hidden: performance.flag(
                    "release-when-hidden",
                    default.performance.release_when_hidden,
                ),
            },
            privacy: Privacy {
                remember_search_history: privacy.flag(
                    "remember-search-history",
                    default.privacy.remember_search_history,
                ),
                redact_paths_in_logs: privacy
                    .flag("redact-paths-in-logs", default.privacy.redact_paths_in_logs),
                log_days: privacy.count("log-days", default.privacy.log_days),
            },
            advanced: Advanced {
                log_level: advanced.text("log-level", &default.advanced.log_level),
                allow_prerelease: advanced
                    .flag("allow-prerelease", default.advanced.allow_prerelease),
                include_environment: advanced
                    .flag("include-environment", default.advanced.include_environment),
            },
            shortcuts: table
                .section(Self::SHORTCUTS)
                .map(|section| {
                    section
                        .entries()
                        .iter()
                        .map(|(action, binding)| (action.clone(), binding.clone()))
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    /// Writes the settings into a document.
    ///
    /// The document is written from scratch so a removed setting does not
    /// linger in the file.
    #[must_use]
    pub fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.set(META, "schema", SCHEMA_VERSION.to_string());

        let mut writer = Writer::new(&mut table, "general");
        writer.text("language", &self.general.language);
        writer.flag("restore-session", self.general.restore_session);
        writer.flag("confirm-destructive", self.general.confirm_destructive);
        writer.flag("check-for-updates", self.general.check_for_updates);
        writer.flag("onboarding-completed", self.general.onboarding_completed);

        let mut writer = Writer::new(&mut table, "appearance");
        writer.choice("theme", self.appearance.theme);
        writer.choice("density", self.appearance.density);
        writer.flag("graph-lanes", self.appearance.graph_lanes);
        writer.flag("reduced-motion", self.appearance.reduced_motion);

        let mut writer = Writer::new(&mut table, "git");
        writer.choice("binary", self.git.binary);
        writer.flag("sign-commits", self.git.sign_commits);
        writer.text("default-branch", &self.git.default_branch);
        writer.flag("auto-fetch", self.git.auto_fetch);
        writer.flag("force-with-lease", self.git.force_with_lease);
        writer.flag("prune-on-fetch", self.git.prune_on_fetch);

        let mut writer = Writer::new(&mut table, "accounts");
        writer.flag("default-use-ssh", self.accounts.default_use_ssh);
        writer.flag("remember-last", self.accounts.remember_last);
        writer.text("keychain-service", &self.accounts.keychain_service);

        let mut writer = Writer::new(&mut table, "ssh");
        writer.optional("config-path", self.ssh.config_path.as_deref());
        writer.flag("identities-only", self.ssh.identities_only);
        writer.flag("agent-forwarding", self.ssh.agent_forwarding);

        let mut writer = Writer::new(&mut table, "integrations");
        writer.flag(
            "open-links-in-browser",
            self.integrations.open_links_in_browser,
        );
        writer.optional(
            "editor-command",
            self.integrations.editor_command.as_deref(),
        );
        writer.optional(
            "terminal-command",
            self.integrations.terminal_command.as_deref(),
        );
        writer.choice("protocol", self.integrations.protocol);

        let mut writer = Writer::new(&mut table, "terminal");
        writer.text("font-family", &self.terminal.font_family);
        writer.count("font-size", u64::from(self.terminal.font_size));
        writer.count("scrollback", self.terminal.scrollback);
        writer.flag("cursor-blink", self.terminal.cursor_blink);
        writer.optional("shell", self.terminal.shell.as_deref());
        writer.flag("copy-on-select", self.terminal.copy_on_select);

        let mut writer = Writer::new(&mut table, "workspaces");
        writer.flag("restore-on-start", self.workspaces.restore_on_start);
        writer.flag("auto-fetch", self.workspaces.auto_fetch);
        writer.count("status-interval", self.workspaces.status_interval_secs);
        writer.count("recent-limit", self.workspaces.recent_limit);

        let mut writer = Writer::new(&mut table, "notifications");
        writer.flag("desktop", self.notifications.desktop);
        writer.flag("inbox-badge", self.notifications.inbox_badge);
        writer.flag("review-requests", self.notifications.review_requests);
        writer.flag("check-failures", self.notifications.check_failures);
        writer.flag("issue-mentions", self.notifications.issue_mentions);
        writer.flag("sound", self.notifications.sound);

        let mut writer = Writer::new(&mut table, "performance");
        writer.count("graph-chunk", self.performance.graph_chunk);
        writer.count("cache-megabytes", self.performance.cache_megabytes);
        writer.flag("prefetch", self.performance.prefetch);
        writer.flag("release-when-hidden", self.performance.release_when_hidden);

        let mut writer = Writer::new(&mut table, "privacy");
        writer.flag(
            "remember-search-history",
            self.privacy.remember_search_history,
        );
        writer.flag("redact-paths-in-logs", self.privacy.redact_paths_in_logs);
        writer.count("log-days", self.privacy.log_days);

        let mut writer = Writer::new(&mut table, "advanced");
        writer.text("log-level", &self.advanced.log_level);
        writer.flag("allow-prerelease", self.advanced.allow_prerelease);
        writer.flag("include-environment", self.advanced.include_environment);

        for (action, binding) in &self.shortcuts {
            table.set(Self::SHORTCUTS, action, binding.clone());
        }

        table
    }

    /// The binding that overrides an action, when one is set.
    #[must_use]
    pub fn shortcut(&self, action: &str) -> Option<&str> {
        self.shortcuts
            .iter()
            .find(|(name, _)| name == action)
            .map(|(_, binding)| binding.as_str())
    }

    /// Overrides the binding of an action.
    ///
    /// An empty binding removes the override, which restores the default.
    pub fn set_shortcut(&mut self, action: impl Into<String>, binding: impl Into<String>) {
        let action = action.into();
        let binding = binding.into();
        self.shortcuts.retain(|(name, _)| name != &action);
        if !binding.is_empty() {
            self.shortcuts.push((action, binding));
        }
    }
}

impl fmt::Display for Settings {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} theme, {} density, {} accounts",
            self.appearance.theme.label(),
            self.appearance.density.label(),
            self.accounts.keychain_service
        )
    }
}

struct Access<'a> {
    table: &'a Table,
    section: &'static str,
}

impl<'a> Access<'a> {
    const fn new(table: &'a Table, section: &'static str) -> Self {
        Self { table, section }
    }

    fn text(&self, key: &str, fallback: &str) -> String {
        self.table.string_or(self.section, key, fallback)
    }

    fn flag(&self, key: &str, fallback: bool) -> bool {
        self.table.bool_or(self.section, key, fallback)
    }

    fn count(&self, key: &str, fallback: u64) -> u64 {
        self.table.u64_or(self.section, key, fallback)
    }

    fn optional(&self, key: &str) -> Option<String> {
        self.table
            .get(self.section, key)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    }

    fn choice<T: Choice>(&self, key: &str, fallback: T) -> T {
        self.table
            .get(self.section, key)
            .and_then(T::from_key)
            .unwrap_or(fallback)
    }
}

struct Writer<'a> {
    table: &'a mut Table,
    section: &'static str,
}

impl<'a> Writer<'a> {
    const fn new(table: &'a mut Table, section: &'static str) -> Self {
        Self { table, section }
    }

    fn text(&mut self, key: &str, value: &str) {
        self.table.set(self.section, key, value);
    }

    fn flag(&mut self, key: &str, value: bool) {
        self.table
            .set(self.section, key, if value { "true" } else { "false" });
    }

    fn count(&mut self, key: &str, value: u64) {
        self.table.set(self.section, key, value.to_string());
    }

    fn optional(&mut self, key: &str, value: Option<&str>) {
        match value {
            Some(value) => self.table.set(self.section, key, value),
            None => {
                self.table.remove(self.section, key);
            }
        }
    }

    fn choice<T: Choice>(&mut self, key: &str, value: T) {
        self.table.set(self.section, key, value.key());
    }
}
