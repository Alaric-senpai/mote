// SPDX-License-Identifier: GPL-3.0-or-later

//! Behaviour tests for the account store, credentials, SSH configuration and
//! repository-to-account mapping.

use std::path::PathBuf;

use mote_accounts::{
    AccountId, AccountStore, Credential, CredentialError, CredentialProvider, Keychain,
    KeychainCredentials, MemoryKeychain, Provider, RuleSet, Secret, SshConfig, UnavailableKeychain,
    pattern_matches, redact_url, test_rules,
};

#[test]
fn accounts_are_numbered_and_grouped_by_provider() {
    let mut store = AccountStore::new();
    let personal = store.add(Provider::GitHub, "Personal", "alice");
    let work = store.add_on(Provider::GitHub, "Work", "alice-work", "github.example.com");
    let codeberg = store.add(Provider::Forgejo, "Codeberg", "alice");

    assert_eq!(store.len(), 3);
    assert!(!store.is_empty());
    assert_eq!(store.count_for(Provider::GitHub), 2);
    assert_eq!(store.count_for(Provider::Forgejo), 1);
    assert_eq!(store.count_for(Provider::GitLab), 0);
    assert_ne!(personal, work);
    assert_eq!(
        store.get(codeberg).map(|account| account.host.as_str()),
        Some("codeberg.org")
    );

    let work = store.get(work).expect("the work account exists");
    assert!(!work.uses_default_host());
    assert_eq!(work.display_name(), "Work · GitHub");
    assert_eq!(work.provider.key(), "github");
    assert_eq!(Provider::from_key("forgejo"), Some(Provider::Forgejo));
    assert_eq!(Provider::from_key("unknown"), None);
}

#[test]
fn accounts_can_be_edited_and_removed() {
    let mut store = AccountStore::new();
    let id = store.add(Provider::GitLab, "Self-hosted", "alice");

    assert!(store.set_email(id, Some("alice@example.com".to_owned())));
    assert!(store.set_use_ssh(id, true));
    assert!(store.set_host(id, "gitlab.example.com"));

    let account = store.get(id).expect("the account exists");
    assert_eq!(account.email.as_deref(), Some("alice@example.com"));
    assert!(account.use_ssh);
    assert_eq!(
        store
            .find_by_host(Provider::GitLab, "GITLAB.example.com")
            .map(|a| a.id),
        Some(id)
    );

    assert!(store.remove(id));
    assert!(!store.remove(id));
    assert!(store.is_empty());
    assert!(!store.set_email(id, None));
}

#[test]
fn secret_never_renders_in_debug_or_display() {
    let token = "ghp_averyrealtokenvalue";
    let secret = Secret::new(token);

    assert_eq!(secret.expose(), token);
    assert!(!format!("{secret:?}").contains(token));
    assert!(!format!("{secret}").contains(token));
    assert_eq!(format!("{secret:?}"), Secret::placeholder());

    let credential = Credential::Token(Secret::new(token));
    assert!(!format!("{credential:?}").contains(token));
    assert_eq!(credential.kind(), "Access token");
    assert!(Secret::new("").is_empty());
}

#[test]
fn keychain_provider_round_trips_each_credential_kind() {
    let credentials = KeychainCredentials::new(MemoryKeychain::new(), "mote-test");
    let account = AccountId::from_value(7);

    let kinds = [
        Credential::Token(Secret::new("ghp_token")),
        Credential::Password {
            username: "alice".to_owned(),
            secret: Secret::new("pa:ss:word"),
        },
        Credential::SshKey {
            path: PathBuf::from("/home/alice/.ssh/id_ed25519"),
            passphrase: Some(Secret::new("pass phrase")),
        },
        Credential::SshKey {
            path: PathBuf::from("C:\\Users\\alice\\.ssh\\id_rsa"),
            passphrase: None,
        },
    ];

    for credential in kinds {
        credentials
            .store(account, &credential)
            .expect("the keychain accepts the credential");
        assert_eq!(credentials.credential(account), Ok(credential.clone()));
    }

    assert_eq!(credentials.service(), "mote-test");
    assert_eq!(credentials.keychain().len(), 1);

    credentials.forget(account).expect("the keychain forgets");
    assert_eq!(
        credentials.credential(account),
        Err(CredentialError::Missing(account))
    );
}

#[test]
fn keychain_provider_reports_missing_and_corrupt_payloads() {
    let credentials = KeychainCredentials::with_default_service(MemoryKeychain::new());
    let account = AccountId::from_value(3);

    assert_eq!(
        credentials.credential(account),
        Err(CredentialError::Missing(account))
    );

    credentials
        .keychain()
        .set("mote", "account-3", "not a payload")
        .expect("the keychain accepts a value");
    assert_eq!(
        credentials.credential(account),
        Err(CredentialError::Corrupt(account))
    );

    credentials
        .keychain()
        .set("mote", "account-3", "token:%3Aescaped%25value")
        .expect("the keychain accepts a value");
    assert_eq!(
        credentials.credential(account),
        Ok(Credential::Token(Secret::new(":escaped%value")))
    );
}

#[test]
fn unavailable_keychain_reports_an_error_instead_of_falling_back() {
    let credentials = KeychainCredentials::new(UnavailableKeychain, "mote");
    let account = AccountId::from_value(1);

    let error = credentials
        .credential(account)
        .expect_err("no credential is available");
    assert!(matches!(error, CredentialError::Keychain(_)));
    assert!(
        credentials
            .store(account, &Credential::Token(Secret::new("ghp_token")))
            .is_err()
    );
    assert!(!error.to_string().contains("ghp_token"));
}

#[test]
fn url_redaction_hides_tokens() {
    assert_eq!(
        redact_url("https://alice:ghp_secret@github.com/acme/repo.git"),
        "https://alice:***@github.com/acme/repo.git"
    );
    assert_eq!(
        redact_url("https://github.com/acme/repo.git"),
        "https://github.com/acme/repo.git"
    );
    assert_eq!(
        redact_url("git@github.com:acme/repo.git"),
        "git@github.com:acme/repo.git"
    );
    assert_eq!(
        redact_url("ssh://git@host:2222/org/repo.git"),
        "ssh://git@host:2222/org/repo.git"
    );
    assert_eq!(
        redact_url("https://user:pw@host?x=1"),
        "https://user:***@host?x=1"
    );
}

#[test]
fn ssh_config_resolves_the_first_value_per_keyword() {
    let config = SshConfig::parse(
        r#"
# A work account
Host work
    HostName github-work.example.com
    User git
    Port 2222
    IdentityFile ~/.ssh/id_work
    IdentitiesOnly yes

Host *.example.com
    User someone
    IdentityFile ~/.ssh/id_default

Host work
    HostName ignored.example.com
"#,
    );

    assert_eq!(config.len(), 3);
    let resolved = config.resolve("work").expect("the work host resolves");
    assert_eq!(resolved.host_name, "github-work.example.com");
    assert_eq!(resolved.user.as_deref(), Some("git"));
    assert_eq!(resolved.port, Some(2222));
    assert_eq!(
        resolved.identity_files,
        vec![PathBuf::from("~/.ssh/id_work")]
    );
    assert!(resolved.identities_only);
    assert_eq!(resolved.target(), "git@github-work.example.com:2222");
    assert_eq!(
        resolved.primary_identity(),
        Some(PathBuf::from("~/.ssh/id_work").as_path())
    );

    let api = config
        .resolve("api.example.com")
        .expect("the wildcard host resolves");
    assert_eq!(api.host_name, "api.example.com");
    assert_eq!(api.user.as_deref(), Some("someone"));
    assert_eq!(api.identity_files, vec![PathBuf::from("~/.ssh/id_default")]);

    assert!(config.resolve("unrelated.host").is_none());
}

#[test]
fn ssh_config_honours_wildcards_and_exclusions() {
    let config =
        SshConfig::parse("Host *.internal !secret.internal\n  User ops\n  ProxyJump bastion\n");

    let api = config
        .resolve("api.internal")
        .expect("the wildcard applies");
    assert_eq!(api.user.as_deref(), Some("ops"));
    assert_eq!(api.proxy_jump.as_deref(), Some("bastion"));
    assert!(config.resolve("secret.internal").is_none());

    assert!(pattern_matches("*", "anything"));
    assert!(pattern_matches("git-?", "git-a"));
    assert!(!pattern_matches("git-?", "git-ab"));
    assert!(pattern_matches("API.*", "api.example.com"));
    assert!(!pattern_matches("api.*", "web.example.com"));
}

#[test]
fn ssh_config_reports_a_missing_file_as_empty() {
    let path =
        std::env::temp_dir().join(format!("mote-accounts-missing-{}.conf", std::process::id()));
    let config = SshConfig::from_path(&path).expect("a missing file is not an error");
    assert!(config.is_empty());
    assert!(config.hosts().is_empty());
}

#[test]
fn ssh_config_lists_concrete_hosts() {
    let config = SshConfig::parse("Host alpha beta\n  User git\nHost *.example.com\n  User ops\n");
    let hosts = config.hosts();
    assert_eq!(hosts.len(), 2);
    assert_eq!(hosts[0].host, "alpha");
    assert_eq!(hosts[1].host, "beta");
    assert_eq!(hosts[0].user.as_deref(), Some("git"));
}

#[test]
fn mapping_rules_resolve_the_first_match() {
    let mut store = AccountStore::new();
    let personal = store.add(Provider::GitHub, "Personal", "alice");
    let work = store.add(Provider::GitHub, "Work", "alice-work");

    let mut rules = RuleSet::new();
    let work_rule = rules.push("github.com/acme/*", work);
    rules.push("*", personal);

    assert_eq!(rules.len(), 2);
    assert_eq!(
        rules.resolve("https://github.com/acme/repo.git"),
        Some(work)
    );
    assert_eq!(rules.resolve("git@github.com:acme/repo.git"), Some(work));
    assert_eq!(
        rules.resolve("https://gitlab.com/other/repo.git"),
        Some(personal)
    );

    // A more specific rule above a broad one wins; below it, it loses.
    assert!(rules.move_rule(work_rule, 1));
    assert_eq!(
        rules.resolve("https://github.com/acme/repo.git"),
        Some(personal)
    );
    assert!(rules.move_rule(work_rule, -1));
    assert_eq!(
        rules.resolve("https://github.com/acme/repo.git"),
        Some(work)
    );

    let empty = RuleSet::new();
    assert!(empty.is_empty());
    assert!(
        empty
            .resolve_or_error("https://github.com/acme/repo.git")
            .is_err()
    );
}

#[test]
fn rule_tester_reports_every_candidate() {
    let mut store = AccountStore::new();
    let personal = store.add(Provider::GitHub, "Personal", "alice");
    let work = store.add(Provider::GitHub, "Work", "alice-work");

    let mut rules = RuleSet::new();
    rules.push("github.com/acme/*", work);
    rules.push("*", personal);

    let evaluation = test_rules(&rules, "https://github.com/acme/repo.git");
    assert_eq!(evaluation.remote, "https://github.com/acme/repo.git");
    assert_eq!(evaluation.winner, Some(work));
    assert_eq!(evaluation.winner_pattern(), Some("github.com/acme/*"));
    assert_eq!(evaluation.matched_count(), 2);
    assert_eq!(evaluation.candidates.len(), 2);
    assert!(
        evaluation
            .candidates
            .iter()
            .all(|candidate| candidate.matched)
    );

    let unmatched = test_rules(&RuleSet::new(), "https://example.com/x.git");
    assert_eq!(unmatched.winner, None);
    assert_eq!(unmatched.winner_pattern(), None);
    assert_eq!(unmatched.matched_count(), 0);
}

#[test]
fn mapping_rules_can_be_removed_and_inserted_first() {
    let mut store = AccountStore::new();
    let personal = store.add(Provider::GitHub, "Personal", "alice");
    let work = store.add(Provider::GitHub, "Work", "alice-work");

    let mut rules = RuleSet::new();
    rules.push("*", personal);
    let work_rule = rules.insert(0, "github.com/acme/*", work);

    assert_eq!(
        rules.resolve("https://github.com/acme/repo.git"),
        Some(work)
    );
    assert_eq!(rules.rules()[0].id, work_rule);

    assert!(rules.remove(work_rule));
    assert!(!rules.remove(work_rule));
    assert_eq!(
        rules.resolve("https://github.com/acme/repo.git"),
        Some(personal)
    );
}

#[test]
fn diagnostics_never_contain_a_secret() {
    let token = "glpat_1234567890abcdef";
    let secret = Secret::new(token);
    let credential = Credential::Token(secret.clone());

    let diagnostics = format!(
        "account={} credential={credential:?} secret={secret:?} secret_text={secret} remote={}",
        AccountId::from_value(4),
        redact_url(&format!("https://alice:{token}@gitlab.com/acme/repo.git")),
    );

    assert!(!diagnostics.contains(token));
    assert!(diagnostics.contains(Secret::placeholder()));
    assert!(diagnostics.contains("***"));
}
