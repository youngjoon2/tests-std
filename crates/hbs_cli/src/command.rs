//! The command line of stage 1: `hbs run <test.hbt> --dut <file.dut.toml> --simulated
//! --out <folder>` (`hbs_cli.md` section 3).

use std::ffi::{OsStr, OsString};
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
}

/// The command of this stage; also the spelling of the missing command.
const RUN: &str = "run";
/// The spelling that stands for the test file in [`UsageError`].
const TEST_FILE: &str = "<test.hbt>";
const DUT: &str = "--dut";
const OUT: &str = "--out";
const SIMULATED: &str = "--simulated";

/// The commands of design 7 that a later contract adds (OD-42), known by name.
const LATER_COMMANDS: [&str; 7] = ["check", "plan", "fmt", "pack", "probe", "safe", "engine"];

/// The options of design 7 that a later contract adds (OD-42), known by name. Their values
/// are not read.
const LATER_OPTIONS: [&str; 6] = [
    "--bench",
    "--arm",
    "--test",
    "--tag",
    "--image",
    "--require",
];

/// Reads the arguments after the program name (`std::env::args_os().skip(1)`) as a command
/// (`hbs_cli.md` 3.3). It reads no file and no environment variable. An argument that is not
/// Unicode is refused with [`UsageError::NotUnicode`], wherever it stands.
///
/// The arguments are read from the left and the first error stops the reading. After the last
/// argument the missing ones are looked for in this order: the test file, `--dut`,
/// `--simulated`, `--out`. A path is taken as the text it was given: nothing is normalized,
/// unquoted or looked up.
pub fn parse_args(args: &[OsString]) -> Result<Command, UsageError> {
    let mut rest = args.iter();
    let Some(command) = rest.next() else {
        return Err(UsageError::Missing { option: RUN });
    };
    let word = text(command)?;
    if word != RUN {
        return Err(match known(&LATER_COMMANDS, word) {
            Some(option) => UsageError::NotSupportedYet { option },
            None => UsageError::Unknown {
                argument: command.clone(),
            },
        });
    }
    let mut test = None;
    let mut dut = None;
    let mut simulated = false;
    let mut out = None;
    while let Some(argument) = rest.next() {
        let word = text(argument)?;
        match word {
            DUT => dut = Some(value(DUT, dut.is_some(), rest.next())?),
            OUT => out = Some(value(OUT, out.is_some(), rest.next())?),
            SIMULATED if simulated => {
                return Err(UsageError::Repeated { option: SIMULATED });
            }
            SIMULATED => simulated = true,
            _ => {
                if let Some(option) = known(&LATER_OPTIONS, word) {
                    return Err(UsageError::NotSupportedYet { option });
                }
                if word.is_empty() || word.starts_with('-') {
                    return Err(UsageError::Unknown {
                        argument: argument.clone(),
                    });
                }
                if test.is_some() {
                    return Err(UsageError::NotSupportedYet { option: TEST_FILE });
                }
                test = Some(argument.clone());
            }
        }
    }
    let Some(test) = test else {
        return Err(UsageError::Missing { option: TEST_FILE });
    };
    let Some(dut) = dut else {
        return Err(UsageError::Missing { option: DUT });
    };
    if !simulated {
        return Err(UsageError::Missing { option: SIMULATED });
    }
    let Some(out) = out else {
        return Err(UsageError::Missing { option: OUT });
    };
    Ok(Command::Run(RunRequest {
        tests: vec![InputRef {
            path: PathBuf::from(test),
            expected: None,
        }],
        dut: InputRef {
            path: PathBuf::from(dut),
            expected: None,
        },
        target: RunTarget::Simulated,
        out: PathBuf::from(out),
    }))
}

/// The argument as text, or the usage error of an argument that is not Unicode.
fn text(argument: &OsStr) -> Result<&str, UsageError> {
    argument.to_str().ok_or_else(|| UsageError::NotUnicode {
        argument: argument.to_os_string(),
    })
}

/// The spelling of `word` in `table`, with the lifetime of the table.
fn known(table: &[&'static str], word: &str) -> Option<&'static str> {
    table.iter().copied().find(|spelling| *spelling == word)
}

/// The value of `option`: the next argument, whatever it is (`-x` too). A second `option` is
/// [`UsageError::Repeated`] before its value is read; no next argument, or an empty one, is
/// [`UsageError::Missing`]; a next argument that is not Unicode is
/// [`UsageError::NotUnicode`], at its place.
fn value(
    option: &'static str,
    given: bool,
    next: Option<&OsString>,
) -> Result<OsString, UsageError> {
    if given {
        return Err(UsageError::Repeated { option });
    }
    let Some(next) = next else {
        return Err(UsageError::Missing { option });
    };
    if text(next)?.is_empty() {
        return Err(UsageError::Missing { option });
    }
    Ok(next.clone())
}
