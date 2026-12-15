// SPDX-License-Identifier: GPL-3.0-or-later

//! Running the system Git command line with cancellation and progress.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::error::{CliError, CliResult};
use crate::progress::Progress;

/// How often a running command is checked for completion or cancellation.
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// A shared flag that asks a running command to stop.
#[derive(Debug, Clone, Default)]
pub struct Cancellation {
    flag: Arc<AtomicBool>,
}

impl Cancellation {
    /// Creates a flag that no one has raised yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks the command that holds this flag to stop.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    /// Whether the flag has been raised.
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

/// The captured result of one command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    /// The command that ran, for messages.
    pub command: String,
    /// The exit code, or `None` when the process was terminated by a signal.
    pub status: Option<i32>,
    /// Everything the command wrote to standard output.
    pub stdout: String,
    /// Everything the command wrote to standard error.
    pub stderr: String,
}

impl CommandOutput {
    /// Whether the command reported success.
    pub fn success(&self) -> bool {
        self.status == Some(0)
    }

    /// The captured standard output, one line at a time.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.stdout.lines()
    }

    /// Returns the output when the command succeeded, or the captured error
    /// text when it did not.
    pub fn ensure_success(self) -> CliResult<Self> {
        if self.success() {
            return Ok(self);
        }
        Err(CliError::Failed {
            command: self.command.clone(),
            status: self.status.unwrap_or(-1),
            stderr: self.stderr.trim().to_owned(),
        })
    }

    /// Whether the command stopped because the operation needs a decision
    /// from the user, such as a merge conflict.
    pub fn interrupted(&self) -> bool {
        if self.success() {
            return false;
        }
        let text = self.stderr.to_ascii_lowercase();
        text.contains("conflict")
            || text.contains("could not apply")
            || text.contains("needs merge")
            || text.contains("unmerged")
    }
}

/// One Git command, configured before it runs.
#[derive(Debug, Clone)]
pub struct GitCommand {
    program: OsString,
    dir: PathBuf,
    args: Vec<OsString>,
    envs: Vec<(OsString, OsString)>,
    input: Option<Vec<u8>>,
    cancellation: Option<Cancellation>,
}

impl GitCommand {
    /// Starts a command that runs in `dir`.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            program: crate::GIT_PROGRAM.into(),
            dir: dir.into(),
            args: Vec::new(),
            envs: Vec::new(),
            input: None,
            cancellation: None,
        }
    }

    /// Replaces the executable, for a bundled Git.
    pub fn program(mut self, program: impl Into<OsString>) -> Self {
        self.program = program.into();
        self
    }

    /// Adds one argument.
    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// Adds several arguments.
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        for arg in args {
            self.args.push(arg.into());
        }
        self
    }

    /// Sets an environment variable for this command only.
    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.envs.push((key.into(), value.into()));
        self
    }

    /// Writes `bytes` to the command's standard input.
    pub fn input(mut self, bytes: impl Into<Vec<u8>>) -> Self {
        self.input = Some(bytes.into());
        self
    }

    /// Stops the command when the flag is raised, killing the process.
    pub fn cancellation(mut self, cancellation: Cancellation) -> Self {
        self.cancellation = Some(cancellation);
        self
    }

    /// Runs the command and collects its output.
    pub fn run(self) -> CliResult<CommandOutput> {
        self.run_with_progress(|_| {})
    }

    /// Runs the command, reporting progress lines as they arrive.
    pub fn run_with_progress<P>(self, mut on_progress: P) -> CliResult<CommandOutput>
    where
        P: FnMut(&Progress),
    {
        let description = describe(&self.program, &self.args);
        let mut command = Command::new(&self.program);
        command.current_dir(&self.dir);
        command.args(&self.args);
        for (key, value) in &self.envs {
            command.env(key, value);
        }
        command.stdin(if self.input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
        let mut child = command.spawn().map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => CliError::NotInstalled {
                program: self.program.to_string_lossy().into_owned(),
            },
            _ => CliError::Spawn {
                program: self.program.to_string_lossy().into_owned(),
                source: error,
            },
        })?;

        let input = self.input;
        let writer = match (input, child.stdin.take()) {
            (Some(bytes), Some(mut sink)) => Some(thread::spawn(move || {
                let _ = sink.write_all(&bytes);
                let _ = sink.flush();
            })),
            _ => None,
        };
        let stdout_reader = child
            .stdout
            .take()
            .map(|stream| thread::spawn(move || read_all(stream)));
        let (sender, receiver) = mpsc::channel::<String>();
        let stderr_reader = child
            .stderr
            .take()
            .map(|stream| thread::spawn(move || read_lines(stream, sender)));

        let mut status: Option<ExitStatus> = None;
        let mut cancelled = false;
        loop {
            match child.try_wait() {
                Ok(Some(exit)) => {
                    status = Some(exit);
                    break;
                }
                Ok(None) => {}
                Err(error) => return Err(CliError::Io(error)),
            }
            drain(&receiver, &mut on_progress);
            if let Some(cancellation) = &self.cancellation
                && cancellation.is_cancelled()
            {
                cancelled = true;
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            thread::sleep(POLL_INTERVAL);
        }

        if let Some(writer) = writer {
            let _ = writer.join();
        }
        let stdout = stdout_reader
            .and_then(|reader| reader.join().ok())
            .unwrap_or_default();
        let stderr = stderr_reader
            .and_then(|reader| reader.join().ok())
            .unwrap_or_default();
        drain(&receiver, &mut on_progress);

        if cancelled {
            return Err(CliError::Cancelled {
                command: description,
            });
        }
        Ok(CommandOutput {
            command: description,
            status: status.and_then(|exit| exit.code()),
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
        })
    }
}

fn drain<P>(receiver: &mpsc::Receiver<String>, on_progress: &mut P)
where
    P: FnMut(&Progress),
{
    while let Ok(line) = receiver.try_recv() {
        if let Some(progress) = Progress::parse(&line) {
            on_progress(&progress);
        }
    }
}

fn read_all(mut stream: impl Read) -> Vec<u8> {
    let mut buffer = Vec::new();
    let _ = stream.read_to_end(&mut buffer);
    buffer
}

fn read_lines(stream: impl Read, sender: mpsc::Sender<String>) -> Vec<u8> {
    let mut reader = BufReader::new(stream);
    let mut collected = Vec::new();
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => {
                collected.extend_from_slice(&line);
                let _ = sender.send(String::from_utf8_lossy(&line).into_owned());
            }
            Err(_) => break,
        }
    }
    collected
}

fn describe(program: &OsString, args: &[OsString]) -> String {
    let mut text = program.to_string_lossy().into_owned();
    for arg in args {
        text.push(' ');
        text.push_str(&arg.to_string_lossy());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_a_missing_executable() {
        let error = GitCommand::new(".")
            .program("mote-no-such-program-3f9d")
            .run()
            .expect_err("the program is missing");
        assert!(matches!(error, CliError::NotInstalled { .. }));
    }

    #[cfg(unix)]
    fn shell_command(script: &str) -> GitCommand {
        GitCommand::new(".").program("sh").args(["-c", script])
    }

    #[cfg(unix)]
    #[test]
    fn captures_output_and_success() {
        let output = shell_command("printf 'first\\nsecond\\n'")
            .run()
            .expect("the command runs");
        assert!(output.success());
        assert_eq!(output.lines().count(), 2);
        assert!(output.stderr.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_failing_command() {
        let error = shell_command("exit 3")
            .run()
            .expect("the command runs")
            .ensure_success()
            .expect_err("a failing command is an error");
        assert!(error.message().contains("exit code 3"));
    }

    #[cfg(unix)]
    #[test]
    fn writes_standard_input() {
        let output = shell_command("cat")
            .input("hello")
            .run()
            .expect("the command runs");
        assert_eq!(output.stdout, "hello");
    }

    #[cfg(unix)]
    #[test]
    fn reports_progress_lines_from_standard_error() {
        let mut seen = Vec::new();
        shell_command("printf 'Receiving objects:  10%%\\nReceiving objects:  80%%\\n' >&2")
            .run_with_progress(|progress| seen.push(progress.percent))
            .expect("the command runs");
        assert_eq!(seen, vec![10, 80]);
    }

    #[test]
    fn stops_a_cancelled_command() {
        let cancellation = Cancellation::new();
        cancellation.cancel();
        let command = if cfg!(windows) {
            GitCommand::new(".")
                .program("cmd")
                .args(["/c", "ping -n 10 127.0.0.1 >NUL"])
        } else {
            GitCommand::new(".").program("sh").args(["-c", "sleep 10"])
        };
        let error = command
            .cancellation(cancellation)
            .run()
            .expect_err("the command is cancelled");
        assert!(matches!(error, CliError::Cancelled { .. }));
    }
}
