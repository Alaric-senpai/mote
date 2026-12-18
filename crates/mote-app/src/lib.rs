// SPDX-License-Identifier: GPL-3.0-or-later

//! Mote's user interface, rendered by CPUI.
//!
//! This crate owns the window shell, every view, the theme tokens, the command
//! palette, keyboard shortcuts and the user-facing strings. It reaches the Git
//! engine only through the other crates in the workspace.

#![forbid(unsafe_code)]

pub mod app;
pub mod components;
pub mod gallery;
pub mod home;
pub mod multi;
pub mod onboarding;
pub mod repo;
pub mod theme;
pub mod worker;

pub use app::{MoteApp, Screen, run};
pub use theme::fonts;

/// The application state passed to routed pages and layouts.
pub type AppState = MoteApp;

/// Generated route table and renderer.
#[allow(missing_docs)]
mod routes_gen {
    leaf_router::include_routes! {}
}

pub use routes_gen::{Route, guard, render};

/// The user-facing name of the application.
pub const NAME: &str = "Mote";
