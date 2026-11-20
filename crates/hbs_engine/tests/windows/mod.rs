//! Windows (description document, section 5.3): the process-free cases `weak_origin`,
//! `observation_gap`, `edge_straddle` and `too_few_samples`, the late visit of a sample instant
//! the clock has passed, and lines of two poll periods in one window.

use hbs_bench::fixtures::{dut_board_a, sim_board_a};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::{registry_std, supply_v1};
use hbs_engine::{CallCause, CallParts, CallReply, Input};
use hbs_record::{EventBody, Flow, Mode, ReadCause, VerdictEvent};
use hbs_schema::{InconclusiveReason, Nanos, Origin, TimeSpan, UnitTable, Verdict};

use crate::harness::{Asked, Hooked, Ran, Twin, drive, engine, observed, started};
use crate::lines::{
    In, Judged, P, SECOND, a, at, flows, interval, runnable_of, span, tests_of, verdict, verdicts,
    word,
};

/// Runs `text` with `registry` against `board_a` and its model on the twin, with `hook`.
fn run(
    text: &str,
    registry: &Registry,
    hook: impl FnMut(&CallParts, Nanos) -> Hooked + 'static,
) -> Ran {
    let dut = dut_board_a();
    let plan = runnable_of(text, registry, &dut);
    let mut engine = engine(plan, registry, &dut);
    let model = sim_board_a();
    let mut twin = Twin::new(registry, &dut, Some(&model)).on_call(hook);
    drive(&mut engine, started(&["main"]), &mut twin)
}

fn the(line: EventBody) -> VerdictEvent {
    match line {
        EventBody::Verdict(verdict) => verdict,
        other => panic!("not a verdict line: {other:?}"),
    }
}

fn inconclusive(reason: InconclusiveReason) -> Verdict {
    Verdict::Inconclusive(reason)
}

const WEAK: &str = "\
uses supply main

test Weak sample
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      expect main.output == on
  expect main.output == on
";

/// `weak_origin`: a sample whose origin is `commanded_unconfirmed` makes its line inconclusive
/// at once, in a window and outside one; the line names the origin and no value. The test is
/// inconclusive.
#[test]
fn weak_origin_is_inconclusive_at_once() {
    let ran = run(WEAK, &registry_std(), |call, now| {
        if call.member.as_str() != "output" {
            return Hooked::Twin;
        }
        Hooked::Instead(Input::Reply {
            serial: call.serial,
            reply: CallReply::Done {
                values: vec![observed(
                    "output",
                    word("on"),
                    Origin::CommandedUnconfirmed,
                    now,
                )],
            },
            at: TimeSpan {
                start: now,
                end: now,
            },
        })
    });
    let weak = inconclusive(InconclusiveReason::WeakOrigin);
    let in_window = the(verdict(
        at(8, In::Body(1)),
        Mode::Expect,
        Judged {
            window: Some(span(0, SECOND)),
            evidence: Some(interval(0, 0)),
            value: None,
            origin: Some(Origin::CommandedUnconfirmed),
            samples: 1,
            gap: Some(0),
            verdict: weak,
        },
    ));
    let outside = the(verdict(
        at(9, In::Body(1)),
        Mode::Expect,
        Judged {
            window: None,
            evidence: Some(interval(0, 0)),
            value: None,
            origin: Some(Origin::CommandedUnconfirmed),
            samples: 1,
            gap: None,
            verdict: weak,
        },
    ));
    assert_eq!(verdicts(&ran.lines), [&in_window, &outside]);
    assert_eq!(flows(&ran.lines), [Flow::RanToEnd]);
    assert_eq!(tests_of(&ran.lines), [(weak, false, false)]);
}

const LATE_ON: &str = "\
uses supply main

test Late answer
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      always main.voltage in 11 V .. 13 V
";

/// `observation_gap`: the `on` answers 250 ms after it was sent. The window runs from the send
/// instant to the answer plus its length; the first sample comes 250 ms after the send, longer
/// than the poll period, so the `always` cannot pass: inconclusive (observation gap).
#[test]
fn observation_gap_when_the_first_sample_is_late() {
    let late = 250_000_000;
    let ran = run(LATE_ON, &registry_std(), move |call, _| {
        if call.member.as_str() == "on" {
            Hooked::Late(late)
        } else {
            Hooked::Twin
        }
    });
    let expected = the(verdict(
        at(8, In::Body(1)),
        Mode::Always,
        Judged {
            window: Some(span(0, late + SECOND)),
            evidence: Some(interval(late, late + SECOND)),
            value: None,
            origin: None,
            samples: 11,
            gap: Some(late),
            verdict: inconclusive(InconclusiveReason::ObservationGap),
        },
    ));
    assert_eq!(verdicts(&ran.lines), [&expected]);
    let on = crate::lines::actions(&ran.lines)[1];
    assert_eq!(on.t, Some(span(0, late)));
    assert_eq!(
        tests_of(&ran.lines),
        [(
            inconclusive(InconclusiveReason::ObservationGap),
            false,
            false
        )]
    );
}

const EDGE: &str = "\
uses supply main

test Edge
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      expect main.current in 0.4 A .. 0.6 A
";

/// `edge_straddle`: the last sample is asked at the end of the window and answered after it;
/// it is the only one that meets the `expect`. It lies across the end: inconclusive.
#[test]
fn edge_straddle_when_the_only_match_lies_across_the_end() {
    let after = SECOND + 50_000_000;
    let ran = run(EDGE, &registry_std(), move |call, now| {
        if call.member.as_str() == "current"
            && call.cause == CallCause::Window
            && now == Nanos(SECOND)
        {
            return Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![observed("current", a(5, 1), Origin::Measured, now)],
                },
                at: TimeSpan {
                    start: now,
                    end: Nanos(after),
                },
            });
        }
        Hooked::Twin
    });
    let expected = the(verdict(
        at(8, In::Body(1)),
        Mode::Expect,
        Judged {
            window: Some(span(0, SECOND)),
            evidence: Some(interval(0, after)),
            value: None,
            origin: None,
            samples: 11,
            gap: Some(P),
            verdict: inconclusive(InconclusiveReason::EdgeStraddle),
        },
    ));
    assert_eq!(verdicts(&ran.lines), [&expected]);
}

const ZERO_WINDOW: &str = "\
uses supply main

test Zero window
  setup
    main.set voltage=12V limit=2A
  main.on
    within 0 s
      always main.voltage in 11 V .. 13 V
";

/// `too_few_samples`: a window of length 0 has one sample instant; its coverage is complete
/// and one sample cannot show that something always held.
#[test]
fn too_few_samples_in_a_window_of_length_zero() {
    let ran = run(ZERO_WINDOW, &registry_std(), |_, _| Hooked::Twin);
    let expected = the(verdict(
        at(8, In::Body(1)),
        Mode::Always,
        Judged {
            window: Some(span(0, 0)),
            evidence: Some(interval(0, 0)),
            value: None,
            origin: None,
            samples: 1,
            gap: Some(0),
            verdict: inconclusive(InconclusiveReason::TooFewSamples),
        },
    ));
    assert_eq!(verdicts(&ran.lines), [&expected]);
}

const EXPECT_CURRENT: &str = "\
uses supply main

test Slow sample
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      expect main.current in 0.1 A .. 0.5 A
";

/// A sample instant the clock has passed is not skipped: it is visited late, without a wait.
/// The first sample answers at 150 ms, so the instant 100 ms is read at once at 150 ms, then the
/// engine waits for 200 ms. The gap is the longest distance between asks.
#[test]
fn a_passed_sample_instant_is_visited_late() {
    let ran = run(EXPECT_CURRENT, &registry_std(), |call, now| {
        if call.member.as_str() == "current" && now == Nanos(0) {
            Hooked::Late(150_000_000)
        } else {
            Hooked::Twin
        }
    });
    let asks: Vec<u64> = window_reads(&ran).iter().map(|(_, ask)| *ask).collect();
    assert_eq!(asks, [0, 150_000_000, 2 * P, 3 * P]);
    let waits: Vec<&Asked> = ran
        .asked
        .iter()
        .filter(|asked| matches!(asked, Asked::Wait(_)))
        .collect();
    assert_eq!(
        waits,
        [&Asked::Wait(Nanos(2 * P)), &Asked::Wait(Nanos(3 * P))]
    );
    let expected = the(verdict(
        at(8, In::Body(1)),
        Mode::Expect,
        Judged {
            window: Some(span(0, SECOND)),
            evidence: Some(interval(3 * P, 3 * P)),
            value: Some(a(25, 2)),
            origin: Some(Origin::Measured),
            samples: 4,
            gap: Some(150_000_000),
            verdict: Verdict::Pass,
        },
    ));
    assert_eq!(verdicts(&ran.lines), [&expected]);
}

/// The window reads of a run: the reading and the instant it was asked.
fn window_reads(ran: &Ran) -> Vec<(String, u64)> {
    ran.lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Read(read) if read.cause == ReadCause::Window => {
                let ask = read.t.map(|t| t.start.0);
                Some((read.reading.as_str().to_owned(), ask.unwrap_or(u64::MAX)))
            }
            _ => None,
        })
        .collect()
}

const TWO_LINES: &str = "\
uses supply main

test Two periods
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      always main.current in 0 A .. 1 A
      always main.voltage in 11 V .. 13 V
";

/// Each line is sampled at its own poll period; the instants of all open lines are visited in
/// time order, and the lines of one instant in line order.
#[test]
fn each_line_is_sampled_at_its_own_period() {
    let mut kind = supply_v1();
    for reading in &mut kind.readings {
        if reading.name.as_str() == "voltage" {
            reading.poll_period = Some(Nanos(3 * P));
        }
    }
    let registry = Registry::new(vec![kind], UnitTable::product()).unwrap();
    let ran = run(TWO_LINES, &registry, |_, _| Hooked::Twin);
    let mut expected = Vec::new();
    for k in 0..=10 {
        expected.push(("current".to_owned(), k * P));
        if [0, 3, 6, 9, 10].contains(&k) {
            expected.push(("voltage".to_owned(), k * P));
        }
    }
    assert_eq!(window_reads(&ran), expected);
    let judged: Vec<(u32, Option<u64>, Verdict)> = verdicts(&ran.lines)
        .iter()
        .map(|line| (line.samples, line.gap, line.verdict))
        .collect();
    assert_eq!(
        judged,
        [
            (11, Some(P), Verdict::Pass),
            (5, Some(3 * P), Verdict::Pass)
        ]
    );
}
