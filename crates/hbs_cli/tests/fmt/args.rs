//! The arguments after `fmt` (`hbs_cli.md` 19.1): the rules of `run` (3.3) with `--check` as
//! the one option and every other argument a `.hbt` file; and the executable's answer to each
//! usage error, its message of 8.1 followed by the usage line of 19.1.
//!
//! The slips these catch: an order that matters, a file given twice kept once, a `--check`
//! taken twice, an option of `run` taken after `fmt`, a name taken for `.hbt` that is not one
//! (letter case, a suffix after it, no name before it), a reading that goes on after the first
//! error, the usage line of `run` after an error of `fmt`, output on stdout, and a file read or
//! written after a usage error.

use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use hbs_cli::{Command, FmtRequest, UsageError, parse_args};
use hbs_script::fixtures::FMT_CASES;

use super::{FMT_USAGE, ran};
use crate::support::{case_folder, supervised};

fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// `a` followed by an unpaired surrogate: not Unicode.
fn surrogate() -> OsString {
    OsString::from_wide(&[0x61, 0xD800])
}

fn fmt_of(files: &[&str], check: bool) -> Command {
    Command::Fmt(FmtRequest {
        files: files.iter().map(PathBuf::from).collect(),
        check,
    })
}

#[test]
fn the_files_and_check_are_read_in_any_order_and_a_file_twice_stays_twice() {
    let row = |args: &[&str]| parse_args(&words(args));
    assert_eq!(row(&["fmt", "a.hbt"]), Ok(fmt_of(&["a.hbt"], false)));
    let named = r"프로젝트 폴더\tests\a b.hbt";
    assert_eq!(
        row(&["fmt", "--check", named, "a.hbt", "a.hbt"]),
        Ok(fmt_of(&[named, "a.hbt", "a.hbt"], true))
    );
    assert_eq!(
        row(&["fmt", "a.hbt", "--check", r"..\b.fmt.hbt"]),
        Ok(fmt_of(&["a.hbt", r"..\b.fmt.hbt"], true))
    );
    // Paths are taken as given: `./a.hbt` and `a.hbt` are two files, in their order.
    assert_eq!(
        row(&["fmt", "./a.hbt", "a.hbt", r"C:\x\a.hbt"]),
        Ok(fmt_of(&["./a.hbt", "a.hbt", r"C:\x\a.hbt"], false))
    );
}

#[test]
fn every_rule_after_fmt_has_its_answer() {
    let row = |args: &[&str]| parse_args(&words(args));
    // `--check` twice, wherever the second stands.
    assert_eq!(
        row(&["fmt", "--check", "a.hbt", "--check"]),
        Err(UsageError::Repeated { option: "--check" })
    );
    // Any other argument that starts with `-`, the options of `run` and of later contracts
    // among them, and the empty one, is unknown.
    for unknown in [
        "-h",
        "--",
        "-",
        "--check=yes",
        "--Check",
        "--simulated",
        "--dut",
        "--bench",
        "-a.hbt",
        "",
    ] {
        assert_eq!(
            row(&["fmt", "a.hbt", unknown]),
            Err(UsageError::Unknown {
                argument: OsString::from(unknown)
            }),
            "{unknown:?}"
        );
    }
    // A file whose name is not `<name>.hbt`.
    for name in [
        "a.txt",
        "a.HBT",
        "a.hbt.txt",
        "a.hbt ",
        ".hbt",
        r"tests\.hbt",
        "hbt",
        "a",
        "board_a.dut.toml",
        "fmt",
    ] {
        assert_eq!(
            row(&["fmt", "a.hbt", name]),
            Err(UsageError::NotHbt {
                argument: OsString::from(name)
            }),
            "{name:?}"
        );
    }
    // No file.
    for args in [&["fmt"][..], &["fmt", "--check"][..]] {
        assert_eq!(
            row(args),
            Err(UsageError::Missing {
                option: "<file.hbt>"
            }),
            "{args:?}"
        );
    }
    // The first error stops the reading.
    assert_eq!(
        row(&["fmt", "a.txt", "--check", "--check", "-h"]),
        Err(UsageError::NotHbt {
            argument: OsString::from("a.txt")
        })
    );
    assert_eq!(
        row(&["fmt", "--check", "--check", "a.txt"]),
        Err(UsageError::Repeated { option: "--check" })
    );
    assert_eq!(
        row(&["fmt", "-h", "a.txt"]),
        Err(UsageError::Unknown {
            argument: OsString::from("-h")
        })
    );
}

#[test]
fn an_argument_after_fmt_that_is_not_unicode_is_refused_at_its_place() {
    let not_unicode = Err(UsageError::NotUnicode {
        argument: surrogate(),
    });
    for place in 1..4 {
        let mut args = words(&["fmt", "a.hbt", "--check", "b.hbt"]);
        args[place] = surrogate();
        assert_eq!(parse_args(&args), not_unicode, "place {place}");
    }
    let mut args = words(&["fmt", "-h"]);
    args.push(surrogate());
    assert_eq!(
        parse_args(&args),
        Err(UsageError::Unknown {
            argument: OsString::from("-h")
        })
    );
}

#[test]
fn every_usage_error_of_fmt_is_its_message_and_the_fmt_usage_line_with_code_2() {
    if supervised(
        "fmt::args::every_usage_error_of_fmt_is_its_message_and_the_fmt_usage_line_with_code_2",
    ) {
        return;
    }
    let case = case_folder();
    let folder = case.join("정리 폴더");
    fs::create_dir(&folder).unwrap();
    let spacing = FMT_CASES
        .iter()
        .find(|case| case.name == "spacing")
        .unwrap()
        .text;
    // Files that a run past the arguments would read or rewrite.
    let note = folder.join("메모 파일.txt");
    let test = folder.join("a b.hbt");
    for file in [&note, &test] {
        fs::write(file, spacing).unwrap();
    }
    let test_text = test.to_str().unwrap();
    let note_text = note.to_str().unwrap();
    let mut not_unicode = words(&["fmt", test_text]);
    not_unicode.push(surrogate());
    let cases: Vec<(Vec<OsString>, String)> = vec![
        (words(&["fmt"]), "hbs: 빠진 인자: <file.hbt>".to_owned()),
        (
            words(&["fmt", "--check"]),
            "hbs: 빠진 인자: <file.hbt>".to_owned(),
        ),
        (
            words(&["fmt", test_text, "--check", "--check"]),
            "hbs: 두 번 쓴 인자: --check".to_owned(),
        ),
        (
            words(&["fmt", test_text, "-h"]),
            "hbs: 알 수 없는 인자: -h".to_owned(),
        ),
        (
            words(&["fmt", test_text, note_text]),
            format!("hbs: .hbt 파일이 아니다: {note_text}"),
        ),
        (
            not_unicode,
            "hbs: 유니코드가 아닌 인자: a\u{FFFD}".to_owned(),
        ),
    ];
    for (args, message) in cases {
        let ran = ran(&args, &case);
        assert_eq!(ran.exit_code, Some(2), "{args:?}");
        assert!(ran.stdout.is_empty(), "{args:?}: stdout {:?}", ran.stdout);
        assert_eq!(
            String::from_utf8(ran.stderr).unwrap(),
            format!("{message}\n{FMT_USAGE}\n"),
            "{args:?}"
        );
        for file in [&note, &test] {
            assert_eq!(fs::read_to_string(file).unwrap(), spacing, "{args:?}");
        }
    }
}
