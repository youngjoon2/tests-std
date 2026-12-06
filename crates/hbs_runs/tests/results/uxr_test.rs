//! Package UXR-TEST (contract change UXR-C2, ADR 0071 decision 2; ACC-7.33, ACC-7.34): the tests
//! a record holds, joined to their files, and the last record of each test in one DUT profile
//! and one target. Hand records in a scratch record folder, read as the history reads them.
use super::*;
use hbs_runs::fixtures::{MIXED_FILE_DIGEST, MIXED_RECORD, MIXED_TITLES};
use hbs_runs::{IndexedTest, RecordedOutcome, RunEntry, last_records};
use hbs_schema::{Source, VerdictKind};
use std::path::PathBuf;

/// The history of `records` (folder name, record text) written in a scratch record folder.
async fn history(
    name: &str,
    records: &[(&str, String)],
    cx: &mut TestAppContext,
) -> Arc<[RunEntry]> {
    let scratch = hbs_testkit::scratch_dir(name);
    for (folder, text) in records {
        let folder = scratch.join(folder);
        fs::create_dir(&folder).unwrap_or_else(|error| panic!("{error:?}"));
        fs::write(folder.join("run.jsonl"), text).unwrap_or_else(|error| panic!("{error:?}"));
    }
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    service
        .update(cx, |s, cx| s.read_history(&scratch, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    loop {
        if let RunsEvent::Changed(snapshot) = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
            && let HistoryState::Ready(entries) = &snapshot.history
        {
            return entries.clone();
        }
    }
}

/// The record with its DUT profile file at `dut`.
fn with_dut(dut: &str) -> String {
    MIXED_RECORD.replace("duts/ecu_a.dut.toml", dut)
}

/// The record without its last line, the tail: a record that did not end.
fn torn() -> String {
    let mut lines: Vec<&str> = MIXED_RECORD.lines().collect();
    lines.pop();
    format!("{}\n", lines.join("\n"))
}

fn kinds(entry: &RunEntry) -> Vec<(String, Option<VerdictKind>)> {
    entry
        .tests
        .iter()
        .map(|test| {
            let kind = match &test.outcome {
                RecordedOutcome::Folded { kind, .. } => Some(*kind),
                RecordedOutcome::Unfolded => None,
            };
            (test.title.to_string(), kind)
        })
        .collect()
}

/// The history keeps each test of a complete record with its verdict, joined to its test file
/// by the digest of its `test` line, in record order: the entered tests, then the unrun one
/// (`미평가`). A record that did not end folds no verdict. Catches a test joined to another
/// file, a verdict read from the wrong line, an unrun test left out, and an incomplete record
/// that gives its finished tests' verdicts.
#[gpui::test]
async fn the_history_keeps_each_tests_verdict_and_none_of_a_record_that_did_not_end(
    cx: &mut TestAppContext,
) {
    let entries = history(
        "uxr-test-tests",
        &[
            ("20260101T000000Z-00000001", MIXED_RECORD.to_owned()),
            ("20260102T000000Z-00000002", torn()),
        ],
        cx,
    )
    .await;
    let complete = entries
        .iter()
        .find(|e| e.started_utc.as_deref() == Some("20260101T000000Z"))
        .unwrap_or_else(|| panic!("the complete record"));
    let expected: Vec<(String, Option<VerdictKind>)> = MIXED_TITLES
        .iter()
        .zip([
            VerdictKind::Pass,
            VerdictKind::Fail,
            VerdictKind::Inconclusive,
            VerdictKind::Error,
            VerdictKind::Aborted,
            VerdictKind::NotEvaluated,
        ])
        .map(|(title, kind)| ((*title).to_owned(), Some(kind)))
        .collect();
    assert_eq!(kinds(complete), expected);
    assert!(complete.tests.iter().all(|test| test.input == 0));
    let header = complete
        .header
        .as_deref()
        .unwrap_or_else(|| panic!("header"));
    assert_eq!(header.inputs[0].input.as_str(), MIXED_FILE_DIGEST);
    let incomplete = entries
        .iter()
        .find(|e| e.started_utc.as_deref() == Some("20260102T000000Z"))
        .unwrap_or_else(|| panic!("the record that did not end"));
    assert!(!kinds(incomplete).is_empty());
    assert!(kinds(incomplete).iter().all(|(_, kind)| kind.is_none()));
}

/// The last record of a test is of one DUT profile and one target (`ux.md` 2.1.3): the
/// simulation records of `ecu_a` and `ecu_b` each answer their own profile, and the bench has
/// none, so a simulation's pass is never the bench's or another profile's. The newer record of
/// a profile wins. Catches a last record taken across profiles or targets, and the older record
/// winning.
#[gpui::test]
async fn the_last_record_is_of_the_chosen_profile_and_target(cx: &mut TestAppContext) {
    // The newer record of the same profile: the titles of the first two tests swapped, so its
    // `Passes` failed.
    let newer_fail = MIXED_RECORD
        .replace("Passes", "Swapped")
        .replace("Fails", "Passes")
        .replace("Swapped", "Fails");
    let entries = history(
        "uxr-test-last",
        &[
            ("20260101T000000Z-00000001", MIXED_RECORD.to_owned()),
            ("20260102T000000Z-00000002", with_dut("duts/ecu_b.dut.toml")),
            ("20260103T000000Z-00000003", newer_fail),
        ],
        cx,
    )
    .await;
    let root = Path::new("C:/example/project");
    let none = |_: &Path| Vec::<IndexedTest<'static>>::new();
    let file = PathBuf::from("tests").join("boot.hbt");
    let key = (file.clone(), Arc::<str>::from("Passes"));
    let a = last_records(
        &entries,
        root,
        &PathBuf::from("duts").join("ecu_a.dut.toml"),
        Source::Simulated,
        &none,
    );
    let mark = a.get(&key).unwrap_or_else(|| panic!("ecu_a's last record"));
    assert_eq!(mark.started_utc.as_ref(), "20260103T000000Z");
    assert!(matches!(
        mark.outcome,
        RecordedOutcome::Folded {
            kind: VerdictKind::Fail,
            ..
        }
    ));
    assert_eq!(mark.file_digest.as_str(), MIXED_FILE_DIGEST);
    let b = last_records(
        &entries,
        root,
        &PathBuf::from("duts").join("ecu_b.dut.toml"),
        Source::Simulated,
        &none,
    );
    let mark = b.get(&key).unwrap_or_else(|| panic!("ecu_b's last record"));
    assert_eq!(mark.started_utc.as_ref(), "20260102T000000Z");
    assert!(matches!(
        mark.outcome,
        RecordedOutcome::Folded {
            kind: VerdictKind::Pass,
            ..
        }
    ));
    let bench = last_records(
        &entries,
        root,
        &PathBuf::from("duts").join("ecu_a.dut.toml"),
        Source::Bench,
        &none,
    );
    assert!(bench.is_empty(), "{bench:?}");
}

/// A newer record that did not end is the last record of its tests and folds no verdict for
/// them (`기록 미완`): the older pass does not fill in. A test its selection chose that it never
/// entered is its test too, from the index. Catches the older verdict filling in for an
/// incomplete record, and a test the record chose left with the older verdict.
#[gpui::test]
async fn an_incomplete_newer_record_is_never_filled_with_the_older_verdict(
    cx: &mut TestAppContext,
) {
    // The torn record entered nothing: only its header and its first test's `enter` line.
    let header_only = format!(
        "{}\n",
        MIXED_RECORD.lines().take(2).collect::<Vec<_>>().join("\n")
    );
    let entries = history(
        "uxr-test-incomplete",
        &[
            ("20260101T000000Z-00000001", MIXED_RECORD.to_owned()),
            ("20260102T000000Z-00000002", header_only),
        ],
        cx,
    )
    .await;
    let indexed = |file: &Path| {
        if file == PathBuf::from("tests").join("boot.hbt") {
            MIXED_TITLES
                .iter()
                .map(|title| IndexedTest {
                    title,
                    id: None,
                    tags: None,
                })
                .collect()
        } else {
            Vec::new()
        }
    };
    let last = last_records(
        &entries,
        Path::new("C:/example/project"),
        &PathBuf::from("duts").join("ecu_a.dut.toml"),
        Source::Simulated,
        &indexed,
    );
    for title in MIXED_TITLES {
        let mark = last
            .get(&(PathBuf::from("tests").join("boot.hbt"), Arc::from(title)))
            .unwrap_or_else(|| panic!("{title}"));
        assert_eq!(mark.started_utc.as_ref(), "20260102T000000Z", "{title}");
        assert_eq!(mark.outcome, RecordedOutcome::Unfolded, "{title}");
    }
}
