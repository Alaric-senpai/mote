// SPDX-License-Identifier: GPL-3.0-or-later

//! Repository-to-account mapping rules.
//!
//! Each rule pairs a glob pattern with an account. Rules are evaluated in
//! order and the first match wins, so a specific rule placed above a broad one
//! takes precedence. Resolution never falls back to a different account: when
//! nothing matches, the caller is expected to show the designed credential
//! prompt.

use std::borrow::Cow;
use std::fmt;

use crate::account::AccountId;
use crate::ssh::pattern_matches;

/// One rule that maps a remote URL pattern to an account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MappingRule {
    /// Identifier assigned by the rule set.
    pub id: u64,
    /// Glob pattern matched against the remote URL.
    pub pattern: String,
    /// The account that authenticates a matching remote.
    pub account: AccountId,
}

impl MappingRule {
    /// Whether the rule matches a remote URL.
    ///
    /// A pattern is tried against the full URL and against the host-and-path
    /// form with the scheme and any user information removed, so
    /// `github.com/acme/*` matches `https://github.com/acme/repo.git` and
    /// `git@github.com:acme/repo.git` alike.
    #[must_use]
    pub fn matches(&self, remote: &str) -> bool {
        pattern_matches(&self.pattern, remote)
            || pattern_matches(&self.pattern, &bare_remote(remote))
    }
}

/// The outcome of testing one rule against one remote.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleMatch {
    /// Identifier of the rule.
    pub id: u64,
    /// The pattern of the rule.
    pub pattern: String,
    /// The account the rule points at.
    pub account: AccountId,
    /// Whether the rule matched the remote.
    pub matched: bool,
}

/// The full result of testing a rule set against one remote.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleEvaluation {
    /// The remote the rules were tested against.
    pub remote: String,
    /// The account of the first matching rule, when one matched.
    pub winner: Option<AccountId>,
    /// Every rule with its outcome, in evaluation order.
    pub candidates: Vec<RuleMatch>,
}

impl RuleEvaluation {
    /// How many rules matched the remote.
    #[must_use]
    pub fn matched_count(&self) -> usize {
        self.candidates
            .iter()
            .filter(|candidate| candidate.matched)
            .count()
    }

    /// The pattern of the winning rule, when one matched.
    #[must_use]
    pub fn winner_pattern(&self) -> Option<&str> {
        let winner = self.winner?;
        self.candidates
            .iter()
            .find(|candidate| candidate.matched && candidate.account == winner)
            .map(|candidate| candidate.pattern.as_str())
    }
}

/// Why a remote could not be mapped to an account.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MappingError {
    /// No rule matched the remote.
    NoMatch(String),
}

impl fmt::Display for MappingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoMatch(remote) => write!(formatter, "no account rule matches {remote}"),
        }
    }
}

impl std::error::Error for MappingError {}

/// An ordered set of mapping rules.
#[derive(Clone, Debug, Default)]
pub struct RuleSet {
    rules: Vec<MappingRule>,
    next_id: u64,
}

impl RuleSet {
    /// Creates an empty rule set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Every rule, in evaluation order.
    #[must_use]
    pub fn rules(&self) -> &[MappingRule] {
        &self.rules
    }

    /// How many rules the set holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether the set holds no rules.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Appends a rule and returns its identifier.
    pub fn push(&mut self, pattern: impl Into<String>, account: AccountId) -> u64 {
        let index = self.rules.len();
        self.insert(index, pattern, account)
    }

    /// Inserts a rule at a position and returns its identifier.
    ///
    /// A position past the end appends. Earlier rules are evaluated first, so
    /// inserting at the front gives a rule the highest precedence.
    pub fn insert(&mut self, index: usize, pattern: impl Into<String>, account: AccountId) -> u64 {
        self.next_id += 1;
        let rule = MappingRule {
            id: self.next_id,
            pattern: pattern.into(),
            account,
        };
        let index = index.min(self.rules.len());
        self.rules.insert(index, rule);
        self.next_id
    }

    /// Removes a rule, reporting whether it existed.
    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.rules.len();
        self.rules.retain(|rule| rule.id != id);
        self.rules.len() != before
    }

    /// Moves a rule by `delta` positions, reporting whether it moved.
    ///
    /// Moving past either end leaves the order unchanged.
    pub fn move_rule(&mut self, id: u64, delta: isize) -> bool {
        let Some(index) = self.rules.iter().position(|rule| rule.id == id) else {
            return false;
        };
        let target = index as isize + delta;
        if target < 0 || target as usize >= self.rules.len() {
            return false;
        }
        let rule = self.rules.remove(index);
        self.rules.insert(target as usize, rule);
        true
    }

    /// The account that authenticates a remote, by first matching rule.
    #[must_use]
    pub fn resolve(&self, remote: &str) -> Option<AccountId> {
        self.rules
            .iter()
            .find(|rule| rule.matches(remote))
            .map(|rule| rule.account)
    }

    /// The account that authenticates a remote, or an error when none matches.
    pub fn resolve_or_error(&self, remote: &str) -> Result<AccountId, MappingError> {
        self.resolve(remote)
            .ok_or_else(|| MappingError::NoMatch(remote.to_owned()))
    }

    /// Every rule with its outcome, for the rule tester in the account screen.
    #[must_use]
    pub fn evaluate(&self, remote: &str) -> RuleEvaluation {
        let candidates: Vec<RuleMatch> = self
            .rules
            .iter()
            .map(|rule| RuleMatch {
                id: rule.id,
                pattern: rule.pattern.clone(),
                account: rule.account,
                matched: rule.matches(remote),
            })
            .collect();
        let winner = candidates
            .iter()
            .find(|candidate| candidate.matched)
            .map(|candidate| candidate.account);
        RuleEvaluation {
            remote: remote.to_owned(),
            winner,
            candidates,
        }
    }
}

/// Tests every rule against a remote.
///
/// This is the helper behind the rule tester: it reports the winning account
/// together with every candidate, so a user can see why a remote resolved the
/// way it did.
#[must_use]
pub fn test_rules(rules: &RuleSet, remote: &str) -> RuleEvaluation {
    rules.evaluate(remote)
}

/// Normalises a remote URL to its host-and-path form.
///
/// The scheme, any user information and the `host:path` separator of an
/// scp-style remote are removed, so a single pattern can describe both URL
/// shapes. A port is left alone: only a non-numeric segment after the colon is
/// treated as a path.
fn bare_remote(remote: &str) -> Cow<'_, str> {
    let without_scheme = remote.split_once("://").map_or(remote, |(_, rest)| rest);
    let stripped = match without_scheme.find('@') {
        Some(at) if !without_scheme[..at].contains('/') => &without_scheme[at + 1..],
        _ => without_scheme,
    };
    match stripped.split_once(':') {
        Some((host, rest))
            if !host.contains('/')
                && !rest
                    .split('/')
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .all(|character| character.is_ascii_digit()) =>
        {
            Cow::Owned(format!("{host}/{rest}"))
        }
        _ => Cow::Borrowed(stripped),
    }
}
