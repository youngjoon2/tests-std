//! Package SUITE-N1 (contract change P2-C, ADR 0058; `hbs_wire.md` "P2-C"): the start of a run
//! suite, held against the hand bytes of `fixtures/s11/suites/start.lines`, and the mask of the
//! suite file's path. No codec made these bytes. The engine's refusals of the third and fourth
//! bodies (`suite_selection`, `suite_entries`) are `hbs_cli`'s.

use super::*;

const LINES: &str = include_str!("../../../../fixtures/s11/suites/start.lines");

fn line(n: usize) -> &'static str {
    let lines: Vec<_> = LINES.lines().collect();
    assert_eq!(lines[0], "hbs-lines 1 control");
    assert_eq!(lines.len(), 5);
    lines[n]
}

/// The body of `text`, read and written back to the same bytes, with nothing unknown.
fn round(text: &str) -> Start {
    let raw = raw(text);
    let received = Start::decode(&raw).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert!(received.unknown_fields.is_empty(), "{text}");
    let written = received
        .value
        .encode()
        .unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert_eq!(written.get(), text);
    received.value
}

/// The suite's start reads with the suite file last and the whole run's digest, writes back to
/// its bytes, and so do the two starts the engine refuses (a selection, other `tests`); the start
/// without `suite` writes no member in its place. Catches the suite dropped or written in another
/// place than after every other member, and a suite's start that writes `test_inputs`.
#[test]
fn the_suites_start_carries_its_file_last() {
    let start = round(line(1));
    assert_eq!(
        start.suite,
        Some(InputFile {
            path: "suites/nightly.suite.toml".to_owned(),
            sha256: "4525ab372d6cf15d4a9e56aca5db3beb423c21a2addf3554e69b44d981e482b5".to_owned(),
        })
    );
    assert!(start.test_inputs.is_empty());
    assert_eq!(
        start.input_sha256.as_deref(),
        Some("25d0d49a8d26c5d6ec953b9879adf5b03c7b09c1b54c07dd46c7a0a2dee50181")
    );
    let tagged = round(line(3));
    assert_eq!(tagged.selection.tags, ["smoke"]);
    let one = round(line(4));
    assert_eq!(one.tests.len(), 1);
    let without = Start {
        suite: None,
        ..start.clone()
    };
    let written = without.encode().unwrap_or_else(|e| panic!("{e:?}"));
    assert!(!written.get().contains("\"suite\""), "{}", written.get());
    let mut per_test = start;
    per_test.input_sha256 = None;
    per_test.test_inputs = vec!["6".repeat(64), "7".repeat(64)];
    assert!(per_test.encode().is_err(), "a suite's start has one digest");
}

/// The suite's start that gives one digest per test file in place of the whole run's is the
/// wrong shape of `test_inputs`. Catches a reader that takes a suite's start as two runs.
#[test]
fn a_suites_start_with_a_digest_per_test_is_refused() {
    let raw = raw(line(2));
    assert!(matches!(
        Start::decode(&raw),
        Err(hbs_wire::WireError::WrongType {
            field: "test_inputs"
        })
    ));
}

/// The suite file names a file of this PC: its path is masked as the test files' are, in a
/// start and in a debug start's inner start, and nothing else of it. Catches a suite path left
/// in a transcript, and its digest masked.
#[test]
fn the_suite_files_path_is_masked() {
    let body = line(1);
    let masked_body = body
        .replace("tests/fail_current.hbt", "*")
        .replace("tests/pass.hbt", "*")
        .replace("duts/board_a.dut.toml", "*")
        .replace(r#""output_parent":"runs""#, r#""output_parent":"*""#)
        .replace("suites/nightly.suite.toml", "*");
    let start = format!(r#"{{"method":"run.start","params":{body}}}"#);
    let expected = format!(r#"{{"method":"run.start","params":{masked_body}}}"#);
    assert_eq!(
        mask_transcript_line(&start).unwrap_or_else(|e| panic!("{e:?}")),
        expected
    );
    let debug = format!(r#"{{"method":"run.debug_start","params":{{"start":{body}}}}}"#);
    let expected = format!(r#"{{"method":"run.debug_start","params":{{"start":{masked_body}}}}}"#);
    assert_eq!(
        mask_transcript_line(&debug).unwrap_or_else(|e| panic!("{e:?}")),
        expected
    );
    assert!(expected.contains("4525ab372d6cf15d4a9e56aca5db3beb423c21a2addf3554e69b44d981e482b5"));
}

/// The four spellings of the refusal `usage` of a suite's start are the contract's.
#[test]
fn the_details_of_a_refused_suite_start_are_the_contracts() {
    assert_eq!(
        [SUITE_SELECTION, SUITE_ENTRIES, SUITE_DUTS, SUITE_INVALID],
        [
            "suite_selection",
            "suite_entries",
            "suite_duts",
            "suite_invalid"
        ]
    );
}
