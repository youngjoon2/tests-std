//! Package FX-MEAS2 (FX-MEAS request 6): the report of export version 2 of a test whose deciding
//! line is in a pack's group file, through the real `hbs.exe`. The header lists the pack, not its
//! files, so the run holds no copy of that file: the row's `expected` is empty and the export
//! goes on, where it failed as a whole (`InputUnavailable`) before.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_record::fixtures::{
    GROUP_FAIL_CSV, GROUP_FAIL_JUNIT, GROUP_FAIL_TEST_HEX, export_v3_of_v2,
};

use super::{hbs, text, word};
use crate::support::{self, Simulator, case_folder, supervised};

/// The two formats and the hand report of `group_fail` in each, of export version 2 as written by
/// hand and as export version 3 writes it (package SLOT-N2: the warnings, none here).
fn reports() -> [(&'static str, String); 2] {
    [
        ("csv", export_v3_of_v2(GROUP_FAIL_CSV)),
        ("junit", export_v3_of_v2(GROUP_FAIL_JUNIT)),
    ]
}

/// The run folder `records/group_fail` with the hand record and the run's copy of its test file.
fn stored(records: &Path) -> PathBuf {
    let folder = records.join("group_fail");
    fs::create_dir_all(&folder).unwrap();
    fs::copy(
        support::in_repository("fixtures/s9/measurements/group_fail.run.jsonl"),
        folder.join("run.jsonl"),
    )
    .unwrap();
    let inputs = records.join("inputs");
    fs::create_dir_all(&inputs).unwrap();
    fs::copy(
        support::in_repository("fixtures/s9/measurements/group_fail.hbt"),
        inputs.join(GROUP_FAIL_TEST_HEX),
    )
    .unwrap();
    folder
}

/// Acceptance 3: the hand record `group_fail` (record version 3), whose failed test decided in
/// line 10 of the pack's `commands/check.hbt`, is exported by the real `hbs.exe` as the hand
/// reports, in both formats, the same bytes in either language, with nothing on stderr. Catches:
/// an export that fails as a whole for want of the group file's copy (before FX-MEAS2: exit 2,
/// `InputUnavailable`), a text made up for that line, the line's number, value or origin left
/// out with its text.
#[test]
fn the_report_of_a_test_that_failed_in_a_packs_group_file_is_the_hand_report() {
    if supervised(
        "fx_meas::group_file::the_report_of_a_test_that_failed_in_a_packs_group_file_is_the_hand_report",
    ) {
        return;
    }
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let root = case_folder();
    let folder = stored(&root.join("records"));
    let cwd = root.join("caller");
    fs::create_dir_all(&cwd).unwrap();
    for (format, expected) in reports() {
        for language in [None, Some("en"), Some("ko")] {
            let mut args = Vec::new();
            if let Some(code) = language {
                args.extend([word("--lang"), word(code)]);
            }
            args.extend([
                word("export"),
                folder.clone().into_os_string(),
                word("--format"),
                word(format),
            ]);
            let out = hbs(exe, &args, &cwd);
            assert_eq!(
                out.exit_code,
                Some(0),
                "{format} {language:?}: {}",
                text(&out.stderr)
            );
            assert_eq!(text(&out.stdout), expected, "{format} {language:?}");
            assert!(out.stderr.is_empty(), "{}", text(&out.stderr));
        }
    }
}

/// The hand record `group_fail` is what the real `hbs.exe` and simulator write for its test with
/// `nova_base` of the regression fixture: the run fails in `lab.check_voltage`, the group of the
/// pack `lab` (3.3 V outside its window of 4 V .. 5 V), and the reports of that run are the hand
/// reports, byte for byte. Catches: an export of a real run that fails as a whole (the defect of
/// FX-MEAS request 6, reproduced first: `Input sha256:65e3…: … could not read`), and a hand record
/// no run writes.
#[test]
fn a_real_run_that_fails_in_a_packs_group_gives_the_hand_report() {
    if supervised(
        "fx_meas::group_file::a_real_run_that_fails_in_a_packs_group_gives_the_hand_report",
    ) {
        return;
    }
    let case = case_folder();
    let exe = support::install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    support::copy_tree(
        &support::in_repository("fixtures/s8/multi_profile"),
        &project,
    );
    fs::copy(
        support::in_repository("fixtures/s9/measurements/group_fail.hbt"),
        project.join("tests").join("group_fail.hbt"),
    )
    .unwrap();
    let out = project.join("runs");
    let ran = hbs(
        &exe,
        &[
            word("run"),
            word("tests/group_fail.hbt"),
            word("--dut"),
            word("duts/nova_base.dut.toml"),
            word("--simulated"),
            word("--out"),
            out.clone().into_os_string(),
        ],
        &project,
    );
    // The window of line 10 of the group file holds no 3.3 V: exit 1.
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let folder = fs::read_dir(&out)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.join("run.jsonl").is_file())
        .unwrap();
    for (format, expected) in reports() {
        let report = hbs(
            &exe,
            &[
                word("export"),
                folder.clone().into_os_string(),
                word("--format"),
                word(format),
            ],
            &project,
        );
        assert_eq!(
            report.exit_code,
            Some(0),
            "{format}: {}",
            text(&report.stderr)
        );
        assert_eq!(text(&report.stdout), expected, "{format}");
    }
}
