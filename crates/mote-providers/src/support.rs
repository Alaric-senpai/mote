// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared reading helpers for the adapters.

use crate::error::ProviderError;
use crate::json::Value;
use crate::types::{Health, RateLimit};

/// Parses a response body, reporting a decode failure against the adapter.
pub(crate) fn document(adapter: &'static str, payload: &str) -> Result<Value, ProviderError> {
    Value::parse(payload).map_err(|error| ProviderError::decode(adapter, error.to_string()))
}

/// Parses a response body that holds a list.
///
/// A host that returns one object where a list was expected is treated as a
/// one-element list, which keeps a detail request working against the same
/// decoding path as a listing.
pub(crate) fn objects(adapter: &'static str, payload: &str) -> Result<Vec<Value>, ProviderError> {
    let value = document(adapter, payload)?;
    match value {
        Value::Array(items) => Ok(items),
        Value::Object(_) => Ok(vec![value]),
        _ => Err(ProviderError::shape(
            adapter,
            "expected a list or an object",
        )),
    }
}

/// A required text member.
pub(crate) fn require_text(
    adapter: &'static str,
    value: &Value,
    key: &str,
) -> Result<String, ProviderError> {
    text(value, key).ok_or_else(|| ProviderError::shape(adapter, format!("missing {key}")))
}

/// A required number member.
pub(crate) fn require_number(
    adapter: &'static str,
    value: &Value,
    key: &str,
) -> Result<u64, ProviderError> {
    number(value, key).ok_or_else(|| ProviderError::shape(adapter, format!("missing {key}")))
}

/// A text member.
pub(crate) fn text(value: &Value, key: &str) -> Option<String> {
    value.string_at(key).map(str::to_owned)
}

/// A text member, or a fallback.
pub(crate) fn text_or(value: &Value, key: &str, fallback: &str) -> String {
    text(value, key).unwrap_or_else(|| fallback.to_owned())
}

/// An identifier that a host may send as a string or a number.
pub(crate) fn id_text(value: &Value, key: &str) -> Option<String> {
    value
        .string_at(key)
        .map(str::to_owned)
        .or_else(|| value.u64_at(key).map(|number| number.to_string()))
}

/// A number member.
pub(crate) fn number(value: &Value, key: &str) -> Option<u64> {
    value.u64_at(key)
}

/// A text member of a nested object.
pub(crate) fn nested_text(value: &Value, outer: &str, key: &str) -> Option<String> {
    value.get(outer).and_then(|inner| text(inner, key))
}

/// The names of a labels member.
///
/// Hosts send either `["bug"]` or `[{ "name": "bug" }]`; both shapes are read.
pub(crate) fn label_names(value: &Value, key: &str) -> Vec<String> {
    let Some(labels) = value.array_at(key) else {
        return Vec::new();
    };
    labels
        .iter()
        .filter_map(|label| text(label, "name").or_else(|| label.as_str().map(str::to_owned)))
        .collect()
}

/// The first matching text member of an object.
pub(crate) fn first_text(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| text(value, key))
}

/// Whether a host reported that a pull request was merged.
pub(crate) fn was_merged(value: &Value) -> bool {
    value
        .get("merged_at")
        .is_some_and(|merged| !merged.is_null())
        || value.bool_or("merged", false)
}

/// Reads a request allowance from the shapes hosts use.
///
/// GitHub nests the allowance under `resources.core`, older responses carry
/// the fields at the top level, and a host that reports nothing yields `None`.
pub(crate) fn rate_from(value: &Value) -> Option<RateLimit> {
    let core = value
        .get("resources")
        .and_then(|resources| resources.get("core"));
    let source = core.unwrap_or(value);
    let limit = number(source, "limit")?;
    let remaining = number(source, "remaining")?;
    Some(RateLimit {
        limit,
        remaining,
        reset: number(source, "reset"),
    })
}

/// The result of a probe, from the status code and the body the host returned.
pub(crate) fn health(status: u16, payload: &str) -> Health {
    if (200..300).contains(&status) {
        return Health::ok();
    }
    let detail = Value::parse(payload)
        .ok()
        .and_then(|value| first_text(&value, &["message", "error_description", "error", "detail"]));
    Health::failed(detail.unwrap_or_else(|| format!("The host answered with HTTP {status}")))
}
