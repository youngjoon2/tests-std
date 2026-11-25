//! Package FX-BENCH (FR judgment 96 on the FX-ENG2 request 5): where the host reaches a wait
//! late, a polled line asks its next sample early, by a quarter of its poll period (the engine's
//! `POLL_LEAD_DIVISOR`, `hbs_engine.md` 5.3.2). A rehearsal session is the replaying
//! host here: the engine clock and the arming of a bench, with a twin port whose waits are
//! answered late by a set amount. The rule of the distance between two asks stays strict: a host
//! later than the lead leaves a gap. The fix round adds the wait a host may answer
//! (`Engine::waiting_until`, 4.1 "거둔 대기") and the reads of one instant (5.5). Each test
//! names the old behaviour it catches.

use std::cell::RefCell;
use std::rc::Rc;

use hbs_engine::{CallParts, CallReply, Effect, Input, SafetyInput, SessionControl};
use hbs_record::EventBody;
use hbs_schema::fixtures::name;
use hbs_schema::{InconclusiveReason, Nanos, Origin, TimeSpan, Value, Verdict};

use super::fx_eng1::Drive;
use crate::harness::{Hooked, observed};
use crate::stage_two::{MS, describe};

/// The poll period of `supply.output` (the std type file).
const PERIOD_MS: u64 = 100;

/// The lead of a line of that period: a quarter of it (`hbs_engine.md` 5.3.2).
const LEAD_MS: u64 = 25;

const ALWAYS: &str = "\
uses supply main

test Lead
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      always main.output == on
";

/// The verdict lines of a rehearsal whose host answers every wait `late_ms` after its instant,
/// with reads of `output` that take `read_ms`.
fn always_with(late_ms: u64, read_ms: u64) -> Vec<hbs_record::VerdictEvent> {
    let (drive, started) = Drive::rehearsal_with(ALWAYS, move |port| {
        port.on_call(move |call: &CallParts, now: Nanos| {
            if call.member.as_str() == "output" && read_ms > 0 {
                Hooked::Late(now.0 + read_ms * MS)
            } else {
                Hooked::Twin
            }
        })
        .on_wait(move |at, _| {
            Some(Input::TimeReached {
                now: Nanos(at.0 + late_ms * MS),
            })
        })
    });
    verdicts(drive.run(started).lines)
}

fn verdicts(lines: Vec<EventBody>) -> Vec<hbs_record::VerdictEvent> {
    lines
        .into_iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict),
            _ => None,
        })
        .collect()
}

/// A host that answers every wait 25 ms late (the whole lead) and reads that take 5 ms: the
/// instants are 0, 75, 150, … (one grid), each asked 25 ms after it but the first, so the first
/// distance is 100 ms and the others 75 ms. The coverage is complete and the `always` passes on
/// the samples inside the window (asks at 0 and 100 to 925; the one at 1000 shows the end
/// passed). The old engine placed the next sample a whole period after the one before, so the
/// first distance was 125 ms and the line was `판정 불가(관측 공백)` on every bench whose host is
/// late at all.
#[test]
fn a_host_late_within_the_lead_lets_an_always_pass() {
    let verdicts = always_with(LEAD_MS, 5);
    assert_eq!(verdicts.len(), 1, "{verdicts:#?}");
    let line = &verdicts[0];
    assert_eq!(line.verdict, Verdict::Pass, "{line:?}");
    assert_eq!(line.gap, Some(PERIOD_MS * MS), "{line:?}");
    assert_eq!(line.samples, 13, "{line:?}");
    assert_eq!(
        describe(&EventBody::Verdict(line.clone())),
        "verdict always file/test:1 pass [0,1000] on samples=13"
    );
}

/// A host that answers every wait 30 ms late, beyond the lead: the first two asks are 105 ms
/// apart, more than the poll period, and the `always` is `판정 불가(관측 공백)` with that gap.
/// The lead is no tolerance: an engine that let a distance over the period pass (or led by more
/// than a quarter) would pass this line.
#[test]
fn a_host_later_than_the_lead_leaves_a_gap() {
    let verdicts = always_with(30, 0);
    assert_eq!(verdicts.len(), 1, "{verdicts:#?}");
    let line = &verdicts[0];
    assert_eq!(
        line.verdict,
        Verdict::Inconclusive(InconclusiveReason::ObservationGap),
        "{line:?}"
    );
    assert_eq!(line.gap, Some(105 * MS), "{line:?}");
}

/// A host that answers every wait on time: the samples come every 75 ms, one more each
/// period than the timetable of a simulated run, and the pass rests on the samples inside.
#[test]
fn a_host_on_time_samples_three_quarters_of_a_period_apart() {
    let verdicts = always_with(0, 0);
    assert_eq!(verdicts.len(), 1, "{verdicts:#?}");
    let line = &verdicts[0];
    assert_eq!(line.verdict, Verdict::Pass, "{line:?}");
    assert_eq!(line.gap, Some(75 * MS), "{line:?}");
    // Asks at 0, 75, …, 975 and at 1000, every one a point inside [0, 1000].
    assert_eq!(line.samples, 15, "{line:?}");
}

const TWO_LINES: &str = "\
uses supply main

test One instant
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      always main.output == on
      expect main.output == off
";

/// Review F4, section 5.5: the two lines of one window share every instant on a bench, so when
/// the `always` fails at the instant 150 (its read says `off`), the `expect` is read at that
/// same instant too and passes on it before the body stops. Reads take 5 ms, so the second
/// read of an instant is asked 5 ms after the first. The first round placed the next instant of
/// each line 75 ms after its own ask: the `expect`'s instant was 155 ms, not read at the
/// failure, and the line was `미평가(앞의 실패)`.
#[test]
fn a_failure_mid_window_reads_the_other_line_of_its_instant() {
    let (drive, started) = Drive::rehearsal_with(TWO_LINES, |port| {
        port.on_call(|call: &CallParts, now: Nanos| {
            if call.member.as_str() != "output" || call.cause != hbs_engine::CallCause::Window {
                return Hooked::Twin;
            }
            if now.0 < 150 * MS {
                return Hooked::Late(now.0 + 5 * MS);
            }
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![observed(
                        "output",
                        Value::Word(name("off")),
                        Origin::SetpointReadback,
                        now,
                    )],
                },
                at: TimeSpan {
                    start: now,
                    end: Nanos(now.0 + 5 * MS),
                },
            })
        })
    });
    let found: Vec<String> = verdicts(drive.run(started).lines)
        .into_iter()
        .map(|line| describe(&EventBody::Verdict(line)))
        .collect();
    assert_eq!(
        found,
        [
            "verdict always file/test:1 fail [0,1000] off samples=3",
            "verdict expect file/test:1 pass [0,1000] off samples=3",
        ]
    );
}

/// At one `WaitUntil`: the instant it asked for when no control input came at it, and the
/// engine's `waiting_until` after those inputs.
type Waits = (Option<Nanos>, Option<Nanos>);

const STOPPED: &str = "\
uses supply main

test Withdrawn
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      always main.output == on
  teardown
    main.off
";

/// Review F1, `hbs_engine.md` 4.1 "거둔 대기": while a wait is outstanding `waiting_until` is
/// its instant; a person's stop, a pause request and a resume withdraw it without an effect, and
/// then `waiting_until` is `None`. The rehearsal stops the run at its second wait (the window's
/// instant 75 ms); the run goes on to its cleanup and its end. A second rehearsal pauses at that
/// wait and resumes. A `TimeReached` for the withdrawn wait, which a host that kept the instant
/// of `WaitUntil` gave (the bench host of the first round and before: its copy came due during
/// the cleanup's call), is refused (`UnexpectedInput`); the bench host of this round reads
/// `waiting_until` and gives none.
#[test]
fn a_stop_a_pause_and_a_resume_withdraw_the_wait() {
    for control in [SessionControl::Stop, SessionControl::Pause] {
        let seen: Rc<RefCell<Vec<Waits>>> = Rc::default();
        let (mut drive, started) = Drive::rehearsal(STOPPED);
        let mut waits = 0;
        drive.before = Box::new(move |effect, now, _| {
            let Effect::WaitUntil { .. } = effect else {
                return Vec::new();
            };
            waits += 1;
            if waits == 2 {
                vec![Input::Safety(Box::new(SafetyInput::Control {
                    now,
                    control,
                }))]
            } else {
                Vec::new()
            }
        });
        // A paused run asks for nothing: the host resumes it then.
        let mut resumed = false;
        drive.idle = Box::new(move |now, lines| {
            let paused = lines.iter().any(|line| {
                matches!(line, EventBody::Pause(p) if p.action == hbs_record::PauseAction::Paused)
            });
            if paused && !resumed {
                resumed = true;
                vec![Input::Safety(Box::new(SafetyInput::Control {
                    now,
                    control: SessionControl::Resume,
                }))]
            } else {
                Vec::new()
            }
        });
        let record = seen.clone();
        let refused = Rc::new(RefCell::new(None));
        let stale = refused.clone();
        drive.peek = Box::new(move |effect, interrupted, engine| {
            let Effect::WaitUntil { at } = effect else {
                return;
            };
            record
                .borrow_mut()
                .push(((!interrupted).then_some(*at), engine.waiting_until()));
            if interrupted {
                // What the bench host of the first round and before did: its copy of the wait
                // came due (or a stream message came) during the cleanup's call, and it answered.
                *stale.borrow_mut() = Some(engine.handle(Input::TimeReached { now: *at }));
            }
        });
        let driven = drive.run(started);
        assert!(
            matches!(
                refused.borrow().as_ref(),
                Some(Err(hbs_engine::EngineError::UnexpectedInput { .. }))
            ),
            "{control:?}: {:?}",
            refused.borrow()
        );
        let seen = seen.borrow();
        // Every wait the engine still has is the one it asked for; every wait a control input
        // came at is withdrawn.
        assert!(seen.iter().all(|(asked, held)| asked == held), "{seen:?}");
        assert!(
            seen.iter()
                .any(|(asked, held)| asked.is_none() && held.is_none()),
            "{control:?}: {seen:?}"
        );
        assert!(
            driven.end.is_some(),
            "{control:?}: the run ends: {:#?}",
            driven.lines
        );
        assert!(
            driven
                .lines
                .iter()
                .any(|line| matches!(line, EventBody::EndState(_))),
            "{control:?}: {:#?}",
            driven.lines
        );
    }
}
