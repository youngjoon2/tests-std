//! `World::new` on the twins and model forms of contract 24 (`docs/interfaces/hbs_sim.md` 4.6):
//! the std twins, the demo twin and the example model build; a type without a twin is `NoTwin`
//! with its role; and each check of section 4.6 refuses its new name with `UnknownName` and its
//! type mismatch with `Mismatch`, naming the place, in the order of that section. The types and
//! models are the fixtures, changed by hand at one place per case.

use hbs_bench::fixtures::{rule, sim_model};
use hbs_bench::{RuleEffect, SimModel};
use hbs_catalog::fixtures::{
    demo_fan_v1, std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1,
    std_supply_v1, supply_v1, units_demo,
};
use hbs_catalog::{DeviceType, TwinEmit, TwinExpr, TwinLater, TwinPut, TwinReading, TwinVerb};
use hbs_schema::fixtures::{amps, millis, name, type_name, unit, volts};
use hbs_schema::{Dimension, Name, Nanos, Rating, Spanned, UnitTable, Value, ValueType};
use hbs_script::fixtures::{
    compare, condition, condition_of, integer, number, reading as reading_source, reference,
    text as written_text, word as written_word,
};
use hbs_script::{CompareOp, Condition, Radix};
use hbs_sim::SimError;

use crate::support::twin_mut;
use crate::support_s2::{build, roles_e};

fn unknown(role: &str, what: &str) -> SimError {
    SimError::UnknownName {
        role: name(role),
        name: name(what),
    }
}

fn mismatch(role: &str, what: &str) -> SimError {
    SimError::Mismatch {
        role: name(role),
        name: name(what),
    }
}

/// The answer of `World::new` for one role `main` of this type, without a model: `None` when
/// the world is built.
fn refused(kind: DeviceType) -> Option<SimError> {
    build(&[(name("main"), kind)], None, &UnitTable::product()).err()
}

/// The type with one change.
fn with(mut kind: DeviceType, change: impl FnOnce(&mut DeviceType)) -> DeviceType {
    change(&mut kind);
    kind
}

fn literal(value: Value) -> TwinExpr {
    TwinExpr::Literal(value)
}

fn word(text: &str) -> Value {
    Value::Word(name(text))
}

fn var(text: &str) -> TwinExpr {
    TwinExpr::Var(name(text))
}

fn param(text: &str) -> TwinExpr {
    TwinExpr::Param(name(text))
}

fn lookup(table: &str, key: TwinExpr) -> TwinExpr {
    TwinExpr::Lookup {
        table: name(table),
        key: Box::new(key),
    }
}

fn masked(value: TwinExpr, mask: TwinExpr) -> TwinExpr {
    TwinExpr::Masked {
        value: Box::new(value),
        mask: Box::new(mask),
    }
}

fn pairs(given: Vec<(&str, TwinExpr)>) -> Vec<(Name, TwinExpr)> {
    given
        .into_iter()
        .map(|(left, expr)| (name(left), expr))
        .collect()
}

fn emit(reading: &str, fields: Vec<(&str, TwinExpr)>) -> TwinEmit {
    TwinEmit {
        reading: name(reading),
        fields: pairs(fields),
    }
}

/// A twin verb entry with these parts.
fn entry(
    verb: &str,
    set: Vec<(&str, TwinExpr)>,
    put: Vec<TwinPut>,
    emit: Vec<TwinEmit>,
) -> TwinVerb {
    TwinVerb {
        verb: name(verb),
        set: pairs(set),
        put,
        emit,
        later: Vec::new(),
    }
}

fn put(table: &str, key: TwinExpr, value: TwinExpr) -> TwinPut {
    TwinPut {
        table: name(table),
        key,
        value,
    }
}

/// The debugger twin with an entry for `write32(addr, value)` that writes `put`.
fn debugger_writing(puts: Vec<TwinPut>) -> DeviceType {
    with(std_debugger_v1(), |kind| {
        twin_mut(kind)
            .verbs
            .push(entry("write32", Vec::new(), puts, Vec::new()));
    })
}

/// The debugger twin whose `halt` entry produces this event instead of its own.
fn debugger_halting(event: TwinEmit) -> DeviceType {
    with(std_debugger_v1(), |kind| {
        if let Some(halt) = twin_mut(kind)
            .verbs
            .iter_mut()
            .find(|entry| entry.verb.as_str() == "halt")
        {
            halt.emit = vec![event];
        }
    })
}

/// The relay twin whose `pulse` block waits for `after`.
fn relay_after(after: TwinExpr) -> DeviceType {
    with(std_relay_v1(), |kind| {
        if let Some(pulse) = twin_mut(kind)
            .verbs
            .iter_mut()
            .find(|entry| entry.verb.as_str() == "pulse")
        {
            pulse.later[0].after = after;
        }
    })
}

/// The debugger twin whose single-valued reading entry `reading` gives this expression.
fn debugger_reading(reading: &str, expr: TwinExpr) -> DeviceType {
    with(std_debugger_v1(), |kind| {
        if let Some(found) = twin_mut(kind)
            .readings
            .iter_mut()
            .find(|entry| entry.reading.as_str() == reading)
        {
            found.values[0].1 = expr;
        }
    })
}

/// The supply twin whose trip rule has these conditions, `set` and `emit`.
fn supply_rule(
    when: Vec<Condition>,
    set: Vec<(&str, TwinExpr)>,
    emit: Vec<TwinEmit>,
) -> DeviceType {
    with(std_supply_v1(), |kind| {
        let rule = &mut twin_mut(kind).rules[0];
        rule.when = when;
        rule.set = pairs(set);
        rule.emit = emit;
    })
}

fn is(text: &str, left: &str, value: &str) -> Condition {
    condition(text, &[left], compare(CompareOp::Eq, written_word(value)))
}

/// `current > $<name>` on the supply twin.
fn current_above(other: &str) -> Condition {
    let text = format!("current > ${other}");
    condition(
        &text,
        &["current"],
        compare(CompareOp::Gt, reference(&format!("${other}"), other, None)),
    )
}

#[test]
fn a_type_without_a_twin_is_no_twin_with_its_role() {
    assert_eq!(refused(std_raw_v1()), Some(SimError::NoTwin(name("main"))));
    let roles = [(name("link"), std_raw_v1()), (name("main"), supply_v1())];
    assert_eq!(
        build(&roles, None, &UnitTable::product()).err(),
        Some(SimError::NoTwin(name("link")))
    );
}

/// The five std twins and the demo twin build alone, and the world `E` with the example model.
#[test]
fn every_std_twin_the_demo_twin_and_the_example_world_build() {
    for kind in [
        std_supply_v1(),
        std_relay_v1(),
        std_debugger_v1(),
        std_console_v1(),
        std_can_v1(),
    ] {
        assert_eq!(refused(kind.clone()), None, "{:?}", kind.id);
    }
    assert_eq!(
        build(&[(name("cooler"), demo_fan_v1())], None, &units_demo()).err(),
        None
    );
    assert_eq!(
        build(
            &roles_e(),
            Some(&hbs_bench::fixtures::sim_ecu_a()),
            &UnitTable::product()
        )
        .err(),
        None
    );
}

/// Section 4.6, item 2: an integer, a truth value and a text are kinds of variables; bytes, an
/// address, a path, a role and a unit are not, for a state variable and an input alike.
#[test]
fn the_kinds_of_a_variable_are_five() {
    let taken = with(supply_v1(), |kind| {
        let twin = twin_mut(kind);
        for (var, value) in [
            ("count", Value::Int(0)),
            ("armed", Value::Bool(false)),
            ("note", Value::Text("x".to_owned())),
        ] {
            twin.state
                .push(hbs_catalog::fixtures::twin_var(name(var), value));
        }
    });
    assert_eq!(refused(taken), None);
    for value in [
        Value::Bytes(vec![1]),
        Value::Address(1),
        Value::Path("a".to_owned()),
        Value::Role(name("main")),
        Value::Unit(unit("V")),
    ] {
        let state = with(supply_v1(), |kind| {
            twin_mut(kind).state.push(hbs_catalog::fixtures::twin_var(
                name("extra"),
                value.clone(),
            ));
        });
        assert_eq!(refused(state), Some(mismatch("main", "extra")), "{value:?}");
        let input = with(supply_v1(), |kind| {
            twin_mut(kind).inputs[0].initial = value.clone();
        });
        assert_eq!(
            refused(input),
            Some(mismatch("main", "current")),
            "{value:?}"
        );
    }
}

/// Section 4.6, item 3: the key and the value of a table are of the eight types of section 3.1.
#[test]
fn the_key_and_value_types_of_a_table_are_eight() {
    let eight = [
        ValueType::Quantity(Dimension::Voltage),
        ValueType::Enum(vec![name("a")]),
        ValueType::Int,
        ValueType::Bool,
        ValueType::Text,
        ValueType::Bytes,
        ValueType::Address,
        ValueType::Path,
    ];
    let tabled = with(std_debugger_v1(), |kind| {
        let twin = twin_mut(kind);
        for (at, value_type) in eight.iter().enumerate() {
            twin.tables.push(hbs_catalog::TwinTable {
                name: name(&format!("t{at}")),
                key: value_type.clone(),
                value: eight[eight.len() - 1 - at].clone(),
            });
        }
    });
    assert_eq!(refused(tabled), None);
    for outside in [
        ValueType::Image,
        ValueType::Role(type_name("supply")),
        ValueType::Unit,
    ] {
        let key = with(std_debugger_v1(), |kind| {
            twin_mut(kind).tables[0].key = outside.clone();
        });
        assert_eq!(
            refused(key),
            Some(mismatch("main", "memory")),
            "{outside:?}"
        );
        let value = with(std_debugger_v1(), |kind| {
            twin_mut(kind).tables[1].value = outside.clone();
        });
        assert_eq!(
            refused(value),
            Some(mismatch("main", "symbol")),
            "{outside:?}"
        );
    }
}

/// Section 4.6, item 4: the groups and streams a twin declares are the type's.
#[test]
fn a_group_or_stream_the_type_does_not_declare_is_unknown() {
    let group = |extra: &str| {
        with(std_supply_v1(), |kind| {
            twin_mut(kind).groups.push(name(extra));
        })
    };
    assert_eq!(refused(group("ramp")), None);
    assert_eq!(refused(group("flash")), Some(unknown("main", "flash")));
    let stream = |extra: &str| {
        with(std_supply_v1(), |kind| {
            twin_mut(kind).streams.push(name(extra));
        })
    };
    assert_eq!(refused(stream("telemetry")), None);
    assert_eq!(refused(stream("log")), Some(unknown("main", "log")));
    let both = with(std_supply_v1(), |kind| {
        twin_mut(kind).streams.push(name("log"));
        twin_mut(kind).groups.push(name("flash"));
    });
    assert_eq!(
        refused(both),
        Some(unknown("main", "flash")),
        "groups first"
    );
}

/// Section 4.6, item 5: a rating is of a limit kind of the type, its `min` of the dimension of
/// its `max`, and every verb parameter held against that kind a quantity of that dimension.
#[test]
fn a_rating_is_of_a_declared_limit_kind_and_of_one_dimension() {
    let rating = |change: fn(&mut Rating)| {
        with(std_supply_v1(), |kind| {
            change(&mut twin_mut(kind).rating[0])
        })
    };
    assert_eq!(
        refused(rating(|rating| rating.kind = name("power"))),
        Some(unknown("main", "power"))
    );
    assert_eq!(
        refused(rating(|rating| rating.min = Some(amps(1, 0)))),
        Some(mismatch("main", "voltage"))
    );
    assert_eq!(
        refused(rating(|rating| rating.min = Some(volts(1, 0)))),
        None
    );
    assert_eq!(
        refused(rating(|rating| rating.max = amps(5, 0))),
        Some(mismatch("main", "voltage")),
        "`set.voltage` is held against `voltage`"
    );
    let debugger = with(std_debugger_v1(), |kind| {
        twin_mut(kind).rating.push(Rating {
            kind: name("voltage"),
            min: None,
            max: volts(5, 0),
        });
    });
    assert_eq!(refused(debugger), None, "`power_on.voltage` is a voltage");
}

/// Section 4.6, item 6, `put`: a table of the twin, a key and a value of its types, read from
/// the verb's parameters, never from a table.
#[test]
fn a_put_writes_a_table_of_the_twin_with_values_of_its_types() {
    assert_eq!(
        refused(debugger_writing(vec![put(
            "memory",
            param("addr"),
            param("value")
        )])),
        None
    );
    assert_eq!(
        refused(debugger_writing(vec![put(
            "cache",
            param("addr"),
            param("value")
        )])),
        Some(unknown("main", "cache"))
    );
    assert_eq!(
        refused(debugger_writing(vec![put(
            "memory",
            param("value"),
            param("value")
        )])),
        Some(mismatch("main", "memory")),
        "an integer is no address"
    );
    assert_eq!(
        refused(debugger_writing(vec![put(
            "memory",
            param("addr"),
            param("addr")
        )])),
        Some(mismatch("main", "memory"))
    );
    assert_eq!(
        refused(debugger_writing(vec![put(
            "memory",
            param("offset"),
            param("value")
        )])),
        Some(unknown("main", "offset"))
    );
    assert_eq!(
        refused(debugger_writing(vec![put(
            "memory",
            param("addr"),
            lookup("memory", param("addr"))
        )])),
        Some(mismatch("main", "memory")),
        "a table is not read in a put"
    );
    assert_eq!(
        refused(debugger_writing(vec![put(
            "symbol",
            literal(Value::Text("x".to_owned())),
            masked(param("value"), literal(Value::Int(0xFF)))
        )])),
        None,
        "a mask of integers is an integer"
    );
}

/// Section 4.6, item 6, `emit` ("사건"): an event reading of the type, fields of that reading,
/// expressions of the field types; a table may be read in an event's field.
#[test]
fn an_event_of_a_twin_is_of_an_event_reading_and_its_fields() {
    assert_eq!(
        refused(debugger_halting(emit("state", Vec::new()))),
        Some(unknown("main", "state")),
        "a level"
    );
    assert_eq!(
        refused(debugger_halting(emit("stopped", Vec::new()))),
        Some(unknown("main", "stopped"))
    );
    assert_eq!(
        refused(debugger_halting(emit(
            "halted",
            vec![("cause", literal(word("request")))]
        ))),
        Some(unknown("main", "cause"))
    );
    assert_eq!(
        refused(debugger_halting(emit(
            "halted",
            vec![("reason", literal(Value::Int(1)))]
        ))),
        Some(mismatch("main", "reason"))
    );
    assert_eq!(
        refused(debugger_halting(emit(
            "halted",
            vec![("reason", literal(word("asleep")))]
        ))),
        Some(mismatch("main", "reason")),
        "a word outside the field's list"
    );
    assert_eq!(
        refused(debugger_halting(emit(
            "halted",
            vec![("pc", param("addr"))]
        ))),
        Some(unknown("main", "addr")),
        "`halt` has no parameter"
    );
    assert_eq!(
        refused(debugger_halting(emit(
            "halted",
            vec![("pc", lookup("memory", literal(Value::Address(0))))]
        ))),
        Some(mismatch("main", "pc")),
        "the memory holds integers, `pc` is an address"
    );
    assert_eq!(
        refused(debugger_halting(emit(
            "halted",
            vec![("reason", var("state"))]
        ))),
        None,
        "a word variable fits a word field"
    );
}

/// Section 4.6, item 6, `later`: the delay is a duration parameter of the verb or a duration
/// literal; the block's `set` and `emit` are checked as the verb's.
#[test]
fn a_later_block_waits_for_a_duration_of_the_verb_or_a_duration_literal() {
    assert_eq!(
        refused(relay_after(literal(Value::Quantity(millis(10, 0))))),
        None
    );
    for after in [
        var("state"),
        literal(word("soon")),
        literal(Value::Quantity(amps(1, 0))),
    ] {
        assert_eq!(
            refused(relay_after(after.clone())),
            Some(mismatch("main", "pulse")),
            "{after:?}"
        );
    }
    assert_eq!(
        refused(relay_after(param("length"))),
        Some(unknown("main", "length"))
    );
    let voltage_delay = with(std_supply_v1(), |kind| {
        twin_mut(kind).verbs[0].later.push(TwinLater {
            after: param("voltage"),
            set: Vec::new(),
            emit: Vec::new(),
        });
    });
    assert_eq!(refused(voltage_delay), Some(mismatch("main", "set")));
    let block = |set: Vec<(&str, TwinExpr)>, emit: Vec<TwinEmit>| {
        with(std_relay_v1(), |kind| {
            let later = &mut twin_mut(kind).verbs[2].later[0];
            later.set = pairs(set);
            later.emit = emit;
        })
    };
    assert_eq!(
        refused(block(vec![("contact", literal(word("open")))], Vec::new())),
        Some(unknown("main", "contact"))
    );
    assert_eq!(
        refused(block(vec![("state", literal(Value::Int(0)))], Vec::new())),
        Some(mismatch("main", "state"))
    );
    assert_eq!(
        refused(block(Vec::new(), vec![emit("state", Vec::new())])),
        Some(unknown("main", "state")),
        "the relay has no event reading"
    );
}

/// Section 4.6: a table is read only in a reading's values and an event's fields; in a `set` it
/// is refused at that variable, even when the table's values are of its kind.
#[test]
fn a_set_does_not_read_a_table() {
    let reading_in_set = with(std_debugger_v1(), |kind| {
        let twin = twin_mut(kind);
        twin.state
            .push(hbs_catalog::fixtures::twin_var(name("last"), Value::Int(0)));
        twin.verbs.push(entry(
            "write32",
            vec![("last", lookup("memory", param("addr")))],
            Vec::new(),
            Vec::new(),
        ));
    });
    assert_eq!(refused(reading_in_set), Some(mismatch("main", "last")));
    let integer_in_set = with(std_debugger_v1(), |kind| {
        let twin = twin_mut(kind);
        twin.state
            .push(hbs_catalog::fixtures::twin_var(name("last"), Value::Int(0)));
        twin.verbs.push(entry(
            "write32",
            vec![("last", masked(param("value"), literal(Value::Int(0xFF))))],
            Vec::new(),
            Vec::new(),
        ));
    });
    assert_eq!(refused(integer_in_set), None);
}

/// Section 4.6, item 7: a reading entry reads the reading's parameters, the twin's tables with
/// a key of the table's key type, and masks of integers.
#[test]
fn a_reading_entry_reads_its_parameters_tables_and_masks() {
    assert_eq!(
        refused(debugger_reading(
            "read32",
            masked(lookup("memory", param("offset")), param("mask"))
        )),
        Some(unknown("main", "offset"))
    );
    assert_eq!(
        refused(debugger_reading("var", lookup("names", param("name")))),
        Some(unknown("main", "names"))
    );
    assert_eq!(
        refused(debugger_reading(
            "var",
            lookup("symbol", literal(Value::Int(1)))
        )),
        Some(mismatch("main", "var")),
        "the symbol table is keyed by text"
    );
    assert_eq!(
        refused(debugger_reading("var", param("name"))),
        Some(mismatch("main", "var")),
        "a text is no integer"
    );
    assert_eq!(
        refused(debugger_reading(
            "state",
            masked(literal(Value::Int(1)), literal(Value::Int(1)))
        )),
        Some(mismatch("main", "state")),
        "a mask gives an integer"
    );
    assert_eq!(refused(debugger_reading("read32", param("mask"))), None);
}

/// Section 4.6, item 8: a twin rule's conditions read the twin's variables, `$name` another of
/// the same kind; its `set` has no parameter and sets state variables only; its `emit` is an
/// event of the type.
#[test]
fn a_twin_rule_reads_and_sets_its_twin_variables() {
    let output_on = || is("output == on", "output", "on");
    assert_eq!(
        refused(supply_rule(
            vec![is("relay == on", "relay", "on")],
            Vec::new(),
            Vec::new()
        )),
        Some(unknown("main", "relay"))
    );
    assert_eq!(
        refused(supply_rule(
            vec![condition(
                "output < on",
                &["output"],
                compare(CompareOp::Lt, written_word("on"))
            )],
            Vec::new(),
            Vec::new()
        )),
        Some(mismatch("main", "output"))
    );
    assert_eq!(
        refused(supply_rule(
            vec![current_above("trip_level")],
            Vec::new(),
            Vec::new()
        )),
        Some(unknown("main", "trip_level"))
    );
    assert_eq!(
        refused(supply_rule(
            vec![current_above("output")],
            Vec::new(),
            Vec::new()
        )),
        Some(mismatch("main", "current")),
        "a word is not a current"
    );
    assert_eq!(
        refused(supply_rule(
            vec![current_above("voltage")],
            Vec::new(),
            Vec::new()
        )),
        Some(mismatch("main", "current")),
        "a voltage is not a current"
    );
    assert_eq!(
        refused(supply_rule(
            vec![current_above("limit")],
            Vec::new(),
            Vec::new()
        )),
        None
    );
    assert_eq!(
        refused(supply_rule(
            vec![output_on()],
            vec![("output", param("ocp"))],
            Vec::new()
        )),
        Some(unknown("main", "ocp")),
        "a rule has no parameter"
    );
    assert_eq!(
        refused(supply_rule(
            vec![output_on()],
            vec![("current", literal(Value::Quantity(amps(0, 0))))],
            Vec::new()
        )),
        Some(unknown("main", "current")),
        "an input is not set"
    );
    assert_eq!(
        refused(supply_rule(
            vec![output_on()],
            Vec::new(),
            vec![emit("output", Vec::new())]
        )),
        Some(unknown("main", "output"))
    );
}

/// A change of a type that breaks one check, and the error it gives alone.
type Fault = (fn(&mut DeviceType), SimError);

/// The checks of one twin come in the order of section 4.6: two faults of one twin answer the
/// earlier one's error. And the twins come in role order, before the model.
#[test]
fn the_checks_of_a_twin_come_in_the_order_of_section_4_6() {
    let bad_var = |kind: &mut DeviceType| {
        twin_mut(kind).state.push(hbs_catalog::fixtures::twin_var(
            name("extra"),
            Value::Address(0),
        ));
    };
    let bad_table = |kind: &mut DeviceType| twin_mut(kind).tables[0].key = ValueType::Image;
    let bad_group = |kind: &mut DeviceType| twin_mut(kind).groups.push(name("power"));
    let bad_rating = |kind: &mut DeviceType| {
        twin_mut(kind).rating.push(Rating {
            kind: name("speed"),
            min: None,
            max: volts(1, 0),
        });
    };
    let bad_verb = |kind: &mut DeviceType| {
        twin_mut(kind).verbs[0].set[0].0 = name("mode");
    };
    let bad_reading = |kind: &mut DeviceType| {
        twin_mut(kind).readings[0].values[0].1 = var("mode");
    };
    let bad_rule = |kind: &mut DeviceType| twin_mut(kind).rules[0].set[0].0 = name("mode");
    let faults: [Fault; 7] = [
        (bad_var, mismatch("main", "extra")),
        (bad_table, mismatch("main", "memory")),
        (bad_group, unknown("main", "power")),
        (bad_rating, unknown("main", "speed")),
        (bad_verb, unknown("main", "mode")),
        (bad_reading, unknown("main", "mode")),
        (bad_rule, unknown("main", "mode")),
    ];
    for (at, (first, expected)) in faults.iter().enumerate() {
        for (later, _) in faults.iter().skip(at + 1) {
            let both = with(std_debugger_v1(), |kind| {
                later(kind);
                first(kind);
            });
            assert_eq!(refused(both), Some(expected.clone()), "fault {at}");
        }
    }
    let roles = [
        (name("probe"), with(std_debugger_v1(), bad_group)),
        (name("main"), with(std_supply_v1(), bad_var)),
    ];
    assert_eq!(
        build(
            &roles,
            Some(&put_model("aux", "symbol", "x", "1")),
            &UnitTable::product()
        )
        .err(),
        Some(unknown("probe", "power")),
        "role order, and the twins before the model"
    );
}

// The model (section 4.6, "모델").

fn written(text: &str) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    }
}

/// A model of one rule without conditions or delay and with these effects.
fn effects_model(effects: Vec<RuleEffect>) -> SimModel {
    sim_model(Vec::new(), vec![rule(Vec::new(), Nanos(0), effects)])
}

fn put_model(role: &str, table: &str, key: &str, value: &str) -> SimModel {
    effects_model(vec![RuleEffect::Put {
        role: name(role),
        table: name(table),
        key: written(key),
        value: written(value),
    }])
}

/// A model of one rule with this condition, writing a symbol.
fn condition_model(when: Condition) -> SimModel {
    let mut model = put_model("probe", "symbol", "x", "1");
    model.rules[0].when = vec![when];
    model
}

fn debugger_world(model: &SimModel) -> Option<SimError> {
    build(
        &[(name("probe"), std_debugger_v1())],
        Some(model),
        &UnitTable::product(),
    )
    .err()
}

fn hex(written: &str, value: i128) -> hbs_script::fixtures::Written {
    integer(written, value, Radix::Hex)
}

/// `probe.read32 <args> == 1`.
fn read32_is_one(text: &str, args: Vec<(&str, hbs_script::fixtures::Written)>) -> Condition {
    condition_of(
        text,
        reading_source(&["probe", "read32"], args),
        compare(CompareOp::Eq, number("1", 1, 0)),
    )
}

/// Section 4.6 of the model, item 1: the arguments of a condition's reading are its
/// parameters, each once with a value of its type; the required ones and the ones the entry
/// reads are given.
#[test]
fn the_arguments_of_a_model_condition_are_the_parameters_of_its_reading() {
    let given = |text: &str, args: Vec<(&str, hbs_script::fixtures::Written)>| {
        debugger_world(&condition_model(read32_is_one(text, args)))
    };
    assert_eq!(
        given(
            "probe.read32 addr=0x1FFF0000 mask=0xFF == 1",
            vec![
                ("addr", hex("0x1FFF0000", 0x1FFF_0000)),
                ("mask", hex("0xFF", 0xFF))
            ]
        ),
        None
    );
    assert_eq!(
        debugger_world(&condition_model(condition_of(
            "probe.var name=\"boot_state\" == 3",
            reading_source(
                &["probe", "var"],
                vec![("name", written_text("\"boot_state\"", "boot_state"))]
            ),
            compare(CompareOp::Eq, number("3", 3, 0)),
        ))),
        None
    );
    assert_eq!(
        given(
            "probe.read32 addr=0x1 mask=0xFF width=32 == 1",
            vec![
                ("addr", hex("0x1", 1)),
                ("mask", hex("0xFF", 0xFF)),
                ("width", number("32", 32, 0))
            ]
        ),
        Some(unknown("probe", "width"))
    );
    assert_eq!(
        given(
            "probe.read32 addr=0x1 addr=0x2 mask=0xFF == 1",
            vec![
                ("addr", hex("0x1", 1)),
                ("addr", hex("0x2", 2)),
                ("mask", hex("0xFF", 0xFF))
            ]
        ),
        Some(mismatch("probe", "addr"))
    );
    assert_eq!(
        given(
            "probe.read32 addr=\"x\" mask=0xFF == 1",
            vec![
                ("addr", written_text("\"x\"", "x")),
                ("mask", hex("0xFF", 0xFF))
            ]
        ),
        Some(mismatch("probe", "addr"))
    );
    assert_eq!(
        given(
            "probe.read32 addr=-1 mask=0xFF == 1",
            vec![("addr", number("-1", -1, 0)), ("mask", hex("0xFF", 0xFF))]
        ),
        Some(mismatch("probe", "addr")),
        "an address is not below 0"
    );
    assert_eq!(
        given(
            "probe.read32 mask=0xFF == 1",
            vec![("mask", hex("0xFF", 0xFF))]
        ),
        Some(mismatch("probe", "addr")),
        "a required parameter"
    );
    assert_eq!(
        given("probe.read32 addr=0x1 == 1", vec![("addr", hex("0x1", 1))]),
        Some(mismatch("probe", "mask")),
        "a parameter the entry reads; its default is not filled in"
    );
    assert_eq!(
        debugger_world(&condition_model(condition_of(
            "probe.state mode=halt == halted",
            reading_source(&["probe", "state"], vec![("mode", written_word("halt"))]),
            compare(CompareOp::Eq, written_word("halted")),
        ))),
        Some(unknown("probe", "mode")),
        "a reading without parameters"
    );
}

/// Section 4.6 of the model, item 2: a model condition does not read an event, also when the
/// twin has an entry for it.
#[test]
fn a_model_condition_does_not_read_an_event() {
    let with_entry = with(std_debugger_v1(), |kind| {
        twin_mut(kind).readings.push(TwinReading {
            reading: name("halted"),
            when: Vec::new(),
            values: pairs(vec![("reason", literal(word("request")))]),
            cases: Vec::new(),
            otherwise: None,
        });
    });
    let model = condition_model(condition(
        "probe.halted.reason == request",
        &["probe", "halted", "reason"],
        compare(CompareOp::Eq, written_word("request")),
    ));
    assert_eq!(
        build(
            &[(name("probe"), with_entry)],
            Some(&model),
            &UnitTable::product()
        )
        .err(),
        Some(unknown("probe", "halted"))
    );
}

fn emit_effect(role: &str, reading: &str, fields: Vec<(Option<&str>, &str)>) -> RuleEffect {
    RuleEffect::Emit {
        role: name(role),
        reading: name(reading),
        fields: fields
            .into_iter()
            .map(|(field, text)| (field.map(name), written(text)))
            .collect(),
    }
}

fn console_and_can(model: &SimModel, can: DeviceType) -> Option<SimError> {
    build(
        &[(name("uart"), std_console_v1()), (name("bus"), can)],
        Some(model),
        &UnitTable::product(),
    )
    .err()
}

/// Section 4.6 of the model, item 3: an `emit` names a role of the world and an event reading
/// of its type; a field is named, or the reading's default field, or its only field; each
/// once, with a text its type reads.
#[test]
fn a_model_emit_is_of_an_event_reading_and_texts_its_fields_read() {
    let emitted = |effect: RuleEffect| console_and_can(&effects_model(vec![effect]), std_can_v1());
    assert_eq!(
        emitted(emit_effect("uart", "line", vec![(None, "BOOT OK")])),
        None,
        "the only field"
    );
    assert_eq!(
        emitted(emit_effect("bus", "frame", vec![(None, "hex\"01\"")])),
        None,
        "the default field"
    );
    assert_eq!(
        emitted(emit_effect("aux", "line", vec![(None, "x")])),
        Some(SimError::UnknownRole(name("aux")))
    );
    assert_eq!(
        emitted(emit_effect("uart", "state", vec![(None, "open")])),
        Some(unknown("uart", "state")),
        "a level"
    );
    assert_eq!(
        emitted(emit_effect("bus", "frame", vec![(Some("crc"), "1")])),
        Some(unknown("bus", "crc"))
    );
    assert_eq!(
        emitted(emit_effect(
            "bus",
            "frame",
            vec![(Some("id"), "1"), (Some("id"), "2")]
        )),
        Some(mismatch("bus", "id"))
    );
    assert_eq!(
        emitted(emit_effect(
            "bus",
            "frame",
            vec![(None, "hex\"01\""), (Some("data"), "hex\"02\"")]
        )),
        Some(mismatch("bus", "data")),
        "the default field given twice"
    );
    assert_eq!(
        emitted(emit_effect("bus", "frame", vec![(Some("id"), "x")])),
        Some(mismatch("bus", "id"))
    );
    assert_eq!(
        emitted(emit_effect("bus", "frame", vec![(Some("data"), "01")])),
        Some(mismatch("bus", "data")),
        "bytes are written hex\"…\""
    );
    let no_default = with(std_can_v1(), |kind| {
        if let Some(frame) = kind
            .readings
            .iter_mut()
            .find(|r| r.name.as_str() == "frame")
        {
            frame.default_field = None;
        }
    });
    assert_eq!(
        console_and_can(
            &effects_model(vec![emit_effect("bus", "frame", vec![(None, "hex\"01\"")])]),
            no_default
        ),
        Some(unknown("bus", "frame")),
        "several fields and no default"
    );
}

/// Section 4.6 of the model, item 4: a `put` names a role of the world and a table of its twin,
/// with a key and a value its types read.
#[test]
fn a_model_put_is_of_a_table_and_texts_its_types_read() {
    assert_eq!(
        debugger_world(&put_model("probe", "memory", "0x1", "0x2")),
        None
    );
    assert_eq!(
        debugger_world(&put_model("aux", "memory", "0x1", "0x2")),
        Some(SimError::UnknownRole(name("aux")))
    );
    assert_eq!(
        debugger_world(&put_model("probe", "cache", "0x1", "0x2")),
        Some(unknown("probe", "cache"))
    );
    for (key, value) in [
        ("boot", "1"),
        ("-1", "1"),
        ("0x10000000000000000", "1"),
        ("0x1", "1.5"),
        ("0x1", "one"),
    ] {
        assert_eq!(
            debugger_world(&put_model("probe", "memory", key, value)),
            Some(mismatch("probe", "memory")),
            "{key} = {value}"
        );
    }
}

/// Section 4.6 of the model: the effects come after the conditions of their rule, each in list
/// order.
#[test]
fn the_effects_of_a_model_rule_come_after_its_conditions_in_list_order() {
    let mut model = effects_model(vec![
        emit_effect("probe", "state", Vec::new()),
        RuleEffect::Put {
            role: name("probe"),
            table: name("cache"),
            key: written("1"),
            value: written("1"),
        },
    ]);
    assert_eq!(debugger_world(&model), Some(unknown("probe", "state")));
    model.rules[0].effects.swap(0, 1);
    assert_eq!(debugger_world(&model), Some(unknown("probe", "cache")));
    model.rules[0].when = vec![condition(
        "probe.speed == x",
        &["probe", "speed"],
        compare(CompareOp::Eq, written_word("x")),
    )];
    assert_eq!(debugger_world(&model), Some(unknown("probe", "speed")));
}
