//! The inputs the engine does not take (description document, section 4.4): every input that
//! does not answer the outstanding exchange is `UnexpectedInput`, and the engine stays as it
//! was: a run whose every step is probed with such inputs gives the same effects as the run
//! without them. After `Finished` every input is `AlreadyFinished`.

use hbs_bench::fixtures::{dut_board_a, dut_board_a_foreign, sim_board_a, sim_board_a_foreign};
use hbs_bench::{DutProfile, SimModel};
use hbs_catalog::fixtures::registry_std;
use hbs_engine::{
    CallReply, CallSerial, EngineError, ExchangeOutcome, Input, OpenedRole, Outstanding,
    StreamBatch, UnknownCause,
};
use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::{
    runnable_fail_current, runnable_fail_teardown, runnable_foreign_setpoint, runnable_nothing,
    runnable_pass,
};
use hbs_record::StreamRef;
use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, TimeSpan};

use crate::harness::{
    Asked, Hooked, Ran, Twin, detail, drive, drive_probed, engine, point, started,
};

fn done() -> CallReply {
    CallReply::Done { values: Vec::new() }
}

fn lost(now: Nanos, outstanding: Outstanding) -> Input {
    Input::PortLost {
        detail: detail("stdout_closed", None),
        now,
        outstanding,
    }
}

fn earlier(now: Nanos) -> Option<Nanos> {
    now.0.checked_sub(1).map(Nanos)
}

/// The inputs that do not answer what the engine asked, at the engine clock `now`.
pub fn wrong_inputs(asked: &Asked, now: Nanos) -> Vec<Input> {
    let main = name("main");
    let reached = Input::TimeReached {
        now: Nanos(now.0 + 1),
    };
    let store = Input::SafePlanResult {
        role: main.clone(),
        revision: 1,
        outcome: ExchangeOutcome::Done,
    };
    let safe = Input::SafeResult {
        sessions: Vec::new(),
        role: main.clone(),
        outcome: ExchangeOutcome::Done,
        channels: Vec::new(),
        at: point(now),
    };
    let again = started(&["main"]);
    let mut wrong = match asked {
        Asked::Call(call) => {
            let mut wrong = vec![
                Input::Reply {
                    serial: CallSerial(call.serial.0 + 1),
                    reply: done(),
                    at: point(now),
                },
                Input::Reply {
                    serial: call.serial,
                    reply: done(),
                    at: TimeSpan {
                        start: Nanos(now.0 + 2),
                        end: Nanos(now.0 + 1),
                    },
                },
                reached,
                store,
                safe,
                again,
                lost(now, Outstanding::None),
            ];
            if let Some(before) = earlier(now) {
                wrong.push(Input::Reply {
                    serial: call.serial,
                    reply: done(),
                    at: TimeSpan {
                        start: before,
                        end: now,
                    },
                });
                wrong.push(lost(before, Outstanding::Written(UnknownCause::ReplyLost)));
            }
            wrong
        }
        Asked::Store(role, revision, _) => vec![
            Input::SafePlanResult {
                role: role.clone(),
                revision: revision + 1,
                outcome: ExchangeOutcome::Done,
            },
            Input::SafePlanResult {
                role: name("aux"),
                revision: *revision,
                outcome: ExchangeOutcome::Done,
            },
            Input::Reply {
                serial: CallSerial(1),
                reply: done(),
                at: point(now),
            },
            reached,
            safe,
            again,
            lost(now, Outstanding::None),
        ],
        Asked::Safe(role) => vec![
            Input::SafeResult {
                sessions: Vec::new(),
                role: name("aux"),
                outcome: ExchangeOutcome::Done,
                channels: Vec::new(),
                at: point(now),
            },
            Input::SafeResult {
                sessions: Vec::new(),
                role: role.clone(),
                outcome: ExchangeOutcome::Done,
                channels: Vec::new(),
                at: TimeSpan {
                    start: Nanos(now.0 + 2),
                    end: Nanos(now.0 + 1),
                },
            },
            Input::Reply {
                serial: CallSerial(1),
                reply: done(),
                at: point(now),
            },
            reached,
            store,
            again,
            lost(now, Outstanding::None),
        ],
        Asked::Wait(at) => {
            let mut wrong = vec![
                Input::TimeReached {
                    now: Nanos(at.0 - 1),
                },
                Input::Reply {
                    serial: CallSerial(1),
                    reply: done(),
                    at: point(now),
                },
                store,
                safe,
                again,
            ];
            if let Some(before) = earlier(now) {
                wrong.push(lost(before, Outstanding::None));
            }
            wrong
        }
        // The stage-1 runs subscribe to nothing and put no barrier.
        Asked::Finished(_) | Asked::Subscribe(..) | Asked::Mark(_) => Vec::new(),
    };
    // Bundle B (contract 29d): a barrier answer no barrier asked for, a message of a stream
    // the run did not subscribe, a subscription answer no subscription asked for.
    if !matches!(asked, Asked::Finished(_) | Asked::Mark(_)) {
        wrong.push(Input::Marked {
            stream: StreamRef(1),
            outcome: ExchangeOutcome::Done,
            mark_seq: Some(0),
            at: point(now),
        });
    }
    if !matches!(asked, Asked::Finished(_)) {
        wrong.push(Input::Stream {
            stream: StreamRef(1),
            batch: StreamBatch {
                unknown_fields: Vec::new(),
                seq: 1,
                items: Vec::new(),
                through: None,
            },
            at: now,
        });
    }
    if !matches!(asked, Asked::Finished(_) | Asked::Subscribe(..)) {
        wrong.push(Input::Subscribed {
            stream: StreamRef(1),
            outcome: ExchangeOutcome::Done,
            at: point(now),
        });
    }
    // A written request is lost with its reply or with its deadline, never for another cause.
    if !matches!(asked, Asked::Finished(_)) {
        for cause in [
            UnknownCause::AdapterSaidUnknown,
            UnknownCause::Io,
            UnknownCause::NotUnderstood,
        ] {
            wrong.push(lost(now, Outstanding::Written(cause)));
        }
    }
    wrong
}

fn twin_run(plan: RunnablePlan, dut: DutProfile, model: SimModel, probed: bool) -> Ran {
    let registry = registry_std();
    let mut engine = engine(plan, &registry, &dut);
    let mut twin = Twin::new(&registry, &dut, Some(&model));
    let ran = if probed {
        drive_probed(
            &mut engine,
            started(&["main"]),
            &mut twin,
            &mut wrong_inputs,
        )
    } else {
        drive(&mut engine, started(&["main"]), &mut twin)
    };
    // After the end, nothing is taken.
    let after = [
        started(&["main"]),
        Input::TimeReached {
            now: Nanos(u64::MAX),
        },
        lost(Nanos(u64::MAX), Outstanding::None),
        Input::Safety(Box::new(hbs_engine::SafetyInput::Control {
            now: Nanos(u64::MAX),
            control: hbs_engine::SessionControl::Stop,
        })),
        Input::Safety(Box::new(hbs_engine::SafetyInput::Control {
            now: Nanos(u64::MAX),
            control: hbs_engine::SessionControl::Safety,
        })),
        Input::Safety(Box::new(hbs_engine::SafetyInput::Wake {
            now: Nanos(u64::MAX),
        })),
    ];
    for input in after {
        assert_eq!(engine.handle(input), Err(EngineError::AlreadyFinished));
        assert!(engine.is_finished());
    }
    ran
}

/// Every step of these runs is probed with the inputs that do not answer it; each is refused,
/// and the runs give exactly the effects of the runs that were not probed.
#[test]
fn inputs_that_do_not_answer_are_refused_and_change_nothing() {
    for (plan, dut, model) in [
        (
            runnable_pass as fn() -> RunnablePlan,
            dut_board_a(),
            sim_board_a(),
        ),
        (runnable_fail_current, dut_board_a(), sim_board_a()),
        (runnable_fail_teardown, dut_board_a(), sim_board_a()),
        (
            runnable_foreign_setpoint,
            dut_board_a_foreign(),
            sim_board_a_foreign(),
        ),
    ] {
        let plain = twin_run(plan(), dut.clone(), model.clone(), false);
        let probed = twin_run(plan(), dut, model, true);
        assert_eq!(probed, plain);
    }
}

/// Before `Started` only `Started` is taken, and only when it opens every role of the plan once,
/// with exactly one channel each (section 4.4 and section 15, 6). A refused `Started` leaves the
/// engine unstarted.
#[test]
fn started_opens_every_role_once_with_one_channel() {
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = engine(runnable_pass(), &registry, &dut);
    let opened = |roles: Vec<(&str, Vec<&str>)>| Input::Started {
        now: Nanos(0),
        opened: roles
            .into_iter()
            .map(|(role, channels)| OpenedRole {
                endpoint: "twin".into(),
                role: name(role),
                channels: channels.into_iter().map(str::to_owned).collect(),
                ratings: Vec::new(),
                groups: Vec::new(),
            })
            .collect(),
    };
    let wrong = [
        Input::Reply {
            serial: CallSerial(1),
            reply: done(),
            at: point(Nanos(0)),
        },
        Input::TimeReached { now: Nanos(0) },
        lost(Nanos(0), Outstanding::None),
        lost(Nanos(0), Outstanding::NotWritten),
        opened(Vec::new()),
        opened(vec![("main", Vec::new())]),
        opened(vec![("main", vec!["1", "2"])]),
        opened(vec![("main", vec!["1"]), ("main", vec!["1"])]),
        opened(vec![("main", vec!["1"]), ("aux", vec!["1"])]),
        opened(vec![("aux", vec!["1"])]),
    ];
    for input in wrong {
        let shown = format!("{input:?}");
        assert!(
            matches!(
                engine.handle(input),
                Err(EngineError::UnexpectedInput { .. })
            ),
            "{shown}"
        );
        assert!(!engine.is_finished());
    }
    let model = sim_board_a();
    let mut twin = Twin::new(&registry, &dut, Some(&model));
    let ran = drive(&mut engine, started(&["main"]), &mut twin);
    let plain = twin_run(runnable_pass(), dut_board_a(), sim_board_a(), false);
    assert_eq!(ran, plain);
}

/// A plan without tests ends at `Started`; its `Started` is held to the same rule.
#[test]
fn a_plan_without_tests_ends_at_started() {
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = engine(runnable_nothing(), &registry, &dut);
    let none = Input::Started {
        now: Nanos(0),
        opened: Vec::new(),
    };
    assert!(matches!(
        engine.handle(none),
        Err(EngineError::UnexpectedInput { .. })
    ));
    let effects = engine.handle(started(&["main"]));
    assert_eq!(
        effects,
        Ok(vec![hbs_engine::Effect::Finished(
            hbs_engine::RunEnd::Completed
        )])
    );
    assert!(engine.is_finished());
}

/// A reply that comes with a late interval moves the engine clock to its end; a wait is never
/// asked for the time the clock already shows.
#[test]
fn the_clock_follows_the_end_of_each_answer() {
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = engine(runnable_pass(), &registry, &dut);
    let model = sim_board_a();
    let mut twin = Twin::new(&registry, &dut, Some(&model)).on_call(|call, now| {
        if call.member.as_str() == "voltage" {
            Hooked::Late(now.0 + 30_000_000)
        } else {
            Hooked::Twin
        }
    });
    let ran = drive(&mut engine, started(&["main"]), &mut twin);
    // `drive` checks that every wait asks for a time after the clock. Every call is sent at or
    // after the end of the answer before it.
    let spans: Vec<TimeSpan> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            hbs_record::EventBody::Read(read) => read.t,
            hbs_record::EventBody::Action(action) => action.t,
            _ => None,
        })
        .collect();
    assert!(spans.iter().any(|t| t.end.0 == t.start.0 + 30_000_000));
    for pair in spans.windows(2) {
        assert!(pair[1].start >= pair[0].end, "{pair:?}");
    }
    assert_eq!(ran.end, hbs_engine::RunEnd::Completed);
}
