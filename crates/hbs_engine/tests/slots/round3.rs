//! Round 3 of package SLOT-N2 (judgment J192; `hbs_engine.md` "SLOT-C"): the paths of a step's
//! slot the review found untested or wrong. A pause at a failure of a slot's line (the record
//! folds), an error under a slot (it cuts the slot at once), a value a `let` of the slot before
//! fills in its hold, a pause in the hold and between two slots, the overruns of a late
//! preparation and of a late arrival, a slot cut by a person's stop and by a lost port, a
//! barrier's buffer that overflows, a gap in the stream, and an end read of an overran slot.
//! Each runs on the injected clock of [`Timeline`]; the lines listed are the hand file's form
//! ([`listed`]).

use std::collections::BTreeMap;

use hbs_catalog::fixtures::std_registry;
use hbs_engine::{DebugAction, Effect, Input, Outstanding, UnknownCause};
use hbs_record::EventBody;
use hbs_schema::{Detail, Nanos, ScopeSeg, StepRef};

use super::{Case, Event, Level, Timeline, frame, gw, listed, roles};
use crate::harness::{Asked, Port, engine, started, time_of};
use crate::lines::{folded, runnable_of};

const MS: u64 = 1_000_000;

/// What a run gave: its record lines and how many times it rested at a halt.
struct Debugged {
    lines: Vec<EventBody>,
    halts: usize,
}

/// What a test puts in place of the answer to what the engine asked, with the engine clock and
/// the debugger's token: `None` answers it as the port does.
type Instead<'a> = &'a mut dyn FnMut(&Asked, Nanos, Option<u64>) -> Option<Input>;

/// Runs `text` with the facts of `case` and a debugger with `breaks` (pausing at a failure when
/// `on_failure`). Each halt is continued `pause_for` later on the engine clock; `instead` may
/// replace an answer (a pause, a stop, a lost port).
fn run_debugged(
    text: &str,
    case: Case,
    breaks: Vec<StepRef>,
    on_failure: bool,
    pause_for: u64,
    instead: Instead<'_>,
) -> Debugged {
    let registry = std_registry();
    let dut = gw();
    let plan = runnable_of(text, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    engine
        .configure_debug(breaks, on_failure)
        .unwrap_or_else(|error| panic!("{error:?}"));
    let mut port = Timeline::new(case);
    let mut input = started(&roles(text));
    let mut now = Nanos(0);
    let mut lines = Vec::new();
    let mut halts = 0;
    let mut last: BTreeMap<u32, u64> = BTreeMap::new();
    for _ in 0..20_000 {
        now = time_of(&input, now);
        let effects = engine
            .handle(input)
            .unwrap_or_else(|error| panic!("{error:?}"));
        let mut waiting = None;
        for effect in effects {
            match effect {
                Effect::Record(body) => lines.push(body),
                other => waiting = Some(other),
            }
        }
        if engine.is_finished() {
            return Debugged { lines, halts };
        }
        let asked = match waiting {
            None => {
                let position = engine
                    .debug_position()
                    .unwrap_or_else(|| panic!("the run rests without a halt"));
                halts += 1;
                now = Nanos(now.0 + pause_for);
                input = Input::Debug {
                    now,
                    token: position.token,
                    action: Box::new(DebugAction::Continue),
                };
                continue;
            }
            Some(Effect::Call { call, .. }) => Asked::Call(call.into_parts()),
            Some(Effect::StoreSafePlan {
                role,
                revision,
                entries,
            }) => Asked::Store(role, revision, entries),
            Some(Effect::Safe { role }) => Asked::Safe(role),
            Some(Effect::Subscribe {
                stream,
                role,
                reading,
            }) => Asked::Subscribe(stream, role, reading),
            Some(Effect::Mark { stream }) => Asked::Mark(stream),
            Some(Effect::WaitUntil { at }) => Asked::Wait(at),
            Some(Effect::Finished(_)) => return Debugged { lines, halts },
            Some(other) => panic!("an effect the test does not answer: {other:?}"),
        };
        let token = engine.debug_position().map(|position| position.token);
        if let Some(replaced) = instead(&asked, now, token) {
            input = replaced;
            continue;
        }
        let feed = port.feed(&asked, now);
        for message in feed.messages {
            if let Input::Stream { stream, batch, at } = &message {
                last.insert(stream.0, batch.seq);
                now = *at;
            }
            for effect in engine
                .handle(message)
                .unwrap_or_else(|error| panic!("{error:?}"))
            {
                match effect {
                    Effect::Record(body) => lines.push(body),
                    other => panic!("a stream message gave an effect that waits: {other:?}"),
                }
            }
        }
        input = match feed.answer {
            Some(answer) => answer,
            None => match &asked {
                Asked::Call(parts) => port.call(parts, now),
                Asked::Store(role, revision, entries) => port.store(role, *revision, entries, now),
                Asked::Safe(role) => port.safe(role, now),
                Asked::Subscribe(stream, ..) => port.subscribe(*stream, now),
                Asked::Mark(stream) => {
                    port.mark(*stream, last.get(&stream.0).copied().unwrap_or(0), now)
                }
                Asked::Wait(at) => port.wait(*at, now),
                Asked::Finished(_) => panic!("nothing answers Finished"),
            },
        };
    }
    panic!("the run did not end");
}

/// Answers everything as the port does.
fn as_asked(_: &Asked, _: Nanos, _: Option<u64>) -> Option<Input> {
    None
}

/// `run_debugged` without a halt and without a replaced answer.
fn run_plain(text: &str, case: Case) -> Vec<EventBody> {
    run_debugged(text, case, Vec::new(), false, 0, &mut as_asked).lines
}

/// F1: a debugger that pauses at a failure, and a slot's line that fails. The pause comes
/// between the slot's verdict lines and its `slot` line, which stands right before its step's
/// `leave` (written when the person continues); the record folds as version 6. Catches the
/// `slot` line written before the pause (the fold refuses the record as `Misplaced`).
#[test]
fn a_pause_at_a_failure_of_a_slot_keeps_the_record_foldable() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Held failure\n  step 1\n    slot 10 ms\n      never BUS_B.frame id=0x100\n    BUS_A.send id=0x100 data=hex\"01\"\n  step 2\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let case = Case {
        events: vec![frame(2 * MS, 0x100, 1)],
        ..Case::default()
    };
    let ran = run_debugged(text, case, Vec::new(), true, 5 * MS, &mut as_asked);
    assert_eq!(ran.halts, 1, "one halt at the failure");
    assert_eq!(
        listed(&ran.lines),
        [
            "enter 4 at=0",
            "action 7 t=0..0",
            "verdict 6 fail value=01",
            "slot 5 anchor=start nominal=0..10000000 lines_done=0 held_to=10000000",
            "leave 4 flow=stopped_on_fail at=15000000",
        ]
    );
    let at = |found: fn(&EventBody) -> bool| {
        ran.lines
            .iter()
            .position(found)
            .unwrap_or_else(|| panic!("{:#?}", ran.lines))
    };
    let judged = at(|line| matches!(line, EventBody::Verdict(_)));
    let slot = at(|line| matches!(line, EventBody::Slot(_)));
    let leave = at(|line| matches!(line, EventBody::Leave(_)));
    assert!(
        slot > judged + 1,
        "the pause stands between the verdict and the slot line"
    );
    assert_eq!(leave, slot + 1);
    let result = folded(&ran.lines);
    assert_eq!(result.tests[0].verdict, hbs_schema::Verdict::Fail);
}

/// Judgment 7: a slot's line that errs (its read fails) stops the part at once. The slot is
/// cut: its line erred, its `slot` line has neither hold nor overrun, its step is left
/// `stopped_on_error`, and no line of the step after the error goes out (the `wait` and the
/// second `send`), nor the next step under `on fail continue`. Catches an error kept for the
/// slot's end as a failure is (the step's lines would go on to E).
#[test]
fn an_error_under_a_slot_cuts_it_at_once() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Error in a slot\n  on fail continue\n  step 1\n    slot 20 ms\n      expect BUS_B.state == on\n    BUS_A.send id=0x100 data=hex\"01\"\n    wait 5 ms\n    BUS_A.send id=0x101 data=hex\"01\"\n  step 2\n    BUS_A.send id=0x102 data=hex\"01\"\n";
    let case = Case {
        fail_read: true,
        ..Case::default()
    };
    let lines = run_plain(text, case);
    assert_eq!(
        listed(&lines),
        [
            "enter 5 at=0",
            "action 8 t=0..0",
            "verdict 7 error",
            "slot 6 anchor=start nominal=0..20000000 lines_done=0",
            "leave 5 flow=stopped_on_error at=0",
        ]
    );
    let result = folded(&lines);
    assert_eq!(result.tests[0].verdict, hbs_schema::Verdict::Error);
}

/// F2: the next slot of the grid reads a name a `let` of the slot before fills in its hold. Its
/// line is judged with the value it is entered with (the frame of `0x101` holds the value the
/// frame of `0x100` gave), and with a `let` that got none it is not evaluated after that
/// failure. Catches a line of the next slot made before the hold with the name still empty
/// (an error at its slot's end).
#[test]
fn a_value_filled_in_the_hold_is_the_next_slots() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Let in the hold\n  step 1\n    slot 10 ms\n      let v = BUS_B.frame id=0x100\n    BUS_A.send id=0x100 data=hex\"01\"\n  step 2\n    slot 10 ms\n      expect BUS_B.frame id=0x101 == $v\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let filled = Case {
        events: vec![frame(5 * MS, 0x100, 7), frame(12 * MS, 0x101, 7)],
        ..Case::default()
    };
    assert_eq!(
        listed(&run_plain(text, filled)),
        [
            "enter 4 at=0",
            "action 7 t=0..0",
            "slot 5 anchor=start nominal=0..10000000 lines_done=0 held_to=10000000",
            "leave 4 flow=ran_to_end at=10000000",
            "enter 8 at=10000000",
            "action 11 t=10000000..10000000",
            "verdict 10 pass value=07",
            "slot 9 anchor=grid nominal=10000000..20000000 lines_done=10000000 held_to=20000000",
            "leave 8 flow=ran_to_end at=20000000",
        ]
    );
    let empty = Case {
        events: vec![frame(12 * MS, 0x101, 7)],
        ..Case::default()
    };
    let lines = listed(&run_plain(text, empty));
    let of_line_10: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("verdict 10 "))
        .collect();
    assert_eq!(of_line_10, ["verdict 10 not_evaluated/earlier_failure"]);
}

/// F3: a pause in the hold of a slot whose lines were done before E, continued 5 ms after E:
/// the slot overran by the pause (`paused`, by the release of its hold), and the next slot
/// starts after the overrun. Catches a release after E kept as a hold (`held_to` 5 ms late and
/// no warning).
#[test]
fn a_pause_in_the_hold_past_e_is_an_overrun() {
    let text = "uses can BUS_A\ntest Pause in the hold\n  step 1\n    slot 10 ms\n    BUS_A.send id=0x100 data=hex\"01\"\n  step 2\n    slot 10 ms\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let mut paused = false;
    let mut pause = |asked: &Asked, now: Nanos, token: Option<u64>| match (asked, token) {
        (Asked::Wait(at), Some(token)) if *at == Nanos(10 * MS) && !paused => {
            paused = true;
            Some(Input::Debug {
                now,
                token,
                action: Box::new(DebugAction::Pause),
            })
        }
        _ => None,
    };
    let ran = run_debugged(
        text,
        Case::default(),
        Vec::new(),
        false,
        15 * MS,
        &mut pause,
    );
    assert_eq!(
        listed(&ran.lines),
        [
            "enter 3 at=0",
            "action 5 t=0..0",
            "slot 4 anchor=start nominal=0..10000000 lines_done=0 overrun=5000000/paused",
            "leave 3 flow=ran_to_end at=15000000",
            "enter 6 at=15000000",
            "action 8 t=15000000..15000000",
            "slot 7 anchor=after_overrun nominal=15000000..25000000 lines_done=15000000 held_to=25000000",
            "leave 6 flow=ran_to_end at=25000000",
        ]
    );
    let result = folded(&ran.lines);
    assert_eq!(result.tests[0].slot_overruns.len(), 1);
}

/// F4: a halt between two slots of the grid (a breakpoint on the second step), continued 5 ms
/// later: the second slot starts where the walk is (`after_pause`), not on the grid, and its
/// line prepared before the pause judges over the new interval. Catches a slot after a pause
/// between slots on the grid.
#[test]
fn a_pause_between_slots_starts_the_next_after_it() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Pause between\n  step 1\n    slot 10 ms\n    BUS_A.send id=0x100 data=hex\"01\"\n  step 2\n    slot 10 ms\n      expect BUS_B.frame id=0x100\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let case = Case {
        events: vec![frame(17 * MS, 0x100, 1)],
        ..Case::default()
    };
    let at_step_2 = StepRef {
        input: crate::lines::file(),
        line: 7,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(2)],
    };
    let ran = run_debugged(text, case, vec![at_step_2], false, 5 * MS, &mut as_asked);
    assert_eq!(ran.halts, 1, "one halt at the second step");
    assert_eq!(
        listed(&ran.lines),
        [
            "enter 4 at=0",
            "action 6 t=0..0",
            "slot 5 anchor=start nominal=0..10000000 lines_done=0 held_to=10000000",
            "leave 4 flow=ran_to_end at=10000000",
            "enter 7 at=15000000",
            "action 10 t=15000000..15000000",
            "verdict 9 pass value=01",
            "slot 8 anchor=after_pause nominal=15000000..25000000 lines_done=15000000 held_to=25000000",
            "leave 7 flow=ran_to_end at=25000000",
        ]
    );
}

/// F6, `prepare`: the next slot's subscription is answered 3 ms after its request, asked once
/// the first slot's lines are done at 9 ms: the first slot overran by its preparation (2 ms,
/// naming the next slot's `slot` line), and the next slot starts after the overrun. Catches a
/// late preparation counted as late lines or as no overrun.
#[test]
fn a_late_preparation_overruns_the_slot_before() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Prepare late\n  step 1\n    slot 10 ms\n    BUS_A.send id=0x100 data=hex\"01\"\n    wait 9 ms\n  step 2\n    slot 10 ms\n      expect BUS_B.frame id=0x100\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let case = Case {
        subscribe: 3 * MS,
        events: vec![frame(15 * MS, 0x100, 1)],
        ..Case::default()
    };
    assert_eq!(
        listed(&run_plain(text, case)),
        [
            "enter 4 at=0",
            "action 6 t=0..0",
            "slot 5 anchor=start nominal=0..10000000 lines_done=9000000 overrun=2000000/prepare/9",
            "leave 4 flow=ran_to_end at=12000000",
            "enter 8 at=12000000",
            "action 11 t=12000000..12000000",
            "verdict 10 pass value=01",
            "slot 9 anchor=after_overrun nominal=12000000..22000000 lines_done=12000000 held_to=22000000",
            "leave 8 flow=ran_to_end at=22000000",
        ]
    );
}

/// F6, `arrival`: the hold of the first slot wakes 2 ms late, after the end of the next slot of
/// the grid (1 ms long): that slot overran by its arrival, measured to the end of its lines.
/// Catches a late arrival counted as late lines or kept on the grid as a hold.
#[test]
fn a_slot_reached_after_its_end_overruns_by_arrival() {
    let text = "uses can BUS_A\ntest Arrival\n  step 1\n    slot 10 ms\n    BUS_A.send id=0x100 data=hex\"01\"\n  step 2\n    slot 1 ms\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let case = Case {
        wake: 2 * MS,
        ..Case::default()
    };
    assert_eq!(
        listed(&run_plain(text, case)),
        [
            "enter 3 at=0",
            "action 5 t=0..0",
            "slot 4 anchor=start nominal=0..10000000 lines_done=0 held_to=12000000",
            "leave 3 flow=ran_to_end at=12000000",
            "enter 6 at=12000000",
            "action 8 t=12000000..12000000",
            "slot 7 anchor=grid nominal=10000000..11000000 lines_done=12000000 overrun=1000000/arrival",
            "leave 6 flow=ran_to_end at=12000000",
        ]
    );
}

/// F6, a person's stop in the hold: the slot is cut. Its line not decided is not evaluated for
/// the stop, its `slot` line has neither hold nor overrun (E is not past), and the record
/// folds. Catches a stopped slot written as kept, or its line left out.
#[test]
fn a_stop_in_the_hold_cuts_the_slot() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Stop in the hold\n  step 1\n    slot 10 ms\n      never BUS_B.frame id=0x1FF\n    BUS_A.send id=0x100 data=hex\"01\"\n";
    let mut stop = |asked: &Asked, now: Nanos, token: Option<u64>| match (asked, token) {
        (Asked::Wait(at), Some(token)) if *at == Nanos(10 * MS) => Some(Input::Debug {
            now,
            token,
            action: Box::new(DebugAction::Stop),
        }),
        _ => None,
    };
    let ran = run_debugged(text, Case::default(), Vec::new(), false, 0, &mut stop);
    let lines = listed(&ran.lines);
    let shown: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("verdict ") || line.starts_with("slot "))
        .collect();
    assert_eq!(
        shown,
        [
            "verdict 6 not_evaluated/stopped",
            "slot 5 anchor=start nominal=0..10000000 lines_done=0",
        ]
    );
    folded(&ran.lines);
}

/// F6, a lost port while the slot's line runs past E (the cut of the run's end): its line not
/// decided is not evaluated for the lost port, and the `slot` line has the overrun of its lines
/// up to the loss, naming the line that ran at E. Catches a slot cut after E written without its
/// overrun, and its line left out.
#[test]
fn a_lost_port_after_e_cuts_the_slot_with_its_overrun() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Lost port\n  step 1\n    slot 10 ms\n      never BUS_B.frame id=0x1FF\n    BUS_A.send id=0x100 data=hex\"01\"\n";
    let mut lose = |asked: &Asked, _: Nanos, _: Option<u64>| match asked {
        Asked::Call(call) if call.step.as_ref().is_some_and(|step| step.line == 7) => {
            Some(Input::PortLost {
                detail: Detail {
                    kind: "stdout_closed".to_owned(),
                    text: None,
                },
                now: Nanos(12 * MS),
                outstanding: Outstanding::Written(UnknownCause::ReplyLost),
            })
        }
        _ => None,
    };
    let ran = run_debugged(text, Case::default(), Vec::new(), false, 0, &mut lose);
    let lines = listed(&ran.lines);
    assert!(
        lines.contains(
            &"slot 5 anchor=start nominal=0..10000000 lines_done=12000000 overrun=2000000/lines/7"
                .to_owned()
        ),
        "{lines:#?}"
    );
    assert!(
        lines.contains(&"verdict 6 not_evaluated/port_lost".to_owned()),
        "{lines:#?}"
    );
    folded(&ran.lines);
}

/// F6, `MAX_HELD_ITEMS`: more items than the buffer holds come between the next slot's barrier
/// and its start: its `never` did not observe its whole interval and is inconclusive
/// (`observation_gap`), though no frame of the key comes in it. Catches a buffer that drops
/// items without breaking the line's coverage (a pass on what is left).
#[test]
fn more_items_than_the_buffer_holds_break_the_next_slots_line() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Overflow\n  step 1\n    slot 10 ms\n    BUS_A.send id=0x100 data=hex\"01\"\n  step 2\n    slot 10 ms\n      never BUS_B.frame id=0x100\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let events: Vec<Event> = (0..4100u64)
        .map(|k| frame(MS + k * 1_000, 0x100, 1))
        .collect();
    let case = Case {
        events,
        ..Case::default()
    };
    let lines = listed(&run_plain(text, case));
    assert!(
        lines.contains(&"verdict 9 inconclusive/observation_gap".to_owned()),
        "{lines:#?}"
    );
}

/// F6, a gap of the stream in the slot: the first line of an ordered expectation is judged on
/// the first frame, its second place has no frame and the interval was not wholly observed
/// (`observation_gap`), and the slot's `never` without a frame is inconclusive too. Catches a
/// missing frame failed, and a `never` passed, without the whole interval observed.
#[test]
fn a_gap_in_the_stream_leaves_the_slots_lines_inconclusive() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Gap\n  step 1\n    slot 20 ms\n      expect BUS_B.frame id=0x100 == hex\"01\"\n        then BUS_B.frame id=0x100 == hex\"02\"\n      never BUS_B.frame id=0x1FF\n    BUS_A.send id=0x300 data=hex\"00\"\n";
    let case = Case {
        events: vec![frame(MS, 0x100, 1)],
        gap_after: Some(5 * MS),
        ..Case::default()
    };
    let lines = listed(&run_plain(text, case));
    let shown: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("verdict "))
        .collect();
    assert_eq!(
        shown,
        [
            "verdict 6 pass ordinal=1 value=01",
            "verdict 7 inconclusive/observation_gap ordinal=2",
            "verdict 8 inconclusive/observation_gap",
        ]
    );
}

/// F6, an end read of an overran slot: it is read once the lines are done, after E, with how
/// late its request came (`read_late`) and the overrun's note. Catches an end read of an
/// overran slot asked at E, or without its note.
#[test]
fn an_end_read_of_an_overran_slot_is_late_and_noted() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Late end read\n  step 1\n    slot 10 ms\n      expect BUS_B.state == on at end\n    BUS_A.send id=0x100 data=hex\"01\"\n";
    let mut replies = BTreeMap::new();
    replies.insert(7, 12 * MS);
    let case = Case {
        replies,
        levels: vec![Level {
            at: 0,
            role: "BUS_B".to_owned(),
            reading: "state".to_owned(),
            word: "on".to_owned(),
        }],
        ..Case::default()
    };
    assert_eq!(
        listed(&run_plain(text, case)),
        [
            "enter 4 at=0",
            "action 7 t=0..12000000",
            "verdict 6 pass value=on read_late=2000000 notes=slot_overrun",
            "slot 5 anchor=start nominal=0..10000000 lines_done=12000000 overrun=2000000/lines/7",
            "leave 4 flow=ran_to_end at=12000000",
        ]
    );
}

/// F6, a slot in a setup (a group's step the test's setup calls): its line fails at the slot's
/// end, which fails the setup there (`needs_pass`): the step is left stopped on that error, the
/// body does not run, and the test is an error with a failed setup. Catches a slot's failure in
/// a setup that the setup does not count.
#[test]
fn a_failure_in_a_slot_of_a_setup_fails_the_setup() {
    let text = "uses can BUS_A\nuses can BUS_B\ngroup pulse\n  param bus can\n  param out can\n  step 1\n    slot 10 ms\n      never bus.frame id=0x100\n    out.send id=0x100 data=hex\"01\"\ntest Setup slot\n  setup\n    call pulse bus=BUS_B out=BUS_A\n  BUS_A.send id=0x101 data=hex\"01\"\n";
    let case = Case {
        events: vec![frame(2 * MS, 0x100, 1)],
        ..Case::default()
    };
    let lines = run_plain(text, case);
    assert_eq!(
        listed(&lines),
        [
            "enter 6 at=0",
            "action 9 t=0..0",
            "verdict 8 fail value=01",
            "slot 7 anchor=start nominal=0..10000000 lines_done=0 held_to=10000000",
            "leave 6 flow=stopped_on_error at=10000000",
        ]
    );
    let result = folded(&lines);
    let [test] = result.tests.as_slice() else {
        panic!("one test");
    };
    assert!(test.setup_failed);
    assert_eq!(test.verdict, hbs_schema::Verdict::Error);
}

/// F5: a slot of a file's setup (a group's step it calls) that did not keep its time is the
/// file's warning in the fold. Catches a file scope's overrun folded nowhere.
#[test]
fn an_overrun_in_a_file_setup_is_the_files_warning() {
    let text = "uses can BUS_A\nuses can BUS_B\nsetup\n  call pulse bus=BUS_B out=BUS_A\ngroup pulse\n  param bus can\n  param out can\n  step 1\n    slot 10 ms\n    out.send id=0x100 data=hex\"01\"\ntest File slot\n  BUS_A.send id=0x101 data=hex\"01\"\n";
    let mut replies = BTreeMap::new();
    replies.insert(10, 12 * MS);
    let case = Case {
        replies,
        ..Case::default()
    };
    let lines = run_plain(text, case);
    assert!(
        listed(&lines).contains(
            &"slot 9 anchor=start nominal=0..10000000 lines_done=12000000 overrun=2000000/lines/10"
                .to_owned()
        ),
        "{:#?}",
        listed(&lines)
    );
    let result = folded(&lines);
    let [file] = result.files.as_slice() else {
        panic!("one file scope: {:?}", result.files);
    };
    let warnings: Vec<u32> = file
        .slot_overruns
        .iter()
        .map(|(step, _)| step.line)
        .collect();
    assert_eq!(warnings, [9]);
    assert!(result.tests[0].slot_overruns.is_empty());
}
