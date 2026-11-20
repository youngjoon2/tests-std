//! The skeleton of contract 29d (description document, section 16.2): what this stage's engine
//! answers with `NotInThisStage`, where in the order of its checks, and that such an answer
//! leaves the engine as it was. The plans of the stage-2 scenarios hold forms of contract 25
//! the engine lowers to nothing of stage 1; a declared safe order and a member of a capability
//! group are declarations its end safing and its guard would leave out; an open that reports
//! ratings or groups gives the guard checks it does not make; the inputs of bundle B answer no
//! effect this engine gives.

use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_board_a, dut_ecu_a, dut_ecu_b, dut_rig_a, sim_board_a};
use hbs_catalog::fixtures::{registry_demo, registry_std, std_registry, supply_v1};
use hbs_catalog::{DeviceType, Registry, Verb};
use hbs_engine::{
    Effect, Engine, EngineError, ExchangeOutcome, Input, ItemIn, OpenedRole, RunEnd, StreamBatch,
    StreamItem, roles_to_open,
};
use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::{
    runnable_demo_fan, runnable_ex_boot_ecu_a, runnable_ex_boot_ecu_b, runnable_pair,
    runnable_pass, runnable_s1_boot, runnable_s2_flash, runnable_s3_cycle, runnable_stream_faults,
    runnable_suite,
};
use hbs_record::{EventBody, StreamRef};
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{ClockName, Nanos, Origin, Rating, TimeInterval, UnitTable, Value};

use crate::harness::{Port, Twin, config, drive, engine, point, started, time_of};

/// The most inputs one probed run takes.
const MOST_INPUTS: usize = 10_000;

fn new(plan: RunnablePlan, registry: Registry, dut: DutProfile) -> Result<Engine, EngineError> {
    Engine::new(plan, Arc::new(registry), Arc::new(dut), config())
}

/// What `Engine::new` answered, without the engine.
fn answer(plan: RunnablePlan, registry: Registry, dut: DutProfile) -> Result<(), EngineError> {
    new(plan, registry, dut).map(|_| ())
}

fn registry_of(kind: DeviceType) -> Registry {
    match Registry::new(vec![kind], UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("a registry of one type: {error:?}"),
    }
}

/// `supply@1` of stage 1 with `change` made to it.
fn supply_with(change: impl FnOnce(&mut DeviceType)) -> Registry {
    let mut kind = supply_v1();
    change(&mut kind);
    registry_of(kind)
}

fn verb_mut<'k>(kind: &'k mut DeviceType, verb: &str) -> &'k mut Verb {
    match kind
        .verbs
        .iter_mut()
        .find(|candidate| candidate.name.as_str() == verb)
    {
        Some(found) => found,
        None => panic!("supply@1 has the verb {verb}"),
    }
}

/// `supply@1` of stage 1 with the verb or reading `member` in the capability group `extra`.
fn in_a_group(member: &str) -> Registry {
    supply_with(|kind| {
        let group = Some(name("extra"));
        if let Some(verb) = kind
            .verbs
            .iter_mut()
            .find(|candidate| candidate.name.as_str() == member)
        {
            verb.group = group;
        } else if let Some(reading) = kind
            .readings
            .iter_mut()
            .find(|candidate| candidate.name.as_str() == member)
        {
            reading.group = group;
        } else {
            panic!("supply@1 has the member {member}");
        }
    })
}

/// One input of each kind of bundle B, at the engine clock `now`.
fn bundle_b(now: Nanos) -> Vec<Input> {
    let stream = StreamRef(1);
    let item = StreamItem {
        values: vec![(name("line"), Value::Text("BOOT OK".to_owned()))],
        origin: Origin::Measured,
        t: TimeInterval {
            earliest: Some(now),
            latest: now,
        },
        clock: ClockName::Virtual,
    };
    vec![
        Input::Subscribed {
            stream,
            outcome: ExchangeOutcome::Done,
            at: point(now),
        },
        Input::Marked {
            stream,
            outcome: ExchangeOutcome::Done,
            mark_seq: Some(0),
            at: point(now),
        },
        Input::Stream {
            stream,
            batch: StreamBatch {
                seq: 1,
                items: vec![ItemIn::Understood(item), ItemIn::Raw("{}".to_owned())],
                through: Some((now, ClockName::Virtual)),
            },
            at: now,
        },
    ]
}

/// The plan of every runnable stage-2 scenario of contract 25, with the registry and the
/// profile it was built against, is not in this stage. Under the code before contract 29d its
/// first role did not fit (`ContextMismatch`).
#[test]
fn every_runnable_stage_two_scenario_is_not_in_this_stage() {
    let cases: [(&str, RunnablePlan, Registry, DutProfile); 9] = [
        ("s1_boot", runnable_s1_boot(), std_registry(), dut_ecu_a()),
        ("s2_flash", runnable_s2_flash(), std_registry(), dut_ecu_a()),
        ("s3_cycle", runnable_s3_cycle(), std_registry(), dut_ecu_a()),
        ("suite", runnable_suite(), std_registry(), dut_ecu_a()),
        (
            "stream_faults",
            runnable_stream_faults(),
            std_registry(),
            dut_ecu_a(),
        ),
        ("pair", runnable_pair(), std_registry(), dut_ecu_a()),
        (
            "ex_boot_ecu_a",
            runnable_ex_boot_ecu_a(),
            std_registry(),
            dut_ecu_a(),
        ),
        (
            "ex_boot_ecu_b",
            runnable_ex_boot_ecu_b(),
            std_registry(),
            dut_ecu_b(),
        ),
        (
            "demo_fan",
            runnable_demo_fan(),
            registry_demo(),
            dut_rig_a(),
        ),
    ];
    for (id, plan, registry, dut) in cases {
        assert_eq!(
            answer(plan, registry, dut),
            Err(EngineError::NotInThisStage),
            "{id}"
        );
    }
}

/// The stage comes before the fit: a stage-2 plan given declarations it does not fit (the
/// stage-1 registry and profile have no `ign`, `uart` or `probe`) is still `NotInThisStage`,
/// not `ContextMismatch`.
#[test]
fn the_stage_answer_comes_before_the_fit() {
    assert_eq!(
        answer(runnable_s1_boot(), registry_std(), dut_board_a()),
        Err(EngineError::NotInThisStage)
    );
    assert_eq!(
        answer(runnable_suite(), registry_std(), dut_board_a()),
        Err(EngineError::NotInThisStage)
    );
}

/// A selection that leaves a test out is not in this stage, before the fit: this engine runs
/// every test, so taking the plan would run a test the selection left out. The selection of
/// every test is the plan as stage 1 runs it. `roles_to_open` answers the same and, for every
/// test, the roles of the plan in plan order (package S2-C3 row j0, section 16.9).
/// Catches: an engine that takes a selection and runs every test anyway, a selection check
/// after the fit, roles to open that are not the plan's in its order.
#[test]
fn a_selection_that_leaves_a_test_out_is_not_in_this_stage() {
    let every = runnable_pass();
    assert_eq!(every.selected(), [0]);
    assert_eq!(answer(every.clone(), registry_std(), dut_board_a()), Ok(()));
    assert_eq!(roles_to_open(&every), Ok(vec![name("main")]));
    let Ok(none) = every.with_selected(Vec::new()) else {
        panic!("an empty selection is a selection");
    };
    assert_eq!(
        answer(none.clone(), registry_std(), dut_board_a()),
        Err(EngineError::NotInThisStage)
    );
    // Before the fit: the stage-2 profile has no role `main` of `supply@1` of stage 1.
    assert_eq!(
        answer(none.clone(), registry_std(), dut_ecu_a()),
        Err(EngineError::NotInThisStage)
    );
    assert_eq!(roles_to_open(&none), Err(EngineError::NotInThisStage));
    let pair = runnable_pair();
    assert_eq!(
        roles_to_open(&pair),
        Ok(pair
            .plan()
            .roles()
            .iter()
            .map(|role| role.role.clone())
            .collect())
    );
}

/// A profile that declares a safe order: this engine safes in the stage-1 order only, so it
/// does not take the run. The same plan and profile without the order fit.
#[test]
fn a_declared_safe_order_is_not_in_this_stage() {
    assert_eq!(
        answer(runnable_pass(), registry_std(), dut_board_a()),
        Ok(())
    );
    let mut ordered = dut_board_a();
    ordered.safe_order = Some(vec![name("main")]);
    assert_eq!(
        answer(runnable_pass(), registry_std(), ordered),
        Err(EngineError::NotInThisStage)
    );
}

/// A member of a capability group that the run calls of a role (a verb of a line, the safe
/// verb, a reading of a window or a check, the confirm reading, a reading before a verb) is not
/// in this stage: this engine's guard has no group check. A group member the run does not call
/// changes nothing.
#[test]
fn a_member_of_a_capability_group_the_run_calls_is_not_in_this_stage() {
    for member in [
        "set", "on", "off", "current", "voltage", "output", "setpoint",
    ] {
        assert_eq!(
            answer(runnable_pass(), in_a_group(member), dut_board_a()),
            Err(EngineError::NotInThisStage),
            "{member} in a group"
        );
    }
    let uncalled = supply_with(|kind| {
        let mut extra = verb_mut(kind, "off").clone();
        extra.name = name("extra_off");
        extra.group = Some(name("extra"));
        kind.verbs.push(extra);
    });
    assert_eq!(answer(runnable_pass(), uncalled, dut_board_a()), Ok(()));
}

/// An open that reports ratings or groups is not in this stage, and the refused `Started`
/// leaves the engine unstarted: the plain `Started` is taken after it. The stage-1 rules of
/// `Started` come first: an open with two channels is unexpected whatever it reports.
#[test]
fn an_open_that_reports_ratings_or_groups_is_not_in_this_stage() {
    let opened = |channels: &[&str], ratings: Vec<Rating>, groups: &[&str]| Input::Started {
        now: Nanos(0),
        opened: vec![OpenedRole {
            role: name("main"),
            channels: channels
                .iter()
                .map(|channel| (*channel).to_owned())
                .collect(),
            ratings,
            groups: groups.iter().map(|group| name(group)).collect(),
        }],
    };
    let rating = || Rating {
        kind: name("voltage"),
        min: None,
        max: volts(30, 0),
    };
    let mut engine = engine(runnable_pass(), &registry_std(), &dut_board_a());
    assert_eq!(
        engine.handle(opened(&["1"], vec![rating()], &[])),
        Err(EngineError::NotInThisStage)
    );
    assert_eq!(
        engine.handle(opened(&["1"], Vec::new(), &["protection"])),
        Err(EngineError::NotInThisStage)
    );
    assert!(matches!(
        engine.handle(opened(&["1", "2"], vec![rating()], &["protection"])),
        Err(EngineError::UnexpectedInput { .. })
    ));
    let effects = engine.handle(started(&["main"]));
    assert!(
        matches!(
            effects.as_deref(),
            Ok([Effect::StoreSafePlan { revision: 1, .. }])
        ),
        "{effects:?}"
    );
}

/// The lines and the end of `pass` on the twin port when, before every input, one input of each
/// kind of bundle B is put to the engine first: before `Started` and at every step each is
/// `NotInThisStage`, after `Finished` each is `AlreadyFinished`.
fn pass_probed_with_bundle_b() -> (Vec<EventBody>, RunEnd) {
    let registry = registry_std();
    let dut = dut_board_a();
    let model = sim_board_a();
    let mut engine = engine(runnable_pass(), &registry, &dut);
    let mut port = Twin::new(&registry, &dut, Some(&model));
    let mut now = Nanos(0);
    let mut input = started(&["main"]);
    let mut lines = Vec::new();
    for _ in 0..MOST_INPUTS {
        for probe in bundle_b(now) {
            let shown = format!("{probe:?}");
            assert_eq!(
                engine.handle(probe),
                Err(EngineError::NotInThisStage),
                "{shown}"
            );
        }
        let effects = match engine.handle(input) {
            Ok(effects) => effects,
            Err(error) => panic!("the engine does not take the port's answer: {error:?}"),
        };
        let mut next = None;
        for effect in effects {
            next = match effect {
                Effect::Record(body) => {
                    lines.push(body);
                    continue;
                }
                Effect::Call { call, .. } => Some(port.call(&call.into_parts(), now)),
                Effect::StoreSafePlan {
                    role,
                    revision,
                    entries,
                } => Some(port.store(&role, revision, &entries, now)),
                Effect::Safe { role } => Some(port.safe(&role, now)),
                Effect::WaitUntil { at } => Some(port.wait(at, now)),
                Effect::Finished(end) => {
                    for probe in bundle_b(now) {
                        assert_eq!(engine.handle(probe), Err(EngineError::AlreadyFinished));
                    }
                    return (lines, end);
                }
                other => panic!("an effect this stage's engine does not give: {other:?}"),
            };
        }
        input = match next {
            Some(input) => input,
            None => panic!("a step without an effect that waits or ends"),
        };
        now = time_of(&input, now);
    }
    panic!("the run did not end within {MOST_INPUTS} inputs");
}

/// The inputs of bundle B are not in this stage at every step of a run, and the run that takes
/// them in between gives exactly the lines and the end of the run that does not.
#[test]
fn the_inputs_of_bundle_b_are_not_in_this_stage_and_change_nothing() {
    let registry = registry_std();
    let dut = dut_board_a();
    let model = sim_board_a();
    let mut engine = engine(runnable_pass(), &registry, &dut);
    let mut port = Twin::new(&registry, &dut, Some(&model));
    let plain = drive(&mut engine, started(&["main"]), &mut port);
    let (lines, end) = pass_probed_with_bundle_b();
    assert_eq!(lines, plain.lines);
    assert_eq!(end, plain.end);
}

/// The boundary types of contract 29d are plain data with the listed traits, and the effects
/// of bundle B are values a host can compare.
#[test]
fn the_boundary_types_of_contract_29d() {
    let [subscribed, marked, stream] = <[Input; 3]>::try_from(bundle_b(Nanos(7)))
        .unwrap_or_else(|inputs| panic!("three inputs: {inputs:?}"));
    assert_eq!(subscribed.clone(), subscribed);
    assert_eq!(marked.clone(), marked);
    assert_eq!(stream.clone(), stream);
    assert_ne!(subscribed, marked);
    let Input::Stream { batch, .. } = stream else {
        panic!("the third input is a stream message");
    };
    assert_eq!(batch.seq, 1);
    assert_eq!(batch.through, Some((Nanos(7), ClockName::Virtual)));
    assert!(
        matches!(batch.items.as_slice(), [ItemIn::Understood(item), ItemIn::Raw(raw)]
        if item.origin == Origin::Measured && raw == "{}")
    );
    let subscribe = Effect::Subscribe {
        stream: StreamRef(1),
        role: name("uart"),
        reading: name("line"),
    };
    let mark = Effect::Mark {
        stream: StreamRef(1),
    };
    let capture = Effect::Capture {
        handle: name("trace"),
        body: EventBody::Tail,
    };
    assert_ne!(subscribe, mark);
    assert_ne!(mark, capture);
    assert!(format!("{subscribe:?}").contains("Subscribe"));
}
