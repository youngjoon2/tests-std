//! `parse_args`, row by row of the tables of `hbs_cli.md` 3.3 (the first argument, the
//! arguments after `run`, the order in which the missing ones are named), and an argument that
//! is not Unicode in every place. Each case is one slip it catches: a row answered with
//! another error, another spelling, or a reading that goes on after the first error.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use hbs_cli::{Command, FmtRequest, InputRef, RunRequest, UsageError, parse_args};
use hbs_engine::RunTarget;
use hbs_plan::Selection;

fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// `a` followed by an unpaired surrogate: not Unicode.
fn surrogate() -> OsString {
    OsString::from_wide(&[0x61, 0xD800])
}

/// The full command line of the stage, with `test`, `dut` and `out`.
fn full(test: &str, dut: &str, out: &str) -> Vec<OsString> {
    words(&["run", test, "--dut", dut, "--simulated", "--out", out])
}

fn run_of(test: &str, dut: &str, out: &str) -> Command {
    Command::Run(RunRequest {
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
        selection: Selection::default(),
    })
}

#[test]
fn the_full_command_line_is_a_run_request_whatever_the_order() {
    let test = r"프로젝트 폴더\tests\pass.hbt";
    let dut = r"..\duts\board_a.dut.toml";
    let out = r"C:\실행 기록";
    assert_eq!(
        parse_args(&full(test, dut, out)),
        Ok(run_of(test, dut, out))
    );
    let shuffled = words(&["run", "--out", out, "--simulated", "--dut", dut, test]);
    assert_eq!(parse_args(&shuffled), Ok(run_of(test, dut, out)));
    // The value of an option is the next argument, whatever it is; paths are not changed.
    let odd = words(&[
        "run",
        "--dut",
        "-x.dut.toml",
        "\"a b\"",
        "--out",
        "--simulated",
        "--simulated",
    ]);
    assert_eq!(
        parse_args(&odd),
        Ok(run_of("\"a b\"", "-x.dut.toml", "--simulated"))
    );
}

#[test]
fn the_first_argument_is_the_command() {
    // No command: the spelling names no command, as both `run` and `fmt` are (S2-N5).
    assert_eq!(
        parse_args(&[]),
        Err(UsageError::Missing {
            option: "<command>"
        })
    );
    for command in ["check", "plan", "pack", "probe", "safe", "engine"] {
        assert_eq!(
            parse_args(&words(&[command, "x"])),
            Err(UsageError::NotSupportedYet { option: command }),
            "{command}"
        );
    }
    // `fmt` is the command of section 19 (S2-N5): what follows it is read by 19.1 (`tests/fmt`).
    assert_eq!(
        parse_args(&words(&["fmt", "x.hbt"])),
        Ok(Command::Fmt(FmtRequest {
            files: vec![PathBuf::from("x.hbt")],
            check: false
        }))
    );
    assert_eq!(
        parse_args(&words(&["fmt", "x"])),
        Err(UsageError::NotHbt {
            argument: OsString::from("x")
        })
    );
    for unknown in ["Run", "Fmt", "go", "--simulated", ""] {
        assert_eq!(
            parse_args(&words(&[unknown, "--simulated"])),
            Err(UsageError::Unknown {
                argument: OsString::from(unknown)
            }),
            "{unknown:?}"
        );
    }
}

#[test]
fn every_row_after_run_has_its_answer() {
    let row = |args: &[&str]| parse_args(&words(args));
    // `--dut`, `--out`: the next argument; none or an empty one is missing; twice is repeated.
    assert_eq!(
        row(&["run", "t.hbt", "--dut"]),
        Err(UsageError::Missing { option: "--dut" })
    );
    assert_eq!(
        row(&["run", "t.hbt", "--out", ""]),
        Err(UsageError::Missing { option: "--out" })
    );
    assert_eq!(
        row(&["run", "--dut", "a.dut.toml", "--dut", "b.dut.toml"]),
        Err(UsageError::Repeated { option: "--dut" })
    );
    assert_eq!(
        row(&["run", "--out", "a", "--out"]),
        Err(UsageError::Repeated { option: "--out" }),
        "a second option is repeated before its value is looked for"
    );
    // `--simulated` twice.
    assert_eq!(
        row(&["run", "--simulated", "--simulated"]),
        Err(UsageError::Repeated {
            option: "--simulated"
        })
    );
    // The options of later contracts, named; their values are not read.
    for option in [
        "--bench",
        "--arm",
        "--test",
        "--tag",
        "--image",
        "--require",
    ] {
        assert_eq!(
            row(&["run", option]),
            Err(UsageError::NotSupportedYet { option }),
            "{option}"
        );
    }
    // Any other argument that starts with `-`, and the empty one, is unknown.
    for unknown in ["--dut=a.dut.toml", "-h", "--", "-", "--Simulated", ""] {
        assert_eq!(
            row(&["run", unknown]),
            Err(UsageError::Unknown {
                argument: OsString::from(unknown)
            }),
            "{unknown:?}"
        );
    }
    // A second test file.
    assert_eq!(
        row(&["run", "a.hbt", "b.hbt"]),
        Err(UsageError::NotSupportedYet {
            option: "<test.hbt>"
        })
    );
    // The first error stops the reading.
    assert_eq!(
        row(&["run", "-h", "--bench"]),
        Err(UsageError::Unknown {
            argument: OsString::from("-h")
        })
    );
}

#[test]
fn the_missing_ones_are_named_in_order() {
    let row = |args: &[&str]| parse_args(&words(args));
    assert_eq!(
        row(&["run", "--dut", "d.dut.toml", "--simulated", "--out", "o"]),
        Err(UsageError::Missing {
            option: "<test.hbt>"
        })
    );
    assert_eq!(
        row(&["run", "--out", "o", "t.hbt"]),
        Err(UsageError::Missing { option: "--dut" })
    );
    assert_eq!(
        row(&["run", "--out", "o", "t.hbt", "--dut", "d.dut.toml"]),
        Err(UsageError::Missing {
            option: "--simulated"
        })
    );
    assert_eq!(
        row(&["run", "t.hbt", "--dut", "d.dut.toml", "--simulated"]),
        Err(UsageError::Missing { option: "--out" })
    );
}

#[test]
fn an_argument_that_is_not_unicode_is_refused_wherever_it_stands() {
    let not_unicode = Err(UsageError::NotUnicode {
        argument: surrogate(),
    });
    // The command, an option's place, a value, the test file.
    let mut command = vec![surrogate()];
    command.extend(words(&["t.hbt"]));
    assert_eq!(parse_args(&command), not_unicode);
    for place in 1..7 {
        let mut args = full("t.hbt", "d.dut.toml", "o");
        args[place] = surrogate();
        assert_eq!(parse_args(&args), not_unicode, "place {place}");
    }
    // It is refused at its place: an earlier error comes first.
    let mut args = words(&["run", "-h"]);
    args.push(surrogate());
    assert_eq!(
        parse_args(&args),
        Err(UsageError::Unknown {
            argument: OsString::from("-h")
        })
    );
}
