// SPDX-License-Identifier: GPL-3.0-or-later

//! Accounts, credentials and identity.
//!
//! This crate stores accounts, resolves credentials through the operating
//! system keychain, parses SSH configuration and keys, and applies the rules
//! that map a repository remote to the account that authenticates it.

#![forbid(unsafe_code)]

/// The maximum number of accounts supported for one provider.
pub const MAX_ACCOUNTS_PER_PROVIDER: usize = usize::MAX;
