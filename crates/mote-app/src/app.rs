// SPDX-License-Identifier: GPL-3.0-or-later

//! The application shell: custom title bar, icon rail, content area,
//! terminal dock handle and status bar, plus the window entry point.

use cpui::{App, IconName, Options, Style, Ui};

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
        )
    }
}

/// The whole application state held by the shell.
#[derive(Debug)]
pub struct MoteApp {
    /// The current view.
    pub screen: Screen,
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
    pending_minimize: bool,
    /// Path of the repository loaded in the background, when requested.
    pub repo_path: Option<std::path::PathBuf>,
    /// Repository data loaded on a worker thread, when available.
    pub repo_snapshot: Option<crate::worker::RepoSnapshot>,
    /// Error text from the last background repository load, when it failed.
    pub repo_error: Option<String>,
    /// Channel of the in-flight background repository load, when running.
    repo_rx: Option<std::sync::mpsc::Receiver<Result<crate::worker::RepoSnapshot, String>>>,
    /// Live status of every repository in the loaded workspace.
    pub workspace_statuses: Option<Vec<mote_workspace::RepositoryStatus>>,
    /// Channel of the in-flight workspace inspection, when running.
    workspace_rx: Option<std::sync::mpsc::Receiver<Vec<mote_workspace::RepositoryStatus>>>,
}

impl Default for MoteApp {
    fn default() -> Self {
        Self {
            screen: Screen::Home,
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
        }
    }
}

impl MoteApp {
    /// Creates the app showing the given view.
    pub fn for_screen(screen: Screen) -> Self {
        Self {
            screen,
            ..Self::default()
        }
    }

    /// Begins loading the repository at `path` on a background worker.
    pub fn open_repository(&mut self, path: std::path::PathBuf) {
        self.repo_path = Some(path.clone());
        self.repo_snapshot = None;
        self.repo_error = None;
        self.repo_rx = Some(crate::worker::spawn_load(path));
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
        self.workspace_statuses = None;
        self.workspace_rx = Some(crate::worker::spawn_workspace_status(paths));
    }
}

impl App for MoteApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.screen.is_repository() {
            crate::repo::render(ui, self);
            return;
        }
        let theme = ui.theme();
        ui.column()
            .w_fill()
            .h_fill()
            .bg(theme.background)
            .children(|ui| {
                title_bar(ui, self);
                ui.row().w_fill().h_fill().items_stretch().children(|ui| {
                    icon_rail(ui, self);
                    // The content scrolls when the window is smaller than
                    // the content; the rail, terminal handle and status bar
                    // stay pinned and fully visible at any window size.
                    ui.scroll()
                        .w_fill()
                        .h_fill()
                        .children(|ui| match self.screen {
                            Screen::Home => crate::home::home_view(ui, self),
                            Screen::Gallery => crate::gallery::gallery_view(ui, self),
                            _ => {}
                        });
                });
                terminal_handle(ui);
                status_bar(ui);
            });
    }

    fn update(&mut self, control: &mut cpui::AppControl) {
        if let Some(rx) = &self.repo_rx {
            match rx.try_recv() {
                Ok(Ok(snapshot)) => {
                    self.repo_snapshot = Some(snapshot);
                    self.repo_error = None;
                    self.repo_rx = None;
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
            match rx.try_recv() {
                Ok(statuses) => {
                    self.workspace_statuses = Some(statuses);
                    self.workspace_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.workspace_rx = None;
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

fn title_bar(ui: &mut Ui<'_>, app: &mut MoteApp) {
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
                let _ = ui
                    .button(app.scope.clone())
                    .small()
                    .icon_end(IconName::ChevronDown)
                    .clicked();
                let _ = ui.button("+").small().tooltip("New scope").clicked();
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
                ui.avatar("Elena Vance").size(22.0);
                ui.avatar("Alex Chen").size(22.0);
                ui.avatar("Elena Ortiz").size(22.0);
                components::dot(ui, Colour(theme.success), 8.0);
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

fn icon_rail(ui: &mut Ui<'_>, app: &mut MoteApp) {
    let theme = ui.theme();
    ui.column()
        .w(48.0)
        .h_fill()
        .pt(8.0)
        .gap(6.0)
        .items_center()
        .bg(theme.surface)
        .border(1.0, theme.border)
        .children(|ui| {
            if rail_button(ui, IconName::Home, "Home", app.screen == Screen::Home) {
                app.screen = Screen::Home;
            }
            rail_item(ui, IconName::Folder, "Repositories", false);
            // Workspaces: a custom four-squares glyph, drawn to the same
            // 20px optical size as every other rail icon.
            {
                let theme = ui.theme();
                ui.container(Style::row())
                    .w(32.0)
                    .h(32.0)
                    .rounded(6.0)
                    .border(1.0, theme.surface)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        components::grid_icon(ui, theme.muted_foreground);
                    });
            }
            rail_item(ui, IconName::Inbox, "Inbox", false);
            // Terminal: a custom prompt glyph, drawn to the same 20px
            // optical size as every other rail icon.
            {
                let theme = ui.theme();
                ui.container(Style::row())
                    .w(32.0)
                    .h(32.0)
                    .rounded(6.0)
                    .border(1.0, theme.surface)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        components::terminal_icon(ui, theme.muted_foreground);
                    });
            }
            ui.spacer();
            rail_item(ui, IconName::Users, "Accounts", false);
            if rail_button(
                ui,
                IconName::Gear,
                "Settings",
                app.screen == Screen::Gallery,
            ) {
                app.screen = Screen::Gallery;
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
        .items_center()
        .justify_center()
        .children_with_response(|ui| {
            ui.icon(icon).size(20.0).text_color(colour);
        });
    response.clicked()
}

fn terminal_handle(ui: &mut Ui<'_>) {
    let theme = ui.theme();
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
            ui.text("Terminal — 2 sessions")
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

fn status_bar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let palette = crate::theme::palette_for(&theme);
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
                components::dot(ui, Colour(palette.added), 7.0);
                ui.text("Online").text_size(12.0).text_color(palette.added);
            });
            ui.row().gap(6.0).items_center().children(|ui| {
                let _ = ui.spinner();
                ui.text("Fetching 4 repos...")
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
            });
            ui.spacer();
            ui.row().gap(6.0).items_center().children(|ui| {
                ui.text("Active: @elena-dev · GitHub")
                    .text_size(12.0)
                    .text_color(theme.muted_foreground);
                ui.text("v0.9.4")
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
    if let Some(path) = MoteApp::env_repository_path() {
        app.open_repository(path);
    }
    let workspace_paths = MoteApp::env_workspace_paths();
    if !workspace_paths.is_empty() {
        app.open_workspace(workspace_paths);
    }
    cpui::run(options, app)
}
