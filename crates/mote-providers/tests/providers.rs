// SPDX-License-Identifier: GPL-3.0-or-later

//! Behaviour tests for the provider decoders, the JSON reader and the shared
//! model.

use mote_providers::{
    Adapter, Capability, CheckConclusion, CheckStatus, Health, IssueState, JsonError, Provider,
    ProviderError, PullState, Value,
};

const GITHUB_REPO: &str = r#"[
  {
    "id": 9041,
    "name": "api-gateway",
    "full_name": "acme/api-gateway",
    "owner": { "login": "acme" },
    "private": true,
    "archived": false,
    "default_branch": "main",
    "description": "Edge gateway",
    "html_url": "https://github.com/acme/api-gateway",
    "clone_url": "https://github.com/acme/api-gateway.git",
    "ssh_url": "git@github.com:acme/api-gateway.git",
    "updated_at": "2026-01-04T10:00:00Z"
  },
  {
    "id": 9042,
    "name": "notes",
    "full_name": "acme/notes",
    "owner": { "login": "acme" },
    "archived": true,
    "html_url": "https://github.com/acme/notes"
  }
]"#;

#[test]
fn github_repositories_decode_the_shared_model() {
    let repos = Adapter::GitHub
        .list_repos(GITHUB_REPO)
        .expect("the payload decodes");

    assert_eq!(repos.len(), 2);
    let gateway = &repos[0];
    assert_eq!(gateway.id, "9041");
    assert_eq!(gateway.owner, "acme");
    assert_eq!(gateway.name, "api-gateway");
    assert_eq!(gateway.title(), "acme/api-gateway");
    assert!(gateway.private);
    assert!(!gateway.archived);
    assert_eq!(gateway.default_branch.as_deref(), Some("main"));
    assert_eq!(
        gateway.clone_url.as_deref(),
        Some("https://github.com/acme/api-gateway.git")
    );
    assert_eq!(
        gateway.ssh_url.as_deref(),
        Some("git@github.com:acme/api-gateway.git")
    );

    assert!(!repos[1].private);
    assert!(repos[1].archived);
    assert_eq!(repos[1].default_branch, None);
}

#[test]
fn github_organisations_use_the_login_as_a_fallback_name() {
    let orgs = Adapter::GitHub
        .list_orgs(r#"[{"id": 1, "login": "acme"}, {"id": 2, "login": "lab", "name": "The Lab"}]"#)
        .expect("the payload decodes");

    assert_eq!(orgs.len(), 2);
    assert_eq!(orgs[0].login, "acme");
    assert_eq!(orgs[0].name, "acme");
    assert_eq!(orgs[1].name, "The Lab");
}

#[test]
fn github_pull_requests_cover_open_draft_merged_and_closed() {
    let payload = r#"[
      {"id": 1, "number": 12, "title": "Open", "state": "open", "draft": false,
       "user": {"login": "alice"}, "head": {"ref": "feature", "sha": "abc123"},
       "base": {"ref": "main"}, "html_url": "https://github.com/acme/repo/pull/12",
       "labels": [{"name": "bug"}], "mergeable": true, "additions": 10, "deletions": 2,
       "changed_files": 3, "created_at": "2026-01-01T00:00:00Z"},
      {"id": 2, "number": 13, "title": "Draft", "state": "open", "draft": true,
       "user": {"login": "bob"}, "head": {"ref": "wip"}, "base": {"ref": "main"}},
      {"id": 3, "number": 14, "title": "Merged", "state": "closed", "merged_at": "2026-01-02T00:00:00Z",
       "user": {"login": "carol"}, "head": {"ref": "fix"}, "base": {"ref": "main"}},
      {"id": 4, "number": 15, "title": "Closed", "state": "closed", "merged": false,
       "user": {"login": "dan"}, "head": {"ref": "drop"}, "base": {"ref": "main"}}
    ]"#;

    let pulls = Adapter::GitHub
        .list_prs(payload)
        .expect("the payload decodes");
    assert_eq!(pulls.len(), 4);

    assert_eq!(pulls[0].state, PullState::Open);
    assert_eq!(pulls[0].reference(), "#12");
    assert_eq!(pulls[0].author, "alice");
    assert_eq!(pulls[0].source_branch, "feature");
    assert_eq!(pulls[0].target_branch, "main");
    assert_eq!(pulls[0].head_sha.as_deref(), Some("abc123"));
    assert_eq!(pulls[0].labels, vec!["bug"]);
    assert_eq!(pulls[0].mergeable, Some(true));
    assert_eq!(pulls[0].additions, Some(10));
    assert_eq!(pulls[0].changed_files, Some(3));
    assert!(pulls[0].state.is_open());

    assert_eq!(pulls[1].state, PullState::Draft);
    assert!(pulls[1].state.is_open());
    assert_eq!(pulls[2].state, PullState::Merged);
    assert!(!pulls[2].state.is_open());
    assert_eq!(pulls[3].state, PullState::Closed);
    assert_eq!(pulls[3].state.label(), "Closed");
}

#[test]
fn github_issues_skip_pull_request_entries() {
    let payload = r#"[
      {"id": 1, "number": 7, "title": "Crash on open", "state": "open",
       "user": {"login": "alice"}, "labels": ["bug", "confirmed"], "comments": 4},
      {"id": 2, "number": 8, "title": "A pull request", "state": "open",
       "pull_request": {"url": "https://api.github.com/repos/acme/repo/pulls/8"}},
      {"id": 3, "number": 9, "title": "Old idea", "state": "closed", "user": {"login": "bob"}}
    ]"#;

    let issues = Adapter::GitHub
        .list_issues(payload)
        .expect("the payload decodes");
    assert_eq!(issues.len(), 2);
    assert_eq!(issues[0].number, 7);
    assert_eq!(issues[0].labels, vec!["bug", "confirmed"]);
    assert_eq!(issues[0].comments, 4);
    assert_eq!(issues[0].state, IssueState::Open);
    assert_eq!(issues[1].state, IssueState::Closed);
    assert_eq!(issues[0].author, "alice");
}

#[test]
fn github_checks_read_runs_and_commit_statuses() {
    let runs = r#"{"total_count": 2, "check_runs": [
      {"id": 5, "name": "build", "status": "completed", "conclusion": "success",
       "html_url": "https://github.com/acme/repo/runs/5"},
      {"id": 6, "name": "test", "status": "completed", "conclusion": "failure"}
    ]}"#;
    let checks = Adapter::GitHub
        .list_checks(runs)
        .expect("the payload decodes");
    assert_eq!(checks.len(), 2);
    assert_eq!(checks[0].status, CheckStatus::Completed);
    assert_eq!(checks[0].conclusion, Some(CheckConclusion::Success));
    assert!(!checks[0].is_failing());
    assert!(!checks[0].is_pending());
    assert!(checks[1].is_failing());
    assert_eq!(checks[1].conclusion, Some(CheckConclusion::Failure));

    let statuses = r#"{"state": "pending", "statuses": [
      {"id": 1, "context": "ci/lint", "state": "pending"},
      {"id": 2, "context": "ci/build", "state": "success", "target_url": "https://ci/2"}
    ]}"#;
    let checks = Adapter::GitHub
        .list_checks(statuses)
        .expect("the payload decodes");
    assert_eq!(checks[0].status, CheckStatus::Queued);
    assert!(checks[0].is_pending());
    assert_eq!(checks[0].name, "ci/lint");
    assert_eq!(checks[1].conclusion, Some(CheckConclusion::Success));
    assert_eq!(checks[1].web_url.as_deref(), Some("https://ci/2"));
}

#[test]
fn github_notifications_and_rate_limit_decode() {
    let notifications = r#"[
      {"id": "1", "unread": true, "reason": "review_requested",
       "subject": {"title": "Bump the gateway", "type": "PullRequest"},
       "updated_at": "2026-01-03T00:00:00Z"},
      {"id": "2", "unread": false, "reason": "mention",
       "subject": {"title": "Release plan", "type": "Issue"}}
    ]"#;
    let items = Adapter::GitHub
        .list_notifications(notifications)
        .expect("the payload decodes");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].title, "Bump the gateway");
    assert_eq!(items[0].reason, "review_requested");
    assert_eq!(items[0].subject_kind, "PullRequest");
    assert!(items[0].unread);
    assert!(!items[1].unread);

    let rate =
        r#"{"resources": {"core": {"limit": 5000, "remaining": 1234, "reset": 1767225600}}}"#;
    let rate = Adapter::GitHub
        .rate_limit(rate)
        .expect("the payload decodes")
        .expect("a rate limit is reported");
    assert_eq!(rate.limit, 5000);
    assert_eq!(rate.remaining, 1234);
    assert_eq!(rate.used(), 3766);
    assert_eq!(rate.reset, Some(1_767_225_600));
    assert!(rate.fraction_remaining() > 0.24 && rate.fraction_remaining() < 0.25);

    let none = Adapter::GitHub
        .rate_limit(r#"{"message": "not found"}"#)
        .expect("the payload decodes");
    assert!(none.is_none());
}

#[test]
fn forgejo_decodes_repositories_pulls_and_issues() {
    let repos = r#"[{"id": 11, "name": "mote", "full_name": "alice/mote",
      "owner": {"login": "alice"}, "private": true, "default_branch": "dev",
      "html_url": "https://codeberg.org/alice/mote", "clone_url": "https://codeberg.org/alice/mote.git",
      "ssh_url": "git@codeberg.org:alice/mote.git"}]"#;
    let repos = Adapter::Forgejo
        .list_repos(repos)
        .expect("the payload decodes");
    assert_eq!(repos[0].owner, "alice");
    assert_eq!(repos[0].name, "mote");
    assert!(repos[0].private);

    let pulls = r#"[{"id": 3, "number": 21, "title": "Add search", "state": "open",
      "user": {"login": "alice"}, "head": {"ref": "search", "sha": "def456"},
      "base": {"ref": "dev"}, "html_url": "https://codeberg.org/alice/mote/pulls/21",
      "labels": [{"name": "feature"}], "mergeable": false,
      "additions": 120, "deletions": 4, "changed_files": 6}]"#;
    let pulls = Adapter::Forgejo
        .list_prs(pulls)
        .expect("the payload decodes");
    assert_eq!(pulls[0].number, 21);
    assert_eq!(pulls[0].state, PullState::Open);
    assert_eq!(pulls[0].head_sha.as_deref(), Some("def456"));
    assert_eq!(pulls[0].labels, vec!["feature"]);
    assert_eq!(pulls[0].mergeable, Some(false));
    assert_eq!(pulls[0].changed_files, Some(6));

    let merged = r#"[{"id": 4, "number": 22, "title": "Merged", "state": "closed",
      "merged": true, "user": {"login": "alice"}, "head": {"ref": "x"}, "base": {"ref": "dev"}}]"#;
    let merged = Adapter::Forgejo
        .list_prs(merged)
        .expect("the payload decodes");
    assert_eq!(merged[0].state, PullState::Merged);

    let issues = r#"[{"id": 8, "number": 5, "title": "Terminal flicker", "state": "open",
      "user": {"login": "bob"}, "labels": [{"name": "bug"}], "comments": 2}]"#;
    let issues = Adapter::Forgejo
        .list_issues(issues)
        .expect("the payload decodes");
    assert_eq!(issues[0].number, 5);
    assert_eq!(issues[0].labels, vec!["bug"]);
    assert_eq!(issues[0].comments, 2);
}

#[test]
fn forgejo_checks_read_the_combined_status() {
    let payload = r#"{"state": "failure", "statuses": [
      {"id": 1, "context": "woodpecker", "status": "failure"},
      {"id": 2, "context": "docs", "status": "success"}
    ]}"#;
    let checks = Adapter::Forgejo
        .list_checks(payload)
        .expect("the payload decodes");
    assert_eq!(checks.len(), 2);
    assert_eq!(checks[0].status, CheckStatus::Completed);
    assert_eq!(checks[0].conclusion, Some(CheckConclusion::Failure));
    assert_eq!(checks[1].name, "docs");
}

#[test]
fn forgejo_reports_the_unsupported_rate_limit_and_generic_reports_everything() {
    let error = Adapter::Forgejo
        .rate_limit("{}")
        .expect_err("Forgejo reports no rate limit");
    assert_eq!(error.capability(), Some(Capability::RateLimit));
    assert!(error.to_string().contains("does not support rate limits"));

    let failures = [
        Adapter::Generic.list_repos("[]").err(),
        Adapter::Generic.list_orgs("[]").err(),
        Adapter::Generic.list_prs("[]").err(),
        Adapter::Generic.list_issues("[]").err(),
        Adapter::Generic.list_checks("[]").err(),
        Adapter::Generic.list_notifications("[]").err(),
        Adapter::Generic.rate_limit("{}").err(),
    ];
    for (failure, expected) in failures.into_iter().zip(Capability::ALL) {
        let error = failure.expect("the generic adapter decodes nothing");
        assert_eq!(error.capability(), Some(expected));
        assert!(matches!(error, ProviderError::Unsupported { .. }));
    }
}

#[test]
fn gitlab_decodes_repositories_merge_requests_and_issues() {
    let repos = r#"[{"id": 77, "name": "Mote", "path_with_namespace": "acme/mote",
      "namespace": {"full_path": "acme"}, "visibility": "public", "archived": false,
      "default_branch": "dev", "web_url": "https://gitlab.com/acme/mote",
      "http_url_to_repo": "https://gitlab.com/acme/mote.git",
      "ssh_url_to_repo": "git@gitlab.com:acme/mote.git",
      "last_activity_at": "2026-01-05T00:00:00Z"}]"#;
    let repos = Adapter::GitLab
        .list_repos(repos)
        .expect("the payload decodes");
    assert_eq!(repos[0].owner, "acme");
    assert_eq!(repos[0].name, "Mote");
    assert!(!repos[0].private);
    assert_eq!(
        repos[0].clone_url.as_deref(),
        Some("https://gitlab.com/acme/mote.git")
    );

    let pulls = r#"[
      {"id": 1, "iid": 31, "title": "Speed up the graph", "state": "opened",
       "author": {"username": "alice"}, "source_branch": "graph", "target_branch": "dev",
       "sha": "abc999", "web_url": "https://gitlab.com/acme/mote/-/merge_requests/31",
       "labels": ["performance"], "detailed_merge_status": "mergeable", "changes_count": "12"},
      {"id": 2, "iid": 32, "title": "Draft refactor", "state": "opened", "draft": true,
       "author": {"username": "bob"}, "source_branch": "refactor", "target_branch": "dev"},
      {"id": 3, "iid": 33, "title": "Merged", "state": "merged",
       "author": {"username": "carol"}, "source_branch": "x", "target_branch": "dev"},
      {"id": 4, "iid": 34, "title": "Closed", "state": "closed",
       "author": {"username": "dan"}, "source_branch": "y", "target_branch": "dev"}
    ]"#;
    let pulls = Adapter::GitLab
        .list_prs(pulls)
        .expect("the payload decodes");
    assert_eq!(pulls[0].number, 31);
    assert_eq!(pulls[0].state, PullState::Open);
    assert_eq!(pulls[0].mergeable, Some(true));
    assert_eq!(pulls[0].changed_files, Some(12));
    assert_eq!(pulls[0].labels, vec!["performance"]);
    assert_eq!(pulls[1].state, PullState::Draft);
    assert_eq!(pulls[2].state, PullState::Merged);
    assert_eq!(pulls[3].state, PullState::Closed);
    assert_eq!(pulls[0].author, "alice");

    let issues = r#"[{"id": 9, "iid": 4, "title": "Keyboard trap", "state": "opened",
      "author": {"username": "alice"}, "labels": ["accessibility"], "user_notes_count": 3,
      "web_url": "https://gitlab.com/acme/mote/-/issues/4"}]"#;
    let issues = Adapter::GitLab
        .list_issues(issues)
        .expect("the payload decodes");
    assert_eq!(issues[0].number, 4);
    assert_eq!(issues[0].comments, 3);
    assert_eq!(issues[0].labels, vec!["accessibility"]);
}

#[test]
fn gitlab_checks_and_todos_decode() {
    let payload = r#"{"pipelines": [
      {"id": 900, "status": "success", "ref": "dev", "web_url": "https://gitlab.com/p/900"},
      {"id": 901, "status": "failed", "name": "unit", "web_url": "https://gitlab.com/p/901"},
      {"id": 902, "status": "running"},
      {"id": 903, "status": "manual"},
      {"id": 904, "status": "skipped"}
    ]}"#;
    let checks = Adapter::GitLab
        .list_checks(payload)
        .expect("the payload decodes");
    assert_eq!(checks.len(), 5);
    assert_eq!(checks[0].conclusion, Some(CheckConclusion::Success));
    assert_eq!(checks[1].name, "unit");
    assert!(checks[1].is_failing());
    assert_eq!(checks[2].status, CheckStatus::InProgress);
    assert_eq!(checks[3].conclusion, Some(CheckConclusion::ActionRequired));
    assert_eq!(checks[4].conclusion, Some(CheckConclusion::Skipped));
    assert_eq!(checks[0].name, "dev");

    let todos = r#"[{"id": 1, "action_name": "review_requested", "target_type": "MergeRequest",
      "state": "pending", "target": {"title": "Speed up the graph", "web_url": "https://gitlab.com/mr/31"}},
      {"id": 2, "action_name": "mentioned", "target_type": "Issue", "state": "done",
       "target": {"title": "Keyboard trap", "web_url": "https://gitlab.com/i/4"}}]"#;
    let todos = Adapter::GitLab
        .list_notifications(todos)
        .expect("the payload decodes");
    assert_eq!(todos[0].reason, "review_requested");
    assert_eq!(todos[0].subject_kind, "MergeRequest");
    assert!(todos[0].unread);
    assert_eq!(
        todos[0].web_url.as_deref(),
        Some("https://gitlab.com/mr/31")
    );
    assert!(!todos[1].unread);

    assert!(
        Adapter::GitLab
            .rate_limit("{}")
            .expect("no rate limit is decoded")
            .is_none()
    );
}

#[test]
fn adapters_report_their_capabilities_and_api_roots() {
    for capability in Capability::ALL {
        assert!(Adapter::GitHub.supports(capability));
        assert!(Adapter::GitLab.supports(capability));
        assert!(!Adapter::Generic.supports(capability));
    }
    assert!(Adapter::Forgejo.supports(Capability::PullRequests));
    assert!(!Adapter::Forgejo.supports(Capability::RateLimit));

    assert_eq!(
        Adapter::GitHub.api_root("github.example.com").as_deref(),
        Some("https://github.example.com/api/v3")
    );
    assert_eq!(
        Adapter::Forgejo.api_root("codeberg.org").as_deref(),
        Some("https://codeberg.org/api/v1")
    );
    assert_eq!(
        Adapter::GitLab.api_root("gitlab.example.com").as_deref(),
        Some("https://gitlab.example.com/api/v4")
    );
    assert_eq!(
        Adapter::GitHub.api_root("").as_deref(),
        Some("https://github.com/api/v3")
    );
    assert_eq!(Adapter::Generic.api_root("example.com"), None);

    assert_eq!(Adapter::from_key("forgejo"), Some(Adapter::Forgejo));
    assert_eq!(Adapter::from_key("gitea"), None);
    assert_eq!(Adapter::GitLab.key(), "gitlab");
    assert_eq!(Adapter::Generic.label(), "Any Git host");
    assert_eq!(Adapter::Forgejo.default_host(), "codeberg.org");
    assert_eq!(Adapter::Generic.default_host().len(), 0);
    assert_eq!(Capability::PullRequests.label(), "Pull requests");
    assert_eq!(Capability::RateLimit.key(), "rate-limit");
    assert_eq!(Adapter::ALL.len(), 4);
}

#[test]
fn decoding_errors_name_the_adapter_and_the_reason() {
    let error = Adapter::GitHub
        .list_repos("{\"full_name\": }")
        .expect_err("the payload is invalid");
    assert!(matches!(error, ProviderError::Decode { .. }));
    assert_eq!(error.capability(), None);
    let message = error.to_string();
    assert!(message.contains("GitHub"));
    assert!(message.contains("not valid JSON"));

    let error = Adapter::GitLab
        .list_repos(r#"[{"name": "missing the path"}]"#)
        .expect_err("a required member is missing");
    assert!(matches!(error, ProviderError::Shape { .. }));
    assert!(error.to_string().contains("path_with_namespace"));

    let error = Adapter::Forgejo
        .list_repos("42")
        .expect_err("a scalar is not a list");
    assert!(error.to_string().contains("expected a list or an object"));

    assert_eq!(
        JsonError {
            message: "unexpected end of input".to_owned(),
            position: 7,
        }
        .to_string(),
        "invalid JSON at byte 7: unexpected end of input"
    );
}

#[test]
fn health_reports_what_the_host_said() {
    let ok = Adapter::GitHub.health(200, r#"{"login": "alice"}"#);
    assert_eq!(ok, Health::ok());
    assert!(ok.ok);
    assert_eq!(ok.message, "Connected");

    let failed = Adapter::GitHub.health(401, r#"{"message": "Bad credentials"}"#);
    assert!(!failed.ok);
    assert_eq!(failed.message, "Bad credentials");

    let failed = Adapter::GitLab.health(500, r#"{"error_description": "The token expired"}"#);
    assert_eq!(failed.message, "The token expired");

    let failed = Adapter::Forgejo.health(404, "not found");
    assert_eq!(failed.message, "The host answered with HTTP 404");

    assert_eq!(
        Health::failed("Offline"),
        Health {
            ok: false,
            message: "Offline".to_owned()
        }
    );
}

#[test]
fn json_reader_handles_the_whole_grammar() {
    let value = Value::parse(
        r#"{"name": "mote", "count": 3, "ratio": 0.5, "flag": true, "none": null,
            "items": [1, "two"], "nested": {"deep": [{"name": "lab"}]},
            "escaped": "a\"b\\c\/d\u00e9\ud83d\ude00"}"#,
    )
    .expect("the document parses");

    assert_eq!(value.string_at("name"), Some("mote"));
    assert_eq!(value.u64_at("count"), Some(3));
    assert!(
        (value
            .get("ratio")
            .and_then(Value::as_f64)
            .unwrap_or_default()
            - 0.5)
            .abs()
            < 1e-9
    );
    assert_eq!(value.bool_at("flag"), Some(true));
    assert!(value.get("none").is_some_and(Value::is_null));
    assert_eq!(value.array_at("items").map(<[Value]>::len), Some(2));
    assert_eq!(value.index(0), None);
    assert_eq!(
        value
            .get("nested")
            .and_then(|nested| nested.array_at("deep"))
            .and_then(|deep| deep.first())
            .and_then(|item| item.as_object())
            .map(<[(String, Value)]>::len),
        Some(1)
    );
    assert_eq!(value.string_at("escaped"), Some("a\"b\\c/d\u{e9}\u{1f600}"));
    assert_eq!(value.string_or("missing", "fallback"), "fallback");
    assert_eq!(value.u64_or("missing", 9), 9);
    assert!(!value.bool_or("missing", false));
    assert_eq!(
        value.strings_at("items", None),
        vec!["two"] // the number element is not a string
    );
    assert!(Value::parse("[]").is_ok_and(|empty| empty.as_array() == Some(&[])));
    assert!(Value::parse("[1,2] ").is_ok());
}

#[test]
fn json_reader_rejects_malformed_documents() {
    for document in [
        "",
        "{",
        "{\"a\": }",
        "{\"a\" 1}",
        "[1,]",
        "{\"a\": 1} extra",
        "nul",
        "\"unterminated",
        "{\"a\": \"\\q\"}",
        "{\"a\": \"\\ud800\"}",
        "{\"a\": 1.2.3}",
    ] {
        assert!(
            Value::parse(document).is_err(),
            "the document {document:?} must be rejected"
        );
    }
}
