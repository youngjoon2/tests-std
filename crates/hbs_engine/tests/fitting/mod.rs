//! `Engine::new` fits a runnable plan to the declarations it is given (description document,
//! section 3): the first role, in plan order, whose profile entry, type, safe state or nodes do
//! not fit is `ContextMismatch { role }`, and no engine is made. The values and the limits are not
//! looked at.

use std::sync::Arc;

use hbs_bench::fixtures::{dut_board_a, dut_two_roles};
use hbs_bench::{DutProfile, Rail};
use hbs_catalog::fixtures::{param, registry_std, supply_v1};
use hbs_catalog::{DeviceType, EffectDecl, Registry, SafeDecl, SafePosition, SafeState, Verb};
use hbs_engine::{Engine, EngineError, RunEnd};
use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::runnable_pass;
use hbs_schema::fixtures::{name, type_id, volts};
use hbs_schema::{Dimension, EffectClass, Nanos, TypeName, UnitTable, ValueType};
use hbs_script::parse_condition;

use crate::harness::{Twin, config, drive, started};
use crate::lines::runnable_of;
use crate::support::scenarios;

fn new(plan: RunnablePlan, registry: Registry, dut: DutProfile) -> Result<Engine, EngineError> {
    Engine::new(plan, Arc::new(registry), Arc::new(dut), config())
}

fn mismatch(role: &str) -> Result<(), EngineError> {
    Err(EngineError::ContextMismatch { role: name(role) })
}

fn fits(answer: Result<Engine, EngineError>) -> Result<(), EngineError> {
    answer.map(|engine| assert!(!engine.is_finished()))
}

fn registry_of(kind: DeviceType) -> Registry {
    match Registry::new(vec![kind], UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("a registry of one type: {error:?}"),
    }
}

/// `supply@1` changed by `change`.
fn supply_with(change: impl FnOnce(&mut DeviceType)) -> Registry {
    let mut kind = supply_v1();
    change(&mut kind);
    registry_of(kind)
}

/// The one fixed safe state of a stage-1 type (contract 24 made `safe` an enumeration).
fn fixed_mut(kind: &mut DeviceType) -> &mut SafeState {
    match &mut kind.safe {
        SafeDecl::Fixed(state) => state,
        other => panic!("supply@1 has the safe declaration {other:?}"),
    }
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

/// Every runnable plan of the slice fits the declarations it was built with, and the engine has
/// not finished before its first input.
#[test]
fn every_runnable_plan_of_the_slice_fits_its_declarations() {
    let mut runnable = 0;
    for scenario in scenarios() {
        let Some(plan) = scenario.runnable else {
            continue;
        };
        let answer = new(plan(), registry_std(), (scenario.dut)());
        assert_eq!(fits(answer), Ok(()), "{}", scenario.id);
        runnable += 1;
    }
    assert_eq!(runnable, 8);
}

#[test]
fn a_role_the_profile_does_not_declare_does_not_fit() {
    let mut dut = dut_board_a();
    dut.roles[0].name = name("aux");
    assert_eq!(
        fits(new(runnable_pass(), registry_std(), dut)),
        mismatch("main")
    );
}

#[test]
fn a_role_of_another_type_name_does_not_fit() {
    let mut dut = dut_board_a();
    dut.roles[0].type_name = TypeName::new("relay").unwrap();
    assert_eq!(
        fits(new(runnable_pass(), registry_std(), dut)),
        mismatch("main")
    );
}

/// The type is found by its exact id, not by its bare name.
#[test]
fn a_registry_without_the_exact_type_id_does_not_fit() {
    let other_major = DeviceType {
        id: type_id("supply", 2),
        ..supply_v1()
    };
    let answer = new(runnable_pass(), registry_of(other_major), dut_board_a());
    assert_eq!(fits(answer), mismatch("main"));
}

/// The safe verb, its effect class and the confirm condition come from the type; a plan whose
/// safe state is another cannot change them.
#[test]
fn a_safe_state_other_than_the_type_declares_does_not_fit() {
    let safe_on = supply_with(|kind| fixed_mut(kind).verb = name("on"));
    assert_eq!(
        fits(new(runnable_pass(), safe_on, dut_board_a())),
        mismatch("main")
    );
    let off_energizes = supply_with(|kind| {
        verb_mut(kind, "off").effect = EffectDecl::Always(EffectClass::Energize)
    });
    assert_eq!(
        fits(new(runnable_pass(), off_energizes, dut_board_a())),
        mismatch("main")
    );
    let other_word =
        supply_with(|kind| fixed_mut(kind).confirm = parse_condition("output == on").unwrap());
    assert_eq!(
        fits(new(runnable_pass(), other_word, dut_board_a())),
        mismatch("main")
    );
    let other_op =
        supply_with(|kind| fixed_mut(kind).confirm = parse_condition("output != off").unwrap());
    assert_eq!(
        fits(new(runnable_pass(), other_op, dut_board_a())),
        mismatch("main")
    );
    let other_reading =
        supply_with(|kind| fixed_mut(kind).confirm = parse_condition("voltage < 1 V").unwrap());
    assert_eq!(
        fits(new(runnable_pass(), other_reading, dut_board_a())),
        mismatch("main")
    );
}

#[test]
fn a_verb_or_reading_the_type_does_not_have_does_not_fit() {
    let without_on = supply_with(|kind| kind.verbs.retain(|verb| verb.name.as_str() != "on"));
    assert_eq!(
        fits(new(runnable_pass(), without_on, dut_board_a())),
        mismatch("main")
    );
    let without_current = supply_with(|kind| {
        kind.readings
            .retain(|reading| reading.name.as_str() != "current")
    });
    assert_eq!(
        fits(new(runnable_pass(), without_current, dut_board_a())),
        mismatch("main")
    );
}

#[test]
fn a_field_the_reading_does_not_have_does_not_fit() {
    let renamed = supply_with(|kind| {
        let current = kind
            .readings
            .iter_mut()
            .find(|reading| reading.name.as_str() == "current")
            .unwrap();
        current.fields[0].name = name("amps");
    });
    assert_eq!(
        fits(new(runnable_pass(), renamed, dut_board_a())),
        mismatch("main")
    );
}

/// The poll period of an observation is the one its reading declares: a plan cannot sample
/// slower than the type says.
#[test]
fn a_poll_period_other_than_the_reading_declares_does_not_fit() {
    let slower = supply_with(|kind| {
        let voltage = kind
            .readings
            .iter_mut()
            .find(|reading| reading.name.as_str() == "voltage")
            .unwrap();
        voltage.poll_period = Some(Nanos(200_000_000));
    });
    assert_eq!(
        fits(new(runnable_pass(), slower, dut_board_a())),
        mismatch("main")
    );
}

/// The reading a verb reads before it is called must be a level reading of the type: the guard
/// does not send a read the declaration does not describe.
#[test]
fn a_precondition_reading_the_type_does_not_have_does_not_fit() {
    let fresh_temperature =
        supply_with(|kind| verb_mut(kind, "on").requires_fresh = vec![name("temperature")]);
    let answer = new(runnable_pass(), fresh_temperature, dut_board_a());
    assert_eq!(fits(answer), mismatch("main"));
}

const SET_WITH_RAMP: &str =
    "uses supply main\n\ntest Set with a ramp\n  main.set voltage=12V limit=2A ramp=1s\n";
const SET_WITHOUT_LIMIT: &str =
    "uses supply main\n\ntest Set without a limit\n  main.set voltage=12V\n";

/// `args_mismatch` (section 11, two cases): a plan built against a type `supply@1` whose `set`
/// declares an argument more, or does not declare `limit`, runs against `registry_std()`. The
/// first holds an argument the verb does not declare, the second lacks a required argument.
/// Neither gives an engine, so neither makes a call or a line.
#[test]
fn arguments_other_than_the_verb_declares_do_not_fit() {
    let with_ramp = supply_with(|kind| {
        verb_mut(kind, "set").params.push(param(
            name("ramp"),
            ValueType::Quantity(Dimension::Duration),
            true,
        ));
    });
    let plan = runnable_of(SET_WITH_RAMP, &with_ramp, &dut_board_a());
    assert_eq!(fits(new(plan.clone(), with_ramp, dut_board_a())), Ok(()));
    assert_eq!(
        fits(new(plan, registry_std(), dut_board_a())),
        mismatch("main")
    );
    let without_limit = supply_with(|kind| {
        verb_mut(kind, "set")
            .params
            .retain(|param| param.name.as_str() != "limit")
    });
    let plan = runnable_of(SET_WITHOUT_LIMIT, &without_limit, &dut_board_a());
    assert_eq!(
        fits(new(plan.clone(), without_limit, dut_board_a())),
        Ok(())
    );
    assert_eq!(
        fits(new(plan, registry_std(), dut_board_a())),
        mismatch("main")
    );
}

const TWO_ROLES: &str = "uses supply main\nuses supply aux\n\ntest Both\n  main.on\n  aux.on\n";

/// The roles are looked at in plan order: the answer names the first role that does not fit.
#[test]
fn the_first_role_that_does_not_fit_is_named() {
    let plan = runnable_of(TWO_ROLES, &registry_std(), &dut_two_roles());
    let mut aux_relay = dut_two_roles();
    aux_relay.roles[1].type_name = TypeName::new("relay").unwrap();
    assert_eq!(
        fits(new(plan.clone(), registry_std(), aux_relay.clone())),
        mismatch("aux")
    );
    let mut both = aux_relay;
    both.roles[0].type_name = TypeName::new("relay").unwrap();
    assert_eq!(fits(new(plan, registry_std(), both)), mismatch("main"));
}

/// `Engine::new` does not look at limits: a plan built against a wide profile is taken with a
/// narrow one; the guard refuses its calls when they are made (`limit_runtime` in the guard
/// tests).
#[test]
fn limits_are_not_looked_at_when_the_engine_is_made() {
    let mut wide = dut_board_a();
    wide.rails = vec![Rail {
        max: volts(24, 0),
        ..wide.rails[0].clone()
    }];
    let text = "uses supply main\n\ntest High\n  main.set voltage=20V limit=2A\n";
    let plan = runnable_of(text, &registry_std(), &wide);
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = match Engine::new(
        plan,
        Arc::new(registry.clone()),
        Arc::new(dut.clone()),
        config(),
    ) {
        Ok(engine) => engine,
        Err(error) => panic!("{error:?}"),
    };
    let mut twin = Twin::new(&registry, &dut, None);
    let ran = drive(&mut engine, started(&["main"]), &mut twin);
    assert_eq!(ran.end, RunEnd::Completed);
    assert_eq!(ran.members(), ["output"], "only the confirm read is a call");
}

/// Contract 24 as package S2-N14 runs it (description document, sections 3 and 16.11 step 1): a
/// verb whose effect depends on the role's safe side, a safe verb of that kind, and a safe state
/// the role chooses by its position (here the default one) fit when the role's position gives
/// the safe state and the side the plan holds. A type without a safe state does not fit a plan
/// that holds one. Catches: the stage-1 fit that took a fixed safe state and a fixed effect
/// only (row d2's answer), a fit that takes any safe state the plan holds.
#[test]
fn a_safe_state_or_an_effect_chosen_by_the_role_fits_by_its_position() {
    let by_side = EffectDecl::BySafeSide {
        toward_safe: EffectClass::DeEnergize,
        otherwise: EffectClass::Energize,
    };
    let on_by_side = supply_with(|kind| verb_mut(kind, "on").effect = by_side);
    assert_eq!(
        fits(new(runnable_pass(), on_by_side, dut_board_a())),
        Ok(())
    );
    let off_by_side = supply_with(|kind| verb_mut(kind, "off").effect = by_side);
    assert_eq!(
        fits(new(runnable_pass(), off_by_side, dut_board_a())),
        Ok(())
    );
    // The other side of the safe verb is not the effect the plan holds for it.
    let off_wrong_side = supply_with(|kind| {
        verb_mut(kind, "off").effect = EffectDecl::BySafeSide {
            toward_safe: EffectClass::Energize,
            otherwise: EffectClass::DeEnergize,
        }
    });
    assert_eq!(
        fits(new(runnable_pass(), off_wrong_side, dut_board_a())),
        mismatch("main")
    );
    let by_role = supply_with(|kind| {
        let off = fixed_mut(kind).clone();
        kind.safe = SafeDecl::ByRole {
            positions: vec![SafePosition {
                word: name("off"),
                reach: Some(off),
            }],
            default: Some(name("off")),
        };
    });
    assert_eq!(fits(new(runnable_pass(), by_role, dut_board_a())), Ok(()));
    let without = supply_with(|kind| kind.safe = SafeDecl::None);
    assert_eq!(
        fits(new(runnable_pass(), without, dut_board_a())),
        mismatch("main")
    );
}

/// Judgment J177 (`hbs_engine.md` "SLOT-C"): until package SLOT-N2 this engine runs no slot,
/// ordered expectation or end read. The planner refuses such a plan (`not-in-this-stage`), so it
/// starts on no target; a runnable plan that holds one anyway is refused by `Engine::new` with
/// the reason, and no engine is made. Catches a slot step run without its slot (its judging
/// lines and its time silently left out).
#[test]
fn a_plan_with_a_slot_is_not_in_this_stage() {
    let text = "uses supply main\ntest T\n  main.set voltage=12V limit=2A\n  step s\n    slot 10 ms\n      expect main.output == on at end\n    main.on\n  main.off\n";
    let plan = crate::lines::plan_of(text, &registry_std(), &dut_board_a());
    let found: Vec<&str> = plan
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.kind.0)
        .collect();
    assert!(found.contains(&"not-in-this-stage"), "{found:?}");
    let refused = plan.clone().into_runnable();
    assert!(refused.is_err());
    let runnable = hbs_plan::fixtures::runnable_despite_findings(plan);
    match new(runnable, registry_std(), dut_board_a()) {
        Err(EngineError::UnexpectedInput { detail }) => {
            assert!(detail.contains("not in this stage"), "{detail}");
            assert!(detail.contains("slot"), "{detail}");
        }
        other => panic!("the engine took a plan with a slot: {:?}", other.err()),
    }
}
