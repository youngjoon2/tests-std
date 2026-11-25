use gpui::{AppContext, TestAppContext};
use hbs_runs::{RunInputFile, Runs, RunsEvent, reviewed_input::*};
use hbs_schema::Digest;
use std::path::Path;
use std::{num::NonZeroU32, sync::Arc};

#[test]
fn changed_or_contradictory_bytes_cannot_reuse_the_review_of_an_imported_file() {
    let mut request = hbs_runs::fixtures::request();
    let reviewed = ReviewedRunInput {
        file: RunInputFile {
            path: Path::new("EXAMPLE.groups.hbt").into(),
            digest: request.file.digest.clone(),
        },
        lines: Arc::from([ReviewedLine {
            file: RunInputFile {
                path: Path::new("EXAMPLE.groups.hbt").into(),
                digest: request.file.digest.clone(),
            },
            line: NonZeroU32::new(8).unwrap(),
            text: "example.on".into(),
            impact: RunImpact::Energize,
        }]),
    };
    assert_eq!(reviewed.match_request(&request), InputMatch::NotSelected);
    request.inputs = Arc::from([reviewed.file.clone()]);
    assert_eq!(reviewed.match_request(&request), InputMatch::SameBytes);
    let mut changed = reviewed.file.clone();
    changed.digest = Digest::new(&format!("sha256:{}", "e".repeat(64))).unwrap();
    request.profile_chain = Arc::from([changed]);
    assert_eq!(reviewed.match_request(&request), InputMatch::Changed);
}

fn accepted(request: &hbs_runs::RunRequest) -> ReviewedRunInput {
    ReviewedRunInput {
        file: request.file.clone(),
        lines: Arc::from([ReviewedLine {
            file: request.file.clone(),
            line: NonZeroU32::new(4).unwrap(),
            text: "  main.on".into(),
            impact: RunImpact::Energize,
        }]),
    }
}

/// FR-ALL-05: the lines accepted in one session are reviewed before the first run of the next
/// one; the next session is a new model over the same record file.
#[gpui::test]
fn accepted_lines_outlive_the_session_that_accepted_them(cx: &mut TestAppContext) {
    let folder = hbs_testkit::scratch_dir("reviewed-record");
    let record: Arc<Path> = folder.join(RECORD_FILE).into();
    let request = hbs_runs::fixtures::request();
    let first = cx.new(Runs::new);
    first.update(cx, |r, cx| r.keep_reviews_in(record.clone(), cx));
    cx.run_until_parked();
    assert!(
        first
            .update(cx, |r, _| r.run_review(&request, false))
            .is_none(),
        "no record yet: nothing to review"
    );
    first.update(cx, |r, cx| r.note_reviewed(accepted(&request), cx));
    cx.run_until_parked();
    assert!(record.is_file());
    drop(first);

    let second = cx.new(Runs::new);
    let reading = second.update(cx, |r, cx| {
        r.keep_reviews_in(record.clone(), cx);
        r.run_review(&request, false)
    });
    // Until the read answers the earlier record is not known: the review says so.
    let reading = reading.unwrap_or_else(|| panic!("a run before the read answered"));
    assert!(
        reading
            .record
            .as_ref()
            .is_some_and(|why| why.korean.starts_with("수락한 변경 기록을 읽는 중"))
    );
    cx.run_until_parked();
    let shown = second
        .update(cx, |r, _| r.run_review(&request, false))
        .unwrap_or_else(|| panic!("the next session's first run skipped the review"));
    assert_eq!(
        &*shown.entries,
        &[(accepted(&request), InputMatch::SameBytes)]
    );
    assert_eq!(shown.record, None);
    std::fs::remove_dir_all(folder).unwrap();
}

/// A record that cannot be read is reviewed with its reason, never taken as empty; a record
/// that cannot be written is announced.
#[gpui::test]
fn an_unreadable_record_is_reviewed_and_an_unwritten_one_is_announced(cx: &mut TestAppContext) {
    let folder = hbs_testkit::scratch_dir("reviewed-record-faults");
    let record: Arc<Path> = folder.join(RECORD_FILE).into();
    std::fs::write(
        &record,
        b"not a record
",
    )
    .unwrap();
    let request = hbs_runs::fixtures::request();
    let runs = cx.new(Runs::new);
    runs.update(cx, |r, cx| r.keep_reviews_in(record.clone(), cx));
    cx.run_until_parked();
    let shown = runs
        .update(cx, |r, _| r.run_review(&request, false))
        .unwrap_or_else(|| panic!("an unreadable record was taken as empty"));
    assert!(shown.entries.is_empty());
    let why = shown.record.unwrap_or_else(|| panic!("no reason"));
    assert!(
        why.korean.starts_with("수락한 변경 기록을 읽지 못함"),
        "{why:?}"
    );
    assert!(
        why.english
            .starts_with("Record of accepted changes unreadable")
    );
    assert_eq!(
        std::fs::read(&record).unwrap(),
        b"not a record
",
        "kept as found"
    );

    let unwritable = cx.new(Runs::new);
    let mut events = cx.events(&unwritable);
    let missing: Arc<Path> = folder.join("missing").join(RECORD_FILE).into();
    unwritable.update(cx, |r, cx| r.keep_reviews_in(missing, cx));
    cx.run_until_parked();
    unwritable.update(cx, |r, cx| r.note_reviewed(accepted(&request), cx));
    cx.run_until_parked();
    let mut failed = None;
    while let Ok(event) = events.try_recv() {
        if let RunsEvent::ReviewRecordFailed { detail } = event {
            failed = Some(detail);
        }
    }
    let failed = failed.unwrap_or_else(|| panic!("a failed write was not announced"));
    assert!(
        failed
            .korean
            .starts_with("수락한 변경 기록을 저장하지 못함")
    );
    // The session still reviews what it accepted.
    assert!(
        unwritable
            .update(cx, |r, _| r.run_review(&request, false))
            .is_some()
    );
    std::fs::remove_dir_all(folder).unwrap();
}
