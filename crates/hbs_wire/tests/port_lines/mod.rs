//! The judging lines a lost port cut, in records of version 3 (FX-PORT, `hbs_wire.md` 8.5, FR
//! judgment 96 on the FX-ENG5 request 1): `not_evaluated(port_lost)` after the fault
//! `port_lost`, and the hand records that hold them (`fixtures/s7/ports/`): the stage-1
//! `sim_lost` (the window's lines 9 and 10 and the check of line 12), its stage-2 re-issue
//! `a_sim_lost` (the record `hbs run` writes), and the stage-2 `stream_faults` (the check of line
//! 44 in its seventh step). The records of version 1 they widen stay as they are. Each line is
//! read to its typed event and written back to the same bytes; each record folds to its hand
//! result. Each test names its slip.

use hbs_record::fixtures::{
    TEXT_RUN_A_SIM_LOST_CUT, TEXT_RUN_SIM_LOST, TEXT_RUN_SIM_LOST_CUT, TEXT_RUN_STREAM_FAULTS,
    TEXT_RUN_STREAM_FAULTS_CUT, events_sim_lost_cut, events_stream_faults_cut, exit_sim_lost,
    exit_stream_faults, result_sim_lost, result_sim_lost_cut, result_stream_faults,
    result_stream_faults_cut,
};
use hbs_record::{Event, EventBody, ExitCode, FoldError, RunResult, exit_code, fold};
use hbs_schema::{NotEvaluatedReason, UnitTable, Verdict};
use hbs_wire::record::{decode_line, encode_line, unit_table};

// Every file is read by `include_str!` with its path as one literal, outside any macro body, so
// the gate's scan names the files this crate compiles in (`tools/README.md`, "Compile-time
// reads").
const A_SIM_LOST: &str = include_str!("../../../../fixtures/s2/runs/a_sim_lost.run.jsonl");
const RECORD_VERSION_CASES: &str =
    include_str!("../../../../fixtures/s7/stop/record-version.cases");

const PORT_LOST: Verdict = Verdict::NotEvaluated(NotEvaluatedReason::PortLost);

/// The lines of a record, each read with the unit table of its header and written back to its
/// bytes; the header's record version is `version`.
fn read(id: &str, record: &str, version: u32) -> Vec<Event> {
    let mut lines = record.lines();
    let Some(first) = lines.next() else {
        panic!("{id}: an empty record");
    };
    let header = match decode_line(first, &UnitTable::product()) {
        Ok(read) => read.value,
        Err(error) => panic!("{id}: {error:?}: {first}"),
    };
    let EventBody::Header(fields) = &header.body else {
        panic!("{id}: no header");
    };
    assert_eq!(fields.record, version, "{id}");
    assert_eq!(
        encode_line(&header, &UnitTable::product()),
        Ok(first.to_owned())
    );
    let (units, problems) = unit_table(fields);
    assert!(problems.is_empty(), "{id}");
    let mut events = vec![header.clone()];
    for line in lines {
        let read =
            decode_line(line, &units).unwrap_or_else(|error| panic!("{id}: {error:?}: {line}"));
        assert!(read.unknown_fields.is_empty(), "{id}: {line}");
        assert_eq!(
            encode_line(&read.value, &units),
            Ok(line.to_owned()),
            "{id}"
        );
        events.push(read.value);
    }
    events
}

/// The same record without the lines a lost port cut, numbered again, its header of `version`.
fn without_cut_lines(events: &[Event], version: u32) -> Vec<Event> {
    events
        .iter()
        .filter(|event| {
            !matches!(&event.body, EventBody::Verdict(verdict) if verdict.verdict == PORT_LOST)
        })
        .zip(0u64..)
        .map(|(event, n)| {
            let mut event = event.clone();
            event.n = n;
            if let EventBody::Header(header) = &mut event.body {
                header.record = version;
            }
            event
        })
        .collect()
}

/// The one line of `fixtures/s7/stop/record-version.cases` before and after: the start of a
/// header of version 1 and of version 3.
fn record_version_cases() -> (&'static str, &'static str) {
    let mut cases = RECORD_VERSION_CASES.lines();
    let (Some("hbs-record-version 1"), Some(then), Some(now), None) =
        (cases.next(), cases.next(), cases.next(), cases.next())
    else {
        panic!("record-version.cases: its shape");
    };
    (then, now)
}

/// A record of version 3 a lost port cut and the record of version 1 it widens.
struct Widened {
    id: &'static str,
    text: &'static str,
    typed: fn() -> Vec<Event>,
    result: fn() -> RunResult,
    older: &'static str,
    older_result: fn() -> RunResult,
    exit: ExitCode,
}

fn records() -> [Widened; 2] {
    [
        Widened {
            id: "sim_lost",
            text: TEXT_RUN_SIM_LOST_CUT,
            typed: events_sim_lost_cut,
            result: result_sim_lost_cut,
            older: TEXT_RUN_SIM_LOST,
            older_result: result_sim_lost,
            exit: exit_sim_lost(),
        },
        Widened {
            id: "stream_faults",
            text: TEXT_RUN_STREAM_FAULTS_CUT,
            typed: events_stream_faults_cut,
            result: result_stream_faults_cut,
            older: TEXT_RUN_STREAM_FAULTS,
            older_result: result_stream_faults,
            exit: exit_stream_faults(),
        },
    ]
}

/// Each hand record of version 3 is its typed form line for line, every line written back to
/// its bytes, and folds to its hand result with the exit code of the record it widens. The cut
/// lines hold nothing but their place, mode and reason, and stand right after the fault. Catches:
/// a codec that cannot carry `port_lost` as the reason of a judging line, a fold that refuses the
/// line after a lost port in version 3, and a cut line that counts or changes a verdict.
#[test]
fn the_records_a_lost_port_cut_read_and_write_as_their_hand_bytes_and_fold() {
    for Widened {
        id,
        text,
        typed,
        result,
        exit,
        ..
    } in records()
    {
        let events = read(id, text, 3);
        assert_eq!(events, typed(), "{id}");
        let fault = events
            .iter()
            .position(|event| {
                matches!(&event.body, EventBody::Fault(fault)
                    if fault.kind == hbs_record::FaultKind::PortLost)
            })
            .unwrap_or_else(|| panic!("{id}: no lost port"));
        let cut: Vec<usize> = (0..events.len())
            .filter(
                |at| matches!(&events[*at].body, EventBody::Verdict(v) if v.verdict == PORT_LOST),
            )
            .collect();
        assert!(!cut.is_empty(), "{id}");
        assert_eq!(cut.first(), Some(&(fault + 1)), "{id}");
        let folded = fold(&events).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(folded, result(), "{id}");
        assert_eq!(exit_code(&folded), exit, "{id}");
    }
}

/// A record of version 3 a lost port cut is the record of version 1 it widens with the member
/// `record` 3 and the cut lines, nothing else: without them it is that record, and it folds as
/// that record does (a record of version 3 an engine before FX-PORT wrote). The older record, of
/// version 1, folds as it did, and the cut lines have no place in a record of version 1 or 2.
/// Catches: a hand record that differs from its older one in another line, a fold that reads the
/// records of versions 1 and 2 otherwise than before, and one that takes the cut lines there.
#[test]
fn a_record_a_lost_port_cut_is_its_older_record_with_the_cut_lines() {
    for Widened {
        id,
        text,
        older,
        older_result,
        exit,
        ..
    } in records()
    {
        let events = read(id, text, 3);
        let before = read(id, older, 1);
        assert_eq!(without_cut_lines(&events, 1), before, "{id}");
        assert_eq!(fold(&before), Ok(older_result()), "{id} of version 1");
        assert_eq!(exit_code(&older_result()), exit, "{id}");
        assert_eq!(
            fold(&without_cut_lines(&events, 3)),
            Ok(older_result()),
            "{id} of version 3 without the cut lines"
        );
        let first_cut = events
            .iter()
            .find(|event| matches!(&event.body, EventBody::Verdict(v) if v.verdict == PORT_LOST))
            .map(|event| event.n)
            .unwrap_or_else(|| panic!("{id}: no cut line"));
        for version in [1, 2] {
            let mut older_version = events.clone();
            if let EventBody::Header(header) = &mut older_version[0].body {
                header.record = version;
            }
            assert_eq!(
                fold(&older_version),
                Err(FoldError::Misplaced { n: first_cut }),
                "{id} of version {version}"
            );
        }
    }
}

/// `a_sim_lost` of version 3, the record `hbs run` writes for `sim_lost` (masked): the header of
/// the stage-2 re-issue `a_sim_lost` with its member `record` changed as
/// `fixtures/s7/stop/record-version.cases` says, then the lines of the stage-1 record of version 3
/// byte for byte. It folds to the same result. Catches a stage-2 reference whose lines drift from
/// the stage-1 one, or whose header changed more than its version.
#[test]
fn the_reissued_record_a_lost_port_cut_is_the_stage_one_lines_under_its_header() {
    let (then, now) = record_version_cases();
    let mut reissued = TEXT_RUN_A_SIM_LOST_CUT.lines();
    let mut older = A_SIM_LOST.lines();
    let (Some(header), Some(older_header)) = (reissued.next(), older.next()) else {
        panic!("a record without its header");
    };
    assert!(older_header.starts_with(then), "{older_header}");
    assert_eq!(header, older_header.replacen(then, now, 1));
    let stage_one: Vec<&str> = TEXT_RUN_SIM_LOST_CUT.lines().skip(1).collect();
    assert_eq!(reissued.collect::<Vec<_>>(), stage_one);
    assert!(TEXT_RUN_A_SIM_LOST_CUT.ends_with('\n') && !TEXT_RUN_A_SIM_LOST_CUT.contains('\r'));
    let events = read("a_sim_lost", TEXT_RUN_A_SIM_LOST_CUT, 3);
    assert_eq!(fold(&events), Ok(result_sim_lost_cut()));
}
