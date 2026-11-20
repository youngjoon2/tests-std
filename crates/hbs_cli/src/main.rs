//! `hbs.exe` entry point (contract 21, `docs/interfaces/hbs_cli.md` 2.1).
//!
//! The arguments after the program name are read by `parse_args`; a usage error is written
//! with its message and the usage line (`hbs_cli.md` 8.1, 3.1, 19.1) and ends with code 2. The
//! install layout is the one beside this executable's own path (OD-7); no other route finds
//! it. `run` writes its own messages; the exit code is the one it returns or the code of its
//! error. `fmt` needs no install; its exit code is the one it returns (19.3). There is no
//! console control handler, no signal handling and no retry.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use hbs_cli::{Command, HostLimits, Install, UsageError, fmt, parse_args, run};

/// The usage line of `hbs_cli.md` 3.1, written after every usage error but those of `fmt`.
const USAGE: &str = "사용법: hbs run <test.hbt> --dut <file.dut.toml> --simulated --out <folder>";

/// The usage line of `hbs_cli.md` 19.1, written after a usage error whose first argument is
/// the command `fmt`.
const FMT_USAGE: &str = "사용법: hbs fmt <file.hbt>... [--check]";

/// The command whose usage errors end with [`FMT_USAGE`], as `parse_args` spells it.
const FMT: &str = "fmt";

/// The exit code of a usage error and of an executable whose own path is not known.
const USAGE_ERROR: u8 = 2;

/// The message of a usage error (`hbs_cli.md` 8.1).
fn usage(error: &UsageError) -> String {
    match error {
        UsageError::NotUnicode { argument } => {
            format!("hbs: 유니코드가 아닌 인자: {}", argument.to_string_lossy())
        }
        UsageError::Unknown { argument } => {
            format!("hbs: 알 수 없는 인자: {}", argument.to_string_lossy())
        }
        UsageError::Missing {
            option: "<command>",
        } => "hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다".to_owned(),
        UsageError::Missing {
            option: "<test.hbt>",
        } => "hbs: 빠진 인자: 테스트 파일".to_owned(),
        UsageError::Missing { option } => format!("hbs: 빠진 인자: {option}"),
        // The second test file of `hbs plan` (contract 50, `hbs_cli.md` 20.3): `plan` takes
        // one by design, so it is no later form.
        UsageError::Repeated {
            option: "<test.hbt>",
        } => "hbs: 테스트 파일이 둘이다. plan은 테스트 파일 하나를 받는다".to_owned(),
        UsageError::Repeated { option } => format!("hbs: 두 번 쓴 인자: {option}"),
        UsageError::NotSupportedYet {
            option: "<test.hbt>",
        } => "hbs: 둘째 테스트 파일: 쓸 수 없음(이 단계는 테스트 파일 하나만 받는다)".to_owned(),
        UsageError::NotSupportedYet { option } => {
            format!("hbs: {option}: 쓸 수 없음(이 단계에 없음)")
        }
        UsageError::NotHbt { argument } => {
            format!("hbs: .hbt 파일이 아니다: {}", argument.to_string_lossy())
        }
        UsageError::NotAName { option, argument } => {
            format!(
                "hbs: {option}의 값이 이름이 아니다: {}",
                argument.to_string_lossy()
            )
        }
    }
}

/// The usage line after a usage error of `args`: the one of `fmt` when `fmt` is the command,
/// else the one of `run`.
fn usage_line(args: &[OsString]) -> &'static str {
    match args.first() {
        Some(command) if command == FMT => FMT_USAGE,
        _ => USAGE,
    }
}

/// The message when this executable's own path is not known (`hbs_cli.md` 8.5).
fn no_executable(text: &str) -> String {
    format!("hbs: 실행 파일의 경로를 알 수 없다: {text}")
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
    let request = match parse_args(&args) {
        Ok(Command::Run(request)) => request,
        Ok(Command::Fmt(request)) => {
            let mut stdout = std::io::stdout().lock();
            let mut stderr = std::io::stderr().lock();
            return ExitCode::from(fmt(&request, &mut stdout, &mut stderr) as u8);
        }
        Ok(other) => unreachable!("parse_args of this build gives only `run` and `fmt`: {other:?}"),
        Err(error) => {
            tell(&[&usage(&error), usage_line(&args)]);
            return ExitCode::from(USAGE_ERROR);
        }
    };
    let executable = match std::env::current_exe() {
        Ok(executable) => executable,
        Err(error) => {
            tell(&[&no_executable(&error.to_string())]);
            return ExitCode::from(USAGE_ERROR);
        }
    };
    let install = Install::beside(&executable);
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    let code = match run(
        &request,
        &install,
        &HostLimits::PRODUCT,
        env!("CARGO_PKG_VERSION"),
        &mut stdout,
        &mut stderr,
    ) {
        Ok(code) => code,
        Err(error) => error.exit_code(),
    };
    ExitCode::from(code as u8)
}

#[cfg(test)]
mod tests {
    //! The messages of `hbs.exe` itself that no process test of this build can cause: its own
    //! path not known (`hbs_cli.md` 8.5), and the two usage errors of contract 50 whose parse
    //! rules are S2-N16a's and S2-N16b's (8.1, 20.3). The other usage messages are held
    //! against the running executable in the integration tests.

    use std::ffi::OsString;

    use hbs_cli::UsageError;

    use super::{no_executable, usage};

    #[test]
    fn an_unknown_own_path_has_the_words_of_8_5() {
        assert_eq!(
            no_executable("access denied"),
            "hbs: 실행 파일의 경로를 알 수 없다: access denied"
        );
    }

    /// The slips they catch: the second file of `plan` said as a repeated option or as a
    /// later form, and the value of `--tag` left out or said with other words.
    #[test]
    fn the_usage_errors_of_contract_50_have_the_words_of_8_1() {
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
    }
}
