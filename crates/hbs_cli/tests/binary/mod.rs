//! The executable `hbs.exe` (`hbs_cli.md` 2.1): a usage error is its message of 8.1 and the
//! usage line of its command (20.3: the widened line of `run`, the lines of `check` and `plan`) on stderr, nothing on
//! stdout, exit code 2, and no folder made; an error of the run ends with the code of the
//! error. One case per row of 8.1 and an argument that is not Unicode. The slips these catch: a
//! row's words, a missing or changed usage line, the usage line of another command, another
//! exit code, output on stdout, and a folder made after a usage error.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;

use hbs_testkit::run_bounded;

use crate::check::{CHECK_USAGE, PLAN_USAGE};
use crate::support::{PROGRAM, case_folder, supervised};

/// The usage line of `run`, `hbs_cli.md` 3.1 as 20.3 widens it from S2-N16b on (the several
/// test files and the selection) and 20.3.1 from FX-PROF on (`--dut` once or more).
const USAGE: &str = "사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified] | --suite <묶음 파일> [--dut <file.dut.toml>]... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--image <이름>=<경로>]... [--require verified]";

fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

#[test]
fn every_usage_error_is_its_message_and_the_usage_line_with_code_2() {
    if supervised("binary::every_usage_error_is_its_message_and_the_usage_line_with_code_2") {
        return;
    }
    let case = case_folder();
    let out = case.join("기록 폴더");
    let out_text = out.to_str().unwrap();
    let mut not_unicode = words(&["run", "t.hbt", "--dut"]);
    not_unicode.push(OsString::from_wide(&[0x61, 0xD800]));
    // The first argument chooses the usage line (20.3): `check` and `plan` theirs, every other
    // one (none, `run`, a later command, an unknown one) the line of `run`.
    let cases: Vec<(Vec<OsString>, &str, &str)> = vec![
        (not_unicode, "hbs: 유니코드가 아닌 인자: a\u{FFFD}", USAGE),
        (
            words(&["go", "--out", out_text]),
            "hbs: 알 수 없는 인자: go",
            USAGE,
        ),
        (
            words(&[]),
            "hbs: 명령이 없다. 명령은 run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help이다",
            USAGE,
        ),
        (
            words(&[
                "run",
                "--dut",
                "d.dut.toml",
                "--simulated",
                "--out",
                out_text,
            ]),
            "hbs: 빠진 인자: 테스트 파일",
            USAGE,
        ),
        (
            words(&[
                "run",
                "t.hbt",
                "--dut",
                "d.dut.toml",
                "--simulated",
                "--out",
            ]),
            "hbs: 빠진 인자: --out",
            USAGE,
        ),
        (
            words(&[
                "run",
                "t.hbt",
                "--simulated",
                "--simulated",
                "--out",
                out_text,
            ]),
            "hbs: 두 번 쓴 인자: --simulated",
            USAGE,
        ),
        // A second test file is no usage error from S2-N16b on (20.3); the values of the
        // selection are (8.1, 20.9).
        (
            words(&[
                "run", "a.hbt", "b.hbt", "--tag", "fast run", "--out", out_text,
            ]),
            "hbs: --tag의 값이 이름이 아니다: fast run",
            USAGE,
        ),
        (
            words(&["run", "a.hbt", "--test"]),
            "hbs: 빠진 인자: --test",
            USAGE,
        ),
        (
            words(&[
                "run",
                "t.hbt",
                "--dut",
                "d.dut.toml",
                "--bench",
                "bench.toml",
                "--out",
                out_text,
            ]),
            "hbs: 빠진 인자: --arm",
            USAGE,
        ),
        (
            words(&["pack", "t.hbt"]),
            "hbs: 알 수 없는 인자: t.hbt",
            "사용법: hbs pack test <폴더> | enable <폴더> [--interpreter <절대 경로>] | dev <프로젝트 팩 폴더> [--interpreter <절대 경로>] | disable <팩 id> | list [<프로젝트 폴더>] | digest <폴더 또는 zip> | install <폴더 또는 zip> --expect <다이제스트>",
        ),
        (
            words(&["check", "t.hbt"]),
            "hbs: 빠진 인자: --dut",
            CHECK_USAGE,
        ),
        (
            words(&["check", "--dut", "d.dut.toml"]),
            "hbs: 빠진 인자: 테스트 파일",
            CHECK_USAGE,
        ),
        (
            words(&["check", "t.hbt", "--out", out_text]),
            "hbs: 알 수 없는 인자: --out",
            CHECK_USAGE,
        ),
        (
            words(&["check", "t.hbt", "--image", "a.elf"]),
            "hbs: 알 수 없는 인자: --image",
            CHECK_USAGE,
        ),
        (
            words(&["plan", "a.hbt", "b.hbt", "--dut", "d.dut.toml"]),
            "hbs: 테스트 파일이 둘이다. plan은 테스트 파일 하나를 받는다",
            PLAN_USAGE,
        ),
        (
            words(&[
                "plan",
                "t.hbt",
                "--dut",
                "d.dut.toml",
                "--dut",
                "e.dut.toml",
            ]),
            "hbs: 두 번 쓴 인자: --dut",
            PLAN_USAGE,
        ),
    ];
    let hbs = Path::new(env!("CARGO_BIN_EXE_hbs"));
    for (args, message, usage) in cases {
        let ran = run_bounded(
            hbs,
            &crate::support::korean_args(&args),
            &case,
            b"",
            PROGRAM,
        );
        assert_eq!(ran.exit_code, Some(2), "{args:?}");
        assert!(ran.stdout.is_empty(), "{args:?}: stdout {:?}", ran.stdout);
        assert_eq!(
            String::from_utf8(ran.stderr).unwrap(),
            format!("{message}\n{usage}\n"),
            "{args:?}"
        );
        assert!(!out.exists(), "{args:?}: {} was made", out.display());
    }
}

#[test]
fn a_load_error_of_the_run_ends_with_its_message_and_code_2() {
    if supervised("binary::a_load_error_of_the_run_ends_with_its_message_and_code_2") {
        return;
    }
    let case = case_folder();
    let out = case.join("기록 폴더");
    let test = case.join("없는 테스트.hbt");
    let args = crate::support::arguments(&test, &case.join("board_a.dut.toml"), &out);
    let ran = run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs")),
        &crate::support::korean_args(&args),
        &case,
        b"",
        PROGRAM,
    );
    assert_eq!(ran.exit_code, Some(2));
    assert!(ran.stdout.is_empty());
    let stderr = crate::support::lines_of(&ran.stderr);
    let [line] = stderr.as_slice() else {
        panic!("one line: {stderr:?}");
    };
    let read = format!("hbs: {}: 파일을 읽지 못했다: ", test.display());
    assert!(line.starts_with(&read), "{line}");
    assert!(!out.exists(), "{} was made", out.display());
}

#[test]
fn console_language_selects_usage_and_preserves_argument_text() {
    if supervised("binary::console_language_selects_usage_and_preserves_argument_text") {
        return;
    }
    let case = case_folder();
    let hbs = Path::new(env!("CARGO_BIN_EXE_hbs"));
    for (args, diagnostic, usage) in [
        (
            vec!["원문"],
            "hbs: unknown argument: 원문",
            "Usage: hbs run ",
        ),
        (
            vec!["--lang", "en", "원문"],
            "hbs: unknown argument: 원문",
            "Usage: hbs run ",
        ),
        (
            vec!["--lang", "ko", "원문"],
            "hbs: 알 수 없는 인자: 원문",
            "사용법: hbs run ",
        ),
        (
            vec!["engine", "--lang", "en"],
            "hbs: unknown argument: --lang",
            "Usage: hbs [--lang en|ko]",
        ),
        (
            vec!["--lang", "de", "원문"],
            "hbs: invalid value for --lang: de",
            "Usage: hbs [--lang en|ko]",
        ),
    ] {
        let result = run_bounded(hbs, &words(&args), &case, b"", PROGRAM);
        assert_eq!(result.exit_code, Some(2));
        assert!(result.stdout.is_empty());
        let text = String::from_utf8(result.stderr).unwrap();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], diagnostic);
        assert!(lines[1].starts_with(usage), "{text}");
    }
}

#[test]
fn engine_stderr_uses_the_console_language_while_rpc_replies_match() {
    if supervised("binary::engine_stderr_uses_the_console_language_while_rpc_replies_match") {
        return;
    }
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let dir = case_folder();
    let input = include_str!("../../../../fixtures/s7/control/language.input.jsonl");
    let raw = input.lines().nth(1).unwrap();
    let mut expected = None;
    for (args, reason) in [
        (
            vec!["engine"],
            format!("hbs: Engine control: Unavailable ({raw})"),
        ),
        (
            vec!["--lang", "en", "engine"],
            format!("hbs: Engine control: Unavailable ({raw})"),
        ),
        (
            vec!["--lang", "ko", "engine"],
            format!("hbs: 엔진 제어: 쓸 수 없음({raw})"),
        ),
    ] {
        let output = run_bounded(exe, &words(&args), &dir, input.as_bytes(), PROGRAM);
        assert_eq!(output.exit_code, Some(0));
        assert_eq!(String::from_utf8(output.stderr).unwrap().trim_end(), reason);
        assert!(String::from_utf8_lossy(&output.stdout).contains("rpc:2"));
        if let Some(b) = &expected {
            assert_eq!(&output.stdout, b)
        } else {
            expected = Some(output.stdout)
        }
    }
}
