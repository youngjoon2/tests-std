//! The twins and models of contract 24 that this world does not run yet (`hbs_catalog.md` 18,
//! `hbs_sim.md` 4.6, S2-C plan W-2): a type without a twin (`twin = "none"`) is `NoTwin` with
//! its role, and a twin that holds a form contract 24 added, a twin entry for a member with
//! parameters of contract 24, and a model with an effect or a condition of contract 24 are
//! `NotInThisStage`, so nothing is run with a part left out. The stage-1 twin builds as before.

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{sim_board_a, sim_ecu_a};
use hbs_catalog::fixtures::{
    std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1, std_supply_v1, supply_v1,
};
use hbs_catalog::{DeviceType, TwinEmit, TwinExpr, TwinLater, TwinRule, TwinTable};
use hbs_schema::fixtures::{name, type_name, volts};
use hbs_schema::{Name, Rating, UnitTable, Value, ValueType};
use hbs_script::CompareOp;
use hbs_script::fixtures::{
    compare, condition, condition_of, number, quantity, reading as reading_source, word,
};
use hbs_sim::{SimError, SimRole, World};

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

/// A twin entry for a member whose declaration this world does not take yet is not run
/// (section 4.6): a reading with parameters, a verb with a parameter of a value type of
/// contract 22. The same member without a twin entry answers `Unsupported` and does not keep
/// the world from being built.
#[test]
fn an_entry_for_a_member_with_parameters_of_contract_24_is_not_run_yet() {
    let with_param = |kind: &mut DeviceType, value_type: ValueType| {
        kind.readings[0].params.push(hbs_catalog::fixtures::param(
            name("channel"),
            value_type,
            true,
        ));
    };
    let mut reading = supply_v1();
    with_param(&mut reading, ValueType::Int);
    assert_eq!(refused(&reading), Some(SimError::NotInThisStage), "reading");

    // Every value type of contract 22 that section 4.6 names, each alone.
    for value_type in [
        ValueType::Bytes,
        ValueType::Address,
        ValueType::Path,
        ValueType::Image,
        ValueType::Role(type_name("supply")),
        ValueType::Unit,
    ] {
        let mut verb = supply_v1();
        verb.verbs[1].params.push(hbs_catalog::fixtures::param(
            name("extra"),
            value_type.clone(),
            false,
        ));
        assert_eq!(
            refused(&verb),
            Some(SimError::NotInThisStage),
            "{value_type:?}"
        );
    }

    let mut without_entry = supply_v1();
    with_param(&mut without_entry, ValueType::Int);
    twin_mut(&mut without_entry).readings.remove(0);
    assert_eq!(refused(&without_entry), None, "no entry, nothing to run");
}

/// The model forms of contract 24 are not run yet (section 4.6): the effects `emit` and `put`,
/// and a condition with reading arguments. Each alone, in the board model, is refused, and
/// so is the model of the example project with the five std types.
#[test]
fn the_model_forms_of_contract_24_are_not_run_yet() {
    let emit = RuleEffect::Emit {
        role: name("main"),
        reading: name("output"),
        fields: vec![(None, written("on"))],
    };
    let put = RuleEffect::Put {
        role: name("main"),
        table: name("memory"),
        key: written("0x20000000"),
        value: written("1"),
    };
    for effect in [emit, put] {
        let mut model = sim_board_a();
        model.rules[0].effects.push(effect.clone());
        assert_eq!(
            build_with(&supply_v1(), Some(&model)).err(),
            Some(SimError::NotInThisStage),
            "{effect:?}"
        );
    }

    let mut arguments = sim_board_a();
    arguments.rules[0].when[1] = condition_of(
        "main.voltage channel=1 >= 9 V",
        reading_source(&["main", "voltage"], vec![("channel", number("1", 1, 0))]),
        compare(CompareOp::Ge, quantity("9 V", 9, 0, "V")),
    );
    assert_eq!(
        build_with(&supply_v1(), Some(&arguments)).err(),
        Some(SimError::NotInThisStage),
        "reading arguments"
    );

    let roles = [
        ("main", std_supply_v1()),
        ("ign", std_relay_v1()),
        ("probe", std_debugger_v1()),
        ("uart", std_console_v1()),
        ("bus", std_can_v1()),
    ];
    let names: Vec<Name> = roles.iter().map(|(role, _)| name(role)).collect();
    let sim_roles: Vec<SimRole<'_>> = names
        .iter()
        .zip(&roles)
        .map(|(role, (_, device_type))| SimRole { role, device_type })
        .collect();
    assert_eq!(
        World::new(&sim_roles, Some(&sim_ecu_a()), &UnitTable::product()).err(),
        Some(SimError::NotInThisStage),
        "the example project"
    );
}

/// A text as written in a model file, at a range that does not matter here.
fn written(text: &str) -> hbs_schema::Spanned<String> {
    hbs_schema::Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    }
}
