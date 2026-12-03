//! The builders of `hbs_catalog::fixtures` (S2-C plan W-3): each gives the struct with its
//! arguments in their members and every other member "nothing declared". The expected values
//! are struct literals: a contract that adds a member adds it here with its "nothing declared"
//! value, and to the builder. Contract 24 added its members here, and the three changed
//! payloads: the builders keep their stage-1 arguments and give `SafeDecl::Fixed`,
//! `EffectDecl::Always` and `Some(twin)`.
//!
//! Every argument has a value no other argument of the same type has, so a builder that puts
//! an argument into another member fails.

use hbs_catalog::fixtures::{
    device_type, param, reading, reading_field, safe_state, twin, twin_reading, twin_var,
    twin_verb, verb,
};
use hbs_catalog::{
    DeviceType, EffectDecl, Param, Reading, ReadingClass, ReadingField, SafeDecl, SafeState, Twin,
    TwinExpr, TwinReading, TwinVar, TwinVerb, Verb,
};
use hbs_schema::fixtures::{name, type_id, volts};
use hbs_schema::{Dimension, EffectClass, Origin, Value, ValueType};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word};

fn output_off() -> hbs_script::Condition {
    condition(
        "output == off",
        &["output"],
        compare(CompareOp::Eq, word("off")),
    )
}

fn voltage() -> ValueType {
    ValueType::Quantity(Dimension::Voltage)
}

#[test]
fn a_verb_and_its_parameter_hold_their_arguments_and_no_limit() {
    let level = || param(name("voltage"), voltage(), true);
    assert_eq!(
        level(),
        Param {
            name: name("voltage"),
            value_type: voltage(),
            limit: None,
            required: true,
            default: None,
            primary: false,
            range: None,
            filter: None,
            help: None,
        }
    );
    assert_eq!(
        verb(
            name("set"),
            EffectClass::Setpoint,
            vec![level()],
            vec![name("setpoint")],
        ),
        Verb {
            name: name("set"),
            group: None,
            effect: EffectDecl::Always(EffectClass::Setpoint),
            params: vec![level()],
            outputs: Vec::new(),
            requires_fresh: vec![name("setpoint")],
            confirmed_by: None,
            pair: None,
            released_by: None,
            spans: Vec::new(),
            timing: None,
            typical: None,
            title: None,
            help: None,
        }
    );
    assert_eq!(
        safe_state(name("off"), output_off()),
        SafeState {
            verb: name("off"),
            confirm: output_off(),
        }
    );
}

#[test]
fn a_reading_has_no_poll_period_and_a_field_no_unit_and_no_limit() {
    let field = || reading_field(name("output"), ValueType::Bool);
    assert_eq!(
        field(),
        ReadingField {
            name: name("output"),
            value_type: ValueType::Bool,
            unit: None,
            limit: None,
            not_known: Vec::new(),
        }
    );
    assert_eq!(
        reading(
            name("output"),
            ReadingClass::Event,
            Origin::Measured,
            vec![field()],
        ),
        Reading {
            name: name("output"),
            group: None,
            class: ReadingClass::Event,
            origin: Origin::Measured,
            fields: vec![field()],
            default_field: None,
            params: Vec::new(),
            poll_period: None,
            derived: None,
            title: None,
            help: None,
        }
    );
}

#[test]
fn a_twin_holds_its_lists_and_a_twin_reading_no_otherwise() {
    let state = || twin_var(name("output"), Value::Word(name("off")));
    let input = || twin_var(name("current"), Value::Quantity(volts(1, 0)));
    assert_eq!(
        state(),
        TwinVar {
            name: name("output"),
            initial: Value::Word(name("off")),
        }
    );
    let set = || vec![(name("output"), TwinExpr::Var(name("output")))];
    let on = || twin_verb(name("on"), set());
    assert_eq!(
        on(),
        TwinVerb {
            verb: name("on"),
            set: set(),
            put: Vec::new(),
            emit: Vec::new(),
            later: Vec::new(),
        }
    );
    let read = || twin_reading(name("output"), vec![output_off()], set());
    assert_eq!(
        read(),
        TwinReading {
            reading: name("output"),
            when: vec![output_off()],
            values: set(),
            cases: Vec::new(),
            otherwise: None,
        }
    );
    let whole = || twin(vec![state()], vec![input()], vec![on()], vec![read()]);
    assert_eq!(
        whole(),
        Twin {
            state: vec![state()],
            inputs: vec![input()],
            tables: Vec::new(),
            groups: Vec::new(),
            streams: Vec::new(),
            rating: Vec::new(),
            verbs: vec![on()],
            readings: vec![read()],
            rules: Vec::new(),
        }
    );
    let safe = || safe_state(name("off"), output_off());
    assert_eq!(
        device_type(
            type_id("supply", 1),
            true,
            safe(),
            vec![name("voltage")],
            vec![verb(
                name("off"),
                EffectClass::DeEnergize,
                Vec::new(),
                Vec::new()
            )],
            Vec::new(),
            whole(),
        ),
        DeviceType {
            id: type_id("supply", 1),
            title: None,
            help: None,
            per_channel: true,
            safe: SafeDecl::Fixed(safe()),
            limit_kinds: vec![name("voltage")],
            groups: Vec::new(),
            protections: Vec::new(),
            verbs: vec![verb(
                name("off"),
                EffectClass::DeEnergize,
                Vec::new(),
                Vec::new()
            )],
            readings: Vec::new(),
            streams: Vec::new(),
            units: Vec::new(),
            twin: Some(whole()),
            resources: hbs_catalog::session::ResourceDecls::none(),
        }
    );
}
