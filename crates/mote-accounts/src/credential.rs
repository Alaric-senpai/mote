// SPDX-License-Identifier: GPL-3.0-or-later

//! Credentials and the keychain boundary.
//!
//! A secret never leaves this module in a readable form unless the caller
//! explicitly asks for the payload with [`Secret::expose`]. Every type here
//! that can reach a log, a diagnostics report or a settings file renders the
//! secret as a placeholder instead.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;

use crate::account::AccountId;

/// A credential payload that never renders itself.
#[derive(Clone, Eq, PartialEq)]
pub struct Secret(String);

impl Secret {
    /// Wraps a payload.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Borrows the payload for the one call that has to send it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Whether the payload is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The placeholder shown wherever a secret would otherwise appear.
    #[must_use]
    pub const fn placeholder() -> &'static str {
        "<redacted>"
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(Self::placeholder())
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(Self::placeholder())
    }
}

impl From<&str> for Secret {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for Secret {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

/// A credential the application can authenticate with.
///
/// The debug and display forms are safe to write to a log: the payload is
/// always rendered through [`Secret`], which prints a placeholder.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Credential {
    /// A personal access token.
    Token(Secret),
    /// A user name and password pair.
    Password {
        /// The user name the host expects.
        username: String,
        /// The password or app password.
        secret: Secret,
    },
    /// An SSH private key and its optional passphrase.
    SshKey {
        /// Path of the private key file.
        path: PathBuf,
        /// The passphrase that unlocks the key, when it has one.
        passphrase: Option<Secret>,
    },
}

impl Credential {
    /// The kind shown in the account list.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Token(_) => "Access token",
            Self::Password { .. } => "Password",
            Self::SshKey { .. } => "SSH key",
        }
    }

    /// Serialises the credential into a keychain payload.
    ///
    /// Fields are escaped so the separator can never appear inside a value;
    /// a payload therefore round-trips through any secret store that keeps
    /// opaque text.
    #[must_use]
    pub fn encode(&self) -> String {
        match self {
            Self::Token(secret) => format!("token:{}", escape(secret.expose())),
            Self::Password { username, secret } => {
                format!("password:{}:{}", escape(username), escape(secret.expose()))
            }
            Self::SshKey { path, passphrase } => format!(
                "ssh-key:{}:{}",
                escape(&path.to_string_lossy()),
                escape(passphrase.as_ref().map_or("", Secret::expose))
            ),
        }
    }

    /// Parses a keychain payload written by [`Credential::encode`].
    #[must_use]
    pub fn decode(payload: &str) -> Option<Self> {
        let (kind, rest) = payload.split_once(':')?;
        match kind {
            "token" => Some(Self::Token(Secret::new(unescape(rest)?))),
            "password" => {
                let (username, secret) = rest.split_once(':')?;
                Some(Self::Password {
                    username: unescape(username)?,
                    secret: Secret::new(unescape(secret)?),
                })
            }
            "ssh-key" => {
                let (path, passphrase) = rest.split_once(':')?;
                let path = unescape(path)?;
                let passphrase = unescape(passphrase)?;
                Some(Self::SshKey {
                    path: PathBuf::from(path),
                    passphrase: (!passphrase.is_empty()).then(|| Secret::new(passphrase)),
                })
            }
            _ => None,
        }
    }
}

fn escape(field: &str) -> String {
    field.replace('%', "%25").replace(':', "%3A")
}

fn unescape(field: &str) -> Option<String> {
    let mut out = String::with_capacity(field.len());
    let mut chars = field.chars();
    while let Some(character) = chars.next() {
        if character != '%' {
            out.push(character);
            continue;
        }
        let high = chars.next()?;
        let low = chars.next()?;
        match (high, low) {
            ('2', '5') => out.push('%'),
            ('3', 'A' | 'a') => out.push(':'),
            _ => return None,
        }
    }
    Some(out)
}

/// Failure of the platform keychain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KeychainError {
    /// The platform offers no keychain, or it could not be opened.
    Unavailable(String),
    /// The platform keychain refused the request.
    Refused(String),
}

impl fmt::Display for KeychainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(reason) => write!(formatter, "keychain unavailable: {reason}"),
            Self::Refused(reason) => write!(formatter, "keychain refused: {reason}"),
        }
    }
}

impl std::error::Error for KeychainError {}

/// The platform keychain boundary.
///
/// One implementation wraps the operating system store; [`MemoryKeychain`]
/// serves tests, and [`UnavailableKeychain`] stands in where no store exists
/// so a missing keychain surfaces as an error instead of a silent fallback to
/// a plain file.
pub trait Keychain {
    /// Reads the secret stored for a service and account name.
    fn get(&self, service: &str, account: &str) -> Result<Option<String>, KeychainError>;
    /// Stores a secret.
    fn set(&self, service: &str, account: &str, secret: &str) -> Result<(), KeychainError>;
    /// Removes a stored secret.
    fn delete(&self, service: &str, account: &str) -> Result<(), KeychainError>;
}

/// An in-memory keychain for tests and preview builds.
#[derive(Debug, Default)]
pub struct MemoryKeychain {
    entries: RefCell<HashMap<(String, String), String>>,
}

impl MemoryKeychain {
    /// Creates an empty keychain.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// How many secrets are stored.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.borrow().len()
    }

    /// Whether nothing is stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.borrow().is_empty()
    }
}

impl Keychain for MemoryKeychain {
    fn get(&self, service: &str, account: &str) -> Result<Option<String>, KeychainError> {
        Ok(self
            .entries
            .borrow()
            .get(&(service.to_owned(), account.to_owned()))
            .cloned())
    }

    fn set(&self, service: &str, account: &str, secret: &str) -> Result<(), KeychainError> {
        self.entries
            .borrow_mut()
            .insert((service.to_owned(), account.to_owned()), secret.to_owned());
        Ok(())
    }

    fn delete(&self, service: &str, account: &str) -> Result<(), KeychainError> {
        self.entries
            .borrow_mut()
            .remove(&(service.to_owned(), account.to_owned()));
        Ok(())
    }
}

/// A keychain for platforms where no store is available.
///
/// Every request fails with [`KeychainError::Unavailable`], which lets the
/// caller offer the designed credential prompt rather than quietly writing a
/// secret somewhere it should not live.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableKeychain;

impl UnavailableKeychain {
    /// The reason reported by every request.
    pub const REASON: &'static str = "no system keychain is available";
}

impl Keychain for UnavailableKeychain {
    fn get(&self, _service: &str, _account: &str) -> Result<Option<String>, KeychainError> {
        Err(KeychainError::Unavailable(Self::REASON.to_owned()))
    }

    fn set(&self, _service: &str, _account: &str, _secret: &str) -> Result<(), KeychainError> {
        Err(KeychainError::Unavailable(Self::REASON.to_owned()))
    }

    fn delete(&self, _service: &str, _account: &str) -> Result<(), KeychainError> {
        Err(KeychainError::Unavailable(Self::REASON.to_owned()))
    }
}

/// Why a credential could not be produced.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CredentialError {
    /// No credential is stored for the account.
    Missing(AccountId),
    /// The platform keychain failed.
    Keychain(KeychainError),
    /// The stored payload could not be read.
    Corrupt(AccountId),
}

impl fmt::Display for CredentialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(id) => write!(formatter, "no credential is stored for {id}"),
            Self::Keychain(error) => write!(formatter, "{error}"),
            Self::Corrupt(id) => write!(formatter, "the stored credential for {id} is unreadable"),
        }
    }
}

impl std::error::Error for CredentialError {}

impl From<KeychainError> for CredentialError {
    fn from(error: KeychainError) -> Self {
        Self::Keychain(error)
    }
}

/// Supplies and stores credentials for accounts.
pub trait CredentialProvider: fmt::Debug {
    /// The credential that authenticates an account.
    fn credential(&self, account: AccountId) -> Result<Credential, CredentialError>;
    /// Stores the credential for an account.
    fn store(&self, account: AccountId, credential: &Credential) -> Result<(), CredentialError>;
    /// Removes the credential for an account.
    fn forget(&self, account: AccountId) -> Result<(), CredentialError>;
}

/// A credential provider backed by a keychain.
#[derive(Debug)]
pub struct KeychainCredentials<K> {
    keychain: K,
    service: String,
}

impl<K: Keychain> KeychainCredentials<K> {
    /// Creates a provider that writes to `keychain` under `service`.
    pub fn new(keychain: K, service: impl Into<String>) -> Self {
        Self {
            keychain,
            service: service.into(),
        }
    }

    /// Creates a provider that writes under the application service name.
    pub fn with_default_service(keychain: K) -> Self {
        Self::new(keychain, "mote")
    }

    /// The keychain behind the provider.
    #[must_use]
    pub fn keychain(&self) -> &K {
        &self.keychain
    }

    /// The service name the provider writes under.
    #[must_use]
    pub fn service(&self) -> &str {
        &self.service
    }

    fn account_key(account: AccountId) -> String {
        format!("account-{}", account.value())
    }
}

impl<K: Keychain + fmt::Debug> CredentialProvider for KeychainCredentials<K> {
    fn credential(&self, account: AccountId) -> Result<Credential, CredentialError> {
        let payload = self
            .keychain
            .get(&self.service, &Self::account_key(account))?;
        match payload {
            Some(payload) => Credential::decode(&payload).ok_or(CredentialError::Corrupt(account)),
            None => Err(CredentialError::Missing(account)),
        }
    }

    fn store(&self, account: AccountId, credential: &Credential) -> Result<(), CredentialError> {
        self.keychain.set(
            &self.service,
            &Self::account_key(account),
            &credential.encode(),
        )?;
        Ok(())
    }

    fn forget(&self, account: AccountId) -> Result<(), CredentialError> {
        self.keychain
            .delete(&self.service, &Self::account_key(account))?;
        Ok(())
    }
}

/// Rewrites a remote URL so its password never reaches a log or a report.
///
/// `https://user:token@host/org/repo.git` becomes
/// `https://user:***@host/org/repo.git`. A URL without a password, or without
/// a scheme, comes back unchanged.
#[must_use]
pub fn redact_url(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let Some(at) = authority.rfind('@') else {
        return url.to_owned();
    };
    let userinfo = &authority[..at];
    let Some((user, _)) = userinfo.split_once(':') else {
        return url.to_owned();
    };
    let host = &authority[at + 1..];
    format!("{scheme}://{user}:***@{host}{}", &rest[authority_end..])
}
