// SPDX-License-Identifier: GPL-3.0-or-later

//! Pseudo-terminal processes.
//!
//! A session runs its shell on a pseudo-terminal so the shell sees a terminal
//! on its standard streams and tools keep their colours, prompts and progress
//! bars. This module is the FFI boundary of the crate: the `unsafe` blocks are
//! the system calls that allocate the terminal pair, start the child and copy
//! bytes. Everything outside them is safe Rust.
//!
//! Spawning happens on a worker thread. [`Pty::read`] blocks until the shell
//! writes, so the terminal view never calls it from the thread that draws.

use std::fmt;
use std::io;

/// Why a terminal process could not be started or used.
#[derive(Debug)]
pub enum PtyError {
    /// The shell named in Settings is not on disk.
    ShellNotFound(String),
    /// A system call failed.
    Io(io::Error),
    /// This build cannot start terminal processes on this platform.
    Unsupported(&'static str),
}

impl fmt::Display for PtyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShellNotFound(command) => write!(
                formatter,
                "Mote could not find the shell {command}. Choose another shell in Settings to open a terminal."
            ),
            Self::Io(error) => write!(formatter, "The terminal could not be used: {error}."),
            Self::Unsupported(reason) => write!(formatter, "{reason}"),
        }
    }
}

impl std::error::Error for PtyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::ShellNotFound(_) | Self::Unsupported(_) => None,
        }
    }
}

impl From<io::Error> for PtyError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[cfg(unix)]
mod platform {
    use std::ffi::{CString, OsStr};
    use std::fs::File;
    use std::io::{self, Read, Write};
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::process::ExitStatusExt;

    use crate::session::{SessionScope, Size};
    use crate::shell::Shell;

    use super::PtyError;

    /// The size of a pseudo-terminal, as the system call expects it.
    fn window_size(size: Size) -> libc::winsize {
        libc::winsize {
            ws_row: size.rows(),
            ws_col: size.columns(),
            ws_xpixel: 0,
            ws_ypixel: 0,
        }
    }

    /// A shell running on its own pseudo-terminal.
    #[derive(Debug)]
    pub struct Pty {
        master: File,
        child: libc::pid_t,
        status: Option<i32>,
    }

    impl Pty {
        /// Starts a shell on a new pseudo-terminal.
        ///
        /// # Errors
        ///
        /// Returns [`PtyError::ShellNotFound`] when the shell is not on disk,
        /// and [`PtyError::Io`] when the terminal pair or the child process
        /// cannot be created.
        pub fn spawn(shell: &Shell, scope: &SessionScope, size: Size) -> Result<Self, PtyError> {
            let program = shell
                .resolve()
                .ok_or_else(|| PtyError::ShellNotFound(shell.command_line()))?;

            // SAFETY: `posix_openpt` takes a flag set and returns a new
            // descriptor, or -1. It has no other preconditions.
            let master_fd =
                unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC) };
            if master_fd < 0 {
                return Err(PtyError::Io(io::Error::last_os_error()));
            }
            // SAFETY: `master_fd` is a descriptor this function just created
            // and nothing else owns, so it may be adopted here.
            let master = unsafe { OwnedFd::from_raw_fd(master_fd) };

            // SAFETY: `master_fd` is open and owned by this function.
            if unsafe { libc::grantpt(master_fd) } != 0 {
                return Err(PtyError::Io(io::Error::last_os_error()));
            }
            // SAFETY: the same descriptor, already granted.
            if unsafe { libc::unlockpt(master_fd) } != 0 {
                return Err(PtyError::Io(io::Error::last_os_error()));
            }

            let mut name = [0 as libc::c_char; 128];
            // SAFETY: `name` is a writable buffer of exactly the length passed
            // to the call, and `master_fd` is the unlocked terminal.
            let named = unsafe { libc::ptsname_r(master_fd, name.as_mut_ptr(), name.len()) };
            if named != 0 {
                return Err(PtyError::Io(io::Error::from_raw_os_error(named)));
            }

            // SAFETY: `name` holds a NUL-terminated path written by
            // `ptsname_r`, and the flags ask for a descriptor without
            // controlling-terminal or close-on-exec behaviour.
            let slave_fd = unsafe { libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY) };
            if slave_fd < 0 {
                return Err(PtyError::Io(io::Error::last_os_error()));
            }
            // SAFETY: `slave_fd` is fresh and unowned.
            let slave = unsafe { OwnedFd::from_raw_fd(slave_fd) };

            let window = window_size(size);
            // SAFETY: `master_fd` is an open terminal descriptor and `window`
            // is a fully initialised size structure.
            if unsafe { libc::ioctl(master_fd, libc::TIOCSWINSZ, &window) } != 0 {
                return Err(PtyError::Io(io::Error::last_os_error()));
            }

            let program_bytes = CString::new(program.as_os_str().as_bytes())
                .map_err(|_| PtyError::ShellNotFound(shell.command_line()))?;
            let mut arguments: Vec<CString> = Vec::with_capacity(shell.args().len() + 2);
            arguments.push(program_bytes.clone());
            for argument in shell.args() {
                arguments.push(
                    CString::new(argument.as_bytes())
                        .map_err(|_| PtyError::ShellNotFound(shell.command_line()))?,
                );
            }
            let mut argv: Vec<*const libc::c_char> =
                arguments.iter().map(|value| value.as_ptr()).collect();
            argv.push(std::ptr::null());
            let environment = environment();
            let mut envp: Vec<*const libc::c_char> =
                environment.iter().map(|value| value.as_ptr()).collect();
            envp.push(std::ptr::null());
            let directory = CString::new(scope.directory().as_os_str().as_bytes())
                .map_err(|_| PtyError::ShellNotFound(shell.command_line()))?;

            // SAFETY: the child branch calls only async-signal-safe functions
            // and every string it passes was allocated above, so no allocation
            // happens between `fork` and `execve`.
            let child = unsafe { libc::fork() };
            if child < 0 {
                return Err(PtyError::Io(io::Error::last_os_error()));
            }
            if child == 0 {
                // SAFETY: the child is a copy of this single-threaded call
                // path; the calls below take the descriptors and strings built
                // above and end in `execve` or `_exit`, so no destructor runs.
                unsafe {
                    libc::setsid();
                    libc::ioctl(slave_fd, libc::TIOCSCTTY, 0);
                    if libc::dup2(slave_fd, 0) < 0
                        || libc::dup2(slave_fd, 1) < 0
                        || libc::dup2(slave_fd, 2) < 0
                    {
                        libc::_exit(127);
                    }
                    if slave_fd > 2 {
                        libc::close(slave_fd);
                    }
                    libc::close(master_fd);
                    if libc::chdir(directory.as_ptr()) != 0 {
                        libc::_exit(127);
                    }
                    libc::execve(program_bytes.as_ptr(), argv.as_ptr(), envp.as_ptr());
                    libc::_exit(127);
                }
            }

            drop(slave);
            Ok(Self {
                master: File::from(master),
                child,
                status: None,
            })
        }

        /// Returns the process identifier of the shell.
        pub fn process_id(&self) -> u32 {
            u32::try_from(self.child).unwrap_or(0)
        }

        /// Reads what the shell has written, blocking until something arrives.
        ///
        /// Returns zero once the shell has closed the terminal.
        ///
        /// # Errors
        ///
        /// Returns [`PtyError::Io`] when the read fails for any reason other
        /// than the end of the terminal.
        pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize, PtyError> {
            match self.master.read(buffer) {
                Ok(read) => Ok(read),
                // A terminal reports EIO rather than end-of-file when the last
                // process holding it closes it.
                Err(error) if error.raw_os_error() == Some(libc::EIO) => Ok(0),
                Err(error) => Err(PtyError::Io(error)),
            }
        }

        /// Writes to the shell's standard input.
        ///
        /// # Errors
        ///
        /// Returns [`PtyError::Io`] when the terminal no longer accepts input.
        pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), PtyError> {
            self.master.write_all(bytes).map_err(PtyError::Io)
        }

        /// Tells the shell how large the terminal now is.
        ///
        /// # Errors
        ///
        /// Returns [`PtyError::Io`] when the size cannot be reported.
        pub fn resize(&mut self, size: Size) -> Result<(), PtyError> {
            let window = window_size(size);
            // SAFETY: the master descriptor is open for the life of this
            // value and `window` is a fully initialised size structure.
            if unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ, &window) } != 0 {
                return Err(PtyError::Io(io::Error::last_os_error()));
            }
            Ok(())
        }

        /// Returns the exit code once the shell has ended, without waiting.
        ///
        /// # Errors
        ///
        /// Returns [`PtyError::Io`] when the wait fails.
        pub fn try_wait(&mut self) -> Result<Option<i32>, PtyError> {
            if let Some(code) = self.status {
                return Ok(Some(code));
            }
            let mut status = 0;
            // SAFETY: the child identifier belongs to this value, which reaps
            // it, and `status` is a valid out-parameter.
            let waited = unsafe { libc::waitpid(self.child, &mut status, libc::WNOHANG) };
            if waited < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    return Ok(None);
                }
                return Err(PtyError::Io(error));
            }
            if waited == 0 {
                return Ok(None);
            }
            let code = exit_code(status);
            self.status = Some(code);
            Ok(Some(code))
        }

        /// Waits for the shell to end and returns its exit code.
        ///
        /// A shell that was terminated by a signal reports 128 plus the signal
        /// number, which is what a terminal shows.
        ///
        /// # Errors
        ///
        /// Returns [`PtyError::Io`] when the wait fails.
        pub fn wait(&mut self) -> Result<i32, PtyError> {
            if let Some(code) = self.status {
                return Ok(code);
            }
            loop {
                let mut status = 0;
                // SAFETY: the child identifier belongs to this value, which
                // reaps it, and `status` is a valid out-parameter.
                let waited = unsafe { libc::waitpid(self.child, &mut status, 0) };
                if waited < 0 {
                    let error = io::Error::last_os_error();
                    if error.kind() == io::ErrorKind::Interrupted {
                        continue;
                    }
                    return Err(PtyError::Io(error));
                }
                let code = exit_code(status);
                self.status = Some(code);
                return Ok(code);
            }
        }

        /// Asks the shell to stop.
        ///
        /// # Errors
        ///
        /// Returns [`PtyError::Io`] when the signal cannot be sent.
        pub fn terminate(&mut self) -> Result<(), PtyError> {
            self.signal(libc::SIGTERM)
        }

        /// Stops the shell immediately.
        ///
        /// # Errors
        ///
        /// Returns [`PtyError::Io`] when the signal cannot be sent.
        pub fn kill(&mut self) -> Result<(), PtyError> {
            self.signal(libc::SIGKILL)
        }

        fn signal(&mut self, signal: libc::c_int) -> Result<(), PtyError> {
            if self.status.is_some() {
                return Ok(());
            }
            // SAFETY: the identifier belongs to a child this value started.
            if unsafe { libc::kill(self.child, signal) } != 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() == Some(libc::ESRCH) {
                    return Ok(());
                }
                return Err(PtyError::Io(error));
            }
            Ok(())
        }
    }

    /// Builds the environment for the child.
    ///
    /// The terminal advertises a 256-colour terminal with true-colour support,
    /// which is what Mote draws, unless the user already set those variables.
    fn environment() -> Vec<CString> {
        let mut entries = Vec::new();
        let mut has_term = false;
        let mut has_colourterm = false;
        for (name, value) in std::env::vars_os() {
            if name == "TERM" {
                has_term = true;
            }
            if name == "COLORTERM" {
                has_colourterm = true;
            }
            if let Some(entry) = environment_entry(&name, &value) {
                entries.push(entry);
            }
        }
        if !has_term {
            entries.push(CString::new("TERM=xterm-256color").expect("a static string"));
        }
        if !has_colourterm {
            entries.push(CString::new("COLORTERM=truecolor").expect("a static string"));
        }
        entries
    }

    fn environment_entry(name: &OsStr, value: &OsStr) -> Option<CString> {
        let mut bytes = Vec::with_capacity(name.len() + value.len() + 1);
        bytes.extend_from_slice(name.as_bytes());
        bytes.push(b'=');
        bytes.extend_from_slice(value.as_bytes());
        CString::new(bytes).ok()
    }

    fn exit_code(status: i32) -> i32 {
        let status = std::process::ExitStatus::from_raw(status);
        status
            .code()
            .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
    }
}

#[cfg(windows)]
mod platform {
    use crate::session::{SessionScope, Size};
    use crate::shell::Shell;

    use super::PtyError;

    /// A shell running on its own pseudo-terminal.
    ///
    /// Phase 7 (Terminal): start the shell on a Windows pseudo-console
    /// (`CreatePseudoConsole`) instead of reporting that this build cannot.
    /// The session list, the terminal view and the settings are the same on
    /// both platforms, so only this value changes.
    #[derive(Debug)]
    pub struct Pty {
        _private: (),
    }

    impl Pty {
        /// Reports that this build cannot start terminal processes.
        ///
        /// # Errors
        ///
        /// Always returns [`PtyError::Unsupported`].
        pub fn spawn(_shell: &Shell, _scope: &SessionScope, _size: Size) -> Result<Self, PtyError> {
            Err(unsupported())
        }

        /// Returns the process identifier of the shell.
        pub fn process_id(&self) -> u32 {
            0
        }

        /// Reads what the shell has written.
        ///
        /// # Errors
        ///
        /// Always returns [`PtyError::Unsupported`].
        pub fn read(&mut self, _buffer: &mut [u8]) -> Result<usize, PtyError> {
            Err(unsupported())
        }

        /// Writes to the shell's standard input.
        ///
        /// # Errors
        ///
        /// Always returns [`PtyError::Unsupported`].
        pub fn write_all(&mut self, _bytes: &[u8]) -> Result<(), PtyError> {
            Err(unsupported())
        }

        /// Tells the shell how large the terminal now is.
        ///
        /// # Errors
        ///
        /// Always returns [`PtyError::Unsupported`].
        pub fn resize(&mut self, _size: Size) -> Result<(), PtyError> {
            Err(unsupported())
        }

        /// Returns the exit code once the shell has ended, without waiting.
        ///
        /// # Errors
        ///
        /// Always returns [`PtyError::Unsupported`].
        pub fn try_wait(&mut self) -> Result<Option<i32>, PtyError> {
            Err(unsupported())
        }

        /// Waits for the shell to end.
        ///
        /// # Errors
        ///
        /// Always returns [`PtyError::Unsupported`].
        pub fn wait(&mut self) -> Result<i32, PtyError> {
            Err(unsupported())
        }

        /// Asks the shell to stop.
        ///
        /// # Errors
        ///
        /// Always returns [`PtyError::Unsupported`].
        pub fn terminate(&mut self) -> Result<(), PtyError> {
            Err(unsupported())
        }

        /// Stops the shell immediately.
        ///
        /// # Errors
        ///
        /// Always returns [`PtyError::Unsupported`].
        pub fn kill(&mut self) -> Result<(), PtyError> {
            Err(unsupported())
        }
    }

    fn unsupported() -> PtyError {
        PtyError::Unsupported("This build of Mote cannot open a terminal yet.")
    }
}

pub use platform::Pty;
