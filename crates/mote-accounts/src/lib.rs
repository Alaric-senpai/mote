// SPDX-License-Identifier: GPL-3.0-or-later

//! Accounts, credentials and identity.
//!
//! This crate stores accounts, resolves credentials through the operating
//! system keychain, parses SSH configuration and keys, and applies the rules
//! that map a repository remote to the account that authenticates it.
//!
//! Three invariants hold throughout:
//!
//! - An [`Account`] never holds a secret; the secret lives in the keychain.
//! - A [`Secret`] renders as a placeholder in every debug, display and error
//!   path, so a log line cannot leak it.
//! - Resolution never falls back to a different account. When no rule matches,
//!   [`RuleSet::resolve`] returns `None` and the caller shows the credential
//!   prompt instead.

#![forbid(unsafe_code)]

pub mod account;
pub mod credential;
pub mod rules;
pub mod ssh;

pub use account::{Account, AccountId, AccountStore, Provider};
pub use credential::{
    Credential, CredentialError, CredentialProvider, Keychain, KeychainCredentials, KeychainError,
    MemoryKeychain, Secret, UnavailableKeychain, redact_url,
};
pub use rules::{MappingError, MappingRule, RuleEvaluation, RuleMatch, RuleSet, test_rules};
pub use ssh::{HostEntry, ResolvedHost, SshConfig, pattern_matches};

/// The maximum number of accounts supported for one provider.
pub const MAX_ACCOUNTS_PER_PROVIDER: usize = usize::MAX;
