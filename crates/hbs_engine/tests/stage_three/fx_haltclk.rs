//! FX-HALTCLK (FX-LIVE request 2, design 8): a simulated run's halt stops its virtual clock.
//!
//! The old engine asked the wait of a level `watch`'s next sample while a simulated run was
//! halted (a pause, a breakpoint, a failure held), and the simulator's host sends each wait on
//! as `sim.advance`: virtual time went on while a person looked, read lines piled up in the
//! record, and the halt never settled. Now a simulated run's halt asks for no wait: the run rests
//! (no wait outstanding, the next input is a person's), and after the continue the watch samples
//! on from the instant the run halted at, so the record's times are those of the same run without
//! a halt. A run whose clock is real (a rehearsal session, the shape of a bench run) keeps its
//! watch sampling through the halt as before.

use std::cell::RefCell;
use std::rc::Rc;

use hbs_engine::{DebugAction, DebugPhase, DebugPosition, Effect, Input, RunEnd};
use hbs_record::{EventBody, PauseAction};
use hbs_schema::{Nanos, ScopeSeg, StepRef};

use super::fx_eng1::Drive;

/// The test of both shapes: a level watch of the supply's voltage (its poll period is 100 ms),
/// a setpoint, a wait of 250 ms and a check.
const HALT: &str = "uses supply main\n\ntest Halt\n  watch always main.voltage < 15V\n  main.set voltage=12V limit=2A\n  wait 250 ms\n  expect main.voltage < 15V\n";
/// The watch's line.
const WATCH: u32 = 4;
/// The wait's line: the breakpoint's.
const WAIT: u32 = 6;
const MS: u64 = 1_000_000;

/// How the run is halted.
#[derive(Clone, Copy, Debug)]
enum Halt {
    /// A breakpoint on the wait: the run halts before it, at 0 ns.
    Breakpoint,
    /// A person's pause during the wait, asked at the first wait the engine gives at or after
    /// 100 ms (on the simulator at 100 ms, after the watch's second sample).
    Pause,
    /// A person's pause asked while the watch of line 4 reads its sample of 100 ms: it takes
    /// effect once that read is answered.
    PauseInRead,
    /// The check fails and the run holds the failure before its cleanup, at 250 ms.
    Failure,
}

/// A rest of the run, with nothing outstanding: its debug state, the instant of its position and
/// the engine's wait.
type Rest = (DebugPhase, Nanos, Option<Nanos>);

/// What the drive saw of the engine after an effect's inputs: its debug position and its wait.
type Seen = Option<(DebugPosition, Option<Nanos>)>;

/// What a run gave.
struct Halted {
    /// Each time the run rested with nothing outstanding.
    rests: Vec<Rest>,
    /// The engine's wait while the run was halted, at each effect a halted run gave.
    halted_waits: Vec<Option<Nanos>>,
    /// The reads asked while the run was halted: the line of each and the instant it was asked.
    halted_reads: Vec<(u32, Nanos)>,
    lines: Vec<EventBody>,
    end: Option<RunEnd>,
}

fn at_line(line: u32) -> StepRef {
    StepRef {
        input: crate::stage_two::file(0),
        line,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    }
}

fn is_halt(state: DebugPhase) -> bool {
    matches!(
        state,
        DebugPhase::Paused | DebugPhase::AtBreakpoint | DebugPhase::AtFailure
    )
}

/// The record says the run is halted: its last pause line is not a resume.
fn halted(lines: &[EventBody]) -> bool {
    lines.iter().rev().find_map(|line| match line {
        EventBody::Pause(pause) => Some(pause.action != PauseAction::Resumed),
        _ => None,
    }) == Some(true)
}

fn debug(now: Nanos, token: u64, action: DebugAction) -> Input {
    Input::Debug {
        now,
        token,
        action: Box::new(action),
    }
}

/// Runs `text` on the simulator or in a rehearsal session, halted by `halt`, answered by the
/// twins. Where the run rests with nothing outstanding, a person continues it. In a rehearsal,
/// the person continues a halted run after the watch's third sample of the halt.
fn run(text: &str, rehearsal: bool, halt: Option<Halt>) -> Halted {
    let (mut drive, started) = if rehearsal {
        Drive::rehearsal(text)
    } else {
        Drive::simulated(text, |_| {})
    };
    if let Some(halt) = halt {
        let breaks = match halt {
            Halt::Breakpoint => vec![at_line(WAIT)],
            Halt::Pause | Halt::PauseInRead | Halt::Failure => Vec::new(),
        };
        drive.debug(breaks, matches!(halt, Halt::Failure));
    }
    // The engine's debug position and wait after each effect's inputs.
    let seen: Rc<RefCell<Seen>> = Rc::default();
    let rests: Rc<RefCell<Vec<Rest>>> = Rc::default();
    let halted_waits: Rc<RefCell<Vec<Option<Nanos>>>> = Rc::default();
    let halted_reads: Rc<RefCell<Vec<(u32, Nanos)>>> = Rc::default();

    let peeked = seen.clone();
    let waits = halted_waits.clone();
    drive.peek = Box::new(move |_, _, engine| {
        let position = engine.debug_position();
        if position.as_ref().is_some_and(|p| is_halt(p.state)) {
            waits.borrow_mut().push(engine.waiting_until());
        }
        *peeked.borrow_mut() = position.map(|p| (p, engine.waiting_until()));
    });

    let rested = seen.clone();
    let rested_at = rests.clone();
    drive.idle = Box::new(move |now, _| {
        let Some((position, waiting)) = rested.borrow().clone() else {
            return Vec::new();
        };
        let mut rests = rested_at.borrow_mut();
        rests.push((position.state, position.at, waiting));
        // A run that rests again and again does not settle: it ends here.
        if !is_halt(position.state) || rests.len() > 4 {
            return Vec::new();
        }
        vec![debug(now, position.token, DebugAction::Continue)]
    });

    let asked = seen.clone();
    let reads = halted_reads.clone();
    let mut paused = false;
    drive.before = Box::new(move |effect, now, lines| {
        let Some((position, _)) = asked.borrow().clone() else {
            return Vec::new();
        };
        let line = match effect {
            Effect::Call { call, .. } => call.parts().step.as_ref().map(|s| s.line),
            _ => None,
        };
        let watch_reads = || {
            reads
                .borrow()
                .iter()
                .filter(|(line, _)| *line == WATCH)
                .count()
        };
        match effect {
            Effect::Call { .. }
                if matches!(halt, Some(Halt::PauseInRead))
                    && !paused
                    && now >= Nanos(100 * MS)
                    && line == Some(WATCH) =>
            {
                paused = true;
                vec![debug(now, position.token, DebugAction::Pause)]
            }
            Effect::Call { .. } if halted(lines) => {
                if let Some(line) = line {
                    reads.borrow_mut().push((line, now));
                }
                Vec::new()
            }
            Effect::WaitUntil { .. }
                if matches!(halt, Some(Halt::Pause)) && !paused && now >= Nanos(100 * MS) =>
            {
                paused = true;
                vec![debug(now, position.token, DebugAction::Pause)]
            }
            // A rehearsal's halt goes on: the person continues after the watch's third sample.
            Effect::WaitUntil { .. }
                if halted(lines) && is_halt(position.state) && watch_reads() >= 3 =>
            {
                vec![debug(now, position.token, DebugAction::Continue)]
            }
            _ => Vec::new(),
        }
    });

    let driven = drive.run(started);
    let rests = rests.borrow().clone();
    let halted_waits = halted_waits.borrow().clone();
    let halted_reads = halted_reads.borrow().clone();
    Halted {
        rests,
        halted_waits,
        halted_reads,
        lines: driven.lines,
        end: driven.end,
    }
}

/// A line of the record with its times: an action, a read, a wait and a verdict with its line
/// and interval, a scope's leaving instant, and (when `pauses`) a pause line.
fn timed(line: &EventBody, pauses: bool) -> Option<String> {
    match line {
        EventBody::Action(action) => Some(format!("action {:?} {:?}", action.verb, action.t)),
        EventBody::Read(read) => Some(format!(
            "read {:?} {:?} {:?}",
            read.step.as_ref().map(|s| s.line),
            read.t,
            read.outcome
        )),
        EventBody::Wait(wait) => Some(format!(
            "wait {} {:?} late {:?}",
            wait.step.line, wait.t, wait.late
        )),
        EventBody::Verdict(verdict) => Some(format!(
            "verdict {} {:?} {:?} {:?} samples {} gap {:?}",
            verdict.step.line,
            verdict.mode,
            verdict.verdict,
            verdict.window,
            verdict.samples,
            verdict.gap
        )),
        EventBody::Leave(leave) => Some(format!("leave {:?} {:?}", leave.flow, leave.at)),
        EventBody::Pause(pause) if pauses => {
            Some(format!("pause {:?} {:?}", pause.action, pause.at))
        }
        _ => None,
    }
}

/// The record's times line by line, without the halt's own lines.
fn timeline(lines: &[EventBody]) -> Vec<String> {
    lines.iter().filter_map(|line| timed(line, false)).collect()
}

/// The record's times line by line with the pause lines: what an assertion shows.
fn brief(lines: &[EventBody]) -> Vec<String> {
    lines.iter().filter_map(|line| timed(line, true)).collect()
}

/// The instant the halt took effect: its pause line's.
fn halted_at(lines: &[EventBody]) -> Nanos {
    lines
        .iter()
        .find_map(|line| match line {
            EventBody::Pause(pause) if pause.action == PauseAction::Paused => Some(pause.at),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no halt: {:#?}", brief(lines)))
}

/// The pause lines of the record: whether each paused or resumed, at what instant.
fn pauses(lines: &[EventBody]) -> Vec<(PauseAction, Nanos)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Pause(pause) => Some((pause.action, pause.at)),
            _ => None,
        })
        .collect()
}

/// The lines between the halt's pause line and its resume.
fn during_halt(lines: &[EventBody]) -> &[EventBody] {
    let from = lines
        .iter()
        .position(|line| matches!(line, EventBody::Pause(p) if p.action == PauseAction::Paused));
    let to = lines
        .iter()
        .position(|line| matches!(line, EventBody::Pause(p) if p.action == PauseAction::Resumed));
    match (from, to) {
        (Some(from), Some(to)) if from < to => &lines[from + 1..to],
        _ => panic!(
            "the record holds no halt and its resume: {:#?}",
            brief(lines)
        ),
    }
}

/// The watch's reads after the halt's resume: the instant each was asked.
fn watch_reads_after_resume(lines: &[EventBody]) -> Vec<Nanos> {
    let Some(resumed) = lines
        .iter()
        .position(|line| matches!(line, EventBody::Pause(p) if p.action == PauseAction::Resumed))
    else {
        panic!("no resume: {:#?}", brief(lines));
    };
    lines[resumed..]
        .iter()
        .filter_map(|line| match line {
            EventBody::Read(read) if read.step.as_ref().map(|s| s.line) == Some(WATCH) => {
                read.t.map(|t| t.start)
            }
            _ => None,
        })
        .collect()
}

/// Acceptance 1: a level watch armed, the simulated run halts at a breakpoint, at a person's
/// pause and at a failure it holds. Each halt rests: no wait is outstanding
/// (`waiting_until` is `None`), the run asks nothing more and waits for the person's continue,
/// and the record has no line between the halt and its resume. After the continue the watch
/// samples on from the halted instant: the record's times are the times of the same run without
/// a halt (the breakpoint's and the pause's runs read the watch again at 100 ms and 200 ms).
///
/// Catches: the engine asking the watch's next sample while a simulated run is halted (the old
/// engine: the halt never rested, the virtual clock went on in steps of 100 ms and the run did
/// not end within the drive's bound), a wait left outstanding at the halt, a halt that skips the
/// watch's samples of the time after the continue, and times that jump by the halt.
#[test]
fn a_simulated_halt_asks_no_wait_and_the_watch_samples_on_from_the_halted_instant() {
    let failing = HALT.replace("expect main.voltage < 15V", "expect main.voltage > 15V");
    let cases = [
        (Halt::Breakpoint, HALT, DebugPhase::AtBreakpoint, Nanos(0)),
        (Halt::Pause, HALT, DebugPhase::Paused, Nanos(100 * MS)),
        (
            Halt::Failure,
            failing.as_str(),
            DebugPhase::AtFailure,
            Nanos(250 * MS),
        ),
    ];
    for (halt, text, state, at) in cases {
        let plain = run(text, false, None);
        let ran = run(text, false, Some(halt));
        let what = format!("{halt:?}");
        let shown = brief(&ran.lines);
        assert_eq!(
            ran.rests,
            [(state, at, None)],
            "{what}: the halt rests once, with no wait: {shown:#?}"
        );
        assert!(
            ran.halted_waits.iter().all(Option::is_none),
            "{what}: {:?}",
            ran.halted_waits
        );
        assert!(
            ran.halted_reads.is_empty(),
            "{what}: {:?}",
            ran.halted_reads
        );
        assert_eq!(ran.end, Some(RunEnd::Completed), "{what}: {shown:#?}");
        assert_eq!(
            pauses(&ran.lines),
            [(PauseAction::Paused, at), (PauseAction::Resumed, at)],
            "{what}: {shown:#?}"
        );
        assert!(
            during_halt(&ran.lines).is_empty(),
            "{what}: {:#?}",
            brief(during_halt(&ran.lines))
        );
        assert_eq!(plain.end, Some(RunEnd::Completed), "{what}");
        assert!(plain.rests.is_empty(), "{what}: {:?}", plain.rests);
        assert_eq!(timeline(&ran.lines), timeline(&plain.lines), "{what}");
        // The watch's samples after the continue, up to the one it is closed with when the test
        // leaves its body at 250 ms.
        let after = watch_reads_after_resume(&ran.lines);
        let expected: &[u64] = match halt {
            Halt::Breakpoint => &[100, 200, 250],
            Halt::Pause | Halt::PauseInRead => &[200, 250],
            Halt::Failure => &[250],
        };
        let expected: Vec<Nanos> = expected.iter().map(|ms| Nanos(ms * MS)).collect();
        assert_eq!(after, expected, "{what}: {shown:#?}");
    }
}

/// Two level watches due at the same instant (100 ms) and a person's pause asked while the first
/// one's read is outstanding: the halt takes effect when that read is answered, the second
/// watch's sample of that instant is read in the halt (the instant came before the halt, and no
/// time passes), and then the run rests with no wait. After the continue the record's times are
/// those of the run without a halt.
///
/// Catches: a halt that leaves the sample of its own instant unread until the continue (that
/// read then stands after the resume), one that drops it (the record would differ from the
/// unhalted run), and one that reads past that instant (a wait outstanding, reads of 200 ms in
/// the halt).
#[test]
fn a_sample_of_the_halted_instant_is_read_and_nothing_after_it() {
    let text = HALT.replace("  main.set", "  watch always main.current < 3A\n  main.set");
    let plain = run(&text, false, None);
    let ran = run(&text, false, Some(Halt::PauseInRead));
    let shown = brief(&ran.lines);
    let at = Nanos(100 * MS);
    assert_eq!(ran.rests, [(DebugPhase::Paused, at, None)], "{shown:#?}");
    assert!(
        ran.halted_waits.iter().all(Option::is_none),
        "{:?}",
        ran.halted_waits
    );
    // The watch of line 5 (the current) reads its sample of the halted instant.
    assert_eq!(ran.halted_reads, [(WATCH + 1, at)], "{shown:#?}");
    let during: Vec<_> = during_halt(&ran.lines)
        .iter()
        .filter_map(|line| match line {
            EventBody::Read(read) => Some((read.step.as_ref().map(|s| s.line), read.t)),
            _ => None,
        })
        .collect();
    assert_eq!(
        during,
        [(
            Some(WATCH + 1),
            Some(hbs_schema::TimeSpan { start: at, end: at })
        )],
        "{shown:#?}"
    );
    assert_eq!(ran.end, Some(RunEnd::Completed), "{shown:#?}");
    assert_eq!(timeline(&ran.lines), timeline(&plain.lines));
}

/// Acceptance 2: the same test in a rehearsal session, the shape of a bench run (its clock is
/// real). At the breakpoint and at the person's pause the watch samples through the halt as
/// before: the engine waits for each next sample (`waiting_until` is `Some`), the run never
/// rests, and the watch reads within each poll period of the halt (on the rehearsal's grid,
/// 5.3.2) until the person continues after its third sample.
///
/// Catches: the simulated run's rule taken to a run whose clock is real (its watch would stop
/// while real time goes on), and a halt that rests in a rehearsal.
#[test]
fn a_rehearsal_halt_keeps_its_watch_sampling() {
    for halt in [Halt::Breakpoint, Halt::Pause] {
        let ran = run(HALT, true, Some(halt));
        let what = format!("{halt:?}");
        let shown = brief(&ran.lines);
        assert!(ran.rests.is_empty(), "{what}: {:?}", ran.rests);
        assert_eq!(ran.end, Some(RunEnd::Completed), "{what}: {shown:#?}");
        let from = halted_at(&ran.lines);
        let [(WATCH, first), (WATCH, second), (WATCH, third)] = ran.halted_reads[..] else {
            panic!("{what}: {:?} {shown:#?}", ran.halted_reads);
        };
        let period = 100 * MS;
        assert!(
            from < first
                && first.0 - from.0 <= period
                && first < second
                && second.0 - first.0 <= period
                && second < third
                && third.0 - second.0 <= period,
            "{what}: halted at {from:?}, read at {:?}",
            ran.halted_reads
        );
        assert!(
            ran.halted_waits.iter().any(Option::is_some),
            "{what}: {:?}",
            ran.halted_waits
        );
        let reads = during_halt(&ran.lines)
            .iter()
            .filter(|line| matches!(line, EventBody::Read(read) if read.step.as_ref().map(|s| s.line) == Some(WATCH)))
            .count();
        assert_eq!(reads, 3, "{what}: {shown:#?}");
    }
}
