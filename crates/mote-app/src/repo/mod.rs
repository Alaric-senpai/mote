// SPDX-License-Identifier: GPL-3.0-or-later

//! Repository screens: the shared repository chrome and each repository view.

pub mod bisect;
pub mod branches;
pub mod changes;
pub mod compare;
pub mod conflict;
pub mod dialogs;
pub mod filetree;
pub mod history;
pub mod hooks;
pub mod menus;
pub mod merge;
pub mod rebase;
pub mod reflog;
pub mod settings;
pub mod shell;
pub mod stash;
pub mod submodules;
pub mod tag;
pub mod workspace;

use cpui::Ui;

use crate::MoteApp;
use crate::Screen;

/// Renders a repository screen inside the shared shell.
pub fn render(ui: &mut Ui<'_>, app: &mut MoteApp) {
    match app.screen {
        Screen::Workspace => workspace::render(ui, app.repo_snapshot.as_ref()),
        Screen::Worktrees => crate::multi::worktrees::render(ui, app),
        Screen::WorktreeSwitcher => crate::multi::switcher::render(ui, app),
        Screen::Changes => changes::render(ui, app),
        Screen::Conflict => conflict::render(ui, app),
        Screen::Rebase => rebase::render(ui, app),
        Screen::Stash => stash::render(ui, app),
        Screen::Settings => settings::render(ui, app),
        Screen::History => history::render(ui, app),
        Screen::Tag => tag::render(ui, app),
        Screen::Bisect => bisect::render(ui, app),
        Screen::Reflog => reflog::render(ui, app.repo_snapshot.as_ref()),
        Screen::Submodules => submodules::render(ui, app),
        Screen::Branches => branches::render(ui, app),
        Screen::Compare => compare::render(ui, app),
        Screen::Merge => merge::render(ui, app),
        Screen::Dialogs => dialogs::render(ui, app),
        Screen::Menus => menus::render(ui, app),
        Screen::Hooks => hooks::render(ui, app),
        Screen::FileTree => filetree::render(ui, app),
        _ => {}
    }
}
