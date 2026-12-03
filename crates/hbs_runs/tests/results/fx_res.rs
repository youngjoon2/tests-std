//! FX-RES (judgment 97): the model's share of the results flow. The record walk steps back and
//! goes to its start (FR-UXB-35); a finished run's verdicts are counted with their reasons
//! (FR-UXB-33); a record's export is `hbs export`'s bytes and is written to a file the person
//! chose (FR-UXB-34, FR-GAP-10 (1)); several records of the history are deleted after one
//! selection, the ones that cannot be left out with why (FR-UXB-35).
use super::*;
use hbs_runs::debug::{DebugCommand, RecordedLimit, RecordedPlace, RecordedPoint};
use hbs_runs::{ExportFailure, ExportFormat, fixtures};
use std::collections::HashSet;

/// The run folder `<root>\<name>` holding `record`.
fn folder_with(root: &Path, name: &str, record: &str) -> std::path::PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    folder
}

#[gpui::test]
async fn history_caches_only_whole_test_verdicts_and_recorded_stops(cx: &mut TestAppContext) {
    use hbs_schema::VerdictKind as K;
    let root = hbs_testkit::scratch_dir("runs-history-verdicts");
    let pass = include_str!("../../../../fixtures/s1/runs/pass.run.jsonl");
    let incomplete = pass.lines().take(31).collect::<Vec<_>>().join("\n") + "\n";
    let saved = [
        include_str!("../../../../fixtures/s1/runs/fail_teardown.run.jsonl"),
        include_str!("../../../../fixtures/s2/demo/runs/demo_fan.run.jsonl"),
        fixtures::FIRST_STOP_RECORD,
        fixtures::PORT_LOST_RECORD,
        incomplete.as_str(),
        "torn",
        include_str!("../../../../fixtures/s1/runs/nothing.run.jsonl"),
    ];
    for (i, record) in saved.iter().enumerate() {
        folder_with(&root, &format!("20260101T000000Z-{:08}", i + 1), record);
    }
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    service
        .update(cx, |s, cx| s.read_history(&root, cx))
        .unwrap();
    let entries = history_ready(&mut events).await;
    fs::remove_dir_all(root).unwrap();
    assert_eq!(entries.len(), 7);
    let counts = |i: usize| {
        let outcome = entries[i].verdicts.as_ref().expect("complete saved record");
        (outcome.counts().collect::<Vec<_>>(), outcome.stopped)
    };
    assert_eq!(counts(0), (vec![(K::Pass, 1), (K::Fail, 1)], false));
    assert_eq!(counts(1), (vec![(K::Pass, 2)], false));
    assert_eq!(
        counts(2),
        (vec![(K::NotEvaluated, 1), (K::Aborted, 1)], true)
    );
    assert_eq!(
        counts(3),
        (vec![(K::NotEvaluated, 1), (K::Error, 1)], false)
    );
    assert!(matches!(
        entries[4].state,
        EntryState::Recorded {
            complete: false,
            ..
        }
    ));
    assert_eq!(entries[4].verdicts, None);
    assert!(matches!(entries[5].state, EntryState::Unreadable(_)));
    assert_eq!(entries[5].verdicts, None);
    assert_eq!(counts(6), (vec![], false));
}

/// FR-UXB-35, judgment 97 5: each step back returns to the point the Step In before it left,
/// and the same point is the same value; at the start there is nothing before. Catches a step
/// back that goes one recorded point back (the record has points between two Step In stops:
/// boundaries and more points of one line), one that does not stop at the start, and a start
/// that is not the walk's first point.
#[test]
fn a_step_back_returns_to_each_point_a_step_in_left_and_the_start_is_the_first_point() {
    let root = hbs_testkit::scratch_dir("runs-walk-back");
    let folder = folder_with(
        &root,
        "20260101T000000Z-00000001",
        include_str!("../../../../fixtures/s2/runs/s3_cycle.run.jsonl"),
    );
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let mut walk = record
        .recorded_walk()
        .unwrap_or_else(|| panic!("the record has no walk"));
    let first = walk.points()[0].clone();
    assert_eq!(walk.to_start(), Err(RecordedLimit::Start));
    assert_eq!(walk.step_back(), Err(RecordedLimit::Start));
    // Every Step In stop from the start to the end.
    let mut stops: Vec<(usize, RecordedPoint)> = vec![(0, first.clone())];
    loop {
        let point = walk
            .advance(DebugCommand::StepIn, &HashSet::new())
            .unwrap_or_else(|e| panic!("{e:?}"))
            .clone();
        stops.push((walk.index(), point.clone()));
        if point.place == RecordedPlace::End {
            break;
        }
    }
    assert!(
        stops.len() < walk.points().len(),
        "the record has points no Step In stops at: a step back of one point would pass"
    );
    assert!(
        stops.windows(2).any(|pair| pair[1].0 > pair[0].0 + 1),
        "two Step In stops are never apart"
    );
    // Back from the end, one stop at a time, to the start.
    for (index, point) in stops.iter().rev().skip(1) {
        let back = walk.step_back().unwrap_or_else(|e| panic!("{e:?}")).clone();
        assert_eq!((walk.index(), &back), (*index, point));
    }
    assert_eq!(walk.step_back(), Err(RecordedLimit::Start));
    // Forward again and back: the same point, the same value.
    let again = walk
        .advance(DebugCommand::StepIn, &HashSet::new())
        .unwrap_or_else(|e| panic!("{e:?}"))
        .clone();
    assert_eq!(again, stops[1].1);
    walk.advance(DebugCommand::Stop, &HashSet::new())
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(walk.to_start(), Ok(&first));
    assert_eq!(walk.index(), 0);
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FR-UXB-33, judgment 97 1: the counts are the verdict words of ux 3 with their reasons, in
/// the axis' order, a test a stop cut by that stop and an unrun test as `미평가(정지)`; a
/// verdict no test has is not listed. Catches an unrun test left out, a reason dropped (two
/// reasons of one verdict counted as one), and a count of 0.
#[test]
fn the_verdicts_of_a_finished_run_are_counted_with_their_reasons() {
    use hbs_schema::language::Language::{English, Korean};
    use hbs_schema::{InconclusiveReason, SkipReason, Verdict};
    let root = hbs_testkit::scratch_dir("runs-verdict-counts");
    let folder = folder_with(&root, "20260101T000000Z-00000001", fixtures::STOPPED_RECORD);
    let stopped = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let words = |lang, result: &hbs_record::RunResult| {
        hbs_runs::verdict_counts_in(lang, result)
            .into_iter()
            .map(|c| (c.word, c.count))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(Korean, stopped.result()),
        [("미평가(정지)".to_owned(), 1), ("중단(정지)".to_owned(), 1)]
    );
    assert_eq!(
        words(English, stopped.result()),
        [
            ("Not evaluated (Stop)".to_owned(), 1),
            ("Aborted (Stop)".to_owned(), 1)
        ]
    );
    let mut many = hbs_record::fixtures::result_pass();
    let test = many.tests[0].clone();
    for verdict in [
        Verdict::Fail,
        Verdict::Skipped(SkipReason::NotApplicable),
        Verdict::Inconclusive(InconclusiveReason::NoSample),
        Verdict::Fail,
        Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
    ] {
        let mut more = test.clone();
        more.verdict = verdict;
        many.tests.push(more);
    }
    assert_eq!(
        words(Korean, &many),
        [
            ("통과".to_owned(), 1),
            ("실패".to_owned(), 2),
            ("판정 불가(표본 없음)".to_owned(), 1),
            ("판정 불가(약한 근거)".to_owned(), 1),
            ("건너뜀(해당 없음)".to_owned(), 1),
        ]
    );
    assert_eq!(
        words(English, &many)[2],
        ("Indeterminate (No samples)".to_owned(), 1)
    );
    many.tests.clear();
    assert_eq!(words(Korean, &many), []);
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FR-UXB-34, judgment 97 2: the export of a record is the bytes `hbs export` writes for it,
/// the hand references of the record's run (version 2: a person's stop), and a copy of the
/// input the record does not have is the export's failure with that input. Catches bytes made
/// another way than by `hbs_record::export` over the record and its verified copies.
#[test]
fn a_records_export_is_the_hand_reference_and_a_missing_input_copy_is_its_failure() {
    let root = hbs_testkit::scratch_dir("runs-export-bytes");
    let folder = folder_with(
        &root,
        "20260101T000000Z-00000001",
        fixtures::FIRST_STOP_RECORD,
    );
    let without = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let Err(ExportFailure::Input { digest, cause }) = without.export(ExportFormat::Csv) else {
        panic!("an export without the input copy did not fail on it");
    };
    assert_eq!(
        digest.as_str(),
        format!("sha256:{}", fixtures::FIRST_STOP_INPUT_NAME)
    );
    assert!(cause.is_some());
    let failure = ExportFailure::Input { digest, cause };
    for lang in [
        hbs_schema::language::Language::English,
        hbs_schema::language::Language::Korean,
    ] {
        assert!(
            failure
                .message_in(lang)
                .contains(fixtures::FIRST_STOP_INPUT_NAME),
            "{lang:?}"
        );
    }
    let inputs = root.join("inputs");
    fs::create_dir_all(&inputs).unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        inputs.join(fixtures::FIRST_STOP_INPUT_NAME),
        fixtures::FIRST_STOP_INPUT,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        record.export(ExportFormat::Csv),
        Ok(hbs_record::fixtures::export_v3_of_v2(include_str!(
            "../../../../fixtures/s7/stop/first-stop.csv"
        ))
        .to_owned())
    );
    assert_eq!(
        record.export(ExportFormat::Junit),
        Ok(hbs_record::fixtures::export_v3_of_v2(include_str!(
            "../../../../fixtures/s7/stop/first-stop.xml"
        ))
        .to_owned())
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Judgment 97 2: the file is written at the chosen path, never over a file there without its
/// version, and never inside the run's own folder. Catches an export that overwrites without
/// asking and one that puts a file the store does not own in the run folder (the run could then
/// not be deleted).
#[gpui::test]
async fn an_export_is_written_new_never_over_a_file_and_never_in_the_run_folder(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("runs-export-file");
    let folder = folder_with(
        &root,
        "20260101T000000Z-00000001",
        fixtures::FIRST_STOP_RECORD,
    );
    let inputs = root.join("inputs");
    fs::create_dir_all(&inputs).unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        inputs.join(fixtures::FIRST_STOP_INPUT_NAME),
        fixtures::FIRST_STOP_INPUT,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let service = cx.new(Runs::new);
    let export = |path: &Path, replace, cx: &mut TestAppContext| {
        let (folder, record, path) = (folder.clone(), record.clone(), Arc::<Path>::from(path));
        service.update(cx, |runs, cx| {
            runs.export_record(folder.into(), record, ExportFormat::Csv, path, replace, cx)
        })
    };
    let csv = hbs_record::fixtures::export_v3_of_v2(include_str!(
        "../../../../fixtures/s7/stop/first-stop.csv"
    ))
    .into_bytes();
    let target = root.join("내보낸 기록.csv");
    export(&target, None, cx)
        .await
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(fs::read(&target).unwrap_or_default(), csv);
    fs::write(&target, b"old").unwrap_or_else(|e| panic!("{e}"));
    let Err(ExportFailure::Exists { path, version }) = export(&target, None, cx).await else {
        panic!("an export overwrote a file without asking");
    };
    assert_eq!(path.as_ref(), target);
    assert_eq!(fs::read(&target).unwrap_or_default(), b"old");
    export(&target, Some(version), cx)
        .await
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(fs::read(&target).unwrap_or_default(), csv);
    let inside = folder.join("export.csv");
    assert!(matches!(
        export(&inside, None, cx).await,
        Err(ExportFailure::InsideRecord { .. })
    ));
    assert!(!inside.exists());
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Judgment 97 4: several records are deleted after one selection; a folder that is not a run's
/// and one that is not in the history are left out with their reasons; a selection the history
/// changed under deletes nothing and says so for each record; the rest are deleted and the
/// answer comes once for all. Catches a deletion of several that stops at the first record it
/// cannot delete, one that deletes a folder that is not a run's, and one that deletes after the
/// history changed.
#[gpui::test]
async fn several_records_are_deleted_after_one_selection_and_the_rest_left_out_with_why(
    cx: &mut TestAppContext,
) {
    use hbs_record::{EventBody, fixtures::events_pass};
    use hbs_schema::language::Language::Korean;
    let root = hbs_testkit::scratch_dir("runs-delete-several");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let mut runs: Vec<Arc<Path>> = Vec::new();
    for (started, run) in [
        ("20260101T000000Z", "00000001"),
        ("20260102T000000Z", "00000002"),
        ("20260103T000000Z", "00000003"),
    ] {
        let mut writer =
            hbs_run_store::create_run(&root, started, run, hbs_schema::Source::Simulated)
                .unwrap_or_else(|e| panic!("{e:?}"));
        let EventBody::Header(mut header) = events_pass().remove(0).body else {
            panic!("hand header")
        };
        header.started_utc = started.into();
        header.run = run.into();
        writer
            .append(&EventBody::Header(header))
            .unwrap_or_else(|e| panic!("{e:?}"));
        writer
            .append(&EventBody::Tail)
            .unwrap_or_else(|e| panic!("{e:?}"));
        runs.push(writer.folder().into());
    }
    let old: Arc<Path> = root.join("old").into();
    fs::create_dir(&old).unwrap_or_else(|e| panic!("{e}"));
    let elsewhere: Arc<Path> = root.join("20260109T000000Z-00000009").into();
    service
        .update(cx, |s, cx| s.read_history(&root, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    history_ready(&mut events).await;
    let asked = [
        runs[0].clone(),
        old.clone(),
        runs[1].clone(),
        elsewhere.clone(),
    ];
    let select =
        |cx: &mut TestAppContext| service.update(cx, |s, cx| s.select_removals(&asked, cx));
    let selected = select(cx).await;
    assert_eq!(
        selected
            .chosen
            .iter()
            .map(|s| s.folder().to_path_buf())
            .collect::<Vec<_>>(),
        [runs[0].to_path_buf(), runs[1].to_path_buf()]
    );
    assert_eq!(
        selected
            .excluded
            .iter()
            .map(|(folder, why)| (folder.clone(), why.reason_in(Korean)))
            .collect::<Vec<_>>(),
        [
            (old.clone(), "실행 기록으로 나열되지 않은 폴더".to_owned()),
            (elsewhere.clone(), "현재 이력에 없는 실행 기록".to_owned()),
        ]
    );
    // The history is read again: the selection no longer deletes anything.
    service
        .update(cx, |s, cx| s.read_history(&root, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    history_ready(&mut events).await;
    service
        .update(cx, |s, cx| s.confirm_removals(selected.chosen, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let answers = loop {
        if let RunsEvent::RemovalsFinished { results } = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
        {
            break results;
        }
    };
    assert_eq!(answers.len(), 2);
    for (folder, answer) in answers.iter() {
        let refused = answer.as_ref().err().map(|e| e.reason_in(Korean));
        assert_eq!(
            refused.as_deref(),
            Some("삭제 대상을 고른 뒤 이력이 바뀜"),
            "{}",
            folder.display()
        );
    }
    assert!(runs.iter().all(|run| run.is_dir()));
    // Selected again from the history as it is now, the two are deleted; the rest stay.
    let selected = select(cx).await;
    service
        .update(cx, |s, cx| s.confirm_removals(selected.chosen, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let answers = loop {
        if let RunsEvent::RemovalsFinished { results } = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
        {
            break results;
        }
    };
    assert_eq!(
        answers
            .iter()
            .map(|(folder, answer)| (folder.clone(), answer.is_ok()))
            .collect::<Vec<_>>(),
        [(runs[0].clone(), true), (runs[1].clone(), true)]
    );
    assert!(!runs[0].exists() && !runs[1].exists());
    assert!(runs[2].is_dir() && old.is_dir());
    let entries = history_ready(&mut events).await;
    assert_eq!(entries.len(), 2);
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
