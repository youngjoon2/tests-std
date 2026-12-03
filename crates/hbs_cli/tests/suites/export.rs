//! Package SUITE-N2 (ADR 0058 decision 9; `hbs_cli.md` 「여러 기록의 내보내기」): `hbs export`
//! of several run folders, through the real `hbs.exe`. The records are hand records whose
//! exports of one folder are hand references already: `fixtures/s1/runs/no_verdict.run.jsonl`
//! and `fixtures/s7/export/bench-end.run.jsonl` (`fixtures/s7/export/*.xml`, `*.csv`) for the
//! reports of export version 2, and the line reports of `fixtures/s7/ports/sim_lost.run.jsonl`
//! and `fixtures/s9/measurements/rails.run.jsonl` (`hbs_record::fixtures::LINES_*`). The joined
//! references `fixtures/s11/suites/export/two.xml` and `two.csv` were written from the single
//! references by the contract's rule, without the code under test. Each test names its slips.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_testkit::{Bounded, run_bounded};

use crate::support::{self, PROGRAM, case_folder, supervised};

const TWO_XML: &[u8] = include_bytes!("../../../../fixtures/s11/suites/export/two.xml");
const TWO_CSV: &[u8] = include_bytes!("../../../../fixtures/s11/suites/export/two.csv");

/// A run folder `records/<name>` with the record at `record` (a repository path) and, in
/// `records/inputs`, the run's copy of the test file at `test` named by its digest `hex`.
fn stored(records: &Path, name: &str, record: &str, test: &str, hex: &str) -> PathBuf {
    let folder = records.join(name);
    fs::create_dir_all(&folder).unwrap();
    fs::copy(support::in_repository(record), folder.join("run.jsonl")).unwrap();
    let inputs = records.join("inputs");
    fs::create_dir_all(&inputs).unwrap();
    fs::copy(support::in_repository(test), inputs.join(hex)).unwrap();
    folder
}

/// `hbs.exe` (this build's) with `args` in `cwd`, with the `--lang` selection `lang`.
fn hbs(cwd: &Path, lang: Option<&str>, args: &[&OsString]) -> Bounded {
    support::assert_user_place_holds_nothing();
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let mut all: Vec<OsString> = Vec::new();
    if let Some(code) = lang {
        all.extend([OsString::from("--lang"), OsString::from(code)]);
    }
    all.extend(args.iter().map(|arg| (*arg).clone()));
    run_bounded(exe, &all, cwd, b"", PROGRAM)
}

fn word(text: &str) -> OsString {
    OsString::from(text)
}

/// Two folders export as one report: the JUnit `<testsuites>` of both suites in the order
/// given, the CSV's and the line report's header row once and then each folder's rows, the
/// bytes of the hand references in every language; each folder's notes on the error stream as
/// its export alone writes them, in the order given. Catches a second `<?xml` declaration or
/// header row, folders in another order, the indent or a line end changed, and notes lost or
/// put under the other folder.
#[test]
fn two_run_folders_export_as_one_report() {
    if supervised("suites::export::two_run_folders_export_as_one_report") {
        return;
    }
    let root = case_folder();
    let records = root.join("records");
    let cwd = root.join("caller");
    fs::create_dir_all(&cwd).unwrap();
    let no_verdict = stored(
        &records,
        "실행 A",
        "fixtures/s1/runs/no_verdict.run.jsonl",
        "fixtures/s1/project/tests/no_verdict.hbt",
        "f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755",
    );
    let bench_end = stored(
        &records,
        "bench-end",
        "fixtures/s7/export/bench-end.run.jsonl",
        "fixtures/s7/export/bench-end.hbt",
        "80c27d6ecd6855ae41d9b1844966159bcb1d7b2c4abef4d0c68ea29b744db130",
    );
    let (a, b) = (no_verdict.into_os_string(), bench_end.into_os_string());
    for (format, expected) in [("junit", TWO_XML), ("csv", TWO_CSV)] {
        // The hand reports are of export version 2: version 3 adds its warnings (SLOT-N2).
        let expected = hbs_record::fixtures::export_v3_of_v2(
            std::str::from_utf8(expected).unwrap_or_else(|e| panic!("{e}")),
        )
        .into_bytes();
        let format = word(format);
        let alone: Vec<Vec<u8>> = [&a, &b]
            .map(|folder| {
                hbs(
                    &cwd,
                    None,
                    &[&word("export"), folder, &word("--format"), &format],
                )
            })
            .into_iter()
            .map(|out| {
                assert_eq!(out.exit_code, Some(0));
                out.stderr
            })
            .collect();
        for lang in [None, Some("en"), Some("ko")] {
            let out = hbs(
                &cwd,
                lang,
                &[&word("export"), &a, &b, &word("--format"), &format],
            );
            assert_eq!(
                out.exit_code,
                Some(0),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&expected)
            );
            assert_eq!(out.stdout, expected);
            if lang != Some("ko") {
                assert_eq!(out.stderr, alone.concat());
            }
        }
    }

    let sim_lost = stored(
        &records,
        "sim_lost",
        "fixtures/s7/ports/sim_lost.run.jsonl",
        "fixtures/s1/project/tests/pass.hbt",
        "c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e",
    );
    let rails = stored(
        &records,
        "rails",
        "fixtures/s9/measurements/rails.run.jsonl",
        "fixtures/s9/measurements/rails.hbt",
        "e2f088cbd2776c5e3929951ea3876f1b7d37fe6f42d5a4b60690e20ec0d1bb26",
    );
    // The line report's header row once: the rows of `rails` after the hand header row of
    // `sim_lost`, both hand references.
    let (head, rows) = hbs_record::fixtures::LINES_RAILS
        .split_once("\r\n")
        .unwrap();
    assert!(hbs_record::fixtures::LINES_SIM_LOST_CUT.starts_with(&format!("{head}\r\n")));
    let expected = hbs_record::fixtures::line_export_v2_of_v1(
        &format!("{}{rows}", hbs_record::fixtures::LINES_SIM_LOST_CUT),
        &[],
    );
    let out = hbs(
        &cwd,
        None,
        &[
            &word("export"),
            &sim_lost.into_os_string(),
            &rails.into_os_string(),
            &word("--format"),
            &word("csv-lines"),
        ],
    );
    assert_eq!(
        out.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
}

/// When one folder fails, nothing is written and the cause names that folder (exit 2); a folder
/// given twice is the usage error `Repeated` with the export's usage line in each language, and
/// nothing is read. Catches the first folder's report written before the second fails, the
/// failure named under another folder, and a folder exported twice.
#[test]
fn several_folders_export_all_or_nothing_each_once() {
    if supervised("suites::export::several_folders_export_all_or_nothing_each_once") {
        return;
    }
    let root = case_folder();
    let records = root.join("records");
    let cwd = root.join("caller");
    fs::create_dir_all(&cwd).unwrap();
    let good = stored(
        &records,
        "good",
        "fixtures/s1/runs/no_verdict.run.jsonl",
        "fixtures/s1/project/tests/no_verdict.hbt",
        "f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755",
    )
    .into_os_string();
    let missing = records.join("없는 실행").into_os_string();
    let out = hbs(
        &cwd,
        Some("ko"),
        &[
            &word("export"),
            &good,
            &missing,
            &word("--format"),
            &word("junit"),
        ],
    );
    assert_eq!(out.exit_code, Some(2));
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let said = support::lines_of(&out.stderr);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with(&format!(
            "hbs export · {} · ",
            Path::new(&missing).display()
        )),
        "{said:?}"
    );

    for (lang, message, usage) in [
        (
            "ko",
            "hbs: 두 번 쓴 인자: <run-folder>",
            "사용법: hbs export <실행 폴더>... --format junit|csv|csv-lines",
        ),
        (
            "en",
            "hbs: argument specified twice: <run-folder>",
            "Usage: hbs export <run-folder>... --format junit|csv|csv-lines",
        ),
    ] {
        let out = hbs(
            &cwd,
            Some(lang),
            &[
                &word("export"),
                &good,
                &good,
                &word("--format"),
                &word("csv"),
            ],
        );
        assert_eq!(out.exit_code, Some(2));
        assert!(out.stdout.is_empty());
        assert_eq!(support::lines_of(&out.stderr), [message, usage]);
    }
}
