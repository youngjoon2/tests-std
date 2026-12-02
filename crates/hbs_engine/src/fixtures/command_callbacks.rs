use crate::command::{Active, Answer, Callback, Effect, Input, Invocation, Launch, Waiting};
use crate::{
    CallReply, UnknownCause,
    run::{Context, Run},
    walk::Owner,
};
use crate::{OpenedRole, RunConfig, RunTarget, SessionShape};
use hbs_catalog::{CommandId, Output};
use hbs_schema::fixtures::{digest, name, step, type_name};
use hbs_schema::{EffectClass, Nanos, Origin, Value, ValueType};
fn rig() -> (Context, Run) {
    let registry = std::sync::Arc::new(hbs_catalog::fixtures::registry_demo());
    let dut = std::sync::Arc::new(hbs_bench::fixtures::dut_rig_a());
    let fitted = match crate::fit::bench(&registry, &dut) {
        Ok(fit) => fit,
        Err(e) => panic!("fixture fit: {e:?}"),
    };
    let context = Context {
        plan: None,
        fitted,
        registry,
        dut,
        config: RunConfig {
            target: RunTarget::Bench,
            session: SessionShape::SIMULATOR,
            call_deadline_ms: 5,
        },
    };
    let mut run = Run::new(0);
    run.opened.push(OpenedRole {
        endpoint: "example".into(),
        role: name("cooler"),
        channels: vec!["example".into()],
        ratings: vec![],
        groups: vec![],
    });
    let launch = Launch {
        invocation: Invocation(1),
        command: CommandId {
            name: type_name("demo.spin_sample"),
            major: Some(1),
        },
        pack: type_name("demo"),
        args: vec![],
        roles: vec![(name("fan"), name("cooler"))],
        deadline: Nanos(50),
    };
    run.command = Some(Active {
        launch,
        step: step(&digest('1'), 4, &[]),
        owner: Owner::Test(0),
        start: Nanos(0),
        effects: vec![EffectClass::Observe],
        outputs: vec![],
        waiting: Waiting::Adapter,
        seen: 0,
        evidence: Origin::Unknown,
        computed: None,
    });
    (context, run)
}
fn invoke(formal: &str, member: &str) -> Callback {
    Callback::Invoke {
        formal: name(formal),
        member: name(member),
        args: Vec::new(),
    }
}
fn deliver(
    cx: &Context,
    run: &mut Run,
    id: u64,
    ticket: u64,
    body: Callback,
    at: u64,
) -> Vec<crate::Effect> {
    let mut out = vec![];
    assert!(
        run.command_input(
            cx,
            Input::Callback {
                invocation: Invocation(id),
                ticket,
                body,
                now: Nanos(at)
            },
            &mut out
        )
        .is_ok()
    );
    out
}
#[test]
fn only_the_bound_role_and_declared_effect_can_make_a_checked_call() {
    let (cx, mut run) = rig();
    for (id, ticket, body) in [
        (2, 1, invoke("fan", "speed")),
        (1, 1, invoke("cooler", "speed")),
        (1, 3, invoke("fan", "unlisted")),
        (
            1,
            4,
            Callback::Wait {
                duration: Nanos(49),
            },
        ),
    ] {
        let out = deliver(&cx, &mut run, id, ticket, body, 1);
        assert!(
            matches!(out.as_slice(),[crate::Effect::Command(e)] if matches!(**e,Effect::Answer{answer:Answer::Rejected(_),..}))
        );
        assert_eq!(run.calls, 0);
    }
    let refused = deliver(&cx, &mut run, 1, 5, invoke("fan", "start"), 2);
    assert!(
        matches!(&refused[..],[crate::Effect::Record(hbs_record::EventBody::Action(line)),crate::Effect::Command(e)]
        if line.role==name("cooler") && line.verb==name("start") && line.step==step(&digest('1'),4,&[])
        && line.args.is_empty() && line.t.is_none() && matches!(line.outcome,hbs_record::ActionOutcome::Refused(hbs_record::RefusalError::EffectRefused{..}))
        && matches!(&**e,Effect::Answer{answer:Answer::Rejected(d),..} if d.kind=="effect_refused"))
    );
    assert_eq!(run.calls, 0);
    let sent = deliver(&cx, &mut run, 1, 6, invoke("fan", "speed"), 2);
    assert!(
        matches!(sent.as_slice(),[crate::Effect::Call{call,..}] if call.parts().role==name("cooler") && call.parts().member==name("speed") && call.parts().effect==EffectClass::Observe)
    );
    let repeated = deliver(&cx, &mut run, 1, 7, invoke("fan", "speed"), 3);
    assert!(
        matches!(repeated.as_slice(),[crate::Effect::Command(e)] if matches!(**e,Effect::Answer{answer:Answer::Rejected(_),..}))
    );
    assert_eq!(run.calls, 1);
    let at_deadline = deliver(&cx, &mut run, 1, 8, invoke("fan", "speed"), 50);
    assert!(
        at_deadline
            .iter()
            .all(|e| !matches!(e, crate::Effect::Call { .. }))
    );
    assert_eq!(run.emergency.unwrap().kind, "deadline");
    assert_eq!(run.calls, 1);
}
#[test]
fn waits_use_the_engine_clock_and_notes_cannot_create_measurement_evidence() {
    let (cx, mut run) = rig();
    let mut out = deliver(
        &cx,
        &mut run,
        1,
        1,
        Callback::Wait { duration: Nanos(7) },
        2,
    );
    assert!(out.is_empty());
    run.command_advance(&cx, &mut out).unwrap();
    assert!(matches!(
        out.as_slice(),
        [crate::Effect::WaitUntil { at: Nanos(9) }]
    ));
    run.pending = crate::run::Pending::Nothing;
    run.now = Nanos(9);
    out.clear();
    run.command_advance(&cx, &mut out).unwrap();
    assert!(
        matches!(out.as_slice(),[crate::Effect::Command(e)] if matches!(**e,Effect::Answer{ticket:1,answer:Answer::Empty,..}))
    );
    let noted = deliver(
        &cx,
        &mut run,
        1,
        2,
        Callback::Record {
            label: "fixture".into(),
            value: Value::Int(42),
        },
        10,
    );
    assert!(
        matches!(&noted[0],crate::Effect::Record(hbs_record::EventBody::CommandValue(note)) if note.origin.is_none() && note.clock==hbs_schema::ClockName::Engine && note.at==Nanos(10))
    );
    assert!(
        matches!(&noted[1],crate::Effect::Command(e) if matches!(**e,Effect::Answer{ticket:2,answer:Answer::Empty,..}))
    );
    assert_eq!(run.calls, 0);
}
#[test]
fn output_requires_the_declared_unit_origin_ceiling_and_callback_evidence() {
    let (cx, mut run) = rig();
    let active = run.command.as_mut().unwrap();
    let volts = hbs_schema::fixtures::volts(12, 0);
    active.outputs.push(Output {
        name: name("sense"),
        unit: Some(volts.unit.clone()),
        value_type: ValueType::Quantity(volts.unit.dimension.clone()),
        origin: Some(Origin::Measured),
        class: Some(hbs_catalog::ReadingClass::Level),
    });
    let observed = crate::Observed {
        name: name("sense"),
        value: Value::Quantity(volts),
        origin: Origin::Measured,
        t: hbs_schema::TimeInterval {
            earliest: Some(Nanos(1)),
            latest: Nanos(3),
        },
        clock: hbs_schema::ClockName::Engine,
    };
    let reply = |v: Vec<crate::Observed>| CallReply::Done { values: v };
    let unknown = |r: CallReply| {
        matches!(
            r,
            CallReply::Unknown {
                cause: UnknownCause::NotUnderstood,
                ..
            }
        )
    };
    assert!(unknown(active.outputs(&cx, reply(vec![observed.clone()]))));
    active.evidence = Origin::Measured;
    assert_eq!(
        active.outputs(&cx, reply(vec![observed.clone()])),
        reply(vec![observed.clone()])
    );
    assert!(unknown(active.outputs(&cx, reply(vec![]))));
    assert!(unknown(
        active.outputs(&cx, reply(vec![observed.clone(), observed.clone()]))
    ));
    let mut bad = observed.clone();
    bad.name = name("other");
    assert!(unknown(active.outputs(&cx, reply(vec![bad]))));
    let mut bad = observed.clone();
    bad.value = Value::Bool(true);
    assert!(unknown(active.outputs(&cx, reply(vec![bad]))));
    active.outputs[0].origin = Some(Origin::Acknowledged);
    assert!(unknown(active.outputs(&cx, reply(vec![observed]))));
}

#[test]
fn pending_pause_allows_the_current_command_to_complete_its_checked_callback() {
    let (cx, mut run) = rig();
    run.control.pause_requested = true;
    let outputs = deliver(&cx, &mut run, 1, 1, invoke("fan", "speed"), 1);
    assert!(
        matches!(&outputs[..],[crate::Effect::Call{call,..}] if call.parts().member==name("speed"))
    );
    assert!(run.control.pause_requested);
    assert_eq!(run.calls, 1);
}

/// FR-FNA-25 (FX-ENG4): the `let` line of `let s = call demo.spin_sample …` names the command
/// as its `command_value` lines spell it (`name@major`) and the output it took, with the value
/// and the origin the command gave and the command's interval on the engine clock. Catches the
/// old walk, which filled the name and wrote no line, a command spelled without its major, and
/// an origin or time invented for the line.
#[test]
fn the_let_of_a_command_output_names_the_command_and_its_output() {
    let seen = crate::Observed {
        name: name("speed"),
        value: Value::Int(1200),
        origin: Origin::Acknowledged,
        t: hbs_schema::TimeInterval {
            earliest: Some(Nanos(3)),
            latest: Nanos(4),
        },
        clock: hbs_schema::ClockName::Engine,
    };
    let id = CommandId {
        name: type_name("demo.spin_sample"),
        major: Some(1),
    };
    let at = hbs_schema::TimeSpan {
        start: Nanos(2),
        end: Nanos(5),
    };
    let line = crate::walk::output_let(
        step(&digest('1'), 4, &[]),
        name("s"),
        &id,
        &seen,
        at,
        hbs_schema::ClockName::Engine,
        None,
    );
    assert_eq!(
        line,
        hbs_record::EventBody::Let(hbs_record::LetEvent {
            step: step(&digest('1'), 4, &[]),
            name: name("s"),
            source: hbs_record::LetSource::Command {
                command: "demo.spin_sample@1".to_owned(),
                output: name("speed"),
            },
            value: Value::Int(1200).into(),
            origin: Some(Origin::Acknowledged),
            computed_from: None,
            evidence: Some(hbs_schema::TimeInterval {
                earliest: Some(Nanos(2)),
                latest: Nanos(5),
            }),
            clock: Some(hbs_schema::ClockName::Engine),
        })
    );
}
