//! `hbs.exe` entry point (contract 21, `docs/interfaces/hbs_cli.md` 2.1).
//!
//! The arguments after the program name are read by `parse_args`; a usage error is written
//! with its message and the usage line of its command (`hbs_cli.md` 8.1, 3.1, 19.1, 20.3) and
//! ends with code 2. The install layout is the one beside this executable's own path (OD-7), and
//! the user pack place is the one `hbs_files::app_places` forms (contract change S3-CS); no other
//! route finds them, and when either is not known the command ends with code 2 before it reads
//! anything. `run`, `check` and `plan` write their own messages; the exit code is
//! the one they return or the code of their error. `fmt` needs no install; its exit code is the
//! one it returns (19.3). The run and engine workers install native console and power
//! notifications; every signal enters the same engine safety input used by injected tests.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use hbs_cli::{
    Command, HostLimits, Install, UsageError, check, fmt, parse_args, plan, run_console,
};
use hbs_files::{AppFolderError, KnownFolder};

/// The usage line of `run` (`hbs_cli.md` 3.1, widened by 20.3 and 22.2 to the whole command
/// line of design 7, FR-FNB-22, and by SUITE-N2 with the run suite's form of ADR 0058), written
/// after a usage error whose first argument is `run`, none, or no other command.
const USAGE: &str = "사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified] | --suite <묶음 파일> [--dut <file.dut.toml>]... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--image <이름>=<경로>]... [--require verified]";

/// The English usage line of `run`.
const USAGE_EN: &str = "Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--test <id or title>]... [--tag <tag>]... [--image <name>=<path>]... [--require verified] | --suite <suite file> [--dut <file.dut.toml>]... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--image <name>=<path>]... [--require verified]";

/// The usage line of `export` (FX-MEAS2: with the line report `csv-lines` of FX-MEAS; SUITE-N2:
/// one run folder or more).
const EXPORT_USAGE: &str = "사용법: hbs export <실행 폴더>... --format junit|csv|csv-lines";

/// The usage line of `convert` (ADR 0056, `hbs_cli.md` 23.1).
const CONVERT_USAGE: &str = "사용법: hbs convert <test.csv> <new.hbt> [--draft]";

/// The help of `hbs help` and `hbs --help` (FR-VER-11): the language option and every
/// command's usage line, each line of its usage error.
fn help() -> String {
    let lines = [
        hbs_cli::presentation::label(
            "Usage: hbs [--lang en|ko] <command>",
            "사용법: hbs [--lang en|ko] <명령>",
        ),
        hbs_cli::presentation::label(
            "Commands: run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help",
            "명령: run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help",
        ),
        usage_line(&[OsString::from("run")]),
        usage_line(&[OsString::from("fmt")]),
        usage_line(&[OsString::from("check")]),
        usage_line(&[OsString::from("plan")]),
        usage_line(&[OsString::from("export")]),
        usage_line(&[OsString::from("convert")]),
        usage_line(&[OsString::from("engine")]),
        usage_line(&[OsString::from("pack")]),
        usage_line(&[OsString::from("probe")]),
        usage_line(&[OsString::from("safe")]),
        usage_line(&[OsString::from("permit")]),
    ];
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// The usage line of `hbs_cli.md` 19.1, written after a usage error whose first argument is
/// the command `fmt`.
const FMT_USAGE: &str = "사용법: hbs fmt <file.hbt>... [--check]";

/// The usage line of `hbs_cli.md` 20.3 after a usage error whose first argument is `check`: the
/// form of the test files, its `--dut` given once or more (judgment D-28), the form of a bench
/// file (20.5.2), and the run suite's form (ADR 0058, SUITE-N2).
const CHECK_USAGE: &str = "사용법: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id 또는 제목>]... [--tag <태그>]... | --bench <파일> | --suite <묶음 파일> [--dut <file.dut.toml>]...";

/// The usage line of `hbs_cli.md` 20.3 after a usage error whose first argument is `plan`, with
/// the run suite's form (ADR 0058, SUITE-N2).
const PLAN_USAGE: &str = "사용법: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태그>]... | --suite <묶음 파일> [--dut <file.dut.toml>]";

const ENGINE_USAGE: &str = "사용법: hbs engine";
const PACK_USAGE: &str = "사용법: hbs pack test <폴더> | enable <폴더> [--interpreter <절대 경로>] | dev <프로젝트 팩 폴더> [--interpreter <절대 경로>] | disable <팩 id> | list [<프로젝트 폴더>] | digest <폴더 또는 zip> | install <폴더 또는 zip> --expect <다이제스트>";
const PROBE_USAGE: &str = "사용법: hbs probe --bench <파일> [--redacted]";
const SAFE_USAGE: &str = "사용법: hbs safe --bench <파일>";
/// The usage line after a usage error of `hbs permit` (FR-GAP-1).
const PERMIT_USAGE: &str = "사용법: hbs permit list [--format csv]";

/// The exit code of a usage error and of an executable whose own path is not known.
const USAGE_ERROR: u8 = 2;

/// The message of a usage error (`hbs_cli.md` 8.1, 20.9).
fn usage(error: &UsageError) -> String {
    match error {
        UsageError::NotUnicode { argument } => {
            hbs_cli::console_format!("hbs: argument is not Unicode: {}", "hbs: 유니코드가 아닌 인자: {}", argument.to_string_lossy())
        }
        UsageError::Unknown { argument } => {
            hbs_cli::console_format!("hbs: unknown argument: {}", "hbs: 알 수 없는 인자: {}", argument.to_string_lossy())
        }
        // The commands of this stage, all four (S2-C decisions 22: the text is true at every
        // merge).
        UsageError::Missing {
            option: "<command>",
        } => hbs_cli::presentation::label("hbs: missing command. Available commands: run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help","hbs: 명령이 없다. 명령은 run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help이다").to_owned(),
        UsageError::Missing {
            option: "<test.hbt>",
        } => hbs_cli::presentation::label("hbs: missing argument: test file","hbs: 빠진 인자: 테스트 파일").to_owned(),
        UsageError::Missing { option } => hbs_cli::console_format!("hbs: missing argument: {option}", "hbs: 빠진 인자: {option}"),
        // The second test file of `hbs plan` (contract 50, `hbs_cli.md` 20.3): `plan` takes
        // one by design, so it is no later form.
        UsageError::Repeated {
            option: "<test.hbt>",
        } => hbs_cli::presentation::label("hbs: two test files supplied. plan accepts one test file","hbs: 테스트 파일이 둘이다. plan은 테스트 파일 하나를 받는다").to_owned(),
        UsageError::Repeated { option } => hbs_cli::console_format!("hbs: argument specified twice: {option}", "hbs: 두 번 쓴 인자: {option}"),
        UsageError::Conflict { first, second } => {
            hbs_cli::console_format!("hbs: conflicting arguments: {first}, {second}", "hbs: 함께 쓸 수 없는 인자: {first}, {second}")
        }
        UsageError::InvalidValue { option, argument } => {
            hbs_cli::console_format!("hbs: invalid value for {option}: {}", "hbs: {option}의 값이 올바르지 않다: {}",
                argument.to_string_lossy()
            )
        }
        UsageError::RepeatedImage { name } => hbs_cli::console_format!("hbs: image specified twice: {}", "hbs: 두 번 쓴 이미지: {}", name.as_str()),
        UsageError::NotHbt { argument } => {
            hbs_cli::console_format!("hbs: expected an .hbt file: {}", "hbs: .hbt 파일이 아니다: {}", argument.to_string_lossy())
        }
        UsageError::NotAName { option, argument } => {
            hbs_cli::console_format!("hbs: {option} requires a name: {}", "hbs: {option}의 값이 이름이 아니다: {}",
                argument.to_string_lossy()
            )
        }
    }
}

/// The usage line after a usage error of `args`, chosen by the first argument (`hbs_cli.md`
/// 20.3, widening 19.7 item 9): the one of `fmt`, `check` or `plan` when that is the command,
/// else the one of `run`.
fn usage_line(args: &[OsString]) -> &'static str {
    match args.first().and_then(|command| command.to_str()) {
        Some("export") => hbs_cli::presentation::label(
            "Usage: hbs export <run-folder>... --format junit|csv|csv-lines",
            EXPORT_USAGE,
        ),
        Some("fmt") => {
            hbs_cli::presentation::label("Usage: hbs fmt <file.hbt>... [--check]", FMT_USAGE)
        }
        Some("check") => hbs_cli::presentation::label(
            "Usage: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id or title>]... [--tag <tag>]... | --bench <file> | --suite <suite file> [--dut <file.dut.toml>]...",
            CHECK_USAGE,
        ),
        Some("plan") => hbs_cli::presentation::label(
            "Usage: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id or title>]... [--tag <tag>]... | --suite <suite file> [--dut <file.dut.toml>]",
            PLAN_USAGE,
        ),
        Some("convert") => hbs_cli::presentation::label(
            "Usage: hbs convert <test.csv> <new.hbt> [--draft]",
            CONVERT_USAGE,
        ),
        Some("engine") => hbs_cli::presentation::label("Usage: hbs engine", ENGINE_USAGE),
        Some("pack") => hbs_cli::presentation::label(
            "Usage: hbs pack test <folder> | enable <folder> [--interpreter <absolute path>] | dev <project pack folder> [--interpreter <absolute path>] | disable <pack id> | list [<project folder>] | digest <folder or zip> | install <folder or zip> --expect <digest>",
            PACK_USAGE,
        ),
        Some("probe") => hbs_cli::presentation::label(
            "Usage: hbs probe --bench <file> [--redacted]",
            PROBE_USAGE,
        ),
        Some("safe") => hbs_cli::presentation::label("Usage: hbs safe --bench <file>", SAFE_USAGE),
        Some("permit") => {
            hbs_cli::presentation::label("Usage: hbs permit list [--format csv]", PERMIT_USAGE)
        }
        _ => hbs_cli::presentation::label(USAGE_EN, USAGE),
    }
}

/// The message when this executable's own path is not known (`hbs_cli.md` 8.5).
fn no_executable(language: hbs_schema::language::Language, text: &str) -> String {
    hbs_schema::human_format!(
        language,
        "hbs: executable path unknown: {}",
        "hbs: 실행 파일의 경로를 알 수 없다: {}",
        hbs_schema::language::RawSource::Os.marked_in(language, text)
    )
}

/// The message when the user pack place is not known (`hbs_cli.md` 8.5, contract change
/// S3-CS): the known folder asked for and the system's code and text, or that this system has
/// no known-folder call.
fn no_user_place(language: hbs_schema::language::Language, error: &AppFolderError) -> String {
    let name = |folder: &KnownFolder| match folder {
        KnownFolder::RoamingAppData => "RoamingAppData",
        KnownFolder::LocalAppData => "LocalAppData",
    };
    match error {
        AppFolderError::Call {
            folder,
            code,
            detail,
        } => hbs_schema::human_format!(
            language,
            "hbs: user pack location unknown: could not obtain {} folder ({code:#010x}): {}",
            "hbs: 사용자 팩 자리를 알 수 없다: {} 폴더를 얻지 못했다({code:#010x}): {}",
            name(folder),
            hbs_schema::language::RawSource::Os.marked_in(language, detail)
        ),
        AppFolderError::NoCall { folder } => hbs_schema::human_format!(
            language,
            "hbs: user pack location unknown: this system cannot locate the {} folder",
            "hbs: 사용자 팩 자리를 알 수 없다: 이 시스템에는 {} 폴더를 묻는 호출이 없다",
            name(folder)
        ),
    }
}

/// `hbs export <folder>... --format <format>` (`hbs_cli.md` 「기록 내보내기」, 「여러 기록의
/// 내보내기」): the bytes on stdout and 0, then each folder's notes on stderr (who started the
/// run, then why it is incomplete, AIC-CLI; a complete record without `started_by` has none);
/// or nothing on stdout and the cause on stderr with 2. One folder is exported as it always was;
/// several are exported first, each alone, and joined (SUITE-N2).
fn export(folders: &[std::path::PathBuf], format: hbs_cli::ExportKind) -> ExitCode {
    let mut out = std::io::stdout().lock();
    let said = match folders {
        [folder] => hbs_cli::export_record(folder, format, &mut out)
            .map(|exported| vec![exported])
            .map_err(|error| {
                format!(
                    "hbs export · {} · {}",
                    folder.display(),
                    hbs_cli::export_failure(&error)
                )
            }),
        _ => hbs_cli::export_records(folders, format, &mut out).map_err(|error| match error {
            hbs_cli::ExportsError::Folder { folder, error } => format!(
                "hbs export · {} · {}",
                folder.display(),
                hbs_cli::export_failure(&error)
            ),
            hbs_cli::ExportsError::Output(error) => {
                format!("hbs export · {}", hbs_cli::export_failure(&error))
            }
        }),
    };
    match said {
        Ok(said) => {
            let notes: Vec<String> = folders
                .iter()
                .zip(&said)
                .flat_map(|(folder, exported)| exported.notes(folder))
                .collect();
            tell(&notes.iter().map(String::as_str).collect::<Vec<_>>());
            ExitCode::SUCCESS
        }
        Err(line) => {
            tell(&[&line]);
            ExitCode::from(2)
        }
    }
}

/// Writes lines to stderr. When stderr cannot be written either, nothing else can carry the
/// text; the exit code still says what happened.
fn tell(lines: &[&str]) {
    let mut stderr = std::io::stderr().lock();
    for line in lines {
        let _unreported = writeln!(stderr, "{line}");
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let (language, args) = match hbs_cli::command_language(&args) {
        Ok(selection) => selection,
        Err(error) => {
            tell(&[&usage(&error), "Usage: hbs [--lang en|ko] <command>"]);
            return ExitCode::from(USAGE_ERROR);
        }
    };
    if hbs_cli::presentation::select(language).is_err() {
        tell(&["Console language already selected"]);
        return ExitCode::from(USAGE_ERROR);
    }
    // `hbs help` and `hbs --help` alone show the commands (FR-VER-11); nothing is read.
    if let [only] = args
        && (only == "help" || only == "--help")
    {
        let mut stdout = std::io::stdout().lock();
        return match stdout
            .write_all(help().as_bytes())
            .and_then(|()| stdout.flush())
        {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(USAGE_ERROR),
        };
    }
    let parsed = match parse_args(args) {
        // A run suite (ADR 0058): its file names the tests and maybe the profiles, so the
        // command is made of it once it is read. A usage error only the file shows (`--dut`
        // missing) is written as any usage error; every other stop has written its message.
        Ok(Command::Suite(request)) => {
            let mut stderr = std::io::stderr().lock();
            match hbs_cli::suite_command(&request, &mut stderr) {
                Ok(command) => Ok(command),
                Err(hbs_cli::SuiteStop::Usage(error)) => Err(error),
                Err(hbs_cli::SuiteStop::Error(error)) => {
                    return ExitCode::from(error.exit_code() as u8);
                }
            }
        }
        other => other,
    };
    let command = match parsed {
        Ok(Command::Export { folders, format }) => return export(&folders, format),
        Ok(Command::Fmt(request)) => {
            let mut stdout = std::io::stdout().lock();
            let mut stderr = std::io::stderr().lock();
            return ExitCode::from(fmt(&request, &mut stdout, &mut stderr) as u8);
        }
        Ok(command) => command,
        Err(error) => {
            tell(&[&usage(&error), usage_line(args)]);
            return ExitCode::from(USAGE_ERROR);
        }
    };
    let executable = match std::env::current_exe() {
        Ok(executable) => executable,
        Err(error) => {
            tell(&[&no_executable(language, &error.to_string())]);
            return ExitCode::from(USAGE_ERROR);
        }
    };
    // The user pack place is the one `hbs_files::app_places` forms (contract change S3-CS,
    // `hbs_cli.md` 4). When the known-folder call fails, no other folder stands in and the run
    // does not go on without the place: the packs the project pins there would be missing.
    let folders = match hbs_files::app_places(&executable).folders {
        Ok(folders) => folders,
        Err(error) => {
            tell(&[&no_user_place(language, &error)]);
            return ExitCode::from(USAGE_ERROR);
        }
    };
    let mut install = Install::beside(&executable).with_user_packs(folders.user_packs.clone());
    if command == Command::Engine {
        let mut stderr = match hbs_cli::EngineDiagnostics::open() {
            Ok(stderr) => stderr,
            Err(error) => {
                tell(&[&hbs_cli::error_message_in(language, &error)]);
                return ExitCode::from(USAGE_ERROR);
            }
        };
        let code = match hbs_cli::engine_stdio().and_then(|stdio| {
            let root = hbs_machine_store::read::product_root(Ok(&folders))
                .map_err(|e| hbs_cli::CliError::Machine(Box::new(e)))?;
            hbs_cli::engine_at(
                &install,
                stdio,
                env!("CARGO_PKG_VERSION"),
                &mut stderr,
                root,
            )
        }) {
            Ok(code) => code as u8,
            Err(error) => {
                let _unreported =
                    writeln!(stderr, "{}", hbs_cli::error_message_in(language, &error));
                error.exit_code() as u8
            }
        };
        if stderr.finish().is_err() {
            return ExitCode::from(USAGE_ERROR);
        }
        return ExitCode::from(code);
    }
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    let mut machine_root = || {
        hbs_machine_store::read::product_root(Ok(&folders)).map_err(|error| {
            let error = hbs_cli::CliError::Machine(Box::new(error));
            let _unreported = writeln!(stderr, "{}", hbs_cli::error_message_in(language, &error));
            error
        })
    };
    // Constructing this path does not create or read the store. Error-only command paths
    // remain write-free, including a code adapter's pack-test refusal.
    let root = match machine_root() {
        Ok(root) => root,
        Err(error) => return ExitCode::from(error.exit_code() as u8),
    };
    install = install.with_machine_root(root.clone());
    let code = match command {
        Command::Run(request) => match run_console(
            &request,
            &install,
            &HostLimits::PRODUCT,
            env!("CARGO_PKG_VERSION"),
            &mut stdout,
            &mut stderr,
        ) {
            Ok(code) => code as u8,
            Err(error) => error.exit_code() as u8,
        },
        Command::BenchRun(request) => match hbs_cli::run_bench_console(
            &request,
            &install,
            &root,
            env!("CARGO_PKG_VERSION"),
            &mut stdout,
            &mut stderr,
        ) {
            Ok(code) => code as u8,
            Err(error) => {
                let _reported = writeln!(stderr, "{}", hbs_cli::error_message_in(language, &error));
                error.exit_code() as u8
            }
        },
        // Several profiles, one run after another (judgment D-28, `hbs_cli.md` 20.7.1).
        Command::RunProfiles(request) => match hbs_cli::run_profiles(
            &request,
            &install,
            &HostLimits::PRODUCT,
            env!("CARGO_PKG_VERSION"),
            &mut stdout,
            &mut stderr,
        ) {
            Ok(code) => code as u8,
            Err(error) => error.exit_code() as u8,
        },
        Command::Check(request) => match check(&request, &install, &mut stdout, &mut stderr) {
            Ok(code) => code as u8,
            Err(error) => error.exit_code() as u8,
        },
        Command::CheckProfiles(request) => {
            match hbs_cli::check_profiles(&request, &install, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        // A bench file without equipment (GEN-V-13, 20.5.2): nothing is opened.
        Command::CheckBench(request) => {
            match hbs_cli::check_bench(&request, &install, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        Command::Plan(request) => match plan(&request, &install, &mut stdout, &mut stderr) {
            Ok(code) => code as u8,
            Err(error) => error.exit_code() as u8,
        },
        // A run suite's plan (ADR 0058): the suite file read, one profile.
        Command::PlanSuite(request) => {
            match hbs_cli::plan_suite(&request, &install, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        Command::PackTest(request) => {
            match hbs_cli::pack_test(&request, &install, &root, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        Command::PackEnable(request) => match hbs_cli::pack_enable(
            &request,
            &install,
            &root,
            &mut std::io::stdin().lock(),
            &mut stdout,
            &mut stderr,
        ) {
            Ok(code) => code as u8,
            Err(error) => error.exit_code() as u8,
        },
        Command::PackList(request) => {
            match hbs_cli::pack_list(&request, &install, &root, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        // ADR 0060: the development mode without a window, the stated digest, the zip install.
        Command::PackDevelop(request) => match hbs_cli::pack_develop(
            &request,
            &install,
            &root,
            &mut std::io::stdin().lock(),
            &mut stdout,
            &mut stderr,
        ) {
            Ok(code) => code as u8,
            Err(error) => error.exit_code() as u8,
        },
        Command::PackDisable(request) => {
            match hbs_cli::pack_disable(&request, &root, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        Command::PackDigest(request) => {
            match hbs_cli::pack_digest(&request, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        Command::PackInstall(request) => {
            match hbs_cli::pack_install(&request, &install, &root, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        Command::Probe(request) => {
            match hbs_cli::probe(&request, &install, &root, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        Command::Safe(request) => {
            match hbs_cli::safe(&request, &install, &root, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        // A CSV test file made a new `.hbt` file (ADR 0056): nothing runs.
        Command::Convert(request) => {
            match hbs_cli::convert(&request, &install, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        // Reads this PC's permit file only; nothing is made or written (FR-GAP-1).
        Command::PermitList(request) => {
            match hbs_cli::permit_list(&request, &root, &mut stdout, &mut stderr) {
                Ok(code) => code as u8,
                Err(error) => error.exit_code() as u8,
            }
        }
        other => unreachable!("parse_args gives run, fmt, check and plan only: {other:?}"),
    };
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    //! The messages of `hbs.exe` itself that no process test of this build can cause: its own
    //! path not known (`hbs_cli.md` 8.5); the usage errors of contract 50 (8.1, 20.3), also held
    //! against the running executable in the integration tests; and the choice of the usage
    //! line (20.3).

    use std::ffi::OsString;

    use hbs_cli::UsageError;

    use hbs_files::{AppFolderError, KnownFolder};

    use super::{
        CHECK_USAGE, FMT_USAGE, PLAN_USAGE, USAGE, no_executable, no_user_place, usage, usage_line,
    };

    #[test]
    fn an_unknown_own_path_has_the_words_of_8_5() {
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
        assert_eq!(
            no_executable(hbs_schema::language::Language::Korean, "access denied"),
            "hbs: 실행 파일의 경로를 알 수 없다: 운영체제 원문: access denied"
        );
    }

    /// The user pack place not known (contract change S3-CS): the folder asked for, the code in
    /// hexadecimal and the system's text; a system without the call says so. Slips: the folder
    /// or the code left out, another folder named.
    #[test]
    fn an_unknown_user_place_has_the_words_of_8_5() {
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
        assert_eq!(
            no_user_place(
                hbs_schema::language::Language::Korean,
                &AppFolderError::Call {
                    folder: KnownFolder::LocalAppData,
                    code: -2_147_467_259,
                    detail: "EXAMPLE 실패".to_owned(),
                }
            ),
            "hbs: 사용자 팩 자리를 알 수 없다: LocalAppData 폴더를 얻지 못했다(0x80004005): 운영체제 원문: EXAMPLE 실패"
        );
        assert_eq!(
            no_user_place(
                hbs_schema::language::Language::Korean,
                &AppFolderError::NoCall {
                    folder: KnownFolder::RoamingAppData,
                }
            ),
            "hbs: 사용자 팩 자리를 알 수 없다: 이 시스템에는 RoamingAppData 폴더를 묻는 호출이 없다"
        );
    }

    /// The slips they catch: the second file of `plan` said as a repeated option or as a
    /// later form, the value of `--tag` left out or said with other words, and the commands of
    /// the stage named without `check` and `plan` (S2-C decisions 22).
    #[test]
    fn the_usage_errors_of_contract_50_have_the_words_of_8_1() {
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
        assert_eq!(
            usage(&UsageError::Repeated {
                option: "<test.hbt>"
            }),
            "hbs: 테스트 파일이 둘이다. plan은 테스트 파일 하나를 받는다"
        );
        assert_eq!(
            usage(&UsageError::Repeated { option: "--dut" }),
            "hbs: 두 번 쓴 인자: --dut"
        );
        assert_eq!(
            usage(&UsageError::NotAName {
                option: "--tag",
                argument: OsString::from("빠른 시험"),
            }),
            "hbs: --tag의 값이 이름이 아니다: 빠른 시험"
        );
        assert_eq!(
            usage(&UsageError::Missing {
                option: "<command>"
            }),
            "hbs: 명령이 없다. 명령은 run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help이다"
        );
    }

    /// The usage line follows the first argument, spelled exactly (`hbs_cli.md` 20.3). The
    /// slips it catches: the line of `run` after an error of `check` or `plan`, another line's
    /// words (the line of `run` without its several test files and its selection, 20.3), and a
    /// command chosen by another spelling (`Check`) or by a later argument.
    #[test]
    fn the_usage_line_is_the_one_of_the_first_argument() {
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
        let line = |args: &[&str]| usage_line(&args.iter().map(OsString::from).collect::<Vec<_>>());
        // `--dut` once or more for `run` and `check` and the bench form of `check` (judgment
        // D-28, GEN-V-13: FX-PROF); `plan` keeps one `--dut`. The run suite's form of each
        // (ADR 0058, SUITE-N2): no test file and no selection, `--dut` only when the suite
        // declares no profile.
        assert_eq!(
            USAGE,
            "사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified] | --suite <묶음 파일> [--dut <file.dut.toml>]... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--image <이름>=<경로>]... [--require verified]"
        );
        assert_eq!(
            CHECK_USAGE,
            "사용법: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id 또는 제목>]... [--tag <태그>]... | --bench <파일> | --suite <묶음 파일> [--dut <file.dut.toml>]..."
        );
        assert_eq!(
            PLAN_USAGE,
            "사용법: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태그>]... | --suite <묶음 파일> [--dut <file.dut.toml>]"
        );
        // One run folder or more (SUITE-N2).
        assert_eq!(
            line(&["export"]),
            "사용법: hbs export <실행 폴더>... --format junit|csv|csv-lines"
        );
        assert_eq!(line(&["check", "a.hbt"]), CHECK_USAGE);
        assert_eq!(line(&["plan"]), PLAN_USAGE);
        assert_eq!(line(&["fmt", "--x"]), FMT_USAGE);
        assert_eq!(line(&["pack"]), super::PACK_USAGE);
        assert_eq!(line(&["probe"]), super::PROBE_USAGE);
        assert_eq!(line(&["safe"]), super::SAFE_USAGE);
        assert_eq!(line(&["permit", "show"]), super::PERMIT_USAGE);
        for args in [&[][..], &["run"][..], &["Check"][..], &["go", "check"][..]] {
            assert_eq!(line(args), USAGE, "{args:?}");
        }
    }

    #[test]
    fn stage_three_usage_names_the_conflicting_options_and_invalid_values() {
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
        assert_eq!(
            usage(&UsageError::Conflict {
                first: "--simulated",
                second: "--bench"
            }),
            "hbs: 함께 쓸 수 없는 인자: --simulated, --bench"
        );
        assert_eq!(
            usage(&UsageError::InvalidValue {
                option: "--require",
                argument: "anything".into()
            }),
            "hbs: --require의 값이 올바르지 않다: anything"
        );
        assert_eq!(
            usage(&UsageError::RepeatedImage {
                name: hbs_schema::Name::new("app").unwrap()
            }),
            "hbs: 두 번 쓴 이미지: app"
        );
    }
}
