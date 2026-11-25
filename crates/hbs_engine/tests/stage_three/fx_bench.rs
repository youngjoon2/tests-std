//! Package FX-BENCH (FR judgment 96 on the FX-ENG2 request 5): where the host reaches a wait
//! late, a polled line asks its next sample early, by a quarter of its poll period (the engine's
//! `POLL_LEAD_DIVISOR`, `hbs_engine.md` 5.3.2). A rehearsal session is the replaying
//! host here: the engine clock and the arming of a bench, with a twin port whose waits are
//! answered late by a set amount. The rule of the distance between two asks stays strict: a host
//! later than the lead leaves a gap. Each test names the old behaviour it catches.

use hbs_engine::{CallParts, Input};
use hbs_record::EventBody;
use hbs_schema::{InconclusiveReason, Nanos, Verdict};

use super::fx_eng1::Drive;
use crate::harness::Hooked;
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
    drive
        .run(started)
        .lines
        .into_iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict),
            _ => None,
        })
        .collect()
}

/// A host that answers every wait 25 ms late (the whole lead) and reads that take 5 ms: each
/// sample is due 75 ms after the one before was asked and is asked 100 ms after it, so the
/// coverage is complete and the `always` passes on the samples inside the window. The old engine
/// placed the next sample a whole period after the one before, so every distance was 125 ms and
/// the line was `판정 불가(관측 공백)` on every bench whose host is late at all.
#[test]
fn a_host_late_within_the_lead_lets_an_always_pass() {
    let verdicts = always_with(LEAD_MS, 5);
    assert_eq!(verdicts.len(), 1, "{verdicts:#?}");
    let line = &verdicts[0];
    assert_eq!(line.verdict, Verdict::Pass, "{line:?}");
    assert_eq!(line.gap, Some(PERIOD_MS * MS), "{line:?}");
    // Asks at 0, 100, …, 900 lie inside [0, 1000]; the one after 1000 shows the end passed.
    assert_eq!(line.samples, 10, "{line:?}");
    assert_eq!(
        describe(&EventBody::Verdict(line.clone())),
        "verdict always file/test:1 pass [0,1000] on samples=10"
    );
}

/// A host that answers every wait 30 ms late, beyond the lead: two asks are 105 ms apart, more
/// than the poll period, and the `always` is `판정 불가(관측 공백)` with that gap. The lead is no
/// tolerance: an engine that let a distance over the period pass (or led by more than a quarter)
/// would pass this line.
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
