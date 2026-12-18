// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoding of Forgejo, Gitea and Codeberg responses.
//!
//! The three hosts share one API, so a single decoder serves them all.

use crate::error::ProviderError;
use crate::json::Value;
use crate::support::{
    document, id_text, label_names, nested_text, number as number_at, objects, require_number,
    require_text, text, text_or, was_merged,
};
use crate::types::{
    Check, CheckConclusion, CheckStatus, Issue, IssueState, Notification, Organisation,
    PullRequest, PullState, Repository,
};

const ADAPTER: &str = "Forgejo";

pub(crate) fn repositories(payload: &str) -> Result<Vec<Repository>, ProviderError> {
    objects(ADAPTER, payload)?.iter().map(repository).collect()
}

fn repository(value: &Value) -> Result<Repository, ProviderError> {
    let full_name = require_text(ADAPTER, value, "full_name")?;
    let name = text(value, "name")
        .unwrap_or_else(|| full_name.rsplit('/').next().unwrap_or_default().to_owned());
    let owner = nested_text(value, "owner", "login")
        .unwrap_or_else(|| full_name.split('/').next().unwrap_or_default().to_owned());
    Ok(Repository {
        id: id_text(value, "id").unwrap_or_default(),
        name,
        full_name,
        owner,
        private: value.bool_or("private", false),
        archived: value.bool_or("archived", false),
        default_branch: text(value, "default_branch"),
        description: text(value, "description"),
        web_url: text(value, "html_url"),
        clone_url: text(value, "clone_url"),
        ssh_url: text(value, "ssh_url"),
        updated_at: text(value, "updated_at"),
    })
}

pub(crate) fn organisations(payload: &str) -> Result<Vec<Organisation>, ProviderError> {
    objects(ADAPTER, payload)?
        .iter()
        .map(|value| {
            let login = require_text(ADAPTER, value, "username")
                .or_else(|_| require_text(ADAPTER, value, "login"))?;
            let name = text(value, "full_name").unwrap_or_else(|| login.clone());
            Ok(Organisation {
                id: id_text(value, "id").unwrap_or_default(),
                login,
                name,
                web_url: text(value, "website"),
            })
        })
        .collect()
}

pub(crate) fn pull_requests(payload: &str) -> Result<Vec<PullRequest>, ProviderError> {
    objects(ADAPTER, payload)?
        .iter()
        .map(pull_request)
        .collect()
}

fn pull_request(value: &Value) -> Result<PullRequest, ProviderError> {
    let number = require_number(ADAPTER, value, "number")?;
    let title = require_text(ADAPTER, value, "title")?;
    let state = if was_merged(value) {
        PullState::Merged
    } else if text_or(value, "state", "open") == "closed" {
        PullState::Closed
    } else if value.bool_or("draft", false) {
        PullState::Draft
    } else {
        PullState::Open
    };
    Ok(PullRequest {
        id: id_text(value, "id").unwrap_or_default(),
        number,
        title,
        state,
        author: nested_text(value, "user", "login").unwrap_or_default(),
        source_branch: nested_text(value, "head", "ref").unwrap_or_default(),
        target_branch: nested_text(value, "base", "ref").unwrap_or_default(),
        head_sha: nested_text(value, "head", "sha"),
        web_url: text(value, "html_url"),
        labels: label_names(value, "labels"),
        mergeable: value.bool_at("mergeable"),
        additions: number_at(value, "additions"),
        deletions: number_at(value, "deletions"),
        changed_files: number_at(value, "changed_files"),
        created_at: text(value, "created_at"),
        updated_at: text(value, "updated_at"),
    })
}

pub(crate) fn issues(payload: &str) -> Result<Vec<Issue>, ProviderError> {
    let mut issues = Vec::new();
    for value in objects(ADAPTER, payload)? {
        // The issues endpoint also returns pull requests.
        if value.get("pull_request").is_some() {
            continue;
        }
        issues.push(issue(&value)?);
    }
    Ok(issues)
}

fn issue(value: &Value) -> Result<Issue, ProviderError> {
    let number = require_number(ADAPTER, value, "number")?;
    let title = require_text(ADAPTER, value, "title")?;
    let state = if text_or(value, "state", "open") == "closed" {
        IssueState::Closed
    } else {
        IssueState::Open
    };
    Ok(Issue {
        id: id_text(value, "id").unwrap_or_default(),
        number,
        title,
        state,
        author: nested_text(value, "user", "login").unwrap_or_default(),
        labels: label_names(value, "labels"),
        comments: number_at(value, "comments").unwrap_or_default(),
        web_url: text(value, "html_url"),
        created_at: text(value, "created_at"),
        updated_at: text(value, "updated_at"),
    })
}

pub(crate) fn checks(payload: &str) -> Result<Vec<Check>, ProviderError> {
    let value = document(ADAPTER, payload)?;
    if let Some(statuses) = value.array_at("statuses") {
        return Ok(statuses.iter().map(commit_status).collect());
    }
    let Some(items) = value.as_array() else {
        return Err(ProviderError::shape(ADAPTER, "expected commit statuses"));
    };
    Ok(items.iter().map(commit_status).collect())
}

fn commit_status(value: &Value) -> Check {
    let state = text_or(value, "status", &text_or(value, "state", ""));
    let conclusion = CheckConclusion::from_key(&state);
    Check {
        id: id_text(value, "id").unwrap_or_default(),
        name: text_or(value, "context", "status"),
        status: if conclusion.is_some() {
            CheckStatus::Completed
        } else {
            CheckStatus::from_key(&state)
        },
        conclusion,
        web_url: text(value, "target_url"),
    }
}

pub(crate) fn notifications(payload: &str) -> Result<Vec<Notification>, ProviderError> {
    objects(ADAPTER, payload)?
        .iter()
        .map(|value| {
            let subject = value.get("subject");
            Ok(Notification {
                id: id_text(value, "id").unwrap_or_default(),
                title: subject
                    .and_then(|subject| text(subject, "title"))
                    .unwrap_or_default(),
                reason: text_or(value, "reason", "updated"),
                subject_kind: subject
                    .and_then(|subject| text(subject, "type"))
                    .unwrap_or_default(),
                unread: value.bool_or("unread", true),
                web_url: None,
                updated_at: text(value, "updated_at"),
            })
        })
        .collect()
}
