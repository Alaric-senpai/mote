// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoding of GitLab responses, including self-hosted instances.

use crate::error::ProviderError;
use crate::json::Value;
use crate::support::{
    document, id_text, label_names, nested_text, objects, require_number, require_text, text,
    text_or,
};
use crate::types::{
    Check, CheckConclusion, CheckStatus, Issue, IssueState, Notification, Organisation,
    PullRequest, PullState, Repository,
};

const ADAPTER: &str = "GitLab";

pub(crate) fn repositories(payload: &str) -> Result<Vec<Repository>, ProviderError> {
    objects(ADAPTER, payload)?.iter().map(repository).collect()
}

fn repository(value: &Value) -> Result<Repository, ProviderError> {
    let full_name = require_text(ADAPTER, value, "path_with_namespace")?;
    let name = text(value, "name")
        .unwrap_or_else(|| full_name.rsplit('/').next().unwrap_or_default().to_owned());
    let owner = nested_text(value, "namespace", "full_path").unwrap_or_else(|| {
        full_name
            .rsplit_once('/')
            .map_or_else(String::new, |(owner, _)| owner.to_owned())
    });
    let visibility = text_or(value, "visibility", "private");
    Ok(Repository {
        id: id_text(value, "id").unwrap_or_default(),
        name,
        full_name,
        owner,
        private: visibility != "public",
        archived: value.bool_or("archived", false),
        default_branch: text(value, "default_branch"),
        description: text(value, "description"),
        web_url: text(value, "web_url"),
        clone_url: text(value, "http_url_to_repo"),
        ssh_url: text(value, "ssh_url_to_repo"),
        updated_at: text(value, "last_activity_at"),
    })
}

pub(crate) fn organisations(payload: &str) -> Result<Vec<Organisation>, ProviderError> {
    objects(ADAPTER, payload)?
        .iter()
        .map(|value| {
            let login = require_text(ADAPTER, value, "full_path")?;
            let name = text(value, "name").unwrap_or_else(|| login.clone());
            Ok(Organisation {
                id: id_text(value, "id").unwrap_or_default(),
                login,
                name,
                web_url: text(value, "web_url"),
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
    let number = require_number(ADAPTER, value, "iid")?;
    let title = require_text(ADAPTER, value, "title")?;
    let state = match text_or(value, "state", "opened").as_str() {
        "merged" => PullState::Merged,
        "closed" | "locked" => PullState::Closed,
        _ if value.bool_or("draft", false) || value.bool_or("work_in_progress", false) => {
            PullState::Draft
        }
        _ => PullState::Open,
    };
    let mergeable = match text(value, "detailed_merge_status") {
        Some(status) => Some(status == "mergeable"),
        None => text(value, "merge_status").map(|status| status == "can_be_merged"),
    };
    Ok(PullRequest {
        id: id_text(value, "id").unwrap_or_default(),
        number,
        title,
        state,
        author: nested_text(value, "author", "username").unwrap_or_default(),
        source_branch: text_or(value, "source_branch", ""),
        target_branch: text_or(value, "target_branch", ""),
        head_sha: text(value, "sha"),
        web_url: text(value, "web_url"),
        labels: label_names(value, "labels"),
        mergeable,
        additions: None,
        deletions: None,
        changed_files: text(value, "changes_count").and_then(|count| count.parse().ok()),
        created_at: text(value, "created_at"),
        updated_at: text(value, "updated_at"),
    })
}

pub(crate) fn issues(payload: &str) -> Result<Vec<Issue>, ProviderError> {
    objects(ADAPTER, payload)?
        .iter()
        .map(|value| {
            let number = require_number(ADAPTER, value, "iid")?;
            let title = require_text(ADAPTER, value, "title")?;
            let state = if text_or(value, "state", "opened") == "closed" {
                IssueState::Closed
            } else {
                IssueState::Open
            };
            Ok(Issue {
                id: id_text(value, "id").unwrap_or_default(),
                number,
                title,
                state,
                author: nested_text(value, "author", "username").unwrap_or_default(),
                labels: label_names(value, "labels"),
                comments: value.u64_or("user_notes_count", 0),
                web_url: text(value, "web_url"),
                created_at: text(value, "created_at"),
                updated_at: text(value, "updated_at"),
            })
        })
        .collect()
}

pub(crate) fn checks(payload: &str) -> Result<Vec<Check>, ProviderError> {
    let value = document(ADAPTER, payload)?;
    if let Some(pipelines) = value.array_at("pipelines") {
        return Ok(pipelines.iter().map(pipeline).collect());
    }
    let Some(items) = value.as_array() else {
        return Err(ProviderError::shape(ADAPTER, "expected pipelines or jobs"));
    };
    Ok(items.iter().map(pipeline).collect())
}

fn pipeline(value: &Value) -> Check {
    let state = text_or(value, "status", "");
    let id = id_text(value, "id").unwrap_or_default();
    let (status, conclusion) = match state.as_str() {
        "success" | "passed" => (CheckStatus::Completed, Some(CheckConclusion::Success)),
        "failed" => (CheckStatus::Completed, Some(CheckConclusion::Failure)),
        "canceled" | "cancelled" => (CheckStatus::Completed, Some(CheckConclusion::Cancelled)),
        "skipped" => (CheckStatus::Completed, Some(CheckConclusion::Skipped)),
        "manual" => (
            CheckStatus::Completed,
            Some(CheckConclusion::ActionRequired),
        ),
        "running" => (CheckStatus::InProgress, None),
        other => (CheckStatus::from_key(other), None),
    };
    Check {
        id: id.clone(),
        name: text(value, "name")
            .or_else(|| text(value, "ref"))
            .unwrap_or_else(|| format!("pipeline {id}")),
        status,
        conclusion,
        web_url: text(value, "web_url"),
    }
}

pub(crate) fn notifications(payload: &str) -> Result<Vec<Notification>, ProviderError> {
    objects(ADAPTER, payload)?
        .iter()
        .map(|value| {
            let target = value.get("target");
            let state = text_or(value, "state", "pending");
            Ok(Notification {
                id: id_text(value, "id").unwrap_or_default(),
                title: target
                    .and_then(|target| text(target, "title"))
                    .unwrap_or_default(),
                reason: text_or(value, "action_name", "updated"),
                subject_kind: text_or(value, "target_type", ""),
                unread: state != "done",
                web_url: target.and_then(|target| text(target, "web_url")),
                updated_at: text(value, "updated_at").or_else(|| text(value, "created_at")),
            })
        })
        .collect()
}
