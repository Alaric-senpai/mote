// SPDX-License-Identifier: GPL-3.0-or-later

//! The application shell: custom title bar, icon rail, content area,
//! terminal dock handle and status bar, plus the window entry point.

use std::path::PathBuf;

use cpui::{App, IconName, Options, Style, Ui};
use mote_workspace::{BulkOutcome, RepositoryStatus, SearchHit};

use crate::components::{self, Colour};
use crate::theme;

/// Which view the shell is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Home.
    Home,
    /// The changes and diff viewer.
    Changes,
    /// The merge conflict resolver.
    Conflict,
    /// The interactive rebase workspace.
    Rebase,
    /// The stash and patch manager.
    Stash,
    /// Repository settings and remotes.
    Settings,
    /// The tag and release manager.
    Tag,
    /// The git bisect workspace.
    Bisect,
    /// The branches manager.
    Branches,
    /// The branch compare view.
    Compare,
    /// The merge dialog.
    Merge,
    /// Reset, revert and cherry-pick dialogs.
    Dialogs,
    /// The context menus catalogue.
    Menus,
    /// The Git hooks screen.
    Hooks,
    /// The file tree browser.
    FileTree,
    /// The reflog and recovery workspace.
    Reflog,
    /// The submodules and LFS screen.
    Submodules,
    /// File history and blame.
    History,
    /// The token and component gallery.
    Gallery,
    /// Repository workspace with commit graph and inspector.
    Workspace,
    /// The repositories overview listing every configured repository.
    Repositories,
    /// The worktrees screen for the open repository.
    Worktrees,
    /// The multi-repository workspaces screen.
    MultiWorkspace,
    /// The create worktree dialog and worktree switcher.
    WorktreeSwitcher,
    /// The cross-repository search results.
    CrossSearch,
    /// The workspace editor.
    WorkspaceEditor,
    /// The bulk operation results.
    BulkResults,
    /// First-time setup, with its own window chrome.
    Onboarding,
}

impl Screen {
    /// Resolves a design view identifier into a screen.
    pub fn from_view(view: &str) -> Option<Self> {
        match view {
            "home" | "01" => Some(Self::Home),
            "gallery" | "00" => Some(Self::Gallery),
            "workspace" | "03" | "14" => Some(Self::Workspace),
            "changes" | "04" => Some(Self::Changes),
            "conflict" | "08" => Some(Self::Conflict),
            "rebase" | "16" => Some(Self::Rebase),
            "stash" | "19" => Some(Self::Stash),
            "settings" | "25" => Some(Self::Settings),
            "tag" | "20" => Some(Self::Tag),
            "bisect" | "26" => Some(Self::Bisect),
            "reflog" | "23" => Some(Self::Reflog),
            "branches" | "27" => Some(Self::Branches),
            "compare" | "28" => Some(Self::Compare),
            "merge" | "29" => Some(Self::Merge),
            "dialogs" | "30" => Some(Self::Dialogs),
            "menus" | "38" => Some(Self::Menus),
            "hooks" | "51" => Some(Self::Hooks),
            "filetree" | "52" => Some(Self::FileTree),
            "submodules" | "22" => Some(Self::Submodules),
            "history" | "21" => Some(Self::History),
            "repositories" | "02" => Some(Self::Repositories),
            "worktrees" | "07" => Some(Self::Worktrees),
            "multi-workspace" | "13" => Some(Self::MultiWorkspace),
            "switcher" | "37" => Some(Self::WorktreeSwitcher),
            "cross-search" | "41" => Some(Self::CrossSearch),
            "workspace-editor" | "46" => Some(Self::WorkspaceEditor),
            "bulk-results" | "47" => Some(Self::BulkResults),
            "onboarding" | "17" => Some(Self::Onboarding),
            _ => None,
        }
    }

    /// Whether the screen draws its own repository chrome.
    pub fn is_repository(self) -> bool {
        matches!(
            self,
            Self::Workspace
                | Self::Changes
                | Self::Conflict
                | Self::Rebase
                | Self::Stash
                | Self::Tag
                | Self::Settings
                | Self::Bisect
                | Self::Branches
                | Self::Compare
                | Self::Merge
                | Self::Dialogs
                | Self::Menus
                | Self::Hooks
                | Self::FileTree
                | Self::Reflog
                | Self::History
                | Self::Submodules
                | Self::Worktrees
                | Self::WorktreeSwitcher
        )
    }
}

/// A named group of repositories shown in the workspaces screen.
#[derive(Debug, Clone)]
pub struct NamedWorkspace {
    /// The workspace name.
    pub name: String,
    /// The repositories belonging to it.
    pub paths: Vec<PathBuf>,
}

/// The whole application state held by the shell.
#[derive(Debug)]
pub struct MoteApp {
    /// The current view.
    pub screen: Screen,
    /// Whether first-time setup has been completed.
    pub onboarding_completed: bool,
    /// Client-side route state owned by the shell.
    pub router: Option<leaf_router::Router<crate::Route>>,
    /// A route change requested by a view during the current frame.
    pub pending_route: Option<crate::Route>,
    /// The title-bar search text.
    pub search: String,
    /// The scope shown in the title bar.
    pub scope: String,
    /// The selected attention filter.
    pub attention: u8,
    /// Gallery toggle specimen.
    pub notify: bool,
    /// Gallery checkbox specimen.
    pub compact_rows: bool,
    /// Gallery density specimen.
    pub density_choice: u8,
    /// A minimize request from the title bar, applied in the update phase
    /// where the window operation is available.
    pub(crate) pending_minimize: bool,
    /// Path of the repository loaded in the background, when requested.
    pub repo_path: Option<std::path::PathBuf>,
    /// Repository data loaded on a worker thread, when available.
    pub repo_snapshot: Option<crate::worker::RepoSnapshot>,
    /// Error text from the last background repository load, when it failed.
    pub repo_error: Option<String>,
    /// Channel of the in-flight background repository load, when running.
    pub(crate) repo_rx:
        Option<std::sync::mpsc::Receiver<Result<crate::worker::RepoSnapshot, String>>>,
    /// Live status of every repository in the loaded workspace.
    pub workspace_statuses: Option<Vec<mote_workspace::RepositoryStatus>>,
    /// Channel of the in-flight workspace inspection, when running.
    pub(crate) workspace_rx: Option<std::sync::mpsc::Receiver<mote_workspace::RepositoryStatus>>,
    /// Whether the repositories-page add-local panel is open.
    pub repo_scan_open: bool,
    /// Folder entered for the local repository scan.
    pub repo_scan_root: String,
    /// Repositories found by the last local scan.
    pub repo_scan_results: Option<Vec<crate::onboarding::ScannedRepo>>,
    /// Error from the last local scan, when it failed.
    pub repo_scan_error: Option<String>,
    /// Repositories selected in the local scan results.
    pub repo_scan_selected: Vec<String>,
    /// Whether the current local scan feeds the workspace editor.
    pub repo_scan_into_editor: bool,
    /// Channel of the in-flight local repository scan, when running.
    pub(crate) repo_scan_rx:
        Option<std::sync::mpsc::Receiver<Result<Vec<crate::onboarding::ScannedRepo>, String>>>,
    /// The current onboarding step, from one to three.
    pub onboarding_step: u32,
    /// Folder shown in the onboarding scan field.
    pub onboarding_root: String,
    /// Repositories found by the last onboarding scan.
    pub onboarding_repos: Option<Vec<crate::onboarding::ScannedRepo>>,
    /// Error text from the last onboarding scan, when it failed.
    pub onboarding_error: Option<String>,
    /// Repositories the user cleared in the onboarding scan list.
    pub onboarding_deselected: Vec<String>,
    /// Providers connected during onboarding.
    pub onboarding_connected: Vec<String>,
    /// Channel of the in-flight onboarding folder scan, when running.
    pub(crate) onboarding_rx:
        Option<std::sync::mpsc::Receiver<Result<Vec<crate::onboarding::ScannedRepo>, String>>>,
    /// Name of the active workspace.
    pub workspace_name: String,
    /// Repositories registered in the active workspace.
    pub workspace_paths: Vec<PathBuf>,
    /// Every workspace known to this run.
    pub workspaces: Vec<NamedWorkspace>,
    /// Filter text for the repositories screen.
    pub repo_filter: String,
    /// Selected status filter on the repositories screen (0 all, 1 dirty, 2 conflict, 3 failed).
    pub repo_status_filter: u8,
    /// Repositories selected for bulk actions.
    pub selected_repositories: Vec<PathBuf>,
    /// The repository whose details are open in the workspaces screen.
    pub selected_repository: Option<PathBuf>,
    /// Cross-repository search query.
    pub search_query: String,
    /// Search hits loaded on a worker.
    pub search_results: Option<Vec<SearchHit>>,
    /// Search error text, when the search failed.
    pub search_error: Option<String>,
    /// Selected kind filter on the cross-repository search screen.
    pub search_filter: u8,
    /// Selected search hit index for the preview panel.
    pub search_selected: Option<usize>,
    /// Channel of the in-flight cross-repository search.
    pub(crate) search_rx: Option<std::sync::mpsc::Receiver<Vec<SearchHit>>>,
    /// Outcomes of the last bulk operation.
    pub bulk_outcomes: Option<Vec<BulkOutcome>>,
    /// Label of the last bulk operation.
    pub bulk_operation: Option<String>,
    /// Selected result filter on the bulk results screen.
    pub bulk_filter: u8,
    /// Channel of the in-flight bulk operation.
    pub(crate) bulk_rx: Option<std::sync::mpsc::Receiver<Vec<BulkOutcome>>>,
    /// New worktree form fields.
    pub worktree_name: String,
    /// New worktree folder field.
    pub worktree_path: String,
    /// New worktree branch field.
    pub worktree_branch: String,
    /// The worktree selected in the worktrees screen, by path.
    pub selected_worktree: Option<PathBuf>,
    /// Workspace editor name field.
    pub editor_name: String,
    /// Workspace editor member paths.
    pub editor_paths: Vec<PathBuf>,
    /// Paths available to add to the workspace editor.
    pub editor_available: Vec<PathBuf>,
    /// A short status line about the last completed background operation.
    pub status_message: Option<String>,
    /// A configuration persistence notice, when saving state failed.
    pub config_notice: Option<String>,
}

impl Default for MoteApp {
    fn default() -> Self {
        Self {
            screen: Screen::Onboarding,
            onboarding_completed: false,
            router: Some(leaf_router::Router::new(crate::Route::Onboarding)),
            pending_route: None,
            search: String::new(),
            scope: "All repositories".to_owned(),
            attention: 0,
            notify: true,
            compact_rows: true,
            density_choice: 0,
            pending_minimize: false,
            repo_path: None,
            repo_snapshot: None,
            repo_error: None,
            repo_rx: None,
            workspace_statuses: None,
            workspace_rx: None,
            repo_scan_open: false,
            repo_scan_root: String::new(),
            repo_scan_results: None,
            repo_scan_error: None,
            repo_scan_selected: Vec::new(),
            repo_scan_into_editor: false,
            repo_scan_rx: None,
            onboarding_step: 1,
            onboarding_root: "~/projects".to_owned(),
            onboarding_repos: None,
            onboarding_error: None,
            onboarding_deselected: Vec::new(),
            onboarding_connected: Vec::new(),
            onboarding_rx: None,
            workspace_name: "Workspace".to_owned(),
            workspace_paths: Vec::new(),
            workspaces: Vec::new(),
            repo_filter: String::new(),
            repo_status_filter: 0,
            selected_repositories: Vec::new(),
            selected_repository: None,
            search_query: String::new(),
            search_results: None,
            search_error: None,
            search_filter: 0,
            search_selected: None,
            search_rx: None,
            bulk_outcomes: None,
            bulk_operation: None,
            bulk_filter: 0,
            bulk_rx: None,
            worktree_name: String::new(),
            worktree_path: String::new(),
            worktree_branch: String::new(),
            selected_worktree: None,
            editor_name: String::new(),
            editor_paths: Vec::new(),
            editor_available: Vec::new(),
            status_message: None,
            config_notice: None,
        }
    }
}

impl MoteApp {
    /// Creates the app showing the given view.
    pub fn for_screen(screen: Screen) -> Self {
        let mut app = Self {
            screen,
            ..Self::default()
        };
        if !screen.is_repository() && screen != Screen::Onboarding {
            app.onboarding_completed = true;
            let path = match screen {
                Screen::Gallery => "/gallery",
                Screen::Repositories => "/repositories",
                Screen::MultiWorkspace => "/workspaces",
                Screen::CrossSearch => "/search",
                Screen::WorkspaceEditor => "/workspace-editor",
                Screen::BulkResults => "/bulk",
                _ => "/",
            };
            if let Ok(router) = leaf_router::Router::from_path(path) {
                app.router = Some(router);
            }
        }
        app
    }

    /// Requests a route change for the next navigation pass.
    pub fn navigate(&mut self, route: crate::Route) {
        self.pending_route = Some(route);
    }

    /// Marks first-time setup complete, persists the choice and opens Home.
    pub fn finish_onboarding(&mut self) {
        self.onboarding_completed = true;
        self.onboarding_step = 1;
        let store = mote_config::Store::system();
        let (mut settings, _) = store.load_settings_or_default();
        settings.general.onboarding_completed = true;
        if let Err(error) = store.save_settings(&settings) {
            self.config_notice = Some(error.to_string());
        }
        self.navigate(crate::Route::Home);
    }

    /// Begins loading the repository at `path` on a background worker.
    pub fn open_repository(&mut self, path: std::path::PathBuf) {
        self.repo_path = Some(path.clone());
        self.repo_snapshot = None;
        self.repo_error = None;
        self.repo_rx = Some(crate::worker::spawn_load(path.clone()));
        self.selected_worktree = None;
        if !self.workspace_paths.iter().any(|entry| entry == &path) {
            self.workspace_paths.push(path);
        }
        self.remember_repository_in_workspace();
    }

    /// Persists the active repository list into the session state.
    pub fn remember_repository_in_workspace(&mut self) {
        let store = mote_config::Store::system();
        let (mut state, _) = store.load_state_or_default();
        state.recent_repositories = self
            .workspace_paths
            .iter()
            .map(|path| path.display().to_string())
            .collect();
        state.open_repositories = state.recent_repositories.clone();
        state.workspace = Some(self.workspace_name.clone());
        if let Err(error) = store.save_state(&state) {
            self.config_notice = Some(error.to_string());
        }
    }

    /// Loads persisted session state into the app at startup.
    pub fn load_persisted(&mut self) {
        let store = mote_config::Store::system();
        let (settings, settings_error) = store.load_settings_or_default();
        self.onboarding_completed = settings.general.onboarding_completed;
        let (state, error) = store.load_state_or_default();
        self.config_notice = settings_error.or(error).map(|error| error.to_string());
        let start = if self.onboarding_completed {
            "/"
        } else {
            "/onboarding"
        };
        if let Ok(router) = leaf_router::Router::from_path(start) {
            self.router = Some(router);
        }
        if let Some(name) = state.workspace {
            self.workspace_name = name;
        }
        let paths: Vec<PathBuf> = state
            .recent_repositories
            .into_iter()
            .map(PathBuf::from)
            .filter(|path| path.exists())
            .collect();
        if !paths.is_empty() {
            self.workspace_paths = paths.clone();
            self.workspaces = vec![NamedWorkspace {
                name: self.workspace_name.clone(),
                paths: paths.clone(),
            }];
            self.refresh_workspace();
        }
    }

    /// Starts scanning a local folder for repositories to add.
    pub fn start_repo_scan(&mut self) {
        let root = self.repo_scan_root.trim().to_owned();
        if root.is_empty() {
            self.repo_scan_error = Some("Enter a folder to scan.".to_owned());
            self.repo_scan_results = Some(Vec::new());
            return;
        }
        self.repo_scan_error = None;
        self.repo_scan_results = None;
        self.repo_scan_selected.clear();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = mote_workspace::scan_for_repositories(&root);
            let _ = tx.send(result);
        });
        self.repo_scan_rx = Some(rx);
    }

    /// Applies a completed local repository scan result, if ready.
    pub fn poll_repo_scan(&mut self) {
        let Some(rx) = &self.repo_scan_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(repos)) => {
                if self.repo_scan_into_editor {
                    let found = repos.len();
                    for repo in repos {
                        if !self.editor_available.iter().any(|p| p == &repo.path) {
                            self.editor_available.push(repo.path.clone());
                        }
                        if !self.editor_paths.iter().any(|p| p == &repo.path) {
                            self.editor_paths.push(repo.path);
                        }
                    }
                    self.repo_scan_into_editor = false;
                    self.repo_scan_open = false;
                    self.repo_scan_results = None;
                    self.repo_scan_error = None;
                    self.status_message = Some(match found {
                        0 => "No Git repositories were found in that folder.".to_owned(),
                        1 => "Added 1 repository to the workspace draft.".to_owned(),
                        n => format!("Added {n} repositories to the workspace draft."),
                    });
                    self.repo_scan_rx = None;
                    return;
                }
                self.repo_scan_results = Some(repos);
                self.repo_scan_error = None;
                self.repo_scan_rx = None;
            }
            Ok(Err(error)) => {
                self.repo_scan_into_editor = false;
                self.repo_scan_error = Some(error);
                self.repo_scan_results = Some(Vec::new());
                self.repo_scan_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.repo_scan_into_editor = false;
                self.repo_scan_error = Some("The folder scan did not complete.".to_owned());
                self.repo_scan_results = Some(Vec::new());
                self.repo_scan_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    /// Adds selected scanned repositories to the active workspace.
    pub fn add_scanned_repositories(&mut self) {
        let Some(results) = &self.repo_scan_results else {
            return;
        };
        let selected: Vec<PathBuf> = results
            .iter()
            .filter(|repo| {
                self.repo_scan_selected
                    .iter()
                    .any(|p| p == &repo.path.display().to_string())
            })
            .map(|repo| repo.path.clone())
            .collect();
        if selected.is_empty() {
            return;
        }
        for path in selected {
            if !self.workspace_paths.iter().any(|p| p == &path) {
                self.workspace_paths.push(path.clone());
            }
            if !self.editor_available.iter().any(|p| p == &path) {
                self.editor_available.push(path.clone());
            }
            if !self.editor_paths.iter().any(|p| p == &path) {
                self.editor_paths.push(path);
            }
        }
        self.remember_repository_in_workspace();
        self.refresh_workspace();
        self.repo_scan_open = false;
        self.repo_scan_results = None;
        self.repo_scan_selected.clear();
        self.repo_scan_error = None;
    }

    /// Adds the repositories selected on the repositories page to the active
    /// workspace.
    pub fn add_selected_to_workspace(&mut self) {
        let selected = self.selected_repositories.clone();
        if selected.is_empty() {
            return;
        }
        let mut added = 0usize;
        for path in selected {
            if !self.workspace_paths.iter().any(|entry| entry == &path) {
                self.workspace_paths.push(path.clone());
                added += 1;
            }
            if !self.editor_available.iter().any(|entry| entry == &path) {
                self.editor_available.push(path.clone());
            }
            if !self.editor_paths.iter().any(|entry| entry == &path) {
                self.editor_paths.push(path);
            }
        }
        self.selected_repositories.clear();
        self.remember_repository_in_workspace();
        self.refresh_workspace();
        self.status_message = Some(match added {
            0 => "The selected repositories are already in this workspace.".to_owned(),
            1 => "Added 1 repository to the workspace.".to_owned(),
            count => format!("Added {count} repositories to the workspace."),
        });
    }

    /// Asks for a folder and opens the repository inside it.
    pub fn open_repository_from_folder(&mut self) {
        let Some(folder) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        self.open_local_folder(folder);
    }

    /// Opens `folder` as a repository, or offers it for scanning.
    pub fn open_local_folder(&mut self, folder: PathBuf) {
        self.repo_scan_root = folder.display().to_string();
        if folder.join(".git").exists() {
            self.open_repository(folder);
            self.screen = Screen::Home;
            self.navigate(crate::Route::Workspace);
            return;
        }
        // The chosen folder is not a repository itself; offer to scan it for
        // repositories instead of scanning on the interface thread.
        self.repo_scan_results = None;
        self.repo_scan_selected.clear();
        self.repo_scan_error = None;
        self.repo_scan_open = true;
        self.status_message = Some(
            "That folder is not a Git repository. Scan it to find repositories inside.".to_owned(),
        );
    }

    /// Asks for a folder, scans it and adds what it finds to the workspace
    /// draft being edited.
    pub fn scan_folder_into_editor(&mut self) {
        let Some(folder) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        self.repo_scan_root = folder.display().to_string();
        self.repo_scan_into_editor = true;
        self.start_repo_scan();
    }

    /// Refreshes the live status of every repository in the active workspace.
    pub fn refresh_workspace(&mut self) {
        let paths = self.workspace_paths.clone();
        if paths.is_empty() {
            self.workspace_statuses = Some(Vec::new());
            self.workspace_rx = None;
            return;
        }
        // Seed placeholder rows so repositories are visible and openable while
        // inspection is still running. Each entry is replaced as its result arrives.
        self.workspace_statuses = Some(paths.iter().map(|path| placeholder_status(path)).collect());
        self.workspace_rx = Some(crate::worker::spawn_workspace_status(paths));
    }

    /// Paths targeted by a bulk action: the selection, or the whole workspace.
    pub fn action_targets(&self) -> Vec<PathBuf> {
        if self.selected_repositories.is_empty() {
            self.workspace_paths.clone()
        } else {
            self.selected_repositories.clone()
        }
    }

    /// Starts a cross-repository search on a worker thread.
    pub fn run_search(&mut self) {
        let query = self.search_query.trim().to_owned();
        if query.is_empty() {
            self.search_results = Some(Vec::new());
            self.search_error = None;
            self.search_selected = None;
            self.search_rx = None;
            return;
        }
        let paths = if self.selected_repositories.is_empty() {
            self.workspace_paths.clone()
        } else {
            self.selected_repositories.clone()
        };
        self.search_results = None;
        self.search_error = None;
        self.search_selected = None;
        self.search_rx = Some(crate::worker::spawn_workspace_search(paths, query, 200));
    }

    /// Starts a bulk operation over the active targets.
    pub fn run_bulk(&mut self, fetch: bool) {
        let paths = self.action_targets();
        let label = if fetch { "Fetch" } else { "Status" };
        self.bulk_operation = Some(label.to_owned());
        self.status_message = Some(format!("{label} in progress"));
        self.bulk_rx = Some(crate::worker::spawn_workspace_bulk(paths, fetch));
    }

    /// Opens the workspace editor for a named workspace.
    pub fn open_workspace_editor(&mut self, name: String, paths: Vec<PathBuf>) {
        self.editor_name = name;
        self.editor_paths = paths;
        let mut available = self.workspace_paths.clone();
        for path in &self.editor_paths {
            if !available.iter().any(|entry| entry == path) {
                available.push(path.clone());
            }
        }
        self.editor_available = available;
        self.navigate(crate::Route::WorkspaceEditor);
    }

    /// Switches the active workspace to the given one.
    pub fn switch_workspace(&mut self, index: usize) {
        if let Some(workspace) = self.workspaces.get(index).cloned() {
            self.workspace_name = workspace.name;
            self.workspace_paths = workspace.paths;
            self.selected_repositories.clear();
            self.selected_repository = None;
            self.selected_worktree = None;
            self.refresh_workspace();
        }
    }

    /// Saves the editor fields into the active workspace.
    pub fn save_workspace_editor(&mut self) {
        let name = if self.editor_name.trim().is_empty() {
            "Workspace".to_owned()
        } else {
            self.editor_name.trim().to_owned()
        };
        self.workspace_name = name.clone();
        self.workspace_paths = self.editor_paths.clone();
        if let Some(existing) = self
            .workspaces
            .iter_mut()
            .find(|workspace| workspace.name == name)
        {
            existing.name = name;
            existing.paths = self.editor_paths.clone();
        } else {
            self.workspaces.push(NamedWorkspace {
                name,
                paths: self.editor_paths.clone(),
            });
        }
        self.selected_repositories.clear();
        self.selected_repository = None;
        self.remember_repository_in_workspace();
        self.refresh_workspace();
        self.navigate(crate::Route::Workspaces);
    }

    /// Live repository statuses, or an empty slice while loading.
    pub fn statuses(&self) -> &[RepositoryStatus] {
        self.workspace_statuses.as_deref().unwrap_or(&[])
    }

    /// Runs one mutating action on a worker thread, when a repository is open.
    pub fn dispatch_action(&mut self, action: crate::worker::RepoAction) {
        if let Some(path) = self.repo_path.clone() {
            self.repo_rx = Some(crate::worker::spawn_action(path, action));
        }
    }

    /// The repository path from the environment, when one was supplied.
    pub fn env_repository_path() -> Option<std::path::PathBuf> {
        std::env::var_os("MOTE_REPO").map(std::path::PathBuf::from)
    }

    /// The workspace repositories from the environment, when supplied.
    ///
    /// `MOTE_WORKSPACE` holds a list of paths in the platform path-list
    /// format. Without it, a single `MOTE_REPO` repository forms a
    /// one-repository workspace.
    pub fn env_workspace_paths() -> Vec<std::path::PathBuf> {
        if let Some(value) = std::env::var_os("MOTE_WORKSPACE") {
            let paths: Vec<std::path::PathBuf> = std::env::split_paths(&value).collect();
            if !paths.is_empty() {
                return paths;
            }
        }
        Self::env_repository_path().into_iter().collect()
    }

    /// Begins inspecting every repository in a workspace in the background.
    pub fn open_workspace(&mut self, paths: Vec<std::path::PathBuf>) {
        self.workspace_statuses = Some(paths.iter().map(|path| placeholder_status(path)).collect());
        self.workspace_rx = Some(crate::worker::spawn_workspace_status(paths));
    }
}

/// Decides whether a navigation is allowed for the current onboarding state.
pub fn route_guard(onboarded: bool, to: &leaf_router::Location) -> leaf_router::GuardDecision {
    if !onboarded && to.path() != "/onboarding" {
        return leaf_router::GuardDecision::Redirect(
            leaf_router::Location::parse("/onboarding").unwrap_or_default(),
        );
    }
    if onboarded && to.path() == "/onboarding" {
        return leaf_router::GuardDecision::Redirect(
            leaf_router::Location::parse("/").unwrap_or_default(),
        );
    }
    leaf_router::GuardDecision::Allow
}

impl App for MoteApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let Some(mut router) = self.router.take() else {
            return;
        };
        let nav = std::rc::Rc::new(leaf_router::Nav::new());
        let route = router.route().clone();
        leaf_router_cpui::with_scope(&router, nav.clone(), || {
            let theme = ui.theme();
            if self.screen.is_repository() {
                ui.column()
                    .w_fill()
                    .h_fill()
                    .bg(theme.background)
                    .children(|ui| {
                        ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                            crate::app::icon_rail(ui, &nav);
                            ui.column().w_fill().h_fill().children(|ui| {
                                crate::repo::render(ui, self);
                            });
                        });
                        crate::app::status_bar(ui, self);
                    });
            } else {
                crate::render(&route, self, ui, &nav);
            }
        });
        let route_before = leaf_router::Route::path(router.route()).to_string();
        if let Some(route) = self.pending_route.take() {
            if self.screen.is_repository() {
                self.screen = Screen::Home;
            }
            nav.push(&route);
        }
        router.retain_layout_scopes(&["shell".to_string()]);
        let onboarded = self.onboarding_completed;
        let _ = router.apply(&nav, |to| route_guard(onboarded, to));
        let route_after = leaf_router::Route::path(router.route()).to_string();
        if route_before != route_after && self.screen.is_repository() {
            self.screen = Screen::Home;
        }
        self.router = Some(router);
    }

    fn update(&mut self, control: &mut cpui::AppControl) {
        crate::onboarding::poll_scan(self);
        self.poll_repo_scan();
        if let Some(rx) = &self.repo_rx {
            match rx.try_recv() {
                Ok(Ok(snapshot)) => {
                    self.repo_snapshot = Some(snapshot);
                    self.repo_error = None;
                    // Keep the receiver alive: a quick snapshot may be followed by a full one.
                }
                Ok(Err(error)) => {
                    self.repo_error = Some(error);
                    self.repo_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.repo_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = &self.workspace_rx {
            loop {
                match rx.try_recv() {
                    Ok(status) => {
                        let statuses = self.workspace_statuses.get_or_insert_with(Vec::new);
                        if let Some(slot) = statuses
                            .iter_mut()
                            .find(|existing| existing.path == status.path)
                        {
                            *slot = status;
                        } else {
                            statuses.push(status);
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        // Mark anything still waiting so the interface never looks stuck.
                        if let Some(statuses) = &mut self.workspace_statuses {
                            for status in statuses.iter_mut() {
                                if status.state == mote_workspace::RepositoryState::Unopened {
                                    status.state = mote_workspace::RepositoryState::Failed;
                                    status.error = Some(
                                        "Inspection did not complete. Refresh to try again."
                                            .to_owned(),
                                    );
                                }
                            }
                        }
                        self.workspace_rx = None;
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                }
            }
        }
        if let Some(rx) = &self.search_rx {
            match rx.try_recv() {
                Ok(hits) => {
                    self.search_results = Some(hits);
                    self.search_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.search_error = Some("Search worker stopped.".to_owned());
                    self.search_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = &self.bulk_rx {
            match rx.try_recv() {
                Ok(outcomes) => {
                    let completed = outcomes.iter().filter(|outcome| outcome.ok).count();
                    let label = self
                        .bulk_operation
                        .clone()
                        .unwrap_or_else(|| "Operation".to_owned());
                    self.status_message =
                        Some(format!("{label}: {completed}/{} completed", outcomes.len()));
                    self.bulk_outcomes = Some(outcomes);
                    self.bulk_rx = None;
                    self.refresh_workspace();
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.status_message = Some("Bulk worker stopped.".to_owned());
                    self.bulk_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.pending_minimize {
            self.pending_minimize = false;
            control.minimize_window(cpui::Window::MAIN);
        }
    }
}

pub(crate) fn title_bar(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .h(36.0)
        .px(12.0)
        .gap(12.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(8.0).items_center().children(|ui| {
                components::dot(ui, Colour(theme.accent), 9.0);
                ui.text("Mote")
                    .font_semibold()
                    .text_size(13.0)
                    .text_color(theme.foreground);
            });
            ui.row().gap(6.0).items_center().children(|ui| {
                if ui
                    .button(app.scope.clone())
                    .small()
                    .icon_end(IconName::ChevronDown)
                    .clicked()
                {
                    app.scope = if app.scope == "All repositories" {
                        app.workspace_name.clone()
                    } else {
                        "All repositories".to_owned()
                    };
                }
                if ui.button("+").small().tooltip("New workspace").clicked() {
                    let paths = app.workspace_paths.clone();
                    app.open_workspace_editor(String::new(), paths);
                }
            });
            ui.spacer();
            ui.row().w(380.0).items_center().children(|ui| {
                ui.text_input(&mut app.search)
                    .placeholder("Search or run a command...")
                    .icon(IconName::Search);
                ui.kbd("Ctrl+K");
            });
            ui.spacer();
            ui.row().gap(8.0).items_center().children(|ui| {
                let names: Vec<String> = app
                    .statuses()
                    .iter()
                    .take(3)
                    .map(|status| status.name.clone())
                    .collect();
                if names.is_empty() {
                    ui.avatar(&app.workspace_name).size(22.0);
                } else {
                    for name in &names {
                        ui.avatar(name).size(22.0);
                    }
                }
                let online = app.workspace_rx.is_none() && app.bulk_rx.is_none();
                components::dot(
                    ui,
                    Colour(if online {
                        theme.success
                    } else {
                        theme.muted_foreground
                    }),
                    8.0,
                );
            });
            ui.row().gap(4.0).items_center().children(|ui| {
                if ui
                    .button("")
                    .ghost()
                    .small()
                    .icon(IconName::Minus)
                    .tooltip("Minimize")
                    .clicked()
                {
                    app.pending_minimize = true;
                }
                if ui
                    .button("")
                    .ghost()
                    .small()
                    .icon(IconName::WindowMaximize)
                    .tooltip("Maximize")
                    .clicked()
                {
                    let maximized = ui.window_maximized();
                    ui.set_window_maximized(!maximized);
                }
                if ui
                    .button("")
                    .ghost()
                    .small()
                    .icon(IconName::Close)
                    .tooltip("Close")
                    .clicked()
                {
                    ui.request_close();
                }
            });
        });
}

pub(crate) fn icon_rail(ui: &mut Ui<'_>, nav: &leaf_router::Nav) {
    let theme = ui.theme();
    let path = leaf_router_cpui::use_pathname().unwrap_or_default();
    ui.column()
        .w(48.0)
        .h_fill()
        .pt(8.0)
        .gap(6.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            if rail_button(ui, IconName::Home, "Home", path == "/") {
                nav.push(&crate::Route::Home);
            }
            if rail_button(
                ui,
                IconName::Folder,
                "Repositories",
                path == "/repositories",
            ) {
                nav.push(&crate::Route::Repositories);
            }
            if rail_button(ui, IconName::Modules, "Workspaces", path == "/workspaces") {
                nav.push(&crate::Route::Workspaces);
            }
            // Phase 6 (Providers): wire the inbox rail entry to the unified
            // provider inbox once provider accounts are connected.
            rail_item(ui, IconName::Inbox, "Inbox", false);
            // Phase 7 (Terminal): open the terminal dock when a session exists.
            rail_item(ui, IconName::Terminal, "Terminal", false);
            ui.spacer();
            // Phase 5 (Accounts): open the accounts manager once account
            // storage and credential prompts are wired.
            rail_item(ui, IconName::Users, "Accounts", false);
            if rail_button(ui, IconName::Gear, "Settings", path == "/gallery") {
                nav.push(&crate::Route::Gallery);
            }
        });
}

/// One rail entry: a 32px box holding a 20px icon, identically sized for
/// every destination. The active destination carries the amber border.
/// This rail is shared by every screen.
fn rail_item(ui: &mut Ui<'_>, icon: IconName, _label: &str, active: bool) {
    let theme = ui.theme();
    let colour = if active {
        theme.accent
    } else {
        theme.muted_foreground
    };
    let border = if active { theme.accent } else { theme.surface };
    ui.container(Style::row())
        .w(32.0)
        .h(32.0)
        .rounded(6.0)
        .border(1.0, border)
        .items_center()
        .justify_center()
        .children(|ui| {
            ui.icon(icon).size(20.0).text_color(colour);
        });
}

/// A clickable rail entry, drawn inside the same 32px box as [`rail_item`]
/// so navigation entries match the others exactly.
fn rail_button(ui: &mut Ui<'_>, icon: IconName, label: &str, active: bool) -> bool {
    let theme = ui.theme();
    let border = if active { theme.accent } else { theme.surface };
    let colour = if active {
        theme.accent
    } else {
        theme.muted_foreground
    };
    let _ = label;
    let (_, response) = ui
        .container(Style::row())
        .w(32.0)
        .h(32.0)
        .rounded(6.0)
        .border(1.0, border)
        .hover(|s| s.bg(theme.muted))
        .items_center()
        .justify_center()
        .children_with_response(|ui| {
            ui.icon(icon).size(20.0).text_color(colour);
        });
    response.clicked()
}

pub(crate) fn terminal_handle(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    // Phase 7 (Terminal): show the live terminal session count from the
    // terminal manager once `mote-terminal` exposes per-repository sessions
    // and the dock can be opened.
    ui.row()
        .w_fill()
        .h(28.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.icon(IconName::Terminal)
                .size(15.0)
                .text_color(theme.muted_foreground);
            ui.text("Terminal")
                .text_size(12.0)
                .text_color(theme.muted_foreground);
            ui.spacer();
            ui.text("Ctrl+`")
                .mono()
                .text_size(11.0)
                .text_color(theme.muted_foreground);
            ui.icon(IconName::ChevronUp)
                .size(14.0)
                .text_color(theme.muted_foreground);
        });
}

fn active_context(app: &MoteApp) -> String {
    let snapshot = app.repo_snapshot.as_ref();
    let path = snapshot
        .map(|snapshot| &snapshot.path)
        .or(app.repo_path.as_ref());
    if let Some(path) = path {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let provider = snapshot
            .map(provider_from_snapshot)
            .unwrap_or_else(|| "No remote".to_owned());
        return format!("Active: {name} · {provider}");
    }
    if !app.workspace_paths.is_empty() {
        return format!(
            "Active: {} · {} repositories",
            app.workspace_name,
            app.workspace_paths.len()
        );
    }
    "Active: no repository".to_owned()
}

fn provider_from_snapshot(snapshot: &crate::worker::RepoSnapshot) -> String {
    snapshot
        .remotes
        .iter()
        .find(|(name, _)| name == "origin")
        .or_else(|| {
            snapshot
                .remotes
                .iter()
                .find(|(_, url)| !url.trim().is_empty())
        })
        .map(|(_, url)| provider_from_url(url))
        .unwrap_or_else(|| "No remote".to_owned())
}

fn placeholder_status(path: &std::path::Path) -> mote_workspace::RepositoryStatus {
    mote_workspace::RepositoryStatus {
        name: path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string()),
        path: path.to_path_buf(),
        state: mote_workspace::RepositoryState::Unopened,
        ..mote_workspace::RepositoryStatus::default()
    }
}

fn provider_from_url(url: &str) -> String {
    let lower = url.to_ascii_lowercase();
    if url.trim().is_empty() {
        "No remote"
    } else if lower.contains("github.com") {
        "GitHub"
    } else if lower.contains("gitlab") {
        "GitLab"
    } else if lower.contains("codeberg.org") {
        "Codeberg"
    } else if lower.contains("forgejo") {
        "Forgejo"
    } else if lower.contains("gitea") {
        "Gitea"
    } else {
        "Git"
    }
    .to_owned()
}

pub(crate) fn status_bar(ui: &mut Ui<'_>, app: &MoteApp) {
    let theme = ui.theme();
    let palette = crate::theme::palette_for(&theme);
    let inspecting = app
        .workspace_statuses
        .as_ref()
        .map(|statuses| {
            statuses
                .iter()
                .filter(|status| status.state == mote_workspace::RepositoryState::Unopened)
                .count()
        })
        .unwrap_or(0);
    let busy = inspecting > 0
        || app.repo_rx.is_some()
        || app.search_rx.is_some()
        || app.bulk_rx.is_some()
        || app.onboarding_rx.is_some()
        || app.repo_scan_rx.is_some();
    let activity = if app.bulk_rx.is_some() {
        let label = app
            .bulk_operation
            .as_deref()
            .unwrap_or("Workspace operation");
        format!("{label} in progress…")
    } else if app.search_rx.is_some() {
        "Searching repositories…".to_owned()
    } else if inspecting > 0 {
        format!("Checking {inspecting} repositories…")
    } else if app.repo_rx.is_some() {
        "Loading repository details…".to_owned()
    } else if app.onboarding_rx.is_some() || app.repo_scan_rx.is_some() {
        "Scanning folders…".to_owned()
    } else {
        app.status_message
            .clone()
            .unwrap_or_else(|| "Ready".to_owned())
    };
    ui.row()
        .w_fill()
        .h(24.0)
        .px(12.0)
        .gap(14.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            ui.row().gap(6.0).items_center().children(|ui| {
                let (colour, label) = if busy {
                    (Colour(theme.accent), "Working")
                } else {
                    (Colour(palette.added), "Ready")
                };
                components::dot(ui, colour, 7.0);
                ui.text(label).text_size(12.0).text_color(colour.0);
            });
            ui.row().gap(6.0).items_center().children(|ui| {
                if busy {
                    let _ = ui.spinner();
                }
                ui.text(activity)
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
            });
            ui.spacer();
            ui.row().gap(6.0).items_center().children(|ui| {
                ui.text(active_context(app))
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                ui.text(format!("v{}", mote_version::version()))
                    .mono()
                    .text_size(12.0)
                    .text_color(theme.accent);
            });
        });
}

/// Launches the window.
pub fn run() -> Result<(), cpui::Error> {
    let (light, _) = theme::light();
    let (dark, _) = theme::dark();
    let options = Options::new("Mote")
        .size(1280.0, 800.0)
        .min_size(960.0, 640.0)
        .themes(light, dark)
        .fonts(theme::fonts())
        .decorations(false)
        .integrated_title_bar(true);
    let mut app = MoteApp::default();
    app.load_persisted();
    if let Some(path) = MoteApp::env_repository_path() {
        app.open_repository(path);
    }
    let workspace_paths = MoteApp::env_workspace_paths();
    if !workspace_paths.is_empty() {
        app.open_workspace(workspace_paths);
    }
    cpui::run(options, app)
}
