// SPDX-License-Identifier: GPL-3.0-or-later

//! Behaviour of the session list, the shell and the terminal appearance.

use std::path::Path;

use mote_terminal::{
    CursorStyle, MAX_COLUMNS, MAX_FONT_SIZE, MAX_ROWS, MAX_SCROLLBACK, MAX_SESSIONS, MIN_COLUMNS,
    MIN_FONT_SIZE, MIN_ROWS, MIN_SCROLLBACK, Rgba, Sessions, Shell, Size, TerminalStyle,
};

fn scope(directory: &str) -> mote_terminal::SessionScope {
    mote_terminal::SessionScope::repository(Path::new(directory))
}

#[test]
fn sessions_open_in_order_and_the_newest_comes_forward() {
    let mut sessions = Sessions::new();
    let first = sessions.open(scope("/one"), "one").expect("room for one");
    let second = sessions.open(scope("/two"), "two").expect("room for two");

    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions.active_id(), Some(second));
    assert_eq!(
        sessions.list().iter().map(|s| s.id()).collect::<Vec<_>>(),
        vec![first, second]
    );
    assert_eq!(sessions.list()[1].title(), "two");
    assert_eq!(sessions.list()[0].scope().directory(), Path::new("/one"));
}

#[test]
fn opening_a_scope_twice_focuses_the_existing_session() {
    let mut sessions = Sessions::new();
    let first = sessions.open(scope("/repo"), "repo").expect("room");
    let other = sessions.open(scope("/other"), "other").expect("room");

    let again = sessions.ensure(&scope("/repo"), "repo").expect("existing");

    assert_eq!(again, first);
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions.active_id(), Some(first));
    assert_ne!(again, other);
}

#[test]
fn the_session_count_is_bounded() {
    let mut sessions = Sessions::new();
    for index in 0..MAX_SESSIONS {
        sessions
            .open(scope(&format!("/repo-{index}")), "shell")
            .expect("room");
    }

    assert!(sessions.open(scope("/one-too-many"), "shell").is_err());
    assert_eq!(sessions.len(), MAX_SESSIONS);
}

#[test]
fn closing_moves_the_focus_to_the_neighbour() {
    let mut sessions = Sessions::new();
    let first = sessions.open(scope("/one"), "one").expect("room");
    let second = sessions.open(scope("/two"), "two").expect("room");
    let third = sessions.open(scope("/three"), "three").expect("room");

    assert!(sessions.close(second));
    assert_eq!(sessions.active_id(), Some(third));
    assert_eq!(sessions.len(), 2);

    assert!(sessions.close(third));
    assert_eq!(sessions.active_id(), Some(first));

    assert!(sessions.close(first));
    assert_eq!(sessions.active_id(), None);
    assert!(sessions.is_empty());
    assert!(!sessions.close(first));
}

#[test]
fn a_closed_repository_closes_only_its_own_sessions() {
    let mut sessions = Sessions::new();
    let repository = mote_terminal::SessionScope::repository("/repo");
    let worktree = mote_terminal::SessionScope::worktree("/repo", "/repo-worktree");
    sessions.open(repository.clone(), "repo").expect("room");
    sessions.open(repository.clone(), "repo").expect("room");
    sessions.open(worktree.clone(), "worktree").expect("room");
    sessions
        .open(scope("/elsewhere"), "elsewhere")
        .expect("room");

    assert_eq!(sessions.close_all_in(&repository), 2);
    assert_eq!(sessions.len(), 2);
    assert!(sessions.in_scope(&repository).next().is_none());
    assert_eq!(sessions.in_scope(&worktree).count(), 1);
    assert!(sessions.active_id().is_some());
}

#[test]
fn cycling_walks_the_tabs_and_wraps() {
    let mut sessions = Sessions::new();
    let first = sessions.open(scope("/one"), "one").expect("room");
    let second = sessions.open(scope("/two"), "two").expect("room");
    let third = sessions.open(scope("/three"), "three").expect("room");

    assert_eq!(sessions.cycle(true), Some(first));
    assert_eq!(sessions.cycle(true), Some(second));
    assert_eq!(sessions.cycle(false), Some(first));
    assert_eq!(sessions.cycle(false), Some(third));

    assert!(sessions.focus(second));
    assert_eq!(sessions.active().map(|s| s.id()), Some(second));
    assert!(!sessions.focus(mote_terminal::SessionId::new(999)));
}

#[test]
fn a_session_records_its_state_and_size() {
    let mut sessions = Sessions::new();
    let id = sessions.open(scope("/repo"), "repo").expect("room");

    assert!(
        sessions
            .get(id)
            .expect("session")
            .state()
            .is_running()
            .eq(&false)
    );
    assert!(sessions.mark_running(id));
    assert!(sessions.get(id).expect("session").state().is_running());

    assert!(sessions.mark_exited(id, Some(3)));
    let state = sessions.get(id).expect("session").state();
    assert!(state.is_finished());
    assert_eq!(state.code(), Some(3));
    assert_eq!(state.error(), None);

    assert!(sessions.mark_failed(id, "the shell is not installed"));
    assert_eq!(
        sessions.get(id).expect("session").state().error(),
        Some("the shell is not installed")
    );

    assert!(sessions.resize(id, Size::new(200, 50)));
    assert_eq!(sessions.get(id).expect("session").size().columns(), 200);
    assert!(!sessions.resize(mote_terminal::SessionId::new(999), Size::DEFAULT));
}

#[test]
fn sizes_stay_inside_the_supported_range() {
    let tiny = Size::new(1, 1);
    assert_eq!(tiny.columns(), MIN_COLUMNS);
    assert_eq!(tiny.rows(), MIN_ROWS);

    let huge = Size::new(5_000, 5_000);
    assert_eq!(huge.columns(), MAX_COLUMNS);
    assert_eq!(huge.rows(), MAX_ROWS);
    assert_eq!(Size::default(), Size::DEFAULT);
}

#[test]
fn a_scope_names_the_repository_it_belongs_to() {
    let repository = mote_terminal::SessionScope::repository("/repo");
    assert_eq!(repository.kind(), mote_terminal::ScopeKind::Repository);
    assert_eq!(repository.repository_root(), Some(Path::new("/repo")));
    assert_eq!(repository.identity(), "repository:/repo");

    let worktree = mote_terminal::SessionScope::worktree("/repo", "/repo-feature");
    assert_eq!(worktree.kind(), mote_terminal::ScopeKind::Worktree);
    assert_eq!(worktree.repository_root(), Some(Path::new("/repo")));
    assert_eq!(worktree.directory(), Path::new("/repo-feature"));
    assert_eq!(worktree.identity(), "worktree:/repo:/repo-feature");

    let workspace = mote_terminal::SessionScope::workspace("/home");
    assert_eq!(workspace.kind(), mote_terminal::ScopeKind::Workspace);
    assert_eq!(workspace.repository_root(), None);
    assert_eq!(workspace.identity(), "workspace:/home");
}

#[test]
fn the_shell_is_read_from_a_setting() {
    let shell = Shell::from_setting("zsh -l").expect("a shell");
    assert_eq!(shell.program(), Path::new("zsh"));
    assert_eq!(shell.args(), ["-l"]);
    assert_eq!(shell.command_line(), "zsh -l");

    assert!(Shell::from_setting("   ").is_none());

    let absolute = Shell::new("/bin/sh", ["-c".to_owned(), "true".to_owned()]);
    #[cfg(unix)]
    assert_eq!(
        absolute.resolve(),
        Some(std::path::PathBuf::from("/bin/sh"))
    );
    #[cfg(not(unix))]
    assert!(absolute.resolve().is_none());
    assert!(
        Shell::new("/nonexistent/shell", Vec::new())
            .resolve()
            .is_none()
    );
    assert!(!Shell::detect().command_line().is_empty());
}

#[test]
fn colours_are_read_and_written_as_hexadecimal() {
    let opaque = Rgba::from_hex("#0d1117").expect("a colour");
    assert_eq!(
        (opaque.red(), opaque.green(), opaque.blue()),
        (0x0d, 0x11, 0x17)
    );
    assert_eq!(opaque.alpha(), 0xff);
    assert_eq!(opaque.to_hex(), "#0d1117");

    let translucent = Rgba::from_hex("0d111780").expect("a colour");
    assert_eq!(translucent.alpha(), 0x80);
    assert_eq!(translucent.to_hex(), "#0d111780");

    assert!(Rgba::from_hex("#0d1").is_none());
    assert!(Rgba::from_hex("#zzzzzz").is_none());
}

#[test]
fn a_ghostty_configuration_is_imported_where_mote_draws_it() {
    let text = "\
# Ghostty configuration
font-family = \"JetBrains Mono\"
font-size = 14.4
cursor-style = bar
cursor-style-blink = true
scrollback-limit = 1200000
background = #0d1117
foreground = #e6edf3
theme = catppuccin-mocha
window-padding-x = 8
keybind = ctrl+shift+t=new_tab
not a setting
";
    let imported = mote_terminal::style::import(text);

    assert_eq!(imported.applied(), 8);
    assert_eq!(
        imported.ignored(),
        ["window-padding-x", "keybind", "not a setting"]
    );
    assert!(!imported.is_empty());

    let style = imported.into_style();
    assert_eq!(style.font_family(), "JetBrains Mono");
    assert_eq!(style.font_size(), 14);
    assert_eq!(style.cursor(), CursorStyle::Bar);
    assert!(style.blink());
    assert_eq!(style.scrollback(), 10_000);
    assert_eq!(
        style.background().map(Rgba::to_hex).as_deref(),
        Some("#0d1117")
    );
    assert_eq!(
        style.foreground().map(Rgba::to_hex).as_deref(),
        Some("#e6edf3")
    );
    assert_eq!(style.theme(), Some("catppuccin-mocha"));
}

#[test]
fn imported_values_are_kept_inside_the_supported_range() {
    let text = "font-size = 200\nscrollback-limit = 1\ncursor-style = diagonal\n";
    let imported = mote_terminal::style::import(text);

    assert_eq!(imported.applied(), 2);
    assert_eq!(imported.ignored(), ["cursor-style"]);

    let style = imported.style();
    assert_eq!(style.font_size(), MAX_FONT_SIZE);
    assert_eq!(style.scrollback(), MIN_SCROLLBACK);
    assert_eq!(style.cursor(), CursorStyle::Block);
}

#[test]
fn an_empty_configuration_changes_nothing() {
    let imported = mote_terminal::style::import("# nothing here\n\n");
    assert!(imported.is_empty());
    assert_eq!(imported.applied(), 0);
    assert_eq!(imported.style(), &TerminalStyle::default());
    assert_eq!(TerminalStyle::default().scrollback(), 10_000);
    assert_eq!(
        TerminalStyle::default().scrollback().max(MAX_SCROLLBACK),
        MAX_SCROLLBACK
    );
    assert_eq!(TerminalStyle::default().font_size().max(MIN_FONT_SIZE), 13);
    assert_eq!(MIN_FONT_SIZE, 6);
}
