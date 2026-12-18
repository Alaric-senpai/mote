// SPDX-License-Identifier: GPL-3.0-or-later

//! Generates the typed route table from `src/routes`.

fn main() {
    leaf_router_build::Builder::new()
        .routes_dir("src/routes")
        .state_type("crate::AppState")
        .build()
        .expect("route generation failed");
}
