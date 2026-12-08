//! Record version 5, package ENG-LATE's share (`hbs_record.md` "기록 판 5", the late results of
//! the ladder; `hbs_wire.md` "P2-C"): the four `connection` lines of `fixtures/s11/record5/
//! v5.lines` whose actions are the ladder's late results, read and written back to their hand
//! bytes. No codec made these bytes.

use hbs_record::{ConnectionAction, ConnectionEvent, Event, EventBody};
use hbs_schema::{ClockName, Detail, Nanos, Source, UnitTable};
use hbs_wire::record::{decode_line, encode_line};

const V5: &str = include_str!("../../../../fixtures/s11/record5/v5.lines");

fn line_of(action: &str) -> &'static str {
    let mark = format!("\"action\":\"{action}\"");
    V5.lines()
        .find(|line| line.contains(&mark))
        .unwrap_or_else(|| panic!("no line {action} in v5.lines"))
}

fn detail(kind: &str, text: &str) -> Option<Detail> {
    Some(Detail {
        kind: kind.to_owned(),
        text: Some(text.to_owned()),
    })
}

/// Each late action reads to its label with its instant, its engine clock and the cause the host
/// gave (none for the done ones), and writes back to the hand bytes: `action` in its place,
/// `detail` after `clock` only when there is one. The slips: a late action read as the on-time
/// one (`restarted_late` as `restarted`), a cause dropped, a detail written for a done result.
#[test]
fn the_late_results_of_the_ladder_read_and_write_as_their_hand_bytes() {
    for (n, action, at, cause) in [
        (
            11,
            ConnectionAction::RestartFailedLate,
            6_000_000_000,
            detail("restart_failed", "example open deadline"),
        ),
        (12, ConnectionAction::RestartedLate, 6_000_000_000, None),
        (13, ConnectionAction::EndedLate, 6_100_000_000, None),
        (
            14,
            ConnectionAction::EndFailedLate,
            6_100_000_000,
            detail("transport", "example termination deadline"),
        ),
    ] {
        let line = line_of(action.as_str());
        let read = decode_line(line, &UnitTable::product()).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(read.unknown_fields.is_empty(), "{line}");
        let expected = Event {
            n,
            source: Source::Bench,
            body: EventBody::Connection(ConnectionEvent {
                connection: "psu1".to_owned(),
                action,
                at: Nanos(at),
                clock: ClockName::Engine,
                detail: cause,
            }),
            redacted: None,
        };
        assert_eq!(read.value, expected, "{line}");
        assert_eq!(
            encode_line(&expected, &UnitTable::product()).unwrap_or_else(|e| panic!("{e:?}")),
            line
        );
    }
}
