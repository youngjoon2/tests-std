#![cfg(test)]
use crate::{
    harness::{Port, Twin, engine, time_of},
    stage_two::{Case, started_for},
};
use hbs_engine::{
    DebugAction as A, DebugPhase as P, DebugPosition, Effect, Engine, EngineError, Input,
};
use hbs_record::{EventBody, ScopeKind};
use hbs_schema::{ClockName, Nanos, ScopeSeg, StepRef};

const PROGRAM: &str = "uses supply main\n\ngroup check\n  param psu supply\n  expect psu.output == off\n\ntest Walk\n  call check psu=main\n  wait 3 ms\n  teardown\n    main.off\n";
struct Trial {
    engine: Engine,
    twin: Twin,
    now: Nanos,
    calls: Vec<String>,
    record: Vec<EventBody>,
}
impl Trial {
    fn open(text: &str, on_failure: bool) -> (Self, Input, StepRef) {
        let case = Case::ecu(&[text]);
        let plan = case.plan();
        let call = StepRef {
            input: crate::stage_two::file(0),
            line: 8,
            path: vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(8)],
        };
        let mut engine = engine(plan.clone(), &case.registry, &case.dut);
        let twin = Twin::new(&case.registry, &case.dut, Some(&case.model));
        let started = started_for(&twin, &plan, &case.registry, &case.dut, &mut |_| {});
        let mut invalid = call.clone();
        invalid.line = 99;
        assert!(engine.configure_debug(vec![invalid], false).is_err());
        assert!(
            engine
                .configure_debug(vec![call.clone(), call.clone()], false)
                .is_err()
        );
        engine
            .configure_debug(
                if on_failure {
                    vec![]
                } else {
                    vec![call.clone()]
                },
                on_failure,
            )
            .unwrap();
        (
            Self {
                engine,
                twin,
                now: Nanos(0),
                calls: vec![],
                record: vec![],
            },
            started,
            call,
        )
    }
    fn drive(&mut self, mut input: Input) -> DebugPosition {
        for _ in 0..100 {
            self.now = time_of(&input, self.now);
            let mut answer = None;
            for effect in self.engine.handle(input).unwrap() {
                match effect {
                    Effect::Record(body) => self.record.push(body),
                    Effect::Call { call, .. } => {
                        self.calls.push(call.parts().member.as_str().into());
                        answer = Some(self.twin.call(call.parts(), self.now));
                    }
                    Effect::StoreSafePlan {
                        role,
                        revision,
                        entries,
                    } => answer = Some(self.twin.store(&role, revision, &entries, self.now)),
                    Effect::Safe { role } => answer = Some(self.twin.safe(&role, self.now)),
                    Effect::WaitUntil { at } => answer = Some(self.twin.wait(at, self.now)),
                    Effect::Finished(_) => {}
                    other => panic!("unexpected effect {other:?}"),
                }
            }
            let Some(next) = answer else {
                return self.engine.debug_position().unwrap();
            };
            input = next;
        }
        panic!("run did not suspend or finish within 100 inputs")
    }
    fn command(&mut self, token: u64, action: A) -> DebugPosition {
        self.drive(Input::Debug {
            now: self.now,
            token,
            action: Box::new(action),
        })
    }
}

#[test]
fn suspend_before_dispatch_step_into_the_group_then_leave_it_and_refuse_the_old_token() {
    let (mut t, started, call) = Trial::open(PROGRAM, false);
    let held = t.drive(started);
    assert_eq!(
        (held.state, held.clock, held.at, held.step.as_ref()),
        (P::AtBreakpoint, ClockName::Virtual, Nanos(0), Some(&call))
    );
    assert!(t.calls.is_empty());
    let inner = t.command(held.token, A::StepIn);
    assert_eq!(inner.state, P::Paused);
    assert_eq!(inner.step.as_ref().unwrap().line, 5);
    assert_eq!(inner.step.as_ref().unwrap().path, call.path);
    assert!(t.calls.is_empty());
    assert!(
        matches!(t.record.iter().rev().find(|e|matches!(e,EventBody::Enter(_))),Some(EventBody::Enter(e)) if e.scope==ScopeKind::Call && e.title.as_deref()==Some("check"))
    );
    let stale = Input::Debug {
        now: t.now,
        token: held.token,
        action: Box::new(A::Continue),
    };
    assert!(
        matches!(t.engine.handle(stale),Err(EngineError::DebugRejected{detail}) if detail=="stale_debug_token")
    );
    assert_eq!(t.engine.debug_position().unwrap(), inner);
    let outside = t.command(inner.token, A::StepOut);
    assert_eq!(outside.step.unwrap().line, 9);
    assert_eq!(t.calls, ["output"]);
    assert_eq!(t.command(outside.token, A::Stop).state, P::Ended);
    assert!(t.calls.iter().any(|v| v == "off"));
}

#[test]
fn stepping_over_the_group_skips_its_body_and_replacement_cannot_reuse_a_token() {
    let (mut t, started, _) = Trial::open(PROGRAM, false);
    let held = t.drive(started);
    let replaced = t.command(held.token, A::ReplaceBreakpoints(vec![]));
    assert!(replaced.token > held.token);
    let outer = t.command(replaced.token, A::StepOver);
    assert_eq!(outer.step.unwrap().line, 9);
    assert_eq!(t.calls, ["output"]);
    assert_eq!(t.command(outer.token, A::Continue).state, P::Ended);
}

#[test]
fn hold_after_the_failed_read_precedes_any_cleanup_and_control_loss_escapes_the_hold() {
    use hbs_record::ControlLoss;
    let (mut t, started, _) = Trial::open(&PROGRAM.replace("== off", "== on"), true);
    let held = t.drive(started);
    assert_eq!(held.state, P::AtFailure);
    assert_eq!(held.step.unwrap().line, 5);
    assert_eq!(t.calls, ["output"]);
    assert!(
        !t.record
            .iter()
            .any(|e| matches!(e,EventBody::Leave(leave) if leave.scope==ScopeKind::Call))
    );
    let lost = Input::Safety(Box::new(hbs_engine::SafetyInput::ControlLost {
        now: t.now,
        reason: ControlLoss::Eof,
    }));
    assert_eq!(t.drive(lost).state, P::Ended);
    assert!(
        t.record
            .iter()
            .any(|e| matches!(e,EventBody::ControlLost(v) if v.reason==ControlLoss::Eof))
    );
    assert!(t.record.iter().any(|e| matches!(e, EventBody::EndState(_))));
}

#[test]
fn resuming_a_failed_check_preserves_the_failed_scope_and_skips_its_remaining_body() {
    for action in [A::Continue, A::StepIn, A::StepOver, A::StepOut, A::Stop] {
        for text in [
            PROGRAM.replace("== off","== on"),
            "uses supply main\n\nsetup\n  expect main.output == on\n\nteardown\n  main.off\n\ntest Walk\n  main.set voltage=12V limit=2A\n".into(),
        ] {
            let (mut t,started,_) = Trial::open(&text,true);
            let held = t.drive(started);
            assert_eq!(held.state,P::AtFailure);
            assert_eq!(t.calls,["output"]);
            let mut pos=t.command(held.token,action.clone());
            if pos.state!=P::Ended {
                assert_eq!(pos.state,P::Paused,"{action:?}: {pos:?}");
                pos=t.command(pos.token,A::Continue);
            }
            assert_eq!(pos.state,P::Ended,"{action:?}");
            assert!(!t.calls.iter().any(|c|c=="set"));
            assert!(!t.record.iter().any(|e|matches!(e,EventBody::Wait(w) if w.step.line==9)));
            assert!(t.record.iter().any(|e|matches!(e,EventBody::Leave(l) if matches!(l.flow,hbs_record::Flow::StoppedOnFail|hbs_record::Flow::FileSetupFailed))), "{action:?} {text} {:?}", t.record.iter().filter_map(|e| if let EventBody::Leave(l)=e{Some((&l.scope,&l.flow))}else{None}).collect::<Vec<_>>());
            assert!(t.record.iter().any(|e|matches!(e,EventBody::EndState(_))));
            assert!(t.calls.iter().any(|c|c=="off"),"{action:?}: {:?}",t.calls);
        }
    }
}

/// FX-STOP (FR judgment D-1): a Stop of a debug run is the same line as a run's stop. At the
/// breakpoint before the group call the stop stands at the call, the cleanup runs, and the
/// record folds with the test aborted by the stop and exit 2. The old engine wrote no stop line:
/// the test folded to 미평가 without a reason a person could see, and the run to exit 0.
#[test]
fn a_debug_stop_at_a_breakpoint_is_the_stop_line_of_any_run() {
    let (mut t, started, call) = Trial::open(PROGRAM, false);
    let held = t.drive(started);
    assert_eq!(held.state, P::AtBreakpoint);
    assert_eq!(t.command(held.token, A::Stop).state, P::Ended);
    assert!(t.calls.iter().any(|v| v == "off"));
    let stops: Vec<_> = t
        .record
        .iter()
        .filter_map(|e| match e {
            EventBody::Stop(stop) => Some((stop.kind, stop.step.clone(), stop.clock)),
            _ => None,
        })
        .collect();
    assert_eq!(stops.len(), 1, "{:#?}", t.record);
    assert_eq!(stops[0].0, hbs_record::StopKind::Stop);
    assert_eq!(stops[0].1.as_ref().map(|step| step.line), Some(call.line));
    assert_eq!(stops[0].2, ClockName::Virtual);
    let Some(EventBody::Header(mut header)) = hbs_record::fixtures::events_pass()
        .into_iter()
        .next()
        .map(|e| e.body)
    else {
        panic!("events_pass() has no header");
    };
    header.record = hbs_record::RECORD_VERSION;
    let events: Vec<_> = std::iter::once(EventBody::Header(header))
        .chain(t.record.iter().cloned())
        .chain(std::iter::once(EventBody::Tail))
        .zip(0u64..)
        .map(|(body, n)| hbs_record::Event {
            n,
            source: hbs_schema::Source::Simulated,
            body,
            redacted: None,
        })
        .collect();
    let result = hbs_record::fold(&events).unwrap_or_else(|e| panic!("{e:?} {:#?}", t.record));
    assert_eq!(result.tests[0].verdict, hbs_schema::Verdict::Aborted);
    assert_eq!(result.tests[0].stopped, Some(hbs_record::StopKind::Stop));
    assert_eq!(
        hbs_record::exit_code(&result),
        hbs_record::ExitCode::Errored
    );
}
