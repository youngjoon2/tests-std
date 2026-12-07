//! Package UXR-W3J (contract change UXR-C4, `hbs_engine.md` "UXR-C4"; design 8 "멈춘 자리의 이름",
//! "멈춘 까닭"): the names of a debug halt's place and what stopped a halt at a failure, from the
//! engine's own state on the twin port with hand plans. Nothing is read or computed for them.
#![cfg(test)]
use crate::{
    harness::{Hooked, Port, Twin, engine, point, time_of},
    stage_two::{Case, started_for},
};
use hbs_engine::{
    BindingKind, BindingState, CallReply, DebugAction as A, DebugPhase as P, DebugPosition, Effect,
    Engine, INSPECTION_ENTRIES_MAX, Input, Inspection, MissingWhy, StopCause,
};
use hbs_record::{EventBody, VerdictEvent};
use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, Origin, ScopeSeg, StepRef, Value};

struct Trial {
    engine: Engine,
    twin: Twin,
    now: Nanos,
    /// The record lines the engine gave, in order.
    records: Vec<EventBody>,
}

impl Trial {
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
                records: Vec::new(),
            },
            started,
        )
    }

    /// Answers the engine until it waits for a person (a halt) or ends.
    fn drive(&mut self, mut input: Input) -> DebugPosition {
        for _ in 0..2000 {
            self.now = time_of(&input, self.now);
            let mut answer = None;
            for effect in self.engine.handle(input).unwrap() {
                answer = match effect {
                    Effect::Record(line) => {
                        self.records.push(line);
                        continue;
                    }
                    Effect::Capture { .. } | Effect::Finished(_) => continue,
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
                return self.engine.debug_position().unwrap();
            };
            input = next;
        }
        panic!("the run did not halt or end within 2000 inputs")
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

    /// The `verdict` lines the record took, in order.
    fn verdicts(&self) -> Vec<&VerdictEvent> {
        self.records
            .iter()
            .filter_map(|line| match line {
                EventBody::Verdict(verdict) => Some(verdict),
                _ => None,
            })
            .collect()
    }
}

fn line(at: u32) -> StepRef {
    StepRef {
        input: crate::stage_two::file(0),
        line: at,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    }
}

/// The names, their kinds, lines and states of an inspection, for comparison.
fn names(i: &Inspection) -> Vec<(&str, BindingKind, u32, &BindingState)> {
    i.bindings
        .entries
        .iter()
        .map(|b| (b.name.as_str(), b.kind, b.step.line, &b.state))
        .collect()
}

const NAMES: &str = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  let base = main.voltage\n\ntest Names\n  let v = main.voltage\n  for each level in 9 V, 12 V\n    let l = $level\n  main.on\n  let late = main.current\n  expect main.current > 2.5 A\n  teardown\n    main.off\n\ntest Other\n  let other = main.voltage\n";

/// Acceptance ACC-7.44, the engine's share. At a breakpoint before `main.on` the halt names, in
/// the plan's slot order, the file setup's `let` and the test's: `base` and `v` hold the
/// measured voltage with their origin, the loop variable `level` holds its last round's value
/// with no origin (the plan wrote it), the copy `l` of it holds that value with no origin, and
/// `late` is `Empty` (not reached yet); the other test's `other` is not there, and no stopping
/// verdict. At the failure of `expect main.current > 2.5 A`, `late` holds the measured current,
/// and `stopped_by` is a failure at line 13 with the one verdict line the record took there, the
/// same value. Once the run goes on there is no inspection. The slips: a name of another test
/// listed, a name not reached given a value (0 or the last run's), a loop variable given an
/// origin, the stopping verdict recomputed or of another line, a cause given at a breakpoint.
#[test]
fn a_halt_names_its_test_and_file_names_and_a_failure_its_verdict() {
    let (mut t, started) = Trial::open(NAMES, vec![line(11)], |twin| twin);
    let at_break = t.drive(started);
    assert_eq!(at_break.state, P::AtBreakpoint);
    let i = t.inspection();
    assert_eq!(i.stopped_by, None);
    assert_eq!(i.bindings.omitted, 0);
    let listed = names(&i);
    assert_eq!(
        listed
            .iter()
            .map(|(n, k, l, _)| (*n, *k, *l))
            .collect::<Vec<_>>(),
        [
            ("base", BindingKind::Let, 5),
            ("v", BindingKind::Let, 8),
            ("level", BindingKind::Loop, 9),
            ("l", BindingKind::Let, 10),
            ("late", BindingKind::Let, 12),
        ]
    );
    for (n, _, _, state) in &listed[..2] {
        assert!(
            matches!(
                state,
                BindingState::Value {
                    origin: Some(Origin::Measured),
                    not_known: false,
                    inputs: None,
                    ..
                }
            ),
            "{n}: {state:?}"
        );
    }
    let twelve = |state: &BindingState| match state {
        BindingState::Value {
            value: Value::Quantity(q),
            origin: None,
            ..
        } => q.value.to_string() == "12" && q.unit.symbol == "V",
        _ => false,
    };
    assert!(twelve(listed[2].3), "{:?}", listed[2].3);
    assert!(twelve(listed[3].3), "{:?}", listed[3].3);
    assert_eq!(*listed[4].3, BindingState::Empty);
    let failed = t.command(at_break.token, A::Continue);
    assert_eq!(failed.state, P::AtFailure);
    let i = t.inspection();
    let late = &i.bindings.entries[4];
    assert!(
        matches!(
            &late.state,
            BindingState::Value {
                origin: Some(Origin::Measured),
                ..
            }
        ),
        "{late:?}"
    );
    let stopped = i.stopped_by.clone().expect("a cause at the failure");
    assert_eq!(stopped.cause, StopCause::Failure);
    assert_eq!(stopped.step.as_ref().map(|s| s.line), Some(13));
    let written: Vec<VerdictEvent> = t
        .verdicts()
        .into_iter()
        .filter(|v| v.step.line == 13)
        .cloned()
        .collect();
    assert_eq!(written.len(), 1);
    assert_eq!(stopped.verdicts.entries, written);
    assert_eq!(stopped.verdicts.omitted, 0);
    assert!(stopped.verdicts.entries[0].value.is_some());
    let end = t.command(failed.token, A::Continue);
    assert_eq!(end.state, P::Ended);
    assert_eq!(t.engine.inspection().unwrap(), None);
}

const READ_FAILS: &str = "uses supply main\n\ntest Fails\n  main.set voltage=12V limit=2A\n  let v = main.voltage\n  let w = $v\n  teardown\n    main.off\n";

/// A `let` whose read did not end `done` stops the test with an error: the halt names `v` as
/// `Missing(Errored)` and `w` (after it, not reached) as `Empty`; `stopped_by` is an error at
/// the `let` line with no verdict line (an action stopped it, not a verdict). The slips: a
/// failed read's name given a value or shown as not reached, the error read as a failure, a
/// verdict line invented for a read.
#[test]
fn a_let_whose_read_failed_is_missing_and_its_stop_an_error_without_a_verdict() {
    let (mut t, started) = Trial::open(READ_FAILS, vec![], |twin| {
        twin.on_call(|call, now| {
            if call.member.as_str() == "voltage" {
                Hooked::Instead(Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Failed {
                        detail: hbs_schema::Detail {
                            kind: "supply_gone".into(),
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
    let i = t.inspection();
    let listed = names(&i);
    assert_eq!(
        listed
            .iter()
            .map(|(n, _, l, s)| (*n, *l, (*s).clone()))
            .collect::<Vec<_>>(),
        [
            ("v", 5, BindingState::Missing(MissingWhy::Errored)),
            ("w", 6, BindingState::Empty),
        ]
    );
    let stopped = i.stopped_by.expect("a cause at the failure");
    assert_eq!(stopped.cause, StopCause::Error);
    assert_eq!(stopped.step.as_ref().map(|s| s.line), Some(5));
    assert!(stopped.verdicts.entries.is_empty());
    assert_eq!(stopped.verdicts.omitted, 0);
}

/// More names than the bound: the first [`INSPECTION_ENTRIES_MAX`] in the plan's order and the
/// rest counted. The slips: the list cut in silence, or past the bound.
#[test]
fn names_past_the_bound_are_counted() {
    let count = INSPECTION_ENTRIES_MAX + 6;
    let mut text = String::from("uses supply main\n\ntest Many\n  main.set voltage=12V limit=2A\n");
    for at in 0..count {
        text.push_str(&format!("  let v{at} = main.voltage\n"));
    }
    text.push_str("  main.on\n  teardown\n    main.off\n");
    let stop_at = u32::try_from(5 + count).unwrap();
    let (mut t, started) = Trial::open(&text, vec![line(stop_at)], |twin| twin);
    let held = t.drive(started);
    assert_eq!(held.state, P::AtBreakpoint);
    let i = t.inspection();
    assert_eq!(i.bindings.entries.len(), INSPECTION_ENTRIES_MAX);
    assert_eq!(i.bindings.omitted, 6);
    assert_eq!(i.bindings.entries[0].name, name("v0"));
    assert_eq!(
        i.bindings.entries[INSPECTION_ENTRIES_MAX - 1].name,
        name(&format!("v{}", INSPECTION_ENTRIES_MAX - 1))
    );
}

/// Fix round 1 (F1): a halt in a loop's second round, before the round's `let` ran, gives that
/// `let` as not reached (`Empty`), not the first round's value; the loop variable is this round's
/// value. After the line ran the name holds this round's value. The slips: an earlier round's
/// value given as this round's, the loop variable of the earlier round, the walk's own value
/// changed (the round's `let` would then read nothing).
#[test]
fn a_loop_rounds_let_is_not_reached_until_it_runs_in_that_round() {
    let (mut t, started) = Trial::open(NAMES, vec![line(10)], |twin| twin);
    let first = t.drive(started);
    assert_eq!(first.state, P::AtBreakpoint);
    let named = |i: &Inspection, wanted: &str| {
        i.bindings
            .entries
            .iter()
            .find(|b| b.name.as_str() == wanted)
            .map(|b| b.state.clone())
            .unwrap_or_else(|| panic!("no {wanted}"))
    };
    let volts = |state: &BindingState| match state {
        BindingState::Value {
            value: Value::Quantity(q),
            ..
        } => Some(q.value.to_string()),
        _ => None,
    };
    let i = t.inspection();
    assert_eq!(volts(&named(&i, "level")).as_deref(), Some("9"));
    assert_eq!(named(&i, "l"), BindingState::Empty);
    let second = t.command(first.token, A::Continue);
    assert_eq!(second.state, P::AtBreakpoint);
    let i = t.inspection();
    assert_eq!(volts(&named(&i, "level")).as_deref(), Some("12"));
    assert_eq!(
        named(&i, "l"),
        BindingState::Empty,
        "the first round's value"
    );
    // Stepping over the round's `let` gives it this round's value.
    let after = t.command(second.token, A::StepOver);
    assert_eq!(after.state, P::Paused);
    let i = t.inspection();
    assert_eq!(volts(&named(&i, "l")).as_deref(), Some("12"));
}

const NESTED: &str = "uses supply main\n\ntest Nested\n  main.set voltage=12V limit=2A\n  for each a in 1, 2\n    wait 10 ms\n    for each b in 9 V, 12 V\n      let c = $b\n  teardown\n    main.off\n";

/// Fix round 2 (F1): in the outer loop's second round, before its inner loop began again, the
/// inner loop's variable `b` and the inner `let` `c` are not reached in that round (`Empty`),
/// not the values the first outer round's last inner round left; the outer variable `a` is the
/// second round's. The slips: an inner loop's variable of an earlier outer round given as this
/// round's, the outer variable of the first round.
#[test]
fn an_inner_loops_variable_is_not_reached_in_a_new_outer_round() {
    let (mut t, started) = Trial::open(NESTED, vec![line(6)], |twin| twin);
    let first = t.drive(started);
    assert_eq!(first.state, P::AtBreakpoint);
    let states = |i: &Inspection| {
        i.bindings
            .entries
            .iter()
            .map(|b| (b.name.as_str().to_owned(), b.state.clone()))
            .collect::<Vec<_>>()
    };
    let int = |n: i128| BindingState::Value {
        value: Value::Int(n),
        origin: None,
        not_known: false,
        inputs: None,
    };
    assert_eq!(
        states(&t.inspection()),
        [
            ("a".to_owned(), int(1)),
            ("b".to_owned(), BindingState::Empty),
            ("c".to_owned(), BindingState::Empty),
        ]
    );
    let second = t.command(first.token, A::Continue);
    assert_eq!(second.state, P::AtBreakpoint);
    assert_eq!(
        states(&t.inspection()),
        [
            ("a".to_owned(), int(2)),
            ("b".to_owned(), BindingState::Empty),
            ("c".to_owned(), BindingState::Empty),
        ],
        "the first outer round's inner values"
    );
}

const FAIL_THEN: &str = "uses supply main\n\ntest Fails\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.current > 2.5 A\n  teardown\n    main.off\n\ntest After\n  let first = main.voltage\n  let second = main.voltage\n";

/// Fix round 2 (F4), the contract's tests of the cause: after a halt at a failure (its cause
/// given), the next halt at a breakpoint and the pause after a step have none. The slips: the
/// cause kept past its halt (the debugger's change not clearing it, or the inspection not
/// filtering by the phase), a cause given at a breakpoint or a pause.
#[test]
fn a_cause_belongs_to_its_failure_halt_only() {
    let after = StepRef {
        input: crate::stage_two::file(0),
        line: 11,
        path: vec![ScopeSeg::File, ScopeSeg::Test(2)],
    };
    let (mut t, started) = Trial::open(FAIL_THEN, vec![after], |twin| twin);
    let failed = t.drive(started);
    assert_eq!(failed.state, P::AtFailure);
    assert!(t.inspection().stopped_by.is_some());
    let at_break = t.command(failed.token, A::Continue);
    assert_eq!(at_break.state, P::AtBreakpoint);
    assert_eq!(at_break.step.as_ref().map(|s| s.line), Some(11));
    assert_eq!(t.inspection().stopped_by, None);
    let paused = t.command(at_break.token, A::StepOver);
    assert_eq!(paused.state, P::Paused);
    let i = t.inspection();
    assert_eq!(i.stopped_by, None);
    assert!(matches!(
        i.bindings.entries[0].state,
        BindingState::Value { .. }
    ));
}
