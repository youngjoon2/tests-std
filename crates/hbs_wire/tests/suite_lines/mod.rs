//! Record version 5, package SUITE-N1's share (contract change P2-C, ADR 0058; `hbs_record.md`
//! "기록 판 5", `hbs_wire.md` "P2-C"): the record of the hand suite run
//! `fixtures/s11/suites/nightly.run.jsonl` and the suite line of
//! `fixtures/s11/record5/v5.lines`, read and written back to their hand bytes and folded. No
//! codec made these bytes.

use hbs_record::version5::{SuiteHeader, SuiteStopEvent};
use hbs_record::{
    Event, EventBody, ExitCode, Flow, InputKind, NotRunReason, RecordFold, ScopeKind, exit_code,
};
use hbs_schema::{Digest, ScopeSeg, StopOn, UnitTable, VerdictKind};
use hbs_wire::record::{decode_line, encode_line, mask_header};

const NIGHTLY: &str = include_str!("../../../../fixtures/s11/suites/nightly.run.jsonl");
const V5: &str = include_str!("../../../../fixtures/s11/record5/v5.lines");

/// The masked members a run writes as values, written by hand (`run`, `started_utc`).
fn readable(line: &str) -> String {
    line.replacen(r#""run":"*""#, r#""run":"00000001""#, 1)
        .replacen(
            r#""started_utc":"*""#,
            r#""started_utc":"20260101T000000Z""#,
            1,
        )
}

fn decoded(line: &str) -> Event {
    let read = decode_line(line, &UnitTable::product()).unwrap_or_else(|e| panic!("{line}: {e:?}"));
    assert!(read.unknown_fields.is_empty(), "{line}");
    read.value
}

fn digest(text: &str) -> Digest {
    Digest::new(text).unwrap_or_else(|| panic!("{text}"))
}

/// Every line of the hand record reads and writes back to its bytes (the header once its masked
/// values are given, and masked back to the hand line); the header names the suite with its
/// digest and stop word and its two files first among the inputs; the record folds with the
/// stop after the first test, the second test unrun `suite_stopped`, the suite's setup and
/// teardown, and exit code 1. Catches a suite member, a `suite_stop` line or a suite path
/// written in another place or spelling, an input kind read as another, and a suite's stop
/// folded as an end of the run (2).
#[test]
fn the_hand_suite_record_reads_writes_and_folds() {
    let mut lines = NIGHTLY.lines();
    let header_line = lines.next().unwrap_or_else(|| panic!("the header"));
    let given = readable(header_line);
    let header = decoded(&given);
    assert_eq!(
        encode_line(&header, &UnitTable::product()).unwrap_or_else(|e| panic!("{e:?}")),
        given
    );
    assert_eq!(
        mask_header(&given).unwrap_or_else(|e| panic!("{e:?}")),
        header_line
    );
    let EventBody::Header(head) = &header.body else {
        panic!("no header");
    };
    let suite_digest =
        digest("sha256:4525ab372d6cf15d4a9e56aca5db3beb423c21a2addf3554e69b44d981e482b5");
    assert_eq!(
        head.suite,
        Some(SuiteHeader {
            name: hbs_schema::Name::new("nightly").unwrap_or_else(|| panic!("name")),
            input: suite_digest.clone(),
            stop_on: vec![StopOn::Fail],
        })
    );
    let kinds: Vec<InputKind> = head.inputs.iter().map(|input| input.kind).collect();
    assert_eq!(
        kinds[..3],
        [InputKind::Suite, InputKind::SuiteScope, InputKind::Test]
    );
    assert_eq!(head.inputs[0].input, suite_digest);
    let mut fold = RecordFold::new(&header).unwrap_or_else(|e| panic!("{e:?}"));
    let mut stops = Vec::new();
    let mut scopes = Vec::new();
    for line in lines {
        let event = decoded(line);
        assert_eq!(
            encode_line(&event, &UnitTable::product()).unwrap_or_else(|e| panic!("{e:?}")),
            line
        );
        match &event.body {
            EventBody::SuiteStop(stop) => stops.push(stop.clone()),
            EventBody::Enter(enter)
                if matches!(
                    enter.scope,
                    ScopeKind::SuiteSetup | ScopeKind::SuiteTeardown
                ) =>
            {
                scopes.push((enter.scope, enter.step.path.clone()));
            }
            _ => {}
        }
        fold.push(&event)
            .unwrap_or_else(|e| panic!("{line}: {e:?}"));
    }
    assert_eq!(
        scopes,
        [
            (
                ScopeKind::SuiteSetup,
                vec![ScopeSeg::Suite, ScopeSeg::Setup]
            ),
            (
                ScopeKind::SuiteTeardown,
                vec![ScopeSeg::Suite, ScopeSeg::Teardown]
            ),
        ]
    );
    assert_eq!(stops.len(), 1);
    let SuiteStopEvent { step, verdict, .. } = &stops[0];
    assert_eq!(*verdict, VerdictKind::Fail);
    assert_eq!(step.path, [ScopeSeg::File, ScopeSeg::Test(1)]);
    let result = fold.finish().unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(result.suite_stop, Some(stops[0].clone()));
    assert_eq!(result.not_run.len(), 1);
    assert_eq!(result.not_run[0].reason, NotRunReason::SuiteStopped);
    assert_eq!(exit_code(&result), ExitCode::Failed);
}

/// The suite line of `v5.lines` (a test left `suite_setup_failed`) reads and writes back to its
/// bytes. Catches the flow read as `file_setup_failed` or another spelling.
#[test]
fn the_suite_setup_failed_line_of_version_5_reads_and_writes() {
    let line = V5
        .lines()
        .find(|line| line.contains("suite_setup_failed"))
        .unwrap_or_else(|| panic!("the suite line of v5.lines"));
    let event = decoded(line);
    let EventBody::Leave(leave) = &event.body else {
        panic!("not a leave: {line}");
    };
    assert_eq!(leave.flow, Flow::SuiteSetupFailed);
    assert_eq!(leave.scope, ScopeKind::Test);
    assert_eq!(
        encode_line(&event, &UnitTable::product()).unwrap_or_else(|e| panic!("{e:?}")),
        line
    );
}
