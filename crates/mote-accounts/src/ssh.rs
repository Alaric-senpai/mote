// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsing of the SSH client configuration.
//!
//! Only the keywords Mote acts on are read: `Host`, `HostName`, `User`,
//! `Port`, `IdentityFile`, `IdentitiesOnly` and `ProxyJump`. Keywords before
//! the first `Host` block, `Match` blocks and `Include` directives are
//! ignored, which keeps the parser predictable when a configuration uses
//! constructs Mote does not model.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// One `Host` block from an SSH configuration file.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HostEntry {
    /// The patterns the block applies to, in file order.
    pub patterns: Vec<String>,
    /// The real host name to connect to.
    pub host_name: Option<String>,
    /// The remote user name.
    pub user: Option<String>,
    /// The remote port.
    pub port: Option<u16>,
    /// The private keys offered for the host, in file order.
    pub identity_files: Vec<PathBuf>,
    /// Whether only the listed keys may be offered.
    pub identities_only: bool,
    /// The jump host, when the block sets one.
    pub proxy_jump: Option<String>,
}

impl HostEntry {
    /// Whether the block applies to a host name.
    ///
    /// A pattern beginning with `!` excludes the host: it wins over every
    /// positive pattern in the same block, as OpenSSH specifies.
    #[must_use]
    pub fn applies_to(&self, host: &str) -> bool {
        let mut positive = false;
        for pattern in &self.patterns {
            match pattern.strip_prefix('!') {
                Some(negative) if pattern_matches(negative, host) => return false,
                Some(_) => {}
                None if pattern_matches(pattern, host) => positive = true,
                None => {}
            }
        }
        positive
    }
}

/// The settings that apply to one host after the whole file is read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedHost {
    /// The host the user asked for.
    pub host: String,
    /// The real host name to connect to.
    pub host_name: String,
    /// The remote user name.
    pub user: Option<String>,
    /// The remote port.
    pub port: Option<u16>,
    /// The private keys offered for the host, in file order.
    pub identity_files: Vec<PathBuf>,
    /// Whether only the listed keys may be offered.
    pub identities_only: bool,
    /// The jump host, when the configuration sets one.
    pub proxy_jump: Option<String>,
}

impl ResolvedHost {
    /// The first identity file, which is the one to try first.
    #[must_use]
    pub fn primary_identity(&self) -> Option<&Path> {
        self.identity_files.first().map(PathBuf::as_path)
    }

    /// The `user@host:port` form used in a remote URL.
    #[must_use]
    pub fn target(&self) -> String {
        let mut target = String::new();
        if let Some(user) = &self.user {
            target.push_str(user);
            target.push('@');
        }
        target.push_str(&self.host_name);
        if let Some(port) = self.port {
            target.push(':');
            target.push_str(&port.to_string());
        }
        target
    }
}

/// A parsed SSH client configuration.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SshConfig {
    entries: Vec<HostEntry>,
}

impl SshConfig {
    /// Creates a configuration with no blocks.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses configuration text.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut entries: Vec<HostEntry> = Vec::new();
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let (keyword, value) = match line.split_once(char::is_whitespace) {
                Some((keyword, value)) => (keyword, value.trim()),
                None => (line, ""),
            };
            match keyword.to_ascii_lowercase().as_str() {
                "host" => entries.push(HostEntry {
                    patterns: value.split_whitespace().map(str::to_owned).collect(),
                    ..HostEntry::default()
                }),
                // A `Match` block applies conditionally; Mote reads none of its
                // keywords, so the block is recorded without patterns and never
                // applies to a host.
                "match" => entries.push(HostEntry::default()),
                _ => {
                    let Some(entry) = entries.last_mut() else {
                        continue;
                    };
                    match keyword.to_ascii_lowercase().as_str() {
                        "hostname" if entry.host_name.is_none() => {
                            entry.host_name = Some(unquote(value));
                        }
                        "user" if entry.user.is_none() => {
                            entry.user = Some(unquote(value));
                        }
                        "port" if entry.port.is_none() => {
                            entry.port = value.parse().ok();
                        }
                        "identityfile" => {
                            entry.identity_files.push(PathBuf::from(unquote(value)));
                        }
                        "identitiesonly" => {
                            entry.identities_only = value.eq_ignore_ascii_case("yes");
                        }
                        "proxyjump" if entry.proxy_jump.is_none() => {
                            entry.proxy_jump = Some(unquote(value));
                        }
                        _ => {}
                    }
                }
            }
        }
        Self { entries }
    }

    /// Reads and parses a configuration file.
    ///
    /// A missing file is not an error: it means the user has no SSH
    /// configuration, which is a normal state.
    pub fn from_path(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Self::parse(&text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::new()),
            Err(error) => Err(error),
        }
    }

    /// Every block, in file order.
    #[must_use]
    pub fn entries(&self) -> &[HostEntry] {
        &self.entries
    }

    /// How many blocks the file holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the file holds no blocks.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every pattern the file names, in file order and without duplicates.
    #[must_use]
    pub fn patterns(&self) -> Vec<&str> {
        let mut patterns: Vec<&str> = Vec::new();
        for entry in &self.entries {
            for pattern in &entry.patterns {
                if !patterns.contains(&pattern.as_str()) {
                    patterns.push(pattern);
                }
            }
        }
        patterns
    }

    /// Resolves the settings that apply to a host.
    ///
    /// Blocks are read in file order and the first value obtained for a
    /// keyword wins, which is the rule OpenSSH applies. Returns `None` when no
    /// block matches, so the caller can fall back to the host as typed.
    #[must_use]
    pub fn resolve(&self, host: &str) -> Option<ResolvedHost> {
        let mut matched = false;
        let mut host_name: Option<String> = None;
        let mut user: Option<String> = None;
        let mut port: Option<u16> = None;
        let mut identity_files: Vec<PathBuf> = Vec::new();
        let mut identities_only = false;
        let mut proxy_jump: Option<String> = None;

        for entry in &self.entries {
            if !entry.applies_to(host) {
                continue;
            }
            matched = true;
            if host_name.is_none() {
                host_name.clone_from(&entry.host_name);
            }
            if user.is_none() {
                user.clone_from(&entry.user);
            }
            if port.is_none() {
                port = entry.port;
            }
            if identity_files.is_empty() {
                identity_files.clone_from(&entry.identity_files);
            }
            identities_only |= entry.identities_only;
            if proxy_jump.is_none() {
                proxy_jump.clone_from(&entry.proxy_jump);
            }
        }

        matched.then(|| ResolvedHost {
            host: host.to_owned(),
            host_name: host_name.unwrap_or_else(|| host.to_owned()),
            user,
            port,
            identity_files,
            identities_only,
            proxy_jump,
        })
    }

    /// Every host the file resolves, one entry per positive pattern.
    #[must_use]
    pub fn hosts(&self) -> Vec<ResolvedHost> {
        self.patterns()
            .into_iter()
            .filter(|pattern| !pattern.contains(['*', '?']))
            .filter_map(|pattern| self.resolve(pattern))
            .collect()
    }
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    let quoted = value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .or_else(|| {
            value
                .strip_prefix('\'')
                .and_then(|rest| rest.strip_suffix('\''))
        });
    quoted.unwrap_or(value).to_owned()
}

/// Matches a host name against an SSH pattern.
///
/// `*` matches any run of characters and `?` matches one character. Matching
/// ignores ASCII case because host names are case-insensitive.
#[must_use]
pub fn pattern_matches(pattern: &str, text: &str) -> bool {
    let pattern = pattern.as_bytes();
    let text = text.as_bytes();
    let (mut pattern_index, mut text_index) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;

    while text_index < text.len() {
        if pattern_index < pattern.len()
            && (pattern[pattern_index] == b'?'
                || pattern[pattern_index].eq_ignore_ascii_case(&text[text_index]))
        {
            pattern_index += 1;
            text_index += 1;
        } else if pattern_index < pattern.len() && pattern[pattern_index] == b'*' {
            star = Some((pattern_index, text_index));
            pattern_index += 1;
        } else if let Some((star_pattern, star_text)) = star {
            pattern_index = star_pattern + 1;
            text_index = star_text + 1;
            star = Some((star_pattern, star_text + 1));
        } else {
            return false;
        }
    }

    while pattern_index < pattern.len() && pattern[pattern_index] == b'*' {
        pattern_index += 1;
    }
    pattern_index == pattern.len()
}
