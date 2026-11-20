//! The twins of contract 24 that this world does not run yet (`hbs_catalog.md` 18, S2-C plan
//! W-2): a type without a twin (`twin = "none"`) is `NoTwin` with its role, and a twin
//! that holds a form contract 24 added is `NotInThisStage`, so no twin is run with a part left
//! out. The stage-1 twin builds as before.

use hbs_catalog::fixtures::{
    std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1, std_supply_v1, supply_v1,
};
use hbs_catalog::{DeviceType, TwinEmit, TwinExpr, TwinLater, TwinRule, TwinTable};
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{Rating, Value, ValueType};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word};
use hbs_sim::SimError;

use crate::support::{build_with, twin_mut};

fn refused(kind: &DeviceType) -> Option<SimError> {
    build_with(kind, None).err()
}

#[test]
fn a_type_without_a_twin_is_no_twin_with_its_role() {
    assert_eq!(refused(&std_raw_v1()), Some(SimError::NoTwin(name("main"))));
}

#[test]
fn every_std_twin_of_contract_24_is_not_run_yet() {
    for kind in [
        std_supply_v1(),
        std_relay_v1(),
        std_debugger_v1(),
        std_console_v1(),
        std_can_v1(),
    ] {
        assert_eq!(
            refused(&kind),
            Some(SimError::NotInThisStage),
            "{:?}",
            kind.id
        );
    }
}

/// Each form alone, added to the stage-1 twin, is refused; the stage-1 twin itself builds.
#[test]
fn each_form_of_contract_24_alone_is_not_run_yet() {
    assert_eq!(refused(&supply_v1()), None);
    let later_forms: [fn(&mut DeviceType); 8] = [
        |kind| {
            twin_mut(kind).tables.push(TwinTable {
                name: name("memory"),
                key: ValueType::Address,
                value: ValueType::Int,
            })
        },
        |kind| twin_mut(kind).groups.push(name("protection")),
        |kind| twin_mut(kind).streams.push(name("telemetry")),
        |kind| {
            twin_mut(kind).rating.push(Rating {
                kind: name("voltage"),
                min: None,
                max: volts(30, 0),
            })
        },
        |kind| {
            twin_mut(kind).rules.push(TwinRule {
                when: vec![condition(
                    "output == on",
                    &["output"],
                    compare(CompareOp::Eq, word("on")),
                )],
                set: vec![(name("output"), TwinExpr::Literal(Value::Word(name("off"))))],
                emit: Vec::new(),
            })
        },
        |kind| {
            twin_mut(kind).verbs[1].emit.push(TwinEmit {
                reading: name("output"),
                fields: Vec::new(),
            })
        },
        |kind| {
            twin_mut(kind).verbs[1].later.push(TwinLater {
                after: TwinExpr::Literal(Value::Word(name("soon"))),
                set: Vec::new(),
                emit: Vec::new(),
            })
        },
        |kind| {
            twin_mut(kind).verbs[1].put.push(hbs_catalog::TwinPut {
                table: name("memory"),
                key: TwinExpr::Var(name("output")),
                value: TwinExpr::Var(name("output")),
            })
        },
    ];
    for (at, add) in later_forms.into_iter().enumerate() {
        let mut kind = supply_v1();
        add(&mut kind);
        assert_eq!(refused(&kind), Some(SimError::NotInThisStage), "form {at}");
    }
}
