//! What a run of the gate reaches outside itself: the files of the tree, three environment
//! variables, the programs it starts (git, cargo, rustc, PowerShell for one rule) and its lines.
//! main.rs holds the host of this PC; the tests use a scripted one.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What a path names, without following a link at its end (as `[IO.File]::Exists` and
/// `Get-Item` see it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Missing,
    Folder,
    /// A file; `link` when the path itself is a file-system link (a reparse point).
    File {
        link: bool,
    },
}

/// Where the output of a started program goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    /// Its standard output comes back; its errors go to the gate's own error stream.
    Capture,
    /// Both streams come back.
    CaptureAll,
    /// Both streams go to the gate's own, in order with the gate's lines.
    Pass,
    /// Neither is kept: only the exit code counts.
    Quiet,
}

/// A program the gate starts by argv: never through a shell, never a `.cmd` file. The name is
/// found as Windows finds an executable for `CreateProcess` without a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub name: &'static str,
    pub args: Vec<OsString>,
    /// The program's current folder.
    pub dir: PathBuf,
    /// Variables set for the program only.
    pub vars: Vec<(&'static str, &'static str)>,
    pub output: Output,
}

impl Program {
    pub fn new(name: &'static str, dir: &Path, output: Output) -> Program {
        Program {
            name,
            args: Vec::new(),
            dir: dir.to_path_buf(),
            vars: Vec::new(),
            output,
        }
    }

    pub fn arg(mut self, argument: impl Into<OsString>) -> Program {
        self.args.push(argument.into());
        self
    }

    pub fn args<I, A>(mut self, arguments: I) -> Program
    where
        I: IntoIterator<Item = A>,
        A: Into<OsString>,
    {
        self.args.extend(arguments.into_iter().map(Into::into));
        self
    }

    pub fn var(mut self, name: &'static str, value: &'static str) -> Program {
        self.vars.push((name, value));
        self
    }

    /// The command as the gate prints it: the name and the arguments, separated by spaces.
    pub fn shown(&self) -> String {
        let mut shown = self.name.to_string();
        for argument in &self.args {
            shown.push(' ');
            shown.push_str(&argument.to_string_lossy());
        }
        shown
    }
}

/// How a started program ended. `code` is `None` when Windows gave no exit code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl Ran {
    pub fn succeeded(&self) -> bool {
        self.code == Some(0)
    }

    /// The exit code as the gate's lines write it.
    pub fn exit(&self) -> String {
        match self.code {
            Some(code) => code.to_string(),
            None => "unknown".to_string(),
        }
    }
}

/// Why a program did not start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// No executable of that name where Windows looks.
    NotFound,
    /// It was found but did not start.
    Other(String),
}

pub trait Host {
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>>;
    fn entry(&self, path: &Path) -> Entry;
    /// Whether the environment variable is set to a value that is not empty.
    fn is_set(&self, variable: &str) -> bool;
    fn run(&self, program: &Program) -> Result<Ran, RunError>;
    /// Writes a new file, with the folders above it; a file that is there already is an error.
    fn write(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()>;
    /// Prints one line of the gate, before anything a program started after it prints.
    fn line(&self, text: &str);
}
