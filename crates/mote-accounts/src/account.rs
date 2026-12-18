// SPDX-License-Identifier: GPL-3.0-or-later

//! Account records and the store that holds them.
//!
//! An account is one identity on one host. A provider family can hold any
//! number of accounts, which is what lets a user keep a personal and a work
//! account on the same host without either one shadowing the other.

use std::fmt;

/// The family a host belongs to.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Provider {
    /// GitHub, including GitHub Enterprise instances.
    GitHub,
    /// GitLab, including self-hosted instances.
    GitLab,
    /// Forgejo, Gitea and Codeberg.
    Forgejo,
    /// Any other Git host reached over HTTPS or SSH.
    Generic,
}

impl Provider {
    /// Every provider family, in the order the account list shows them.
    pub const ALL: [Self; 4] = [Self::GitHub, Self::GitLab, Self::Forgejo, Self::Generic];

    /// The name shown for the family.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
            Self::Forgejo => "Forgejo",
            Self::Generic => "Git",
        }
    }

    /// The host an account uses when it does not name one.
    #[must_use]
    pub const fn default_host(self) -> &'static str {
        match self {
            Self::GitHub => "github.com",
            Self::GitLab => "gitlab.com",
            Self::Forgejo => "codeberg.org",
            Self::Generic => "localhost",
        }
    }

    /// The short identifier stored in settings files.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::GitLab => "gitlab",
            Self::Forgejo => "forgejo",
            Self::Generic => "generic",
        }
    }

    /// Reads a provider family back from its short identifier.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|provider| provider.key().eq_ignore_ascii_case(key))
    }
}

impl fmt::Display for Provider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

/// Identifier of one stored account.
///
/// Identifiers are assigned by the store, never reused, and stable for the
/// lifetime of the settings file, so a mapping rule can point at one.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct AccountId(u64);

impl AccountId {
    /// Wraps a stored identifier, used when loading settings.
    #[must_use]
    pub const fn from_value(value: u64) -> Self {
        Self(value)
    }

    /// The stored identifier.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

impl fmt::Display for AccountId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "account-{}", self.0)
    }
}

/// One identity on one host.
///
/// Accounts never hold a secret. The credential for an account lives in the
/// operating system keychain and is fetched through the credential provider,
/// so an account can be logged, listed and copied without leaking anything.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Account {
    /// Identifier assigned by the store.
    pub id: AccountId,
    /// The family the host belongs to.
    pub provider: Provider,
    /// The name shown in the account list.
    pub label: String,
    /// The user name the host knows the account by.
    pub username: String,
    /// The host that serves the account.
    pub host: String,
    /// The commit author email, when the account sets one.
    pub email: Option<String>,
    /// Whether the account authenticates over SSH rather than HTTPS.
    pub use_ssh: bool,
}

impl Account {
    /// The account name as a user reads it, for example `work · GitHub`.
    #[must_use]
    pub fn display_name(&self) -> String {
        format!("{} · {}", self.label, self.provider.label())
    }

    /// Whether the account sits on its provider's default host.
    #[must_use]
    pub fn uses_default_host(&self) -> bool {
        self.host.eq_ignore_ascii_case(self.provider.default_host())
    }
}

/// The set of accounts the application knows about.
#[derive(Clone, Debug, Default)]
pub struct AccountStore {
    accounts: Vec<Account>,
    next_id: u64,
}

impl AccountStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an account on its provider's default host and returns its identifier.
    pub fn add(
        &mut self,
        provider: Provider,
        label: impl Into<String>,
        username: impl Into<String>,
    ) -> AccountId {
        self.add_on(provider, label, username, provider.default_host())
    }

    /// Adds an account on an explicit host and returns its identifier.
    pub fn add_on(
        &mut self,
        provider: Provider,
        label: impl Into<String>,
        username: impl Into<String>,
        host: impl Into<String>,
    ) -> AccountId {
        self.next_id += 1;
        let id = AccountId::from_value(self.next_id);
        self.accounts.push(Account {
            id,
            provider,
            label: label.into(),
            username: username.into(),
            host: host.into(),
            email: None,
            use_ssh: false,
        });
        id
    }

    /// Every account, in the order they were added.
    #[must_use]
    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    /// How many accounts the store holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.accounts.len()
    }

    /// Whether the store holds no accounts.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
    }

    /// Looks one account up by identifier.
    #[must_use]
    pub fn get(&self, id: AccountId) -> Option<&Account> {
        self.accounts.iter().find(|account| account.id == id)
    }

    /// Looks one account up by identifier for editing.
    #[must_use]
    pub fn get_mut(&mut self, id: AccountId) -> Option<&mut Account> {
        self.accounts.iter_mut().find(|account| account.id == id)
    }

    /// Removes an account, reporting whether it existed.
    pub fn remove(&mut self, id: AccountId) -> bool {
        let before = self.accounts.len();
        self.accounts.retain(|account| account.id != id);
        self.accounts.len() != before
    }

    /// Every account of one provider family.
    pub fn for_provider(&self, provider: Provider) -> impl Iterator<Item = &Account> + '_ {
        self.accounts
            .iter()
            .filter(move |account| account.provider == provider)
    }

    /// How many accounts one provider family holds.
    #[must_use]
    pub fn count_for(&self, provider: Provider) -> usize {
        self.for_provider(provider).count()
    }

    /// Sets the commit author email of an account.
    pub fn set_email(&mut self, id: AccountId, email: Option<String>) -> bool {
        match self.get_mut(id) {
            Some(account) => {
                account.email = email;
                true
            }
            None => false,
        }
    }

    /// Sets the host of an account.
    pub fn set_host(&mut self, id: AccountId, host: impl Into<String>) -> bool {
        match self.get_mut(id) {
            Some(account) => {
                account.host = host.into();
                true
            }
            None => false,
        }
    }

    /// Chooses whether an account authenticates over SSH.
    pub fn set_use_ssh(&mut self, id: AccountId, use_ssh: bool) -> bool {
        match self.get_mut(id) {
            Some(account) => {
                account.use_ssh = use_ssh;
                true
            }
            None => false,
        }
    }

    /// Finds the first account of a provider that uses a host.
    #[must_use]
    pub fn find_by_host(&self, provider: Provider, host: &str) -> Option<&Account> {
        self.for_provider(provider)
            .find(|account| account.host.eq_ignore_ascii_case(host))
    }
}
