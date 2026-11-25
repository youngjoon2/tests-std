//! The command line: `hbs run <test.hbt>... --dut <file.dut.toml> --simulated --out <folder>
//! [--test <제목>]... [--tag <태그>]...` (`hbs_cli.md` sections 3 and 20.3), `hbs fmt
//! <file.hbt>... [--check]` (section 19), and `hbs check <test.hbt>... --dut <file.dut.toml>`
//! and `hbs plan <test.hbt> --dut <file.dut.toml>` of contract 50 (section 20.3).

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use hbs_engine::RunTarget;
use hbs_plan::Selection;
use hbs_schema::{Digest, Name};

mod stage_args;

/// One saved input file of a run: its path and, when the caller knows it, the digest its
/// bytes must have (design 7: a run is given saved files by path and digest; the engine
/// process reads the bytes itself).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputRef {
    pub path: PathBuf,
    pub expected: Option<Digest>,
}

/// What `hbs run` is asked to do: one or more test files, run as one run (OD-66 (a),
/// `hbs_cli.md` 20.3, 20.7).
///
/// `selection` is what `--test` and `--tag` gave, as written and in command-line order
/// (`hbs_cli.md` 20.2, 20.7); the empty selection selects every test. Preflight chooses the
/// tests it names (`hbs_plan.md` 6.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRequest {
    pub tests: Vec<InputRef>,
    pub dut: InputRef,
    pub target: RunTarget,
    pub out: PathBuf,
    pub selection: Selection,
    pub images: Vec<crate::ImageOverride>,
    pub require: Option<crate::RunRequirement>,
    /// Engine-mode saved-input expectations; None for the ordinary command line.
    pub expected: Option<crate::RunExpectations>,
}

/// A bench run binds its CLI permit to the exact session built from this bench file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchRunRequest {
    pub run: RunRequest,
    pub bench: PathBuf,
    pub permit: Name,
}

/// What `hbs check` is asked to do (`hbs_cli.md` 20.2, 20.5): the test files in the order
/// given, a file given twice standing twice, and the profile to check them against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckRequest {
    pub tests: Vec<InputRef>,
    pub dut: InputRef,
    /// The tests the check applies (`--test`, `--tag`; judgment D-20), as for `run`. Empty:
    /// every test.
    pub selection: Selection,
}

/// What `hbs plan` is asked to do (`hbs_cli.md` 20.2, 20.6): one test file and the profile to
/// plan it with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanRequest {
    pub test: InputRef,
    pub dut: InputRef,
    /// As [`CheckRequest::selection`].
    pub selection: Selection,
}

/// What `hbs fmt` is asked to do (`hbs_cli.md` 19): the files in the order they were given,
/// a file given twice standing twice, and whether only to check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FmtRequest {
    pub files: Vec<PathBuf>,
    pub check: bool,
}

/// The implemented command surface of `hbs.exe` (contracts 50 and 52).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Run(RunRequest),
    BenchRun(BenchRunRequest),
    Fmt(FmtRequest),
    Check(CheckRequest),
    Plan(PlanRequest),
    Engine,
    Export {
        folder: PathBuf,
        format: hbs_record::ExportFormat,
    },
    PackTest(crate::PackTestRequest),
    PackEnable(crate::PackEnableRequest),
    PackList(crate::PackListRequest),
    Probe(crate::ProbeRequest),
    Safe(crate::SafeRequest),
    /// `hbs permit list [--format csv]` (FR-GAP-1): the unattended permits of this PC's store.
    PermitList(crate::PermitListRequest),
}

/// Why the arguments are not a command of this stage. The spellings in `option` are the
/// ones of `hbs_cli.md` 3.3; the text a user sees is the table of `hbs_cli.md` 8.1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UsageError {
    /// An argument that is not Unicode (on Windows, an unpaired surrogate), as given. A path
    /// becomes a text of the record exactly as it was received, so it must be one.
    NotUnicode {
        argument: OsString,
    },
    /// An argument that is no command, option or value of this stage, as given.
    Unknown {
        argument: OsString,
    },
    /// A required argument, or the value of an option, is missing or empty.
    Missing {
        option: &'static str,
    },
    /// An option given twice, or a second test file of `plan` (`<test.hbt>`, `hbs_cli.md` 20.3).
    Repeated {
        option: &'static str,
    },
    Conflict {
        first: &'static str,
        second: &'static str,
    },
    InvalidValue {
        option: &'static str,
        argument: OsString,
    },
    RepeatedImage {
        name: Name,
    },
    /// A file given to `hbs fmt` whose file name is not `<name>.hbt`, as given.
    NotHbt {
        argument: OsString,
    },
    /// The value of `option` must be a name and is not, as given: `--tag` of contract 50
    /// (`hbs_cli.md` 20.3). The message is 8.1's.
    NotAName {
        option: &'static str,
        argument: OsString,
    },
}

/// The command that runs tests (`hbs_cli.md` 3, 20.3).
const RUN: &str = "run";
/// The commands of contract 50 besides `fmt` (`hbs_cli.md` 20.3).
const CHECK: &str = "check";
const PLAN: &str = "plan";
/// The spelling that stands for the missing command in [`UsageError`].
const COMMAND: &str = "<command>";
/// The spelling that stands for the test file in [`UsageError`].
const TEST_FILE: &str = "<test.hbt>";
const DUT: &str = "--dut";
const OUT: &str = "--out";
const SIMULATED: &str = "--simulated";
/// The command of `hbs_cli.md` 19.
const FMT: &str = "fmt";
/// The one option of `fmt`.
const FMT_CHECK: &str = "--check";
/// The spelling that stands for the files of `fmt` in [`UsageError`].
const FMT_FILE: &str = "<file.hbt>";
/// The suffix of a file name `fmt` takes, letter case included.
const HBT_SUFFIX: &str = ".hbt";

/// The options that select tests (`hbs_cli.md` 20.3): each may be given again, and every value
/// goes to the selection in command-line order. `run`, `check` and `plan` take them (FX-GEN2,
/// judgment D-20: the check applies what the run applies).
const TEST: &str = "--test";
const TAG: &str = "--tag";

/// The global display option precedes the command. Command arguments stay byte-for-byte intact.
pub fn command_language(
    args: &[OsString],
) -> Result<(hbs_schema::language::Language, &[OsString]), UsageError> {
    if args.first().is_none_or(|a| a != "--lang") {
        if args.iter().any(|a| a == "--lang") {
            return Err(UsageError::Unknown {
                argument: "--lang".into(),
            });
        }
        return Ok((hbs_schema::language::Language::English, args));
    }
    let raw = args
        .get(1)
        .ok_or(UsageError::Missing { option: "--lang" })?;
    let selected = hbs_schema::language::Language::parse(text(raw)?).ok_or_else(|| {
        UsageError::InvalidValue {
            option: "--lang",
            argument: raw.clone(),
        }
    })?;
    if args[2..].iter().any(|a| a == "--lang") {
        return Err(UsageError::Repeated { option: "--lang" });
    }
    Ok((selected, &args[2..]))
}

/// Reads the arguments after the program name (`std::env::args_os().skip(1)`) as a command
/// (`hbs_cli.md` 3.3, 19.1 for `fmt`, 20.3 for `check` and `plan`). It reads no file and no
/// environment variable. An argument that is not Unicode is refused with
/// [`UsageError::NotUnicode`], wherever it stands.
///
/// The arguments are read from the left and the first error stops the reading. After the last
/// argument of `run` the missing ones are looked for in this order: the test file, `--dut`,
/// `--simulated`, `--out`; after those of `check` and `plan`: the test file, `--dut`. A path is
/// taken as the text it was given: nothing is normalized, unquoted or looked up. The test files
/// of `run` and `check` stay in the order given, a file given twice standing twice.
pub fn parse_args(args: &[OsString]) -> Result<Command, UsageError> {
    let mut rest = args.iter();
    let Some(command) = rest.next() else {
        return Err(UsageError::Missing { option: COMMAND });
    };
    let word = text(command)?;
    if word == "engine" {
        if let Some(argument) = rest.next() {
            text(argument)?;
            return Err(UsageError::Unknown {
                argument: argument.clone(),
            });
        }
        return Ok(Command::Engine);
    }
    if word == "export" {
        return export_args(rest);
    }
    if word == FMT {
        return fmt_args(rest);
    }
    if word == "pack" {
        return stage_args::pack(rest);
    }
    if word == "permit" {
        return stage_args::permit(rest);
    }
    if word == "probe" || word == "safe" {
        return stage_args::bench_command(word, rest);
    }
    if word == CHECK {
        let (tests, dut, selection) = checked_args(rest, Files::Many)?;
        return Ok(Command::Check(CheckRequest {
            tests: tests.into_iter().map(given).collect(),
            dut: given(dut),
            selection,
        }));
    }
    if word == PLAN {
        let (tests, dut, selection) = checked_args(rest, Files::One)?;
        let mut tests = tests.into_iter();
        let (Some(test), None) = (tests.next(), tests.next()) else {
            unreachable!("checked_args gives plan exactly one test file");
        };
        return Ok(Command::Plan(PlanRequest {
            test: given(test),
            dut: given(dut),
            selection,
        }));
    }
    if word != RUN {
        return Err(UsageError::Unknown {
            argument: command.clone(),
        });
    }
    run_args(rest)
}

/// One run folder and a requested report encoding.
fn export_args(mut args: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let mut folder = None;
    let mut format = None;
    while let Some(arg) = args.next() {
        let word = text(arg)?;
        if word == "--format" {
            let raw = value("--format", format.is_some(), args.next())?;
            format = Some(match text(&raw)? {
                "junit" => hbs_record::ExportFormat::Junit,
                "csv" => hbs_record::ExportFormat::Csv,
                _ => {
                    return Err(UsageError::InvalidValue {
                        option: "--format",
                        argument: raw,
                    });
                }
            });
        } else if word.starts_with('-') {
            return Err(UsageError::Unknown {
                argument: arg.clone(),
            });
        } else if word.is_empty() {
            return Err(UsageError::Missing {
                option: "<run-folder>",
            });
        } else if folder.replace(PathBuf::from(arg)).is_some() {
            return Err(UsageError::Repeated {
                option: "<run-folder>",
            });
        }
    }
    Ok(Command::Export {
        folder: folder.ok_or(UsageError::Missing {
            option: "<run-folder>",
        })?,
        format: format.ok_or(UsageError::Missing { option: "--format" })?,
    })
}

/// The arguments after `run` (`hbs_cli.md` 3.3, 20.3): any order; `--dut` and `--out` with the
/// value rule of 3.3 and once each; `--simulated` once; `--test` and `--tag` with the value
/// rule and as often as given, a `--tag` value a name; stage-three values follow contract 52;
/// any other argument that starts with `-` and the empty one unknown; every
/// other argument a test file, in the order given.
fn run_args(mut rest: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let mut tests = Vec::new();
    let mut dut = None;
    let mut simulated = false;
    let mut out = None;
    let mut selection = Selection::default();
    let mut bench = None;
    let mut arm = None;
    let mut images = Vec::new();
    let mut require = None;
    while let Some(argument) = rest.next() {
        let word = text(argument)?;
        match word {
            DUT => dut = Some(value(DUT, dut.is_some(), rest.next())?),
            OUT => out = Some(value(OUT, out.is_some(), rest.next())?),
            SIMULATED if simulated => {
                return Err(UsageError::Repeated { option: SIMULATED });
            }
            SIMULATED => {
                if bench.is_some() {
                    return Err(UsageError::Conflict {
                        first: "--bench",
                        second: SIMULATED,
                    });
                }
                // A permit arms a bench run only (FR-FNB-22): with `--simulated` the two
                // conflict, whichever comes first.
                if arm.is_some() {
                    return Err(UsageError::Conflict {
                        first: "--arm",
                        second: SIMULATED,
                    });
                }
                simulated = true;
            }
            "--bench" => {
                if simulated {
                    return Err(UsageError::Conflict {
                        first: SIMULATED,
                        second: "--bench",
                    });
                }
                bench = Some(value("--bench", bench.is_some(), rest.next())?);
            }
            "--arm" => {
                if simulated {
                    return Err(UsageError::Conflict {
                        first: SIMULATED,
                        second: "--arm",
                    });
                }
                arm = Some(value("--arm", arm.is_some(), rest.next())?);
            }
            "--image" => {
                let argument = value("--image", false, rest.next())?;
                let image = stage_args::image(argument)?;
                if images
                    .iter()
                    .any(|prior: &crate::ImageOverride| prior.name == image.name)
                {
                    return Err(UsageError::RepeatedImage { name: image.name });
                }
                images.push(image);
            }
            "--require" => {
                let argument = value("--require", require.is_some(), rest.next())?;
                if text(&argument)? != "verified" {
                    return Err(UsageError::InvalidValue {
                        option: "--require",
                        argument,
                    });
                }
                require = Some(crate::RunRequirement::Verified);
            }
            TEST | TAG => select(&mut selection, word, rest.next())?,
            _ => {
                if word.is_empty() || word.starts_with('-') {
                    return Err(UsageError::Unknown {
                        argument: argument.clone(),
                    });
                }
                tests.push(argument.clone());
            }
        }
    }
    if arm.is_some() && bench.is_none() {
        return Err(UsageError::Missing { option: "--bench" });
    }

    if tests.is_empty() {
        return Err(UsageError::Missing { option: TEST_FILE });
    }
    let Some(dut) = dut else {
        return Err(UsageError::Missing { option: DUT });
    };
    if !simulated && bench.is_none() {
        return Err(UsageError::Missing { option: SIMULATED });
    }
    let Some(out) = out else {
        return Err(UsageError::Missing { option: OUT });
    };
    let run = RunRequest {
        tests: tests.into_iter().map(given).collect(),
        dut: given(dut),
        target: if bench.is_some() {
            RunTarget::Bench
        } else {
            RunTarget::Simulated
        },
        out: PathBuf::from(out),
        selection,
        images,
        require,
        expected: None,
    };
    match bench {
        Some(path) => {
            let argument = arm.ok_or(UsageError::Missing { option: "--arm" })?;
            let permit = Name::new(text(&argument)?).ok_or(UsageError::NotAName {
                option: "--arm",
                argument,
            })?;
            Ok(Command::BenchRun(BenchRunRequest {
                run,
                bench: path.into(),
                permit,
            }))
        }
        None => Ok(Command::Run(run)),
    }
}

/// The arguments after `fmt` (`hbs_cli.md` 19.1), read by the rules of `run` (3.3): any order,
/// `--check` once, any other argument that starts with `-` and the empty one unknown, every
/// other argument a file whose name must be `<name>.hbt`. Files given twice stay twice.
fn fmt_args(rest: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let mut files = Vec::new();
    let mut check = false;
    for argument in rest {
        let word = text(argument)?;
        if word == FMT_CHECK {
            if check {
                return Err(UsageError::Repeated { option: FMT_CHECK });
            }
            check = true;
        } else if word.is_empty() || word.starts_with('-') {
            return Err(UsageError::Unknown {
                argument: argument.clone(),
            });
        } else if !names_an_hbt_file(word) {
            return Err(UsageError::NotHbt {
                argument: argument.clone(),
            });
        } else {
            files.push(PathBuf::from(argument));
        }
    }
    if files.is_empty() {
        return Err(UsageError::Missing { option: FMT_FILE });
    }
    Ok(Command::Fmt(FmtRequest { files, check }))
}

/// How many test files a command of `hbs_cli.md` 20.3 takes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Files {
    /// One or more, in the order given; a file given twice stands twice (`check`).
    Many,
    /// Exactly one: a second is [`UsageError::Repeated`] at its place, since a plan is shown of
    /// one file and a second file is no later form (`plan`).
    One,
}

/// The arguments after `check` or `plan` (`hbs_cli.md` 20.3), read by the rules of 3.3: any
/// order, `--dut` with the value rule of 3.3, `--test` and `--tag` as for `run` (judgment
/// D-20), any other argument that starts with `-` (`--simulated` and `--out` among them) and
/// the empty one unknown, every other argument a test file. After the last argument the missing
/// ones are looked for in this order: the test file, `--dut`.
fn checked_args(
    mut rest: std::slice::Iter<'_, OsString>,
    files: Files,
) -> Result<(Vec<OsString>, OsString, Selection), UsageError> {
    let mut tests = Vec::new();
    let mut dut = None;
    let mut selection = Selection::default();
    while let Some(argument) = rest.next() {
        let word = text(argument)?;
        if word == DUT {
            dut = Some(value(DUT, dut.is_some(), rest.next())?);
            continue;
        }
        if word == TEST || word == TAG {
            select(&mut selection, word, rest.next())?;
            continue;
        }
        if word.is_empty() || word.starts_with('-') {
            return Err(UsageError::Unknown {
                argument: argument.clone(),
            });
        }
        if files == Files::One && !tests.is_empty() {
            return Err(UsageError::Repeated { option: TEST_FILE });
        }
        tests.push(argument.clone());
    }
    if tests.is_empty() {
        return Err(UsageError::Missing { option: TEST_FILE });
    }
    let Some(dut) = dut else {
        return Err(UsageError::Missing { option: DUT });
    };
    Ok((tests, dut, selection))
}

/// The value of `--test` (`option` is `TEST`) or `--tag` (`TAG`) into `selection`, by the value
/// rule of 3.3: `--test` takes any text, `--tag` a name (`NotAName` otherwise).
fn select(
    selection: &mut Selection,
    option: &str,
    next: Option<&OsString>,
) -> Result<(), UsageError> {
    if option == TEST {
        let given = value(TEST, false, next)?;
        selection.tests.push(text(&given)?.to_owned());
        return Ok(());
    }
    let given = value(TAG, false, next)?;
    let Some(tag) = Name::new(text(&given)?) else {
        return Err(UsageError::NotAName {
            option: TAG,
            argument: given,
        });
    };
    selection.tags.push(tag);
    Ok(())
}

/// A path the command line gave: as received, with no digest (`hbs_cli.md` 3.3).
fn given(path: OsString) -> InputRef {
    InputRef {
        path: PathBuf::from(path),
        expected: None,
    }
}

/// Whether the last component of `path` is `<name>.hbt`: the suffix exactly, letter case
/// included, after a name that is not empty (the rule `profile_name_of` has for `.dut.toml`).
fn names_an_hbt_file(path: &str) -> bool {
    Path::new(path)
        .file_name()
        .and_then(OsStr::to_str)
        .and_then(|name| name.strip_suffix(HBT_SUFFIX))
        .is_some_and(|name| !name.is_empty())
}

/// The argument as text, or the usage error of an argument that is not Unicode.
fn text(argument: &OsStr) -> Result<&str, UsageError> {
    argument.to_str().ok_or_else(|| UsageError::NotUnicode {
        argument: argument.to_os_string(),
    })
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
