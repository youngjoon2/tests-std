//! The command line: `hbs run <test.hbt>... --dut <file.dut.toml> --simulated --out <folder>
//! [--test <제목>]... [--tag <태그>]...` (`hbs_cli.md` sections 3 and 20.3) with its run suite
//! form `hbs run --suite <file>`, `check --suite` and `plan --suite` (ADR 0058), `hbs fmt
//! <file.hbt>... [--check]` (section 19), and `hbs check <test.hbt>... --dut <file.dut.toml>`
//! and `hbs plan <test.hbt> --dut <file.dut.toml>` of contract 50 (section 20.3). `run
//! --simulated` and `check` take `--dut` more than once (judgment D-28, 20.3.1), and `hbs check
//! --bench <file>` checks a bench file (20.5.2).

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
    /// The run suite file of a suite run (ADR 0058): then `tests` are the suite's entry files in
    /// entry order, `selection` is empty, and the run is one run with one record. `None`: the
    /// run is no suite's.
    pub suite: Option<InputRef>,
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
    /// The run suite file of a suite's check (ADR 0058), as [`RunRequest::suite`]: then `tests`
    /// are the suite's entry files in entry order and `selection` is empty. `None`: no suite.
    pub suite: Option<InputRef>,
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

/// What `hbs plan --suite` is asked to do once its suite file is read (ADR 0058, `hbs_cli.md`
/// 「실행 묶음」): the suite file with the digest of the bytes read, its entries' test files in
/// entry order, and the one profile to plan them with. The suite's entries select its tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuitePlanRequest {
    pub suite: InputRef,
    pub tests: Vec<InputRef>,
    pub dut: InputRef,
}

/// `hbs run --suite`, `hbs check --suite` or `hbs plan --suite` as the command line gave it
/// (ADR 0058, `hbs_cli.md` 「실행 묶음」): the suite file and the `--dut` values as received. The
/// suite file names the test files and may name the profiles, so nothing here is a run yet:
/// [`suite_command`](crate::suite_command) reads the file and makes the ordinary command of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteRequest {
    /// The suite file, as received.
    pub suite: PathBuf,
    /// Every `--dut`, in the order given; empty when none was given (a suite that declares its
    /// profiles takes none).
    pub duts: Vec<InputRef>,
    pub form: SuiteForm,
}

/// Which command a [`SuiteRequest`] is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SuiteForm {
    Run(SuiteRun),
    Check,
    Plan,
}

/// The options of `hbs run --suite` besides the suite and the profiles: those of `hbs run`
/// that select no test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteRun {
    pub target: RunTarget,
    pub out: PathBuf,
    pub images: Vec<crate::ImageOverride>,
    pub require: Option<crate::RunRequirement>,
    /// The bench file and the permit of a bench run (`--bench`, `--arm`); `None` for
    /// `--simulated`.
    pub bench: Option<SuiteBench>,
}

/// The bench of `hbs run --suite … --bench <file> --arm <permit id>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteBench {
    pub bench: PathBuf,
    pub permit: Name,
}

/// `hbs run … --simulated` or `hbs check` with `--dut` given more than once (judgment D-28,
/// `hbs_cli.md` 20.3.1): each profile is run (or checked) on its own, one after another, in the
/// order given. `request` is the request every profile shares, with the first `--dut` as its
/// `dut`; the runner gives each profile its own `dut` and, for a run, its own folder
/// (`hbs_cli.md` 20.7.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EachProfile<R> {
    pub request: R,
    /// Every `--dut`, in command-line order, the first included: two or more. A file given
    /// twice stands twice.
    pub duts: Vec<InputRef>,
}

/// What `hbs check --bench <file>` is asked to do (`hbs_cli.md` 20.5.2): the bench file, as
/// received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckBenchRequest {
    pub bench: PathBuf,
}

/// What `hbs fmt` is asked to do (`hbs_cli.md` 19): the files in the order they were given,
/// a file given twice standing twice, and whether only to check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FmtRequest {
    pub files: Vec<PathBuf>,
    pub check: bool,
}

/// What `hbs convert` is asked to do (ADR 0056, `hbs_cli.md` 23): the CSV test file, the new
/// `.hbt` file, and whether the conversion is the draft import (`--draft`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConvertRequest {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub draft: bool,
}

/// The implemented command surface of `hbs.exe` (contracts 50 and 52).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Run(RunRequest),
    /// `hbs run … --simulated` with two or more `--dut` (judgment D-28).
    RunProfiles(EachProfile<RunRequest>),
    BenchRun(BenchRunRequest),
    Fmt(FmtRequest),
    Check(CheckRequest),
    /// `hbs check` with two or more `--dut` (judgment D-28).
    CheckProfiles(EachProfile<CheckRequest>),
    /// `hbs check --bench <file>` (GEN-V-13, `hbs_cli.md` 20.5.2).
    CheckBench(CheckBenchRequest),
    Plan(PlanRequest),
    /// `hbs plan --suite` once its suite file is read (ADR 0058).
    PlanSuite(SuitePlanRequest),
    /// `hbs run --suite`, `hbs check --suite` or `hbs plan --suite` before its suite file is
    /// read (ADR 0058): [`suite_command`](crate::suite_command) makes one of the other commands
    /// of it.
    Suite(SuiteRequest),
    Engine,
    /// `hbs export <folder>... --format junit|csv|csv-lines` (FX-MEAS: `csv-lines`; SUITE-N2:
    /// several folders, in the order given, each once).
    Export {
        folders: Vec<PathBuf>,
        format: crate::export::ExportKind,
    },
    PackTest(crate::PackTestRequest),
    PackEnable(crate::PackEnableRequest),
    PackList(crate::PackListRequest),
    /// `hbs pack dev <folder>` (ADR 0060): `pack enable` that records the folder in development.
    PackDevelop(crate::PackEnableRequest),
    PackDigest(crate::PackDigestRequest),
    PackInstall(crate::PackInstallRequest),
    PackDisable(crate::PackDisableRequest),
    Probe(crate::ProbeRequest),
    Safe(crate::SafeRequest),
    /// `hbs permit list [--format csv]` (FR-GAP-1): the unattended permits of this PC's store.
    PermitList(crate::PermitListRequest),
    /// `hbs convert <test.csv> <new.hbt> [--draft]` (ADR 0056).
    Convert(ConvertRequest),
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
    /// A second `--dut` is this only for `plan` and a bench run (20.3.1).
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
/// The bench file of a bench run (contract 52) and of `hbs check --bench` (20.5.2).
const BENCH: &str = "--bench";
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

/// The run suite file of `run`, `check` and `plan` (ADR 0058): with it the suite's entries name
/// the test files and select the tests, so it takes no test file, no `--test` and no `--tag`.
const SUITE: &str = "--suite";

/// What a suite's request reads in place of the test files and their selection: the first of
/// them given, by the spelling a [`UsageError::Conflict`] names it with, and then the conflict
/// with `--suite` at the place of whichever of the two came second (`hbs_cli.md` 「실행 묶음」).
#[derive(Default)]
struct Picked {
    /// The first test file, `--test` or `--tag` given.
    first: Option<&'static str>,
    /// The suite file, once `--suite` was given.
    suite: Option<OsString>,
}

impl Picked {
    /// A test file, `--test` or `--tag` (`what`, its spelling) at this place: a conflict when
    /// `--suite` came before.
    fn pick(&mut self, what: &'static str) -> Result<(), UsageError> {
        if self.suite.is_some() {
            return Err(UsageError::Conflict {
                first: SUITE,
                second: what,
            });
        }
        self.first.get_or_insert(what);
        Ok(())
    }

    /// `--suite` at this place, its value the next argument: a conflict when a test file,
    /// `--test` or `--tag` came before, repeated when `--suite` did.
    fn suite(&mut self, next: Option<&OsString>) -> Result<(), UsageError> {
        if let Some(first) = self.first {
            return Err(UsageError::Conflict {
                first,
                second: SUITE,
            });
        }
        self.suite = Some(value(SUITE, self.suite.is_some(), next)?);
        Ok(())
    }
}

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
/// of `run` and `check` stay in the order given, a file given twice standing twice; so do the
/// `--dut` values of `run --simulated` and `check` (judgment D-28, `hbs_cli.md` 20.3.1).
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
    // `hbs help` and `hbs --help` take no argument: the help of the one word is the caller's
    // (`main`). The argument after the word is the one not taken (BB3 FN-F6: before, the word
    // itself was named); the word alone is no command of this function.
    if word == "help" || word == "--help" {
        let argument = rest.next().unwrap_or(command);
        text(argument)?;
        return Err(UsageError::Unknown {
            argument: argument.clone(),
        });
    }
    if word == "export" {
        return export_args(rest);
    }
    if word == CONVERT {
        return convert_args(rest);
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
        // `hbs check --bench <file>` is the form whose first argument is `--bench` (20.5.2);
        // after a test file `--bench` is no option of `check` (20.3).
        if rest.as_slice().first().is_some_and(|first| first == BENCH) {
            return bench_check_args(rest);
        }
        let read = checked_args(rest, Files::Many)?;
        if let Some(suite) = read.suite {
            return Ok(suite_request(suite, read.duts, SuiteForm::Check));
        }
        let mut duts = read.duts.into_iter().map(given);
        let Some(dut) = duts.next() else {
            unreachable!("checked_args gives at least one --dut");
        };
        let request = CheckRequest {
            tests: read.tests.into_iter().map(given).collect(),
            dut,
            selection: read.selection,
            suite: None,
        };
        let more: Vec<InputRef> = duts.collect();
        if more.is_empty() {
            return Ok(Command::Check(request));
        }
        let mut each = vec![request.dut.clone()];
        each.extend(more);
        return Ok(Command::CheckProfiles(EachProfile {
            request,
            duts: each,
        }));
    }
    if word == PLAN {
        let read = checked_args(rest, Files::One)?;
        if let Some(suite) = read.suite {
            return Ok(suite_request(suite, read.duts, SuiteForm::Plan));
        }
        let mut tests = read.tests.into_iter();
        let (Some(test), None) = (tests.next(), tests.next()) else {
            unreachable!("checked_args gives plan exactly one test file");
        };
        let mut duts = read.duts.into_iter();
        let (Some(dut), None) = (duts.next(), duts.next()) else {
            unreachable!("checked_args gives plan exactly one --dut");
        };
        return Ok(Command::Plan(PlanRequest {
            test: given(test),
            dut: given(dut),
            selection: read.selection,
        }));
    }
    if word != RUN {
        return Err(UsageError::Unknown {
            argument: command.clone(),
        });
    }
    run_args(rest)
}

/// The command of `hbs_cli.md` 23 and its words in [`UsageError`].
const CONVERT: &str = "convert";
const CONVERT_SOURCE: &str = "<test.csv>";
const CONVERT_DESTINATION: &str = "<new.hbt>";
const DRAFT: &str = "--draft";

/// The arguments after `convert` (`hbs_cli.md` 23.1): the CSV file, then the new `.hbt` file,
/// and `--draft` once anywhere. Another argument that starts with `-`, a third file and the
/// empty argument are refused; the new file's name is `<name>.hbt`. Nothing is read here.
fn convert_args(args: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let mut files: Vec<&OsString> = Vec::new();
    let mut draft = false;
    for arg in args {
        let word = text(arg)?;
        if word == DRAFT {
            if draft {
                return Err(UsageError::Repeated { option: DRAFT });
            }
            draft = true;
        } else if word.starts_with('-') || files.len() == 2 {
            return Err(UsageError::Unknown {
                argument: arg.clone(),
            });
        } else if word.is_empty() {
            let option = if files.is_empty() {
                CONVERT_SOURCE
            } else {
                CONVERT_DESTINATION
            };
            return Err(UsageError::Missing { option });
        } else {
            files.push(arg);
        }
    }
    let mut files = files.into_iter();
    let source = files.next().ok_or(UsageError::Missing {
        option: CONVERT_SOURCE,
    })?;
    let destination = files.next().ok_or(UsageError::Missing {
        option: CONVERT_DESTINATION,
    })?;
    let named = Path::new(destination)
        .file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|name| name.len() > HBT_SUFFIX.len() && name.ends_with(HBT_SUFFIX));
    if !named {
        return Err(UsageError::NotHbt {
            argument: destination.clone(),
        });
    }
    Ok(Command::Convert(ConvertRequest {
        source: PathBuf::from(source),
        destination: PathBuf::from(destination),
        draft,
    }))
}

/// One or more run folders and a requested report encoding (`hbs_cli.md` 「여러 기록의
/// 내보내기」): the folders in the order given; a folder given again with the same text is
/// repeated, at its place.
fn export_args(mut args: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let mut folders: Vec<PathBuf> = Vec::new();
    let mut format = None;
    while let Some(arg) = args.next() {
        let word = text(arg)?;
        if word == "--format" {
            let raw = value("--format", format.is_some(), args.next())?;
            format = Some(match text(&raw)? {
                "junit" => hbs_record::ExportFormat::Junit.into(),
                "csv" => hbs_record::ExportFormat::Csv.into(),
                "csv-lines" => crate::export::ExportKind::Lines,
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
        } else if folders.iter().any(|folder| folder.as_os_str() == arg) {
            return Err(UsageError::Repeated {
                option: "<run-folder>",
            });
        } else {
            folders.push(PathBuf::from(arg));
        }
    }
    if folders.is_empty() {
        return Err(UsageError::Missing {
            option: "<run-folder>",
        });
    }
    Ok(Command::Export {
        folders,
        format: format.ok_or(UsageError::Missing { option: "--format" })?,
    })
}

/// The arguments after `run` (`hbs_cli.md` 3.3, 20.3): any order; `--dut` with the value rule
/// of 3.3, as often as given (judgment D-28, 20.3.1) but once for a bench run: a second `--dut`
/// with `--bench` is repeated, wherever `--bench` stands; `--out` with the value rule and once;
/// `--simulated` once; `--test` and `--tag` with the value rule and as often as given, a `--tag`
/// value a name; stage-three values follow contract 52; any other argument that starts with `-`
/// and the empty one unknown; every other argument a test file, in the order given. One `--dut`
/// is [`Command::Run`] as before; two or more are [`Command::RunProfiles`]. `--suite` (ADR 0058)
/// takes no test file, `--test` or `--tag` beside it ([`UsageError::Conflict`] at the place of
/// whichever came second) and makes the request a [`Command::Suite`]: only the target and
/// `--out` are looked for missing, the profiles after the suite file is read.
fn run_args(mut rest: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let mut picked = Picked::default();
    let mut tests = Vec::new();
    let mut duts: Vec<OsString> = Vec::new();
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
            // A bench run is one profile: a person changes the board between profiles, so the
            // runs of several profiles are never made one after another on a bench (20.3.1).
            DUT => duts.push(value(
                DUT,
                bench.is_some() && !duts.is_empty(),
                rest.next(),
            )?),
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
            BENCH => {
                if simulated {
                    return Err(UsageError::Conflict {
                        first: SIMULATED,
                        second: BENCH,
                    });
                }
                if duts.len() > 1 {
                    return Err(UsageError::Repeated { option: DUT });
                }
                bench = Some(value(BENCH, bench.is_some(), rest.next())?);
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
            SUITE => picked.suite(rest.next())?,
            TEST | TAG => {
                picked.pick(if word == TEST { TEST } else { TAG })?;
                select(&mut selection, word, rest.next())?;
            }
            _ => {
                if word.is_empty() || word.starts_with('-') {
                    return Err(UsageError::Unknown {
                        argument: argument.clone(),
                    });
                }
                picked.pick(TEST_FILE)?;
                tests.push(argument.clone());
            }
        }
    }
    if arm.is_some() && bench.is_none() {
        return Err(UsageError::Missing { option: "--bench" });
    }
    if let Some(suite) = picked.suite {
        // A suite names its test files and may name its profiles: what is missing is looked
        // for after it is read (`--dut`, `suite_command`).
        if !simulated && bench.is_none() {
            return Err(UsageError::Missing { option: SIMULATED });
        }
        let Some(out) = out else {
            return Err(UsageError::Missing { option: OUT });
        };
        let bench = match bench {
            Some(path) => Some(SuiteBench {
                bench: path.into(),
                permit: permit(arm)?,
            }),
            None => None,
        };
        let run = SuiteRun {
            target: if bench.is_some() {
                RunTarget::Bench
            } else {
                RunTarget::Simulated
            },
            out: PathBuf::from(out),
            images,
            require,
            bench,
        };
        return Ok(suite_request(suite, duts, SuiteForm::Run(run)));
    }

    if tests.is_empty() {
        return Err(UsageError::Missing { option: TEST_FILE });
    }
    let mut duts = duts.into_iter().map(given);
    let Some(dut) = duts.next() else {
        return Err(UsageError::Missing { option: DUT });
    };
    let more: Vec<InputRef> = duts.collect();
    if !simulated && bench.is_none() {
        return Err(UsageError::Missing { option: SIMULATED });
    }
    let Some(out) = out else {
        return Err(UsageError::Missing { option: OUT });
    };
    let run = RunRequest {
        tests: tests.into_iter().map(given).collect(),
        dut,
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
        suite: None,
    };
    match bench {
        Some(path) => Ok(Command::BenchRun(BenchRunRequest {
            run,
            bench: path.into(),
            permit: permit(arm)?,
        })),
        None if more.is_empty() => Ok(Command::Run(run)),
        None => {
            let mut each = vec![run.dut.clone()];
            each.extend(more);
            Ok(Command::RunProfiles(EachProfile {
                request: run,
                duts: each,
            }))
        }
    }
}

/// The permit of a bench run: the value of `--arm`, a name (`hbs_cli.md` 22.2). Missing after
/// `--bench` is `Missing { option: "--arm" }`.
fn permit(arm: Option<OsString>) -> Result<Name, UsageError> {
    let argument = arm.ok_or(UsageError::Missing { option: "--arm" })?;
    Name::new(text(&argument)?).ok_or(UsageError::NotAName {
        option: "--arm",
        argument,
    })
}

/// The request of `--suite <suite>` with the `--dut` values `duts`, as given.
fn suite_request(suite: OsString, duts: Vec<OsString>, form: SuiteForm) -> Command {
    Command::Suite(SuiteRequest {
        suite: PathBuf::from(suite),
        duts: duts.into_iter().map(given).collect(),
        form,
    })
}

/// The arguments after `check` when the first of them is `--bench` (`hbs_cli.md` 20.5.2):
/// `--bench` with the value rule of 3.3 and once; any other argument is no argument of this form
/// (`--dut`, a test file, `--test` among them) and unknown.
fn bench_check_args(mut rest: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let mut bench = None;
    while let Some(argument) = rest.next() {
        if text(argument)? == BENCH {
            bench = Some(value(BENCH, bench.is_some(), rest.next())?);
            continue;
        }
        return Err(UsageError::Unknown {
            argument: argument.clone(),
        });
    }
    let bench = bench.ok_or(UsageError::Missing { option: BENCH })?;
    Ok(Command::CheckBench(CheckBenchRequest {
        bench: PathBuf::from(bench),
    }))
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

/// What the arguments after `check` or `plan` gave: the test files and the `--dut` values in
/// the order given, the selection, and the suite file of `--suite`.
struct CheckedArgs {
    tests: Vec<OsString>,
    duts: Vec<OsString>,
    selection: Selection,
    suite: Option<OsString>,
}

/// The arguments after `check` or `plan` (`hbs_cli.md` 20.3), read by the rules of 3.3: any
/// order, `--dut` with the value rule of 3.3 (as often as given for `check`, judgment D-28;
/// once for `plan`, a second one repeated), `--test` and `--tag` as for `run` (judgment D-20),
/// `--suite` as for `run` (ADR 0058: no test file, `--test` or `--tag` beside it), any other
/// argument that starts with `-` (`--simulated` and `--out` among them) and the empty one
/// unknown, every other argument a test file. After the last argument the missing ones are
/// looked for in this order: the test file, `--dut`; a suite's are looked for once its file is
/// read. The `--dut` values are in the order given, at least one without a suite.
fn checked_args(
    mut rest: std::slice::Iter<'_, OsString>,
    files: Files,
) -> Result<CheckedArgs, UsageError> {
    let mut picked = Picked::default();
    let mut tests = Vec::new();
    let mut duts = Vec::new();
    let mut selection = Selection::default();
    while let Some(argument) = rest.next() {
        let word = text(argument)?;
        if word == DUT {
            let repeated = files == Files::One && !duts.is_empty();
            duts.push(value(DUT, repeated, rest.next())?);
            continue;
        }
        if word == SUITE {
            picked.suite(rest.next())?;
            continue;
        }
        if word == TEST || word == TAG {
            picked.pick(if word == TEST { TEST } else { TAG })?;
            select(&mut selection, word, rest.next())?;
            continue;
        }
        if word.is_empty() || word.starts_with('-') {
            return Err(UsageError::Unknown {
                argument: argument.clone(),
            });
        }
        picked.pick(TEST_FILE)?;
        if files == Files::One && !tests.is_empty() {
            return Err(UsageError::Repeated { option: TEST_FILE });
        }
        tests.push(argument.clone());
    }
    if picked.suite.is_none() {
        if tests.is_empty() {
            return Err(UsageError::Missing { option: TEST_FILE });
        }
        if duts.is_empty() {
            return Err(UsageError::Missing { option: DUT });
        }
    }
    Ok(CheckedArgs {
        tests,
        duts,
        selection,
        suite: picked.suite,
    })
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
