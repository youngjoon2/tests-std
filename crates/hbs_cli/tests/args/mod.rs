//! `parse_args`, row by row of the tables of `hbs_cli.md` 3.3 (the first argument, the
//! arguments after `run`, the order in which the missing ones are named) and 20.3 (the
//! arguments after `check` and `plan`; the several test files, `--test` and `--tag` of `run`),
//! and an argument that is not Unicode in every place.
//! Each case is one slip it catches: a row answered with another error, another spelling, or a
//! reading that goes on after the first error.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use hbs_cli::{
    CheckRequest, Command, FmtRequest, InputRef, PlanRequest, RunRequest, UsageError, parse_args,
};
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
        images: Vec::new(),
        require: None,
        expected: None,
        suite: None,
    })
}

fn given(path: &str) -> InputRef {
    InputRef {
        path: PathBuf::from(path),
        expected: None,
    }
}

fn check_of(tests: &[&str], dut: &str) -> Command {
    Command::Check(CheckRequest {
        tests: tests.iter().map(|test| given(test)).collect(),
        dut: given(dut),
        selection: Default::default(),
        suite: None,
    })
}

fn plan_of(test: &str, dut: &str) -> Command {
    Command::Plan(PlanRequest {
        test: given(test),
        dut: given(dut),
        selection: Default::default(),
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
    // No command: the spelling names no command, as `run`, `fmt`, `check` and `plan` all are
    // (S2-N5, S2-N16a).
    assert_eq!(
        parse_args(&[]),
        Err(UsageError::Missing {
            option: "<command>"
        })
    );
    // The later commands of design 7 (OD-42); `check` and `plan` are commands since S2-N16a
    // (20.3) and no longer answer this.
    for command in ["pack", "probe", "safe"] {
        assert_eq!(
            parse_args(&words(&[command, "x"])),
            Err(UsageError::Unknown {
                argument: "x".into()
            }),
            "{command}"
        );
    }
    assert_eq!(parse_args(&words(&["engine"])), Ok(Command::Engine));
    assert_eq!(
        parse_args(&words(&["engine", "x"])),
        Err(UsageError::Unknown {
            argument: "x".into()
        })
    );
    // `check` and `plan` are the commands of 20.3: what follows them is read by its table.
    assert_eq!(
        parse_args(&words(&["check", "x.hbt", "--dut", "d.dut.toml"])),
        Ok(check_of(&["x.hbt"], "d.dut.toml"))
    );
    assert_eq!(
        parse_args(&words(&["plan", "x.hbt", "--dut", "d.dut.toml"])),
        Ok(plan_of("x.hbt", "d.dut.toml"))
    );
    for command in ["check", "plan"] {
        assert_eq!(
            parse_args(&words(&[command, "x"])),
            Err(UsageError::Missing { option: "--dut" }),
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
    for unknown in ["Run", "Fmt", "Check", "PLAN", "go", "--simulated", ""] {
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
    // `--dut`, `--out`: the next argument; none or an empty one is missing; `--out` twice is
    // repeated. `--dut` is taken again since FX-PROF (judgment D-28, 20.3.1): a second one is
    // repeated only in a bench run (`fx_prof::args` has the rows of several profiles).
    assert_eq!(
        row(&["run", "t.hbt", "--dut"]),
        Err(UsageError::Missing { option: "--dut" })
    );
    assert_eq!(
        row(&["run", "t.hbt", "--out", ""]),
        Err(UsageError::Missing { option: "--out" })
    );
    assert_eq!(
        row(&[
            "run",
            "--bench",
            "b.bench.toml",
            "--dut",
            "a.dut.toml",
            "--dut",
            "b.dut.toml"
        ]),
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
    // Stage-three options require values.
    for option in ["--bench", "--arm", "--image", "--require"] {
        assert_eq!(
            row(&["run", option]),
            Err(UsageError::Missing { option }),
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
    // Several test files, in the order given, a file given twice standing twice (20.3, OD-66
    // (a); both files participate in selection).
    let Ok(Command::Run(request)) = row(&[
        "run",
        "b.hbt",
        "--dut",
        "d.dut.toml",
        "a.hbt",
        "--simulated",
        "b.hbt",
        "--out",
        "o",
    ]) else {
        panic!("several test files");
    };
    assert_eq!(
        request.tests,
        [given("b.hbt"), given("a.hbt"), given("b.hbt")]
    );
    // The first error stops the reading.
    assert_eq!(
        row(&["run", "-h", "--bench"]),
        Err(UsageError::Unknown {
            argument: OsString::from("-h")
        })
    );
}

/// `--test` and `--tag` of `run` (`hbs_cli.md` 20.3): the next argument is the value, whatever
/// it is; none or an empty one is missing; each may be given again, and the values go to the
/// selection in command-line order, as written; a `--tag` value must be a name. Slips: a value
/// read by another rule, a second `--test` taken as repeated, the values reordered, merged or
/// dropped, a tag that is no name taken, its argument changed in the error, a later error
/// reported before an earlier one.
#[test]
fn the_selection_of_run_is_its_test_and_tag_values_in_order() {
    let row = |args: &[&str]| parse_args(&words(args));
    let mut args = full("t.hbt", "d.dut.toml", "o");
    args.extend(words(&[
        "--tag",
        "fast",
        "--test",
        "Power on draws nominal current",
        "--test",
        "-x",
        "--tag",
        "board_a",
        "--test",
        "Power on draws nominal current",
    ]));
    let Ok(Command::Run(request)) = parse_args(&args) else {
        panic!("a selection");
    };
    assert_eq!(
        request.selection.tests,
        [
            "Power on draws nominal current",
            "-x",
            "Power on draws nominal current"
        ]
    );
    let tags: Vec<&str> = request
        .selection
        .tags
        .iter()
        .map(|tag| tag.as_str())
        .collect();
    assert_eq!(tags, ["fast", "board_a"]);
    let mut expected = run_of("t.hbt", "d.dut.toml", "o");
    let Command::Run(expected_request) = &mut expected else {
        unreachable!()
    };
    expected_request.selection = request.selection.clone();
    assert_eq!(Command::Run(request), expected);
    for option in ["--test", "--tag"] {
        assert_eq!(
            row(&["run", "t.hbt", option]),
            Err(UsageError::Missing { option }),
            "{option} without a value"
        );
        assert_eq!(
            row(&["run", "t.hbt", option, ""]),
            Err(UsageError::Missing { option }),
            "{option} with an empty value"
        );
        let mut args = words(&["run", option]);
        args.push(surrogate());
        assert_eq!(
            parse_args(&args),
            Err(UsageError::NotUnicode {
                argument: surrogate()
            }),
            "{option}"
        );
    }
    for tag in ["fast run", "1st", "a-b", "a.b", "-x", "보드"] {
        assert_eq!(
            row(&["run", "t.hbt", "--tag", tag, "--bench"]),
            Err(UsageError::NotAName {
                option: "--tag",
                argument: OsString::from(tag)
            }),
            "{tag:?}"
        );
    }
    // A selection with no test file is still a run without its test file.
    assert_eq!(
        row(&[
            "run",
            "--test",
            "a.hbt",
            "--dut",
            "d.dut.toml",
            "--simulated",
            "--out",
            "o"
        ]),
        Err(UsageError::Missing {
            option: "<test.hbt>"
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

/// `check` and `plan` (`hbs_cli.md` 20.3): any order; the test files of `check` in the order
/// given, a file given twice standing twice; the value of `--dut` is the next argument,
/// whatever it is; paths are taken as given. Slips: test files reordered, merged or dropped, a
/// value read by another rule, a path changed.
#[test]
fn check_and_plan_read_their_test_files_and_dut_in_any_order() {
    let row = |args: &[&str]| parse_args(&words(args));
    let test = r"프로젝트 폴더\tests\a b.hbt";
    let dut = r"..\duts\ecu_a.dut.toml";
    assert_eq!(
        row(&["check", test, "--dut", dut]),
        Ok(check_of(&[test], dut))
    );
    assert_eq!(
        row(&["check", "--dut", dut, "b.hbt", test, "b.hbt"]),
        Ok(check_of(&["b.hbt", test, "b.hbt"], dut))
    );
    assert_eq!(
        row(&["check", "t.hbt", "--dut", "-x.dut.toml"]),
        Ok(check_of(&["t.hbt"], "-x.dut.toml"))
    );
    assert_eq!(row(&["plan", "--dut", dut, test]), Ok(plan_of(test, dut)));
    assert_eq!(
        row(&["plan", "\"a b\"", "--dut", "--out"]),
        Ok(plan_of("\"a b\"", "--out"))
    );
}

/// Every row of 20.3 after `check` and after `plan` has its answer. Slips: `--dut` without a
/// value not refused, a second `--dut` of `plan` not refused (`check` takes it again since
/// FX-PROF, judgment D-28), an option of stage 3 read as unknown or as a file, an option of
/// `run` (`--simulated`, `--out`, `--test`, `--tag`) taken, a second file of `plan` taken or
/// said as a later form, a reading that goes on after the first error.
#[test]
fn every_row_after_check_and_plan_has_its_answer() {
    let row = |args: &[&str]| parse_args(&words(args));
    for command in ["check", "plan"] {
        assert_eq!(
            row(&[command, "t.hbt", "--dut"]),
            Err(UsageError::Missing { option: "--dut" }),
            "{command}"
        );
        assert_eq!(
            row(&[command, "t.hbt", "--dut", ""]),
            Err(UsageError::Missing { option: "--dut" }),
            "{command}"
        );
        // A second `--dut`: `plan` refuses it before its value is looked for; `check` takes it,
        // so its missing value is what is said (20.3.1).
        let second = if command == "plan" {
            UsageError::Repeated { option: "--dut" }
        } else {
            UsageError::Missing { option: "--dut" }
        };
        assert_eq!(
            row(&[command, "--dut", "a.dut.toml", "--dut"]),
            Err(second),
            "{command}"
        );
        for option in ["--bench", "--arm", "--image", "--require"] {
            assert_eq!(
                row(&[command, "t.hbt", option, "x"]),
                Err(UsageError::Unknown {
                    argument: option.into()
                }),
                "{command} {option}"
            );
        }
        for unknown in [
            "--simulated",
            "--out",
            "--check",
            "--dut=a.dut.toml",
            "-h",
            "--",
            "-",
            "",
        ] {
            assert_eq!(
                row(&[command, "t.hbt", unknown, "x"]),
                Err(UsageError::Unknown {
                    argument: OsString::from(unknown)
                }),
                "{command} {unknown:?}"
            );
        }
        // `--test` and `--tag` select as for `run` (FX-GEN2, judgment D-20): in the order given,
        // a `--tag` value a name, an empty value missing.
        assert_eq!(
            row(&[command, "--tag", "x y"]),
            Err(UsageError::NotAName {
                option: "--tag",
                argument: OsString::from("x y")
            }),
            "{command}"
        );
        assert_eq!(
            row(&[command, "t.hbt", "--test", ""]),
            Err(UsageError::Missing { option: "--test" }),
            "{command}"
        );
        let selection = hbs_plan::Selection {
            tests: vec!["Boot".to_owned(), "-x".to_owned()],
            tags: vec![hbs_schema::Name::new("quick").unwrap()],
        };
        let selected = row(&[
            command,
            "--test",
            "Boot",
            "t.hbt",
            "--tag",
            "quick",
            "--dut",
            "d.dut.toml",
            "--test",
            "-x",
        ]);
        match selected {
            Ok(Command::Check(request)) => assert_eq!(request.selection, selection),
            Ok(Command::Plan(request)) => assert_eq!(request.selection, selection),
            other => panic!("{command}: {other:?}"),
        }
        // The first error stops the reading.
        assert_eq!(
            row(&[command, "-h", "--bench"]),
            Err(UsageError::Unknown {
                argument: OsString::from("-h")
            }),
            "{command}"
        );
    }
    assert_eq!(
        row(&["plan", "a.hbt", "b.hbt", "--dut", "d.dut.toml"]),
        Err(UsageError::Repeated {
            option: "<test.hbt>"
        })
    );
    assert_eq!(
        row(&["plan", "a.hbt", "a.hbt"]),
        Err(UsageError::Repeated {
            option: "<test.hbt>"
        }),
        "the second file is refused at its place, before --dut is looked for"
    );
    assert_eq!(
        row(&["plan", "a.hbt", "b.hbt", "-h"]),
        Err(UsageError::Repeated {
            option: "<test.hbt>"
        }),
        "the first error stops the reading"
    );
}

/// After the last argument of `check` and `plan` the test file is looked for first, then
/// `--dut` (20.3). Slips: the other order, a missing one not named.
#[test]
fn the_missing_ones_of_check_and_plan_are_named_in_order() {
    let row = |args: &[&str]| parse_args(&words(args));
    for command in ["check", "plan"] {
        assert_eq!(
            row(&[command]),
            Err(UsageError::Missing {
                option: "<test.hbt>"
            }),
            "{command}"
        );
        assert_eq!(
            row(&[command, "--dut", "d.dut.toml"]),
            Err(UsageError::Missing {
                option: "<test.hbt>"
            }),
            "{command}"
        );
        assert_eq!(
            row(&[command, "t.hbt"]),
            Err(UsageError::Missing { option: "--dut" }),
            "{command}"
        );
    }
}

/// An argument that is not Unicode after `check` or `plan` is refused at its place: a test
/// file, the option's place, the value of `--dut`. Slip: one place read lossily.
#[test]
fn an_argument_that_is_not_unicode_is_refused_after_check_and_plan() {
    let not_unicode = Err(UsageError::NotUnicode {
        argument: surrogate(),
    });
    for command in ["check", "plan"] {
        for place in 1..4 {
            let mut args = words(&[command, "t.hbt", "--dut", "d.dut.toml"]);
            args[place] = surrogate();
            assert_eq!(parse_args(&args), not_unicode, "{command} place {place}");
        }
    }
}
