//! FX-LIVE (FR-GAP-5, FR-UXB-1; design 8 "실시간 들여다보기", UC-5.4 flow 2): what a debug halt
//! shows of its run from the engine's own state, on the twin port. What the scopes hold and the
//! line that took it, the observers armed with the start of their interval, the debugger targets
//! with the last read of their `state` (none, not read, read, unanswered), and nothing while the
//! run is not halted.
#![cfg(test)]
use crate::{
    harness::{Hooked, Port, Twin, engine, point, time_of},
    stage_two::{Case, started_for},
};
use hbs_engine::{
    CallReply, DebugAction as A, DebugPhase as P, DebugPosition, Effect, Engine, HeldBy, HeldWhat,
    Input, Inspection, ObserverEntry, TargetEntry,
};
use hbs_record::{ActionOutcome, LineOutcome, Mode};
use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, Source, StepRef};

struct Trial {
    engine: Engine,
    twin: Twin,
    now: Nanos,
}

impl Trial {
    /// The run of `text` on the example board, debugged with `breaks` and pause-on-failure.
    fn open(text: &str, breaks: Vec<StepRef>, twin: impl FnOnce(Twin) -> Twin) -> (Self, Input) {
        let case = Case::ecu(&[text]);
        let plan = case.plan();
        let mut engine = engine(plan.clone(), &case.registry, &case.dut);
        let twin = twin(Twin::new(&case.registry, &case.dut, Some(&case.model)));
        let started = started_for(&twin, &plan, &case.registry, &case.dut, &mut |_| {});
        engine.configure_debug(breaks, true).unwrap();
        (
            Self {
                engine,
                twin,
                now: Nanos(0),
            },
            started,
        )
    }

    /// Answers the engine until it waits for a person (a halt) or ends.
    fn drive(&mut self, input: Input) -> DebugPosition {
        self.drive_to(input, false);
        self.engine.debug_position().unwrap()
    }

    /// Answers the engine until it waits for a person or ends, or, with `to_wait`, until it asks
    /// for a wait, which is left unanswered. `true` when it stopped at such a wait.
    fn drive_to(&mut self, mut input: Input, to_wait: bool) -> bool {
        for _ in 0..1000 {
            self.now = time_of(&input, self.now);
            let mut answer = None;
            for effect in self.engine.handle(input).unwrap() {
                answer = match effect {
                    Effect::Record(_) | Effect::Capture { .. } | Effect::Finished(_) => continue,
                    Effect::WaitUntil { .. } if to_wait => return true,
                    Effect::Call { call, .. } => Some(self.twin.call(call.parts(), self.now)),
                    Effect::StoreSafePlan {
                        role,
                        revision,
                        entries,
                    } => Some(self.twin.store(&role, revision, &entries, self.now)),
                    Effect::Safe { role } => Some(self.twin.safe(&role, self.now)),
                    Effect::WaitUntil { at } => Some(self.twin.wait(at, self.now)),
                    Effect::Subscribe { stream, .. } => Some(self.twin.subscribe(stream, self.now)),
                    Effect::Mark { stream } => Some(self.twin.mark(stream, 0, self.now)),
                    other => panic!("unexpected effect {other:?}"),
                };
            }
            let Some(next) = answer else {
                return false;
            };
            input = next;
        }
        panic!("the run did not halt or end within 1000 inputs")
    }

    fn command(&mut self, token: u64, action: A) -> DebugPosition {
        self.drive(Input::Debug {
            now: self.now,
            token,
            action: Box::new(action),
        })
    }

    fn inspection(&self) -> Inspection {
        self.engine
            .inspection()
            .unwrap()
            .unwrap_or_else(|| panic!("no inspection at {:?}", self.engine.debug_position()))
    }
}

/// A step of file 0 at `line` with the path segments given.
fn at(line: u32) -> impl Fn(&Option<StepRef>) -> bool {
    move |step| step.as_ref().is_some_and(|s| s.line == line)
}

const HOLDING: &str = "uses supply main\nuses console uart\n\nsetup\n  main.set voltage=12V limit=2A\n  main.on\n\nteardown\n  main.off\n\ntest Live\n  watch never uart.line contains \"PANIC\"\n  start uart.capture as log\n  expect main.current > 2.5 A\n  teardown\n    stop log\n";

/// Acceptance 1, the engine's share: a test that holds a handle, in a file whose setup holds the
/// supply's output, fails and is held before its cleanup. The inspection names the file's pair
/// (`output` of `main`, released by `off`, taken at line 6) and the test's handle (`log` of
/// `uart.capture`, line 13), the test's event watch armed at 0 ns, no target (the run has no
/// debugger role) and the source simulation. Once the run goes on, there is none. The slips: an
/// empty or unordered list of what is held, a holding without its line or its owner, a judged or
/// missing watch, a role taken for a target by its name, a value given while the run goes on.
#[test]
fn a_failure_halt_names_what_the_scopes_hold_and_the_watch_armed() {
    let (mut t, started) = Trial::open(HOLDING, vec![], |twin| twin);
    let held = t.drive(started);
    assert_eq!(held.state, P::AtFailure);
    assert_eq!(held.step.as_ref().map(|s| s.line), Some(14));
    let i = t.inspection();
    assert_eq!(i.source, Source::Simulated);
    assert_eq!(i.held.omitted, 0);
    assert_eq!(i.held.entries.len(), 2, "{:#?}", i.held);
    let pair = &i.held.entries[0];
    assert_eq!(
        pair.what,
        HeldWhat::Pair {
            role: name("main"),
            pair: name("output"),
            release: name("off"),
        }
    );
    assert_eq!(pair.by, HeldBy::File);
    assert!(at(6)(&pair.step), "{:?}", pair.step);
    let handle = &i.held.entries[1];
    assert_eq!(
        handle.what,
        HeldWhat::Handle {
            handle: name("log"),
            role: name("uart"),
            stream: name("capture"),
        }
    );
    assert_eq!(handle.by, HeldBy::Test);
    assert!(at(13)(&handle.step), "{:?}", handle.step);
    assert_eq!(
        i.observers.entries,
        [ObserverEntry {
            step: i.observers.entries[0].step.clone(),
            mode: Mode::WatchNever,
            role: name("uart"),
            reading: name("line"),
            from: Some(Nanos(0)),
        }]
    );
    assert_eq!(i.observers.entries[0].step.line, 12);
    assert!(i.targets.entries.is_empty());
    assert_eq!(i.targets.omitted, 0);
    // Going on: nothing is said of a run that runs, nor of one that ended.
    let end = t.command(held.token, A::Continue);
    assert_eq!(end.state, P::Ended);
    assert_eq!(t.engine.inspection().unwrap(), None);
}

const WAITS: &str = "uses supply main\n\ntest Waits\n  main.set voltage=12V limit=2A\n  main.on\n  wait until main.current > 2.5 A timeout 1 s\n  teardown\n    main.off\n";

/// A person's pause during a `wait until`: the run is paused with the wait's polled line armed and
/// not judged (a pause holds it, design 8), from its first sample at 0 ns; the test's pair is held
/// from line 5. The slips: the line of the current node missing at a pause, a judged line listed,
/// the start of its interval lost.
#[test]
fn a_pause_in_a_wait_until_leaves_its_line_armed() {
    let (mut t, started) = Trial::open(WAITS, vec![], |twin| twin);
    assert!(t.drive_to(started, true), "the run asks for no wait");
    let token = t.engine.debug_position().unwrap().token;
    let paused = t.command(token, A::Pause);
    assert_eq!(paused.state, P::Paused);
    let i = t.inspection();
    let observers: Vec<_> = i
        .observers
        .entries
        .iter()
        .map(|o| {
            (
                o.step.line,
                o.mode,
                o.role.as_str(),
                o.reading.as_str(),
                o.from,
            )
        })
        .collect();
    assert_eq!(
        observers,
        [(6, Mode::WaitUntil, "main", "current", Some(Nanos(0)))]
    );
    assert_eq!(i.held.entries.len(), 1);
    assert_eq!(i.held.entries[0].by, HeldBy::Test);
    assert!(at(5)(&i.held.entries[0].step));
}

const TARGET: &str = "uses supply main\nuses debugger probe\n\ntest Target\n  probe.connect\n  expect probe.state == halted\n  expect main.output == on\n  teardown\n    main.off\n";

/// The debugger target: at a breakpoint before `probe.connect` the run read nothing of it, so its
/// state is not known; at the failure after `expect probe.state == halted` the last read is done
/// with the word `halted` of the twin. The supply is no target. The slips: a state given before
/// any read, a state taken from the verb sent (`connect`), a role of another type listed.
#[test]
fn a_target_has_the_last_state_the_run_read_and_none_before() {
    let line5 = StepRef {
        input: crate::stage_two::file(0),
        line: 5,
        path: vec![hbs_schema::ScopeSeg::File, hbs_schema::ScopeSeg::Test(1)],
    };
    let (mut t, started) = Trial::open(TARGET, vec![line5], |twin| twin);
    let stop = t.drive(started);
    assert_eq!(stop.state, P::AtBreakpoint);
    assert_eq!(
        t.inspection().targets.entries,
        [TargetEntry {
            role: name("probe"),
            last: None,
        }]
    );
    let failed = t.command(stop.token, A::Continue);
    assert_eq!(failed.state, P::AtFailure);
    assert_eq!(failed.step.as_ref().map(|s| s.line), Some(7));
    let i = t.inspection();
    assert_eq!(i.targets.entries.len(), 1);
    let target = &i.targets.entries[0];
    assert_eq!(target.role, name("probe"));
    let last = target.last.as_ref().unwrap();
    assert_eq!(last.outcome, ActionOutcome::Issued(LineOutcome::Done));
    let state = last.state.as_ref().unwrap();
    assert_eq!(state.field, name("state"));
    assert_eq!(
        state.value,
        hbs_record::LineValue::Known(hbs_schema::Value::Word(name("halted")))
    );
}

/// A target whose driver did not answer: the read of `state` failed, the run is held at that
/// error, and the inspection says the read's outcome with no state. The slip: an unanswered
/// read shown as a state, or as no read at all.
#[test]
fn a_target_whose_state_read_failed_has_its_outcome_and_no_state() {
    let (mut t, started) = Trial::open(TARGET, vec![], |twin| {
        twin.on_call(|call, now| {
            if call.member.as_str() == "state" {
                Hooked::Instead(Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Failed {
                        detail: hbs_schema::Detail {
                            kind: "probe_gone".into(),
                            text: None,
                        },
                    },
                    at: point(now),
                })
            } else {
                Hooked::Twin
            }
        })
    });
    let held = t.drive(started);
    assert_eq!(held.state, P::AtFailure);
    assert_eq!(held.step.as_ref().map(|s| s.line), Some(6));
    let i = t.inspection();
    let last = i.targets.entries[0].last.as_ref().unwrap();
    assert_eq!(last.outcome, ActionOutcome::Issued(LineOutcome::Failed));
    assert_eq!(last.state, None);
}
