//! The level `never` and the level `watch never` (description document, 16.5 L1 and 16.7 T1 to
//! T3; the table of 5.3 for the end of a line), package S2-AN (G3 of the stage-2 check), on the
//! twins of `ecu_a`: `main` is on at 12 V from the start, and once `ign` is closed the board draws
//! 250 mA from 300 ms on. Every level of `supply@1` is polled every 100 ms.
//!
//! A level `never` fails at the first sample inside its window that meets its condition, with
//! that sample's instant as its evidence; at the end of its window it is the `always` of the
//! negated condition: a pass with a complete coverage and two samples or more, else inconclusive
//! (observation gap before too few samples). A level `watch never` is the same over [arming,
//! disarming]: a violation stops the body at once, a clean disarming passes, a gap is
//! inconclusive.

use hbs_engine::{CallCause, CallParts, CallReply, Input};
use hbs_record::{EventBody, Mode};
use hbs_schema::{Nanos, Origin, TimeInterval, TimeSpan, Value, Verdict};

use super::{Case, MS, assert_lines, between};
use crate::harness::{Hooked, observed};

/// A test of `ecu_a` with `main` on in its setup; its body closes `ign` (no window under it)
/// and then runs `window`, a window at block position counted from 0, and the check
/// `expect main.output == on`; its teardown makes both roles safe.
fn closed(window: &str) -> String {
    format!(
        "uses supply main\nuses relay ign\n\ntest Never\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n  ign.close\n{window}  expect main.output == on\n  teardown\n    ign.open\n    main.off\n"
    )
}

/// The lines from the action that closes `ign` to the teardown's first action.
fn body(lines: &[String]) -> Vec<String> {
    between(lines, "action ign.close", "action ign.open")
}

fn expect(lines: &[String], expected: &[String]) {
    let expected: Vec<&str> = expected.iter().map(String::as_str).collect();
    assert_lines(lines, &expected);
}

fn reads(member: &str, value: &str, instants: &[u64]) -> Vec<String> {
    instants
        .iter()
        .map(|at| format!("read main.{member} window @{at} {member}={value} done"))
        .collect()
}

/// The one verdict line of `mode` of a run.
fn verdict_of(lines: &[EventBody], mode: Mode) -> hbs_record::VerdictEvent {
    let found: Vec<&hbs_record::VerdictEvent> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) if verdict.mode == mode => Some(verdict),
            _ => None,
        })
        .collect();
    let [verdict] = found.as_slice() else {
        panic!("{} verdict lines of {mode:?}: {lines:#?}", found.len());
    };
    (*verdict).clone()
}

fn instant(ms: u64) -> TimeInterval {
    TimeInterval {
        earliest: Some(Nanos(ms * MS)),
        latest: Nanos(ms * MS),
    }
}

fn span(from: u64, to: u64) -> TimeSpan {
    TimeSpan {
        start: Nanos(from * MS),
        end: Nanos(to * MS),
    }
}

/// A sample inside the window that meets the condition fails the line there: the board draws
/// 250 mA from 300 ms, so `never main.current > 0.1 A` fails at its fourth sample, with that
/// sample as its evidence ([300, 300] ms), its value and origin, in the window [0, 1000] ms; the
/// body stops there (the check after it is not evaluated, the earlier failure) and the teardown
/// runs at 300 ms. Catches: a `never` that does not fail on a meeting sample (it would run to
/// 1 s and pass), a fail judged at the end of the window, another sample as the evidence.
#[test]
fn a_level_never_fails_at_the_first_sample_that_meets_it() {
    let text = closed("  within 1 s\n    never main.current > 0.1 A\n");
    let run = Case::ecu(&[&text]).run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    expected.extend(reads("current", "0 A", &[0, 100, 200]));
    expected.extend(reads("current", "0.25 A", &[300]));
    expected.push("verdict never file/test:1 fail [0,1000] 0.25 A samples=4".to_owned());
    expected.push("verdict expect file/test:1 not_evaluated:earlier_failure samples=0".to_owned());
    expected.push("action ign.open file/test:1/teardown done @300".to_owned());
    expect(&body(&lines), &expected);
    let never = verdict_of(&run.lines, Mode::Never);
    assert_eq!(never.evidence, Some(instant(300)));
    assert_eq!(never.window, Some(span(0, 1000)));
    assert_eq!(never.origin, Some(Origin::Measured));
    assert_eq!(never.gap, Some(100 * MS));
    assert!(
        lines.contains(&"leave test file/test:1 stopped_on_fail @300".to_owned()),
        "{lines:#?}"
    );
}

/// A window whose samples all miss the condition, with a complete coverage and six samples,
/// passes at its end (the `always` rule): the value of the last sample, the lowest origin, the
/// first ask to the last answer as the evidence. Catches: a `never` that fails on a sample that
/// does not meet it (at 0 ms), one judged before the end of its window.
#[test]
fn a_level_never_whose_samples_all_miss_passes_at_the_end_of_its_window() {
    let text = closed("  within 500 ms\n    never main.voltage > 13 V\n");
    let run = Case::ecu(&[&text]).run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    expected.extend(reads("voltage", "12 V", &[0, 100, 200, 300, 400, 500]));
    expected.push("verdict never file/test:1 pass [0,500] 12 V samples=6".to_owned());
    expected.push("read main.output line @500 output=on done".to_owned());
    expected.push("verdict expect file/test:1 pass on samples=1".to_owned());
    expected.push("action ign.open file/test:1/teardown done @500".to_owned());
    expect(&body(&lines), &expected);
    let never = verdict_of(&run.lines, Mode::Never);
    assert_eq!(
        never.evidence,
        Some(TimeInterval {
            earliest: Some(Nanos(0)),
            latest: Nanos(500 * MS),
        })
    );
    assert_eq!(never.origin, Some(Origin::Measured));
    assert_eq!(never.verdict, Verdict::Pass);
}

/// A window of length 0 has one sample instant: the coverage is complete, and one sample that
/// misses the condition is no pass (too few samples, the `always` rule). Catches: a `never`
/// judged at its end by the rule of `expect` (a complete coverage alone).
#[test]
fn a_level_never_of_one_sample_is_inconclusive() {
    let text = closed("  within 0 s\n    never main.voltage > 13 V\n");
    let lines = Case::ecu(&[&text]).lines();
    let mut expected = vec!["action ign.close file/test:1 done @0".to_owned()];
    expected.extend(reads("voltage", "12 V", &[0]));
    expected
        .push("verdict never file/test:1 inconclusive:too_few_samples [0,0] samples=1".to_owned());
    expected.push("read main.output line @0 output=on done".to_owned());
    expected.push("verdict expect file/test:1 pass on samples=1".to_owned());
    expected.push("action ign.open file/test:1/teardown done @0".to_owned());
    expect(&body(&lines), &expected);
}

/// The read of `main.voltage` asked at `at` ms answers at `until` ms.
fn voltage_late(at: u64, until: u64) -> impl FnMut(&CallParts, Nanos) -> Hooked {
    move |call, now| {
        if call.member.as_str() == "voltage" && now == Nanos(at * MS) {
            Hooked::Late(until * MS)
        } else {
            Hooked::Twin
        }
    }
}

/// The sample of 100 ms answers at 250 ms, so the next is asked 150 ms after it, later than the
/// poll period: the coverage is not complete, and the line is inconclusive (observation gap) at
/// its end though no sample met the condition. Catches: a `never` that passes over a gap.
#[test]
fn a_level_never_with_a_gap_is_inconclusive() {
    let text = closed("  within 500 ms\n    never main.voltage > 13 V\n");
    let run = Case::ecu(&[&text]).hook(voltage_late(100, 250)).run();
    let never = verdict_of(&run.lines, Mode::Never);
    let line = super::describe(&EventBody::Verdict(never.clone()));
    assert_eq!(
        line,
        "verdict never file/test:1 inconclusive:observation_gap [0,500] samples=6"
    );
    assert_eq!(never.gap, Some(150 * MS));
}

const WATCHED: &str = "\
uses supply main

test Watched
  watch never main.output == off
  setup
    main.set voltage=12V limit=2A
    main.on
BODY  teardown
    main.off
";

/// `watch never`, a clean end (T1, T3): the watch samples at arming and every poll period, a
/// wait is cut at its instants, and one closing sample at disarming (before the teardown) ends
/// its window: a pass with four samples, never meeting the condition. Catches: a watch never
/// that fails on a sample that does not meet it, one judged after the teardown.
#[test]
fn a_level_watch_never_that_holds_passes_when_it_is_disarmed() {
    let text = WATCHED.replace("BODY", "  wait 250 ms\n");
    let lines = Case::ecu(&[&text]).lines();
    let part = between(&lines, "action main.on", "leave test");
    assert_lines(
        &part,
        &[
            "action main.on file/test:1/setup done @0",
            "read main.output watch @0 output=on done",
            "read main.output watch @100 output=on done",
            "read main.output watch @200 output=on done",
            "wait file/test:1 [0,250] late=0",
            "read main.output watch @250 output=on done",
            "verdict watch_never file/test:1 pass [0,250] on samples=4",
            "action main.off file/test:1/teardown done @250",
            "leave test file/test:1 ran_to_end @250",
        ],
    );
}

/// `watch never`, a violation in a wait (T2): the body turns `main` off, the watch's sample of
/// 100 ms meets `== off` and fails there with that sample as its evidence; the wait writes no
/// line, the body stops (the check after it not evaluated, the earlier failure), the teardown
/// runs and the test leaves `stopped_on_watch`, under `on fail continue` too. Catches: a watch
/// never that does not fail on a meeting sample, a violation that waits for the wait, a body
/// that goes on, `continue` honoured for a watch.
#[test]
fn a_level_watch_never_violated_in_a_wait_stops_the_body() {
    for head in ["", "  on fail continue\n"] {
        let text = WATCHED
            .replace(
                "BODY",
                "  main.off\n  wait 1 s\n  expect main.output == off\n",
            )
            .replace("  watch never", &format!("{head}  watch never"));
        let run = Case::ecu(&[&text]).run();
        let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
        let part = between(&lines, "read main.output watch @0", "leave test");
        assert_lines(
            &part,
            &[
                "read main.output watch @0 output=on done",
                "action main.off file/test:1 done @0",
                "read main.output watch @100 output=off done",
                "verdict watch_never file/test:1 fail [0,100] off samples=2",
                "verdict expect file/test:1 not_evaluated:earlier_failure samples=0",
                "action main.off file/test:1/teardown done @100",
                "leave test file/test:1 stopped_on_watch @100",
            ],
        );
        let watch = verdict_of(&run.lines, Mode::WatchNever);
        assert_eq!(watch.evidence, Some(instant(100)), "{head:?}");
        assert_eq!(
            watch.value,
            Some(Value::Word(hbs_schema::fixtures::name("off")).into()),
            "{head:?}"
        );
    }
}

/// `watch never` with a gap (T3): the watch's sample of 100 ms answers at 250 ms, so the next
/// is asked later than the poll period after it; at disarming the coverage is not complete and
/// the watch is inconclusive (observation gap), not a pass. Catches: a watch never that passes
/// over a gap.
#[test]
fn a_level_watch_never_with_a_gap_is_inconclusive_when_disarmed() {
    let text = WATCHED.replace("BODY", "  wait 300 ms\n");
    let late = |call: &CallParts, now: Nanos| {
        if call.member.as_str() == "output" && now == Nanos(100 * MS) {
            Hooked::Late(250 * MS)
        } else {
            Hooked::Twin
        }
    };
    let lines = Case::ecu(&[&text]).hook(late).lines();
    assert!(
        lines.contains(
            &"verdict watch_never file/test:1 inconclusive:observation_gap [0,300] samples=4"
                .to_owned()
        ),
        "{lines:#?}"
    );
}

/// `watch never` disarmed at its arming instant (T3, "표본 둘 이상"): the body reads at 0 ms and
/// nothing moves the clock, so the watch has one sample, at arming, and is inconclusive (too few
/// samples), not a pass. Catches: a watch never judged at disarming by its coverage alone.
#[test]
fn a_level_watch_never_of_one_sample_is_inconclusive() {
    let text = WATCHED.replace("BODY", "  expect main.output == on\n");
    let lines = Case::ecu(&[&text]).lines();
    assert!(
        lines.contains(
            &"verdict watch_never file/test:1 inconclusive:too_few_samples [0,0] samples=1"
                .to_owned()
        ),
        "{lines:#?}"
    );
}

/// The answer of the window read of `main.current` at `at` ms is `tenths` tenths of an ampere
/// instead of the twin's.
fn current_at(at: u64, tenths: i128) -> impl FnMut(&CallParts, Nanos) -> Hooked {
    move |call, now| {
        if call.member.as_str() == "current"
            && call.cause == CallCause::Window
            && now == Nanos(at * MS)
        {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![observed(
                        "current",
                        Value::Quantity(hbs_schema::fixtures::amps(tenths, 1)),
                        Origin::Measured,
                        now,
                    )],
                },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    }
}

/// The first meeting sample decides, wherever it stands in the window: a current of 200 mA at
/// 100 ms, before the board draws, fails the `never` there (evidence [100, 100] ms, two
/// samples). Catches: a `never` that waits for a later sample or for the end to fail.
#[test]
fn a_level_never_fails_at_an_early_meeting_sample() {
    let text = closed("  within 1 s\n    never main.current > 0.1 A\n");
    let run = Case::ecu(&[&text]).hook(current_at(100, 2)).run();
    let never = verdict_of(&run.lines, Mode::Never);
    assert_eq!(
        super::describe(&EventBody::Verdict(never.clone())),
        "verdict never file/test:1 fail [0,1000] 0.2 A samples=2"
    );
    assert_eq!(never.evidence, Some(instant(100)));
}
