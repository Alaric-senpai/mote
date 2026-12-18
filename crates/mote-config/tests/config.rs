// SPDX-License-Identifier: GPL-3.0-or-later

//! Behaviour tests for the settings format, settings, session state, directory
//! resolution and the file store.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use mote_config::{
    Density, GitBinary, Mode, Paths, Protocol, SCHEMA_VERSION, Settings, State, Store, Table,
    Theme, WindowState,
};

/// A directory that is removed when the test ends.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "mote-config-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("the scratch directory is created");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn a_table_round_trips_through_its_text_form() {
    let mut table = Table::new();
    table.set("meta", "schema", "1");
    table.set("appearance", "theme", "dark");
    table.set("appearance", "density", "compact");
    table.set("labels", "note", "a value with = an equals sign");
    table.set_list(
        "recent",
        "repositories",
        &["/srv/one".to_owned(), "/srv/two".to_owned()],
    );

    let text = table.render();
    assert!(text.contains("[appearance]"));
    assert!(text.contains("theme = dark"));

    let mut parsed = Table::parse(&text).expect("the document is readable");
    assert_eq!(parsed, table);
    assert_eq!(parsed.get("appearance", "theme"), Some("dark"));
    assert_eq!(
        parsed.get("labels", "note"),
        Some("a value with = an equals sign")
    );
    assert_eq!(
        parsed.list("recent", "repositories"),
        vec!["/srv/one".to_owned(), "/srv/two".to_owned()]
    );
    assert_eq!(
        parsed.section_names(),
        vec!["meta", "appearance", "labels", "recent"]
    );
    assert_eq!(parsed.keys("appearance"), vec!["theme", "density"]);
    assert!(parsed.contains("labels", "note"));
    assert!(parsed.remove("labels", "note"));
    assert!(!parsed.remove("labels", "note"));
}

#[test]
fn a_table_escapes_control_characters() {
    let mut table = Table::new();
    table.set(
        "general",
        "note",
        "line one\nline two\twith a tab\\and a slash",
    );
    let text = table.render();
    assert!(!text.contains("line two\n"), "a newline must be escaped");
    let parsed = Table::parse(&text).expect("the document is readable");
    assert_eq!(
        parsed.get("general", "note"),
        Some("line one\nline two\twith a tab\\and a slash")
    );
}

#[test]
fn a_table_reports_the_line_that_cannot_be_read() {
    let cases = [
        ("[appearance\ntheme = dark", 1),
        ("theme dark", 1),
        ("[appearance]\nba d = dark", 2),
        ("[appearance]\ntheme = bad\\escape", 2),
        ("[bad name!]\ntheme = dark", 1),
    ];
    for (text, line) in cases {
        let error = Table::parse(text).expect_err("the document is not readable");
        assert_eq!(error.line, line, "for {text:?}");
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn a_table_ignores_comments_and_blank_lines() {
    let table = Table::parse(
        "# the settings file\n\n[appearance]\n\n  # a section comment\ntheme = light\n",
    )
    .expect("the document is readable");
    assert_eq!(table.get("appearance", "theme"), Some("light"));
    assert_eq!(table.section_names(), vec!["appearance"]);
}

#[test]
fn a_table_reads_typed_values_with_fallbacks() {
    let table =
        Table::parse("top = 1\n[values]\nflag = yes\noff = 0\ncount = 42\nratio = not a number\n")
            .expect("the document is readable");

    assert_eq!(table.get("", "top"), Some("1"));
    assert!(table.bool_or("values", "flag", false));
    assert!(!table.bool_or("values", "off", true));
    assert!(table.bool_or("values", "missing", true));
    assert_eq!(table.u64_or("values", "count", 0), 42);
    assert_eq!(table.u64_or("values", "count", 7), 42);
    assert_eq!(table.u64_or("values", "missing", 7), 7);
    assert!((table.f32_or("values", "ratio", 1.5) - 1.5).abs() < f32::EPSILON);
    assert_eq!(table.string_or("values", "missing", "fallback"), "fallback");
}

#[test]
fn the_default_settings_survive_a_round_trip() {
    let settings = Settings::default();
    let table = settings.to_table();
    assert_eq!(
        table.get("meta", "schema"),
        Some(SCHEMA_VERSION.to_string().as_str())
    );
    let restored = Settings::from_table(&table);
    assert_eq!(restored, settings);

    let reparsed = Settings::from_table(
        &Table::parse(&table.render()).expect("the rendered settings are readable"),
    );
    assert_eq!(reparsed, settings);
}

#[test]
fn settings_read_every_choice_and_fall_back_on_unknown_values() {
    let table = Table::parse(
        "[appearance]\ntheme = light\ndensity = compact\ngraph-lanes = false\n\
         [git]\nbinary = bundled\nprotocol = ssh\n\
         [integrations]\nprotocol = ssh\neditor-command = code\n\
         [terminal]\nfont-size = 16\nscrollback = 20000\n\
         [shortcuts]\nopen-settings = Ctrl+comma\n",
    )
    .expect("the document is readable");
    let settings = Settings::from_table(&table);

    assert_eq!(settings.appearance.theme, Theme::Light);
    assert_eq!(settings.appearance.density, Density::Compact);
    assert!(!settings.appearance.graph_lanes);
    assert_eq!(settings.git.binary, GitBinary::Bundled);
    assert_eq!(settings.integrations.protocol, Protocol::Ssh);
    assert_eq!(
        settings.integrations.editor_command.as_deref(),
        Some("code")
    );
    assert_eq!(settings.terminal.font_size, 16);
    assert_eq!(settings.terminal.scrollback, 20_000);
    assert_eq!(settings.shortcut("open-settings"), Some("Ctrl+comma"));
    // A value the version does not know keeps the default rather than failing.
    assert!(settings.general.restore_session);

    let unknown = Table::parse("[appearance]\ntheme = ultraviolet\n[git]\nbinary = mercury\n")
        .expect("the document is readable");
    let settings = Settings::from_table(&unknown);
    assert_eq!(settings.appearance.theme, Theme::System);
    assert_eq!(settings.git.binary, GitBinary::System);
}

#[test]
fn settings_keep_shortcut_overrides_and_drop_empty_ones() {
    let mut settings = Settings::default();
    assert_eq!(settings.shortcut("commit"), None);

    settings.set_shortcut("commit", "Ctrl+Enter");
    settings.set_shortcut("close-tab", "Ctrl+w");
    assert_eq!(settings.shortcut("commit"), Some("Ctrl+Enter"));
    assert_eq!(settings.shortcuts.len(), 2);

    settings.set_shortcut("commit", "Ctrl+Shift+Enter");
    assert_eq!(settings.shortcuts.len(), 2);
    assert_eq!(settings.shortcut("commit"), Some("Ctrl+Shift+Enter"));

    settings.set_shortcut("commit", "");
    assert_eq!(settings.shortcut("commit"), None);
    assert_eq!(settings.shortcuts.len(), 1);

    let restored = Settings::from_table(&settings.to_table());
    assert_eq!(restored, settings);
}

#[test]
fn an_empty_file_gives_the_default_settings() {
    let settings = Settings::from_table(&Table::parse("").expect("an empty document is readable"));
    assert_eq!(settings, Settings::default());
}

#[test]
fn recent_repositories_move_to_the_front_and_respect_the_limit() {
    let mut state = State::default();
    state.remember_repository("/srv/one", 3);
    state.remember_repository("/srv/two", 3);
    state.remember_repository("/srv/three", 3);
    state.remember_repository("/srv/four", 3);
    assert_eq!(
        state.recent_repositories,
        vec!["/srv/four", "/srv/three", "/srv/two"]
    );

    state.remember_repository("/srv/two", 3);
    assert_eq!(
        state.recent_repositories,
        vec!["/srv/two", "/srv/four", "/srv/three"]
    );

    assert!(state.forget_repository("/srv/four"));
    assert!(!state.forget_repository("/srv/four"));
    assert_eq!(state.recent_repositories.len(), 2);

    state.remember_workspace("/srv/workspace", 20);
    assert_eq!(state.recent_workspaces, vec!["/srv/workspace"]);
    assert!(state.forget_workspace("/srv/workspace"));
    assert!(state.recent_workspaces.is_empty());
}

#[test]
fn an_interrupted_session_offers_the_previous_repositories() {
    let mut state = State::default();
    state.remember_repository("/srv/one", 20);
    state.open_repositories = vec!["/srv/one".to_owned()];
    state.workspace = Some("/srv/workspace".to_owned());
    state.mark_open();

    let restored = State::from_table(&Table::parse(&state.to_table().render()).expect("readable"));
    assert!(restored.interrupted());
    assert_eq!(restored.recoverable(), ["/srv/one"]);
    assert_eq!(restored.workspace.as_deref(), Some("/srv/workspace"));

    let mut closed = restored.clone();
    closed.mark_closed();
    assert!(!closed.interrupted());
    assert!(closed.recoverable().is_empty());
    assert!(closed.open_repositories.is_empty());
    assert_eq!(closed.workspace, None);
    // The recent list survives a clean close.
    assert_eq!(closed.recent_repositories, vec!["/srv/one"]);
}

#[test]
fn the_window_state_round_trips() {
    let mut state = State::default();
    assert_eq!(state.window, WindowState::default());
    state.window = WindowState {
        width: 1600,
        height: 1000,
        maximized: true,
    };
    let restored = State::from_table(&state.to_table());
    assert_eq!(restored.window, state.window);
    assert_eq!(restored.window.width, 1600);
    assert!(restored.window.maximized);
}

#[test]
fn portable_mode_follows_a_data_folder_beside_the_executable() {
    let scratch = Scratch::new("portable");
    let installation = scratch.path().join("mote");
    fs::create_dir_all(&installation).expect("the installation folder is created");

    let system = Paths::discover(&installation);
    assert_eq!(system.mode(), Mode::System);
    assert!(!system.is_portable());

    fs::create_dir_all(installation.join(mote_config::PORTABLE_DATA_DIRECTORY))
        .expect("the data folder is created");
    let portable = Paths::discover(&installation);
    assert_eq!(portable.mode(), Mode::Portable);
    assert!(portable.is_portable());
    assert_eq!(portable.config_dir(), installation.join("data"));
    assert_eq!(portable.data_dir(), installation.join("data"));
    assert!(
        portable
            .settings_path()
            .starts_with(installation.join("data"))
    );
    assert!(portable.state_path().starts_with(installation.join("data")));
    assert!(portable.logs_dir().starts_with(installation.join("data")));
    assert_eq!(Mode::Portable.label(), "Portable");
}

#[test]
fn the_store_creates_the_directories_and_round_trips_both_files() {
    let scratch = Scratch::new("store");
    let paths = Paths::portable(scratch.path());
    let store = Store::new(paths.clone());
    assert_eq!(store.paths().mode(), Mode::Portable);

    let (settings, error) = store.load_settings_or_default();
    assert!(error.is_none());
    assert_eq!(settings, Settings::default());

    let mut custom = Settings::default();
    custom.appearance.theme = Theme::Dark;
    custom.git.default_branch = "trunk".to_owned();
    custom.set_shortcut("commit", "Ctrl+Enter");
    store
        .save_settings(&custom)
        .expect("the settings are written");
    assert_eq!(
        store.load_settings().expect("the settings are read"),
        custom
    );
    assert!(paths.settings_path().is_file());
    assert!(
        !paths.settings_path().with_extension("tmp").exists(),
        "no temporary file is left behind"
    );

    let mut state = State::default();
    state.remember_repository("/srv/repo", 20);
    state.mark_open();
    store.save_state(&state).expect("the state is written");
    let restored = store.load_state().expect("the state is read");
    assert_eq!(restored, state);
    assert!(paths.state_path().is_file());

    fs::remove_file(paths.settings_path()).expect("the settings file is removed");
    assert_eq!(
        store
            .load_settings()
            .expect("a missing file reads as defaults"),
        Settings::default()
    );
}

#[test]
fn an_unreadable_file_is_kept_aside_and_the_defaults_apply() {
    let scratch = Scratch::new("invalid");
    let paths = Paths::portable(scratch.path());
    let store = Store::new(paths.clone());
    paths.ensure().expect("the directories exist");

    let broken = "this is not a settings file\n";
    fs::write(paths.settings_path(), broken).expect("the broken file is written");

    let (settings, error) = store.load_settings_or_default();
    assert_eq!(settings, Settings::default());
    let error = error.expect("the failure is reported");
    assert!(matches!(error, mote_config::StoreError::Format { .. }));
    assert!(!error.to_string().is_empty());

    let aside = paths.settings_path().with_extension("invalid");
    assert_eq!(
        fs::read_to_string(&aside).expect("the broken file is kept"),
        broken
    );
    assert!(!paths.settings_path().exists());

    fs::write(paths.state_path(), "[window]\nwidth = not a number\n").expect("state is written");
    let (state, error) = store.load_state_or_default();
    assert!(
        error.is_none(),
        "an unreadable value falls back to the default"
    );
    assert_eq!(state.window.width, WindowState::default().width);
}

#[test]
fn every_choice_exposes_a_key_and_a_label() {
    for theme in [Theme::System, Theme::Dark, Theme::Light] {
        assert_eq!(Theme::from_key(theme.key()), Some(theme));
        assert!(!theme.label().is_empty());
    }
    for density in [Density::Comfortable, Density::Compact] {
        assert_eq!(Density::from_key(density.key()), Some(density));
        assert!(!density.label().is_empty());
    }
    for binary in [GitBinary::System, GitBinary::Bundled] {
        assert_eq!(GitBinary::from_key(binary.key()), Some(binary));
        assert!(!binary.label().is_empty());
    }
    for protocol in [Protocol::Https, Protocol::Ssh] {
        assert_eq!(Protocol::from_key(protocol.key()), Some(protocol));
        assert!(!protocol.label().is_empty());
    }
    assert_eq!(Theme::from_key("nonsense"), None);
    assert_eq!(Protocol::from_key("ftp"), None);
    assert_eq!(Mode::System.label(), "System");
    assert!(!Settings::default().to_string().is_empty());
}
