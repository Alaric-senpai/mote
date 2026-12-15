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

use crate::Screen;
use crate::worker::RepoSnapshot;

/// Renders a repository screen inside the shared shell.
pub fn render(ui: &mut Ui<'_>, screen: Screen, snapshot: Option<&RepoSnapshot>) {
    match screen {
        Screen::Workspace => workspace::render(ui, snapshot),
        Screen::Changes => changes::render(ui, snapshot),
        Screen::Conflict => conflict::render(ui),
        Screen::Rebase => rebase::render(ui),
        Screen::Stash => stash::render(ui),
        Screen::Settings => settings::render(ui),
        Screen::History => history::render(ui),
        Screen::Tag => tag::render(ui),
        Screen::Bisect => bisect::render(ui),
        Screen::Reflog => reflog::render(ui),
        Screen::Submodules => submodules::render(ui),
        Screen::Branches => branches::render(ui),
        Screen::Compare => compare::render(ui),
        Screen::Merge => merge::render(ui),
        Screen::Dialogs => dialogs::render(ui),
        Screen::Menus => menus::render(ui),
        Screen::Hooks => hooks::render(ui),
        Screen::FileTree => filetree::render(ui),

        _ => {}
    }
}
