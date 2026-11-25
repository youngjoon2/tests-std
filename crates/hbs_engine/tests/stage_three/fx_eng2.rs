//! Package FX-ENG2 in a rehearsal session (FR judgment 96, D-2 and D-3): the engine clock of a
//! bench, the arming of a bench, and a twin host whose reads take time and whose waits can be
//! answered late. The same judging as on a simulated run (`stage_two::fx_eng2`), on the times a
//! bench gives. Each test names the old behaviour it catches.

use hbs_engine::{CallParts, Input};
use hbs_record::EventBody;
use hbs_schema::{ClockName, Nanos};

use super::fx_eng1::Drive;
use crate::harness::Hooked;
use crate::stage_two::{MS, describe};

/// The verdict lines of a run, written short; each names the engine clock.
fn verdicts(lines: &[EventBody]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => {
                if verdict.clock.is_some() {
                    assert_eq!(verdict.clock, Some(ClockName::Engine), "{verdict:?}");
                }
                Some(describe(line))
            }
            _ => None,
        })
        .collect()
}

/// A read of `output` that takes 5 ms.
fn slow_reads(call: &CallParts, now: Nanos) -> Hooked {
    if call.member.as_str() == "output" {
        Hooked::Late(now.0 + 5 * MS)
    } else {
        Hooked::Twin
    }
}

const WINDOW: &str = "\
uses supply main

test Rehearsal window
  setup
    main.set voltage=12V limit=2A
  main.on
    within 300 ms
      always main.output == on
      expect main.output == off
";

/// FR-FNA-5 (a), judgment D-2, in a rehearsal: every read takes 5 ms, so the sample of `je` is
/// asked at `je` and answered after it. It is no evidence and it shows that the time passed the
/// end: the `always` passes on its samples inside, the `expect` that never held fails. The old
/// engine counted the sample across the end against the pass (판정 불가(가장자리에 걸침)), so no
/// `always` of a bench could pass.
///
/// FX-BENCH (`hbs_engine.md` 5.3.2): on the engine clock each sample is due three quarters of a
/// period after the one before was asked, so the samples are asked at 0, 75, 150, 225 (inside)
/// and 300 (across the end). The expectation was three samples inside, at 0, 100 and 200.
#[test]
fn a_rehearsal_window_passes_an_always_and_fails_an_expect() {
    let (drive, started) = Drive::rehearsal_with(WINDOW, |port| port.on_call(slow_reads));
    let driven = drive.run(started);
    assert_eq!(
        verdicts(&driven.lines),
        [
            "verdict always file/test:1 pass [0,300] on samples=4",
            "verdict expect file/test:1 fail [0,300] on samples=5",
        ]
    );
}

const WAIT: &str = "\
uses supply main

test Rehearsal wait
  main.set voltage=12V limit=2A
  wait until main.output == on timeout 300 ms
  expect main.output == on
";

/// FR-FNA-5 (a), judgment D-2, in a rehearsal: the host answers every wait 30 ms late, so no
/// sample comes within a poll period of the one before. The timeout of the `wait until` is a fail
/// all the same, and it stops the body. The old engine judged it `판정 불가(관측 공백)` and ran
/// the next line as if the condition held.
#[test]
fn a_rehearsal_wait_until_times_out_as_a_fail() {
    let (drive, started) = Drive::rehearsal_with(WAIT, |port| {
        port.on_call(slow_reads).on_wait(|at, _| {
            Some(Input::TimeReached {
                now: Nanos(at.0 + 30 * MS),
            })
        })
    });
    let driven = drive.run(started);
    let found = verdicts(&driven.lines);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found[0].starts_with("verdict wait_until file/test:1 fail [0,300] off"),
        "{found:#?}"
    );
    assert_eq!(
        found[1],
        "verdict expect file/test:1 not_evaluated:earlier_failure samples=0"
    );
}

const WEAK: &str = "\
uses supply main

test Rehearsal weak
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      expect main.output == on
";

/// FR-FNA-10, judgment D-3, in a rehearsal: the first sample of the window is `unknown`, which
/// `output` declares "not known"; the next one holds and passes the line. The old engine ended
/// the line on the first sample: 판정 불가(약한 근거).
#[test]
fn a_rehearsal_weak_sample_does_not_end_an_expect() {
    let mut first = true;
    let (drive, started) = Drive::rehearsal_with(WEAK, move |port| {
        port.on_call(move |call: &CallParts, now: Nanos| {
            if call.member.as_str() != "output" || call.cause != hbs_engine::CallCause::Window {
                return Hooked::Twin;
            }
            if !std::mem::take(&mut first) {
                return Hooked::Twin;
            }
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: hbs_engine::CallReply::Done {
                    values: vec![crate::harness::observed(
                        "output",
                        hbs_schema::Value::Word(hbs_schema::fixtures::name("unknown")),
                        hbs_schema::Origin::SetpointReadback,
                        now,
                    )],
                },
                at: hbs_schema::TimeSpan {
                    start: now,
                    end: now,
                },
            })
        })
    });
    let driven = drive.run(started);
    assert_eq!(
        verdicts(&driven.lines),
        ["verdict expect file/test:1 pass [0,1000] on samples=2"]
    );
}
