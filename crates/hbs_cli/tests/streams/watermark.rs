//! The named limit 3 of bundle B through the real `hbs.exe` (`hbs_cli.md` 21.3 item 5, 21.7;
//! `hbs_record.md` 19.2, 19.3 item 2, 19.4 item 4; package S2-AN, G9 of the stage-2 check):
//! `stream_faults` against the replay peer, with the one message of `bus.frame` (the third
//! step's, `u2`, under the request `bus.send`) holding a member this version does not know at
//! message level and a watermark of 9 s, past the end of every window of the run. The script is
//! the reference transcript with values of that line changed and the unknown member added at
//! the end of its `params`; nothing else changes, so the host writes the transcript's lines.
//!
//! Two forms of the message: the watermark on a clock no version knows (`sundial`), and on the
//! clock the reference gives it (`adapter`). Either way the host hands the engine no watermark
//! of it, only its raw form, and every item raw (a message with an unknown member is understood
//! in nothing). What holds:
//!
//! - The record is the reference's but for that `event` line, whose watermark is `through_raw`
//!   [9 s, the clock as received] in place of `through`: the same items, the same instant.
//! - The watermark is not counted: the line that observes `bus.frame` (the `expect` of the third
//!   step, window [2 s, 3 s]) stays inconclusive (observation gap) and shows the watermark the
//!   run clock reached, 3 s, not 9 s. So it does not pass on it either.
//! - Contract 53 keeps the message-level unknown member's name and raw value in the record.
//! - The exit code, the result lines and the `hbs:` lines are the reference's, and the peer
//!   received the transcript's lines.
//!
//! The slips these catch: a raw watermark counted by the engine (the verdict would show 9 s), a
//! message-level unknown member that leaves the watermark understood (the form on `adapter`
//! would be recorded as `through`), a raw watermark not recorded or recorded with another clock
//! text, an unknown member lost before the record.

use hbs_record::{EventBody, LineThrough, StreamRef};
use hbs_schema::{Nanos, UnitTable, Verdict};
use hbs_wire::record::{decode_line, encode_line};

use super::{STREAM_FAULTS, STREAM_FAULTS_RUN, host_lines, journal, run_reference, sent};
use crate::scenarios::lines_of as fold_lines;
use crate::support::{Simulator, record_lines, result_lines, supervised};

/// The name and the value of the member no version of the bundle knows. A made-up value.
const UNKNOWN_NAME: &str = "vendor_hint";
const UNKNOWN_VALUE: &str = "EXAMPLE0001";

/// The watermark the message carries in place of the reference's 3 s: 9 s, in ns.
const LATE: u64 = 9_000_000_000;

/// The line of the reference session that sends `bus.frame`'s one message: `< ` and its JSON.
fn frame_message() -> &'static str {
    let found: Vec<&str> = STREAM_FAULTS
        .lines()
        .filter(|line| {
            line.starts_with("< ") && line.contains("\"device.event\"") && line.contains("\"u2\"")
        })
        .collect();
    let [line] = found.as_slice() else {
        panic!("the messages of u2: {found:?}");
    };
    line
}

/// `line` with `from` replaced by `to`; `from` stands in it once. The member names are
/// `hbs_wire`'s (design 11 rule 5): only values change here.
fn changed(line: &str, from: &str, to: &str) -> String {
    assert_eq!(line.matches(from).count(), 1, "{from} in {line}");
    line.replacen(from, to, 1)
}

/// The script: the reference transcript with the message of `bus.frame` carrying the watermark
/// [`LATE`] on `clock` and the unknown member at the end of its `params`.
fn script(clock: &str) -> String {
    let message = frame_message();
    let late = changed(message, "3000000000", &LATE.to_string());
    let late = changed(&late, "\"adapter\"", &format!("\"{clock}\""));
    let Some(open) = late.strip_suffix("}}") else {
        panic!("the message does not end its params and itself: {late}");
    };
    let foreign = format!("{open},\"{UNKNOWN_NAME}\":\"{UNKNOWN_VALUE}\"}}}}");
    let script = changed(STREAM_FAULTS, message, &foreign);
    assert!(script.contains(UNKNOWN_VALUE));
    script
}

/// The reference record's lines, the `event` line of the message changed to the raw watermark
/// [`LATE`] on `clock`, written by `hbs_wire` (the record's spelling is its own).
fn expected_record(clock: &str) -> Vec<String> {
    let units = UnitTable::product();
    let mut changed_lines = 0;
    let lines: Vec<String> = STREAM_FAULTS_RUN
        .record
        .lines()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                return line.to_owned();
            }
            let mut event = match decode_line(line, &units) {
                Ok(received) => received.value,
                Err(error) => panic!("reference line {}: {error:?}", index + 1),
            };
            let EventBody::Stream(stream) = &mut event.body else {
                return line.to_owned();
            };
            if stream.stream != StreamRef(2) {
                return line.to_owned();
            }
            assert_eq!(
                stream.through,
                Some(LineThrough::Understood {
                    ns: Nanos(3_000_000_000),
                    clock: hbs_schema::ClockName::Adapter,
                }),
                "the reference's watermark of the message"
            );
            stream.through = Some(LineThrough::Raw {
                ns: Nanos(LATE),
                clock: clock.to_owned(),
            });
            stream.unknown_fields = vec![hbs_record::UnknownMember {
                path: UNKNOWN_NAME.to_owned(),
                raw: format!("\"{UNKNOWN_VALUE}\""),
            }];
            changed_lines += 1;
            match encode_line(&event, &units) {
                Ok(text) => text,
                Err(error) => panic!("the changed line: {error:?}"),
            }
        })
        .collect();
    assert_eq!(changed_lines, 1, "one line of bus.frame's message");
    lines
}

/// One form of the message, run and held to the module's list.
fn run_with_the_late_raw_watermark(clock: &str) {
    let script = script(clock);
    let ran = run_reference(&STREAM_FAULTS_RUN, Simulator::Peer(&script), &|_| {});
    let id = format!("stream_faults with {clock}");
    assert_eq!(
        ran.code,
        Some((STREAM_FAULTS_RUN.exit)() as i64),
        "{id}: the reference's exit code\n{:?}",
        ran.stderr
    );
    let written = record_lines(&ran.folder);
    let expected = expected_record(clock);
    assert_eq!(written.len(), expected.len(), "{id}: lines of the record");
    assert_eq!(
        hbs_wire::record::mask_header(&written[0]).unwrap(),
        crate::support::archived_header(&expected[0]),
        "{id}: the header"
    );
    for (index, (line, reference)) in written.iter().zip(&expected).enumerate().skip(1) {
        assert_eq!(line, reference, "{id}: record line {}", index + 1);
    }
    let text = std::fs::read_to_string(ran.folder.join("run.jsonl")).unwrap();
    assert!(
        text.contains(UNKNOWN_NAME) && text.contains(UNKNOWN_VALUE),
        "{id}: the unknown member was lost before the record"
    );
    // The read record: the message's watermark is raw, every item raw; the line of `bus.frame`
    // is no pass and shows the run clock's 3 s.
    let events = hbs_run_store::read_run(&ran.folder).unwrap().events;
    let message = events.iter().find_map(|event| match &event.body {
        EventBody::Stream(stream) if stream.stream == StreamRef(2) => Some(stream),
        _ => None,
    });
    let Some(message) = message else {
        panic!("{id}: no event line of bus.frame");
    };
    assert_eq!(
        message.through,
        Some(LineThrough::Raw {
            ns: Nanos(LATE),
            clock: clock.to_owned(),
        }),
        "{id}"
    );
    assert!(
        message
            .items
            .iter()
            .all(|item| matches!(item, hbs_record::StreamItemLine::Raw(_))),
        "{id}: an item understood"
    );
    let frame_line = events.iter().find_map(|event| match &event.body {
        EventBody::Verdict(verdict) if verdict.step.line == 23 => Some(verdict),
        _ => None,
    });
    let Some(frame_line) = frame_line else {
        panic!("{id}: no verdict of the third step's expect");
    };
    assert_ne!(frame_line.verdict, Verdict::Pass, "{id}");
    assert_eq!(frame_line.through, Some(Nanos(3_000_000_000)), "{id}");
    let lines = fold_lines(&(STREAM_FAULTS_RUN.result)());
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    assert_eq!(
        ran.stdout,
        result_lines("ecu_a", &lines, &ran.folder),
        "{id}: stdout"
    );
    assert_eq!(
        host_lines(&ran.stderr),
        [
            "hbs: 시뮬레이터 log warn: u1: 1 message dropped",
            "hbs: 시뮬레이터와의 연결을 잃었다: 모르는 구독의 메시지: u3",
        ],
        "{id}: the hbs lines"
    );
    assert_eq!(
        journal(&ran.install),
        sent(&script),
        "{id}: what the host wrote"
    );
}

#[test]
fn a_message_level_unknown_member_and_an_unknown_clock_leave_the_watermark_raw_and_uncounted() {
    if supervised(
        "streams::watermark::a_message_level_unknown_member_and_an_unknown_clock_leave_the_watermark_raw_and_uncounted",
    ) {
        return;
    }
    run_with_the_late_raw_watermark("sundial");
}

#[test]
fn a_message_level_unknown_member_leaves_a_known_clock_s_watermark_raw_and_uncounted() {
    if supervised(
        "streams::watermark::a_message_level_unknown_member_leaves_a_known_clock_s_watermark_raw_and_uncounted",
    ) {
        return;
    }
    run_with_the_late_raw_watermark("adapter");
}
