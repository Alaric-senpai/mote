// SPDX-License-Identifier: GPL-3.0-or-later

//! Failures reported by a provider adapter.

use std::fmt;

use crate::types::Capability;

/// Why a provider request or response could not be used.
///
/// An error never carries request headers, tokens or remote URLs with
/// credentials: the adapter only sees a response body, which holds neither.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProviderError {
    /// The response body is not valid JSON.
    Decode {
        /// The adapter that read the body.
        adapter: &'static str,
        /// What the reader reported.
        detail: String,
    },
    /// The response body is valid JSON but not the shape the adapter expects.
    Shape {
        /// The adapter that read the body.
        adapter: &'static str,
        /// Which part of the shape was missing.
        detail: String,
    },
    /// The provider does not offer the capability at all.
    Unsupported {
        /// The adapter that was asked.
        adapter: &'static str,
        /// The capability the adapter lacks.
        capability: Capability,
    },
}

impl ProviderError {
    pub(crate) fn decode(adapter: &'static str, detail: impl Into<String>) -> Self {
        Self::Decode {
            adapter,
            detail: detail.into(),
        }
    }

    pub(crate) fn shape(adapter: &'static str, detail: impl Into<String>) -> Self {
        Self::Shape {
            adapter,
            detail: detail.into(),
        }
    }

    pub(crate) const fn unsupported(adapter: &'static str, capability: Capability) -> Self {
        Self::Unsupported {
            adapter,
            capability,
        }
    }

    /// The capability that was missing, when the error reports one.
    #[must_use]
    pub const fn capability(&self) -> Option<Capability> {
        match self {
            Self::Unsupported { capability, .. } => Some(*capability),
            _ => None,
        }
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode { adapter, detail } => {
                write!(
                    formatter,
                    "the {adapter} response is not valid JSON: {detail}"
                )
            }
            Self::Shape { adapter, detail } => {
                write!(formatter, "the {adapter} response is incomplete: {detail}")
            }
            Self::Unsupported {
                adapter,
                capability,
            } => write!(
                formatter,
                "{adapter} does not support {}",
                capability.label().to_lowercase()
            ),
        }
    }
}

impl std::error::Error for ProviderError {}
