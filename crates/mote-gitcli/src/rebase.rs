// SPDX-License-Identifier: GPL-3.0-or-later

//! Interactive rebase: editing the instruction list and running it.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::CliResult;
use crate::runner::{Cancellation, CommandOutput, GitCommand};

/// What happens to one commit in an interactive rebase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodoAction {
    /// Keep the commit as it is.
    Pick,
    /// Keep the commit but change its message.
    Reword,
    /// Stop so the commit can be changed, then continue.
    Edit,
    /// Fold the commit into the previous one, keeping both messages.
    Squash,
    /// Fold the commit into the previous one, discarding its message.
    Fixup,
    /// Remove the commit.
    Drop,
    /// Run a command between commits.
    Exec,
    /// Stop the rebase here.
    Break,
    /// Name the current position so a later instruction can return to it.
    Label,
    /// Return to a named position, discarding the commits after it.
    Reset,
    /// Merge a branch at this point.
    Merge,
    /// Update a reference to point here.
    UpdateRef,
}

impl TodoAction {
    /// The keyword written in the instruction list.
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Reword => "reword",
            Self::Edit => "edit",
            Self::Squash => "squash",
            Self::Fixup => "fixup",
            Self::Drop => "drop",
            Self::Exec => "exec",
            Self::Break => "break",
            Self::Label => "label",
            Self::Reset => "reset",
            Self::Merge => "merge",
            Self::UpdateRef => "update-ref",
        }
    }

    /// Reads an action from the keyword Git accepts, including the single
    /// letter forms.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "pick" | "p" => Some(Self::Pick),
            "reword" | "r" => Some(Self::Reword),
            "edit" | "e" => Some(Self::Edit),
            "squash" | "s" => Some(Self::Squash),
            "fixup" | "f" => Some(Self::Fixup),
            "drop" | "d" => Some(Self::Drop),
            "exec" | "x" => Some(Self::Exec),
            "break" | "b" => Some(Self::Break),
            "label" | "l" => Some(Self::Label),
            "reset" | "t" => Some(Self::Reset),
            "merge" | "m" => Some(Self::Merge),
            "update-ref" | "u" => Some(Self::UpdateRef),
            _ => None,
        }
    }
}

/// One line of an interactive rebase instruction list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoEntry {
    /// What happens to the commit.
    pub action: TodoAction,
    /// The commit, or the argument an `exec`, `label`, `reset`, `merge` or
    /// `update-ref` instruction takes.
    pub oid: String,
    /// The commit subject, kept for display and written back unchanged.
    pub subject: String,
}

impl TodoEntry {
    /// The line as it is written to the instruction list.
    pub fn line(&self) -> String {
        format!("{} {} {}", self.action.keyword(), self.oid, self.subject)
            .trim_end()
            .to_owned()
    }
}

/// Reads an instruction list, skipping comments and blank lines.
pub fn read_todo(path: &Path) -> CliResult<Vec<TodoEntry>> {
    let text = std::fs::read_to_string(path)?;
    let mut entries = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.splitn(3, ' ');
        let Some(action) = parts.next().and_then(TodoAction::parse) else {
            continue;
        };
        let oid = parts.next().unwrap_or_default().trim().to_owned();
        let subject = parts.next().unwrap_or_default().trim().to_owned();
        entries.push(TodoEntry {
            action,
            oid,
            subject,
        });
    }
    Ok(entries)
}

/// Writes an instruction list.
pub fn write_todo(path: &Path, entries: &[TodoEntry]) -> CliResult<()> {
    let mut text = String::new();
    for entry in entries {
        text.push_str(&entry.line());
        text.push('\n');
    }
    std::fs::write(path, text)?;
    Ok(())
}

/// The command Git runs to install a prepared instruction list. It copies
/// the file named by `MOTE_REBASE_TODO` over the list Git hands it.
fn sequence_editor() -> &'static str {
    r#"sh -c 'cp "$MOTE_REBASE_TODO" "$1"' mote"#
}

/// Runs an interactive rebase with the given instruction list, starting from
/// `onto` or from the upstream of the current branch.
///
/// A conflict is not an error: Git leaves the rebase in progress and the
/// caller decides whether to resolve, skip or abort it.
pub fn interactive(
    repo: &Path,
    onto: Option<&str>,
    entries: &[TodoEntry],
    cancellation: Option<Cancellation>,
) -> CliResult<CommandOutput> {
    let todo = temporary_path();
    write_todo(&todo, entries)?;
    let mut command = GitCommand::new(repo)
        .args(["rebase", "--interactive", "--no-autosquash"])
        .env("GIT_SEQUENCE_EDITOR", sequence_editor())
        .env("MOTE_REBASE_TODO", todo.as_os_str());
    if let Some(onto) = onto {
        command = command.arg(onto);
    }
    if let Some(cancellation) = cancellation {
        command = command.cancellation(cancellation);
    }
    let result = command.run();
    let _ = std::fs::remove_file(&todo);
    result
}

/// Stops a rebase and restores the branch that was checked out before it.
pub fn abort(repo: &Path) -> CliResult<()> {
    GitCommand::new(repo)
        .args(["rebase", "--abort"])
        .run()?
        .ensure_success()?;
    Ok(())
}

/// Continues a rebase after a conflict was resolved or an `edit` step was
/// finished. A further conflict is reported as an error carrying Git's text.
pub fn resume(repo: &Path) -> CliResult<()> {
    GitCommand::new(repo)
        .args(["rebase", "--continue"])
        .run()?
        .ensure_success()?;
    Ok(())
}

/// Skips the commit that stopped the rebase.
pub fn skip(repo: &Path) -> CliResult<()> {
    GitCommand::new(repo)
        .args(["rebase", "--skip"])
        .run()?
        .ensure_success()?;
    Ok(())
}

/// Whether a rebase, merge, cherry-pick or revert is waiting to be resolved.
pub fn in_progress(repo: &Path) -> bool {
    [
        "rebase-merge",
        "rebase-apply",
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
    ]
    .iter()
    .any(|name| git_path(repo, name).is_some_and(|path| path.exists()))
}

fn git_path(repo: &Path, name: &str) -> Option<PathBuf> {
    let output = GitCommand::new(repo)
        .args(["rev-parse", "--git-path", name])
        .run()
        .ok()?
        .ensure_success()
        .ok()?;
    let text = output.stdout.trim();
    if text.is_empty() {
        return None;
    }
    let path = PathBuf::from(text);
    Some(if path.is_absolute() {
        path
    } else {
        repo.join(path)
    })
}

fn temporary_path() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    std::env::temp_dir().join(format!("mote-rebase-{}-{stamp}.todo", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_long_and_short_keywords() {
        assert_eq!(TodoAction::parse("pick"), Some(TodoAction::Pick));
        assert_eq!(TodoAction::parse("p"), Some(TodoAction::Pick));
        assert_eq!(TodoAction::parse("squash"), Some(TodoAction::Squash));
        assert_eq!(TodoAction::parse("s"), Some(TodoAction::Squash));
        assert_eq!(TodoAction::parse("update-ref"), Some(TodoAction::UpdateRef));
        assert_eq!(TodoAction::parse("unknown"), None);
    }

    #[test]
    fn writes_the_keyword_the_action_parses_from() {
        for action in [
            TodoAction::Pick,
            TodoAction::Reword,
            TodoAction::Edit,
            TodoAction::Squash,
            TodoAction::Fixup,
            TodoAction::Drop,
            TodoAction::Exec,
            TodoAction::Break,
            TodoAction::Label,
            TodoAction::Reset,
            TodoAction::Merge,
            TodoAction::UpdateRef,
        ] {
            assert_eq!(TodoAction::parse(action.keyword()), Some(action));
        }
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let path = std::env::temp_dir().join(format!(
            "mote-todo-{}-{:?}.txt",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::write(
            &path,
            "# a comment\n\npick aaaa111 Add the first screen\ns bbbb222 Fix the layout\n",
        )
        .expect("the file is written");
        let entries = read_todo(&path).expect("the list is read");
        let _ = std::fs::remove_file(&path);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].action, TodoAction::Pick);
        assert_eq!(entries[0].oid, "aaaa111");
        assert_eq!(entries[0].subject, "Add the first screen");
        assert_eq!(entries[1].action, TodoAction::Squash);
    }

    #[test]
    fn round_trips_an_instruction_list() {
        let path = std::env::temp_dir().join(format!(
            "mote-todo-{}-{:?}.txt",
            std::process::id(),
            std::thread::current().id()
        ));
        let entries = vec![
            TodoEntry {
                action: TodoAction::Reword,
                oid: "1234abc".to_owned(),
                subject: "Rename the command".to_owned(),
            },
            TodoEntry {
                action: TodoAction::Drop,
                oid: "5678def".to_owned(),
                subject: String::new(),
            },
        ];
        write_todo(&path, &entries).expect("the list is written");
        let text = std::fs::read_to_string(&path).expect("the file is read");
        let read = read_todo(&path).expect("the list is read");
        let _ = std::fs::remove_file(&path);
        assert!(text.contains("reword 1234abc Rename the command"));
        assert!(text.contains("drop 5678def\n"));
        assert_eq!(read, entries);
    }
}
