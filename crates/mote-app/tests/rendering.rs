// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen render smoke tests for the shell views.

use std::path::PathBuf;

use cpui::{Context, Offscreen};
use leaf_router::{GuardDecision, Location};
use mote_app::app::route_guard;
use mote_app::onboarding::ScannedRepo;
use mote_app::theme;
use mote_app::{MoteApp, Screen};

fn render(screen: Screen, dark: bool) -> Vec<u32> {
    let (theme_value, _) = if dark { theme::dark() } else { theme::light() };
    let mut app = MoteApp::for_screen(screen);
    let mut target = Offscreen::with_fonts(1440.0, 1024.0, 1.0, &theme::fonts())
        .expect("offscreen target with embedded fonts");
    let mut ctx = Context::new(theme_value);
    ctx.frame(&mut target, &mut app);
    target.snapshot().pixels.clone()
}

#[test]
fn home_renders_at_the_reference_canvas() {
    let pixels = render(Screen::Home, true);
    assert_eq!(pixels.len(), 1440 * 1024);
    // The amber accent appears in the title bar dot and active rail item.
    let accent = 0xFF_F2_C8_79_u32;
    assert!(pixels.contains(&accent));
}

#[test]
fn gallery_renders_in_both_themes() {
    for dark in [true, false] {
        let pixels = render(Screen::Gallery, dark);
        assert_eq!(pixels.len(), 1440 * 1024);
        assert!(pixels.iter().any(|&pixel| pixel != 0));
    }
}

#[test]
fn onboarding_renders_with_many_scanned_repositories() {
    let (theme_value, _) = theme::dark();
    let mut app = MoteApp::for_screen(Screen::Onboarding);
    app.onboarding_root = "/home/user/projects".to_owned();
    app.onboarding_repos = Some(
        (0..25)
            .map(|index| ScannedRepo {
                name: format!("repository-{index}"),
                path: PathBuf::from(format!("/home/user/projects/repository-{index}")),
                branch: "main".to_owned(),
            })
            .collect(),
    );
    let mut target = Offscreen::with_fonts(1440.0, 900.0, 1.0, &theme::fonts())
        .expect("offscreen target with embedded fonts");
    let mut ctx = Context::new(theme_value);
    ctx.frame(&mut target, &mut app);
    let pixels = target.snapshot().pixels.clone();
    assert_eq!(pixels.len(), 1440 * 900);
    assert!(pixels.iter().any(|&pixel| pixel != 0));
}

#[test]
fn onboarding_review_step_renders_with_many_selected_repositories() {
    let (theme_value, _) = theme::dark();
    let mut app = MoteApp::for_screen(Screen::Onboarding);
    app.onboarding_step = 3;
    app.workspace_name = "Projects".to_owned();
    let repositories: Vec<ScannedRepo> = (0..26)
        .map(|index| ScannedRepo {
            name: format!("repository-{index}"),
            path: PathBuf::from(format!("/home/user/projects/repository-{index}")),
            branch: "main".to_owned(),
        })
        .collect();
    app.workspace_paths = repositories
        .iter()
        .map(|repository| repository.path.clone())
        .collect();
    app.onboarding_repos = Some(repositories);
    let mut target = Offscreen::with_fonts(1440.0, 900.0, 1.0, &theme::fonts())
        .expect("offscreen target with embedded fonts");
    let mut ctx = Context::new(theme_value);
    ctx.frame(&mut target, &mut app);
    let pixels = target.snapshot().pixels.clone();
    assert_eq!(pixels.len(), 1440 * 900);
    assert!(pixels.iter().any(|&pixel| pixel != 0));
}

#[test]
fn workspaces_screen_renders_many_repositories_with_selection() {
    use mote_app::app::NamedWorkspace;
    use mote_workspace::{RepositoryState, RepositoryStatus};

    let (theme_value, _) = theme::dark();
    let mut app = MoteApp::for_screen(Screen::MultiWorkspace);
    app.workspace_name = "Client projects".to_owned();
    let statuses: Vec<RepositoryStatus> = (0..20)
        .map(|index| RepositoryStatus {
            path: PathBuf::from(format!("/home/user/projects/repo-{index}")),
            name: format!("repo-{index}"),
            state: RepositoryState::Ready,
            head_branch: Some("main".to_owned()),
            head_oid: format!("abc{index:04}"),
            dirty_count: index % 3,
            ahead: index % 2,
            worktree_count: 1,
            remote_url: Some(format!("https://github.com/example/repo-{index}.git")),
            ..RepositoryStatus::default()
        })
        .collect();
    app.workspace_paths = statuses.iter().map(|status| status.path.clone()).collect();
    app.selected_repository = Some(statuses[0].path.clone());
    app.workspace_statuses = Some(statuses.clone());
    app.workspaces = (0..14)
        .map(|index| NamedWorkspace {
            name: format!("Workspace {index}"),
            paths: statuses
                .iter()
                .take(index % 5 + 1)
                .map(|status| status.path.clone())
                .collect(),
        })
        .collect();
    app.workspaces.push(NamedWorkspace {
        name: app.workspace_name.clone(),
        paths: app.workspace_paths.clone(),
    });
    let mut target = Offscreen::with_fonts(1440.0, 900.0, 1.0, &theme::fonts())
        .expect("offscreen target with embedded fonts");
    let mut ctx = Context::new(theme_value);
    ctx.frame(&mut target, &mut app);
    let pixels = target.snapshot().pixels.clone();
    assert_eq!(pixels.len(), 1440 * 900);
    assert!(pixels.iter().any(|&pixel| pixel != 0));
}

#[test]
fn route_guard_requires_completed_onboarding() {
    let onboarding = Location::parse("/onboarding").expect("onboarding path");
    let home = Location::parse("/").expect("home path");
    assert!(matches!(
        route_guard(false, &home),
        GuardDecision::Redirect(target) if target.path() == "/onboarding"
    ));
    assert!(matches!(
        route_guard(false, &onboarding),
        GuardDecision::Allow
    ));
    assert!(matches!(
        route_guard(true, &onboarding),
        GuardDecision::Redirect(target) if target.path() == "/"
    ));
    assert!(matches!(route_guard(true, &home), GuardDecision::Allow));
}
