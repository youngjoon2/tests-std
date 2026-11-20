//! The command line of stage 1: `hbs run <test.hbt> --dut <file.dut.toml> --simulated
//! --out <folder>` (`hbs_cli.md` section 3).

use std::ffi::OsString;
use std::path::PathBuf;

use hbs_engine::RunTarget;
use hbs_schema::Digest;

/// One saved input file of a run: its path and, when the caller knows it, the digest its
/// bytes must have (design 7: a run is given saved files by path and digest; the engine
/// process reads the bytes itself).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputRef {
    pub path: PathBuf,
    pub expected: Option<Digest>,
}

/// What `hbs run` is asked to do. Stage 1 takes exactly one test file (`hbs_cli.md` 3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRequest {
    pub tests: Vec<InputRef>,
    pub dut: InputRef,
    pub target: RunTarget,
    pub out: PathBuf,
}

/// A command of `hbs.exe`. Stage 1 has `run` only; the other commands of design 7 are later
/// contracts (OD-42).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Run(RunRequest),
}

/// Why the arguments are not a command of this stage. The spellings in `option` are the
/// ones of `hbs_cli.md` 3.3; the text a user sees is the table of `hbs_cli.md` 8.1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UsageError {
    /// An argument that is not Unicode (on Windows, an unpaired surrogate), as given. A path
    /// becomes a text of the record exactly as it was received, so it must be one.
    NotUnicode { argument: OsString },
    /// An argument that is no command, option or value of this stage, as given.
    Unknown { argument: OsString },
    /// A required argument, or the value of an option, is missing or empty.
    Missing { option: &'static str },
    /// An option given twice.
    Repeated { option: &'static str },
    /// A command or option of design 7 that a later contract adds, or a second test file.
    NotSupportedYet { option: &'static str },
    /// Stage stub: the body is not written in this stage. Removed by S1-15.
    NotInThisStage,
}

/// Reads the arguments after the program name (`std::env::args_os().skip(1)`) as a command
/// (`hbs_cli.md` 3.3). It reads no file and no environment variable. An argument that is not
/// Unicode is refused with [`UsageError::NotUnicode`], wherever it stands.
///
/// The skeleton reads nothing: it answers [`UsageError::NotInThisStage`].
pub fn parse_args(args: &[OsString]) -> Result<Command, UsageError> {
    let _ = args;
    Err(UsageError::NotInThisStage)
}
