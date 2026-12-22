//! The builders of `hbs_bench::fixtures` (S2-C plan W-3): each gives the struct with its
//! arguments in their members and every other member "nothing declared". The expected values
//! are struct literals: a contract that adds a member adds it here with its "nothing declared"
//! value, and to the builder.
//!
//! Every argument has a value no other argument of the same type has, so a builder that puts
//! an argument into another member fails.

use hbs_bench::fixtures::{dut_profile, initial_state, limit_binding, rail, role, rule, sim_model};
use hbs_bench::{DutProfile, InitialState, LimitBinding, Rail, Role, Rule, RuleEffect, SimModel};
use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Nanos, TypeName, Value};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word};

fn supply() -> TypeName {
    match TypeName::new("supply") {
        Some(type_name) => type_name,
        None => panic!("`supply` is a type name"),
    }
}

fn on() -> hbs_script::Condition {
    condition(
        "main.output == on",
        &["main", "output"],
        compare(CompareOp::Eq, word("on")),
    )
}

fn draw() -> RuleEffect {
    RuleEffect::Draw {
        role: name("main"),
        input: name("current"),
        value: amps(1, 0),
    }
}

#[test]
fn a_model_and_its_parts_are_their_arguments() {
    let values = vec![(name("voltage"), Value::Quantity(volts(30, 0)))];
    assert_eq!(
        initial_state(name("main"), values.clone()),
        InitialState {
            role: name("main"),
            values,
        }
    );
    assert_eq!(
        rule(vec![on()], Nanos(300), vec![draw()]),
        Rule {
            when: vec![on()],
            after: Nanos(300),
            effects: vec![draw()],
        }
    );
    let start = || initial_state(name("aux"), Vec::new());
    let one = || rule(Vec::new(), Nanos(1), Vec::new());
    assert_eq!(
        sim_model(vec![start()], vec![one()]),
        SimModel {
            initial: vec![start()],
            rules: vec![one()],
        }
    );
}

#[test]
fn a_profile_has_no_model_and_a_role_no_rail() {
    let vbat = || {
        rail(
            name("vbat"),
            volts(12, 0),
            volts(6, 0),
            volts(16, 0),
            amps(3, 0),
        )
    };
    assert_eq!(
        vbat(),
        Rail {
            name: name("vbat"),
            nominal: volts(12, 0),
            min: volts(6, 0),
            max: volts(16, 0),
            max_current: amps(3, 0),
        }
    );
    let main = || role(name("main"), supply(), vec![name("protection")]);
    assert_eq!(
        main(),
        Role {
            name: name("main"),
            type_name: supply(),
            needs: vec![name("protection")],
            feeds: None,
            switches: None,
            limits: Vec::new(),
            safe: None,
            flash_regions: Vec::new(),
            target: None,
            aliases: Vec::new(),
        }
    );
    assert_eq!(
        dut_profile(name("board"), vec![vbat()], vec![main()]),
        DutProfile {
            name: name("board"),
            extends: None,
            sim: None,
            procedures: None,
            features: Vec::new(),
            safe_order: None,
            pause_limit: None,
            idle_limit: None,
            allow_unguarded: Vec::new(),
            command_sets: Vec::new(),
            identify: Vec::new(),
            rails: vec![vbat()],
            limits: Vec::new(),
            roles: vec![main()],
            images: Vec::new(),
            vars: Vec::new(),
            inherited: Vec::new(),
        }
    );
}

#[test]
fn a_limit_binding_has_no_minimum() {
    assert_eq!(
        limit_binding(name("voltage"), volts(16, 0), "rail.vbat.max".to_owned()),
        LimitBinding {
            kind: name("voltage"),
            min: None,
            max: volts(16, 0),
            origin: "rail.vbat.max".to_owned(),
            min_origin: None,
        }
    );
}
