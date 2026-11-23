//! The facts of the fixtures that the reference tables of contract 24
//! (`docs/interfaces/hbs_sim.md` 13.6 to 13.14) are written from: the roles of the world `E`,
//! the twins and members of the five std types, and the rules of the example model. If a
//! fixture changes one of these facts, a test fails here, and the tables are written again in
//! the same contract change.

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{dut_ecu_a, sim_ecu_a};
use hbs_catalog::fixtures::{
    std_can_v1, std_console_v1, std_debugger_v1, std_relay_v1, std_supply_v1,
};
use hbs_catalog::{DeviceType, ReadingClass, TwinExpr, TwinRule};
use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Dimension, Name, Nanos, Origin, Value, ValueType};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word as written_word};

use crate::support::{quantity, twin_of, word};

fn texts(names: &[Name]) -> Vec<&str> {
    names.iter().map(Name::as_str).collect()
}

/// The state variables of a type's twin with their start values, in order.
fn state_of(kind: &DeviceType) -> Vec<(&str, Value)> {
    twin_of(kind)
        .state
        .iter()
        .map(|var| (var.name.as_str(), var.initial.clone()))
        .collect()
}

fn verb_entries(kind: &DeviceType) -> Vec<&str> {
    twin_of(kind)
        .verbs
        .iter()
        .map(|entry| entry.verb.as_str())
        .collect()
}

fn reading_entries(kind: &DeviceType) -> Vec<&str> {
    twin_of(kind)
        .readings
        .iter()
        .map(|entry| entry.reading.as_str())
        .collect()
}

/// The `set` of a twin verb entry.
fn sets<'a>(kind: &'a DeviceType, verb: &str) -> &'a [(Name, TwinExpr)] {
    match twin_of(kind)
        .verbs
        .iter()
        .find(|entry| entry.verb.as_str() == verb)
    {
        Some(entry) => &entry.set,
        None => panic!("no twin entry for {verb}"),
    }
}

/// The value expression of a single-valued twin reading entry.
fn value_of<'a>(kind: &'a DeviceType, reading: &str) -> &'a TwinExpr {
    match twin_of(kind)
        .readings
        .iter()
        .find(|entry| entry.reading.as_str() == reading)
        .map(|entry| entry.values.as_slice())
    {
        Some([(_, expr)]) => expr,
        other => panic!("{reading}: {other:?}"),
    }
}

fn literal(text: &str) -> TwinExpr {
    TwinExpr::Literal(word(text))
}

fn param(text: &str) -> TwinExpr {
    TwinExpr::Param(name(text))
}

fn assignment(var: &str, expr: TwinExpr) -> (Name, TwinExpr) {
    (name(var), expr)
}

/// The reading's class, origin, field names with their types, and default field.
fn reading_shape(
    kind: &DeviceType,
    reading: &str,
) -> (
    ReadingClass,
    Origin,
    Vec<(String, ValueType)>,
    Option<String>,
) {
    let Some(found) = kind.reading(&name(reading)) else {
        panic!("{:?} has no reading {reading}", kind.id);
    };
    (
        found.class,
        found.origin,
        found
            .fields
            .iter()
            .map(|field| (field.name.as_str().to_owned(), field.value_type.clone()))
            .collect(),
        found
            .default_field
            .as_ref()
            .map(|field| field.as_str().to_owned()),
    )
}

/// The parameters of a member: name, type, limit kind, default.
fn params_of(params: &[hbs_catalog::Param]) -> Vec<(&str, ValueType, Option<&str>, Option<Value>)> {
    params
        .iter()
        .map(|param| {
            (
                param.name.as_str(),
                param.value_type.clone(),
                param.limit.as_ref().map(Name::as_str),
                param.default.clone(),
            )
        })
        .collect()
}

fn verb_params<'a>(
    kind: &'a DeviceType,
    verb: &str,
) -> Vec<(&'a str, ValueType, Option<&'a str>, Option<Value>)> {
    match kind.verb(&name(verb)) {
        Some(found) => params_of(&found.params),
        None => panic!("{:?} has no verb {verb}", kind.id),
    }
}

/// Table 13.6: the world `E` has the roles of `ecu_a` in profile order with these types.
#[test]
fn the_world_e_has_the_roles_of_ecu_a_in_profile_order() {
    let profile = dut_ecu_a();
    let roles: Vec<(&str, &str)> = profile
        .roles
        .iter()
        .map(|role| (role.name.as_str(), role.type_name.as_str()))
        .collect();
    assert_eq!(
        roles,
        [
            ("main", "supply"),
            ("ign", "relay"),
            ("probe", "debugger"),
            ("uart", "console"),
            ("bus", "can"),
        ]
    );
}

/// Tables 13.7, 13.8, 13.11 and 13.13: the supply twin's state, groups, ratings, entries, the
/// limits of the rated parameters and the trip rule.
#[test]
fn the_supply_twin_has_the_state_ratings_and_trip_rule_of_the_tables() {
    let supply = std_supply_v1();
    assert!(supply.per_channel);
    assert_eq!(
        state_of(&supply),
        [
            ("voltage", Value::Quantity(volts(0, 0))),
            ("limit", Value::Quantity(amps(0, 0))),
            ("output", word("off")),
            ("ovp", Value::Quantity(volts(30, 0))),
            ("ocp", Value::Quantity(amps(5, 0))),
            ("sense", word("local")),
            ("watchdog", word("disarmed")),
            ("period", Value::Quantity(quantity(0, 0, "s"))),
        ]
    );
    let twin = twin_of(&supply);
    assert_eq!(
        texts(&twin.groups),
        ["protection", "watchdog", "remote_sense"]
    );
    let ratings: Vec<(&str, Option<_>, _)> = twin
        .rating
        .iter()
        .map(|rating| (rating.kind.as_str(), rating.min.clone(), rating.max.clone()))
        .collect();
    assert_eq!(
        ratings,
        [
            ("voltage", None, volts(30, 0)),
            ("current", None, amps(5, 0))
        ]
    );
    assert_eq!(
        verb_entries(&supply),
        [
            "set",
            "on",
            "off",
            "set_ovp",
            "set_ocp",
            "clear_trip",
            "arm",
            "kick",
            "sense"
        ]
    );
    assert_eq!(
        reading_entries(&supply),
        [
            "voltage",
            "current",
            "setpoint",
            "output",
            "protection_state",
            "watchdog_state"
        ]
    );
    let voltage = || ValueType::Quantity(Dimension::Voltage);
    let current = || ValueType::Quantity(Dimension::Current);
    assert_eq!(
        verb_params(&supply, "set"),
        [
            ("voltage", voltage(), Some("voltage"), None),
            ("limit", current(), Some("current"), None)
        ]
    );
    assert_eq!(
        verb_params(&supply, "set_ovp"),
        [("voltage", voltage(), Some("voltage"), None)]
    );
    assert_eq!(
        verb_params(&supply, "set_ocp"),
        [("current", current(), Some("current"), None)]
    );
    assert!(
        supply.verb(&name("ramp")).is_some(),
        "ramp is a member without an entry"
    );
    assert_eq!(
        sets(&supply, "set_ocp"),
        [assignment("ocp", param("current"))]
    );
    assert_eq!(
        sets(&supply, "clear_trip"),
        [assignment("output", literal("on"))]
    );

    let [rule] = twin.rules.as_slice() else {
        panic!("one twin rule: {:?}", twin.rules);
    };
    assert_eq!(rule.when.len(), 2);
    assert_eq!(rule.set, [assignment("output", literal("tripped"))]);
    let [emit] = rule.emit.as_slice() else {
        panic!("one event: {:?}", rule.emit);
    };
    assert_eq!(emit.reading.as_str(), "trip");
    assert_eq!(emit.fields, [assignment("cause", literal("ocp"))]);
    assert_eq!(
        reading_shape(&supply, "trip"),
        (
            ReadingClass::Event,
            Origin::Measured,
            vec![(
                "cause".to_owned(),
                ValueType::Enum(vec![name("ovp"), name("ocp"), name("unknown")])
            )],
            None
        )
    );
}

/// Table 13.12: the relay twin starts open, `close` and `open` set the state, and `pulse`
/// closes and opens again after its width.
#[test]
fn the_relay_twin_closes_and_opens_again_after_the_pulse_width() {
    let relay = std_relay_v1();
    assert!(relay.per_channel);
    assert_eq!(state_of(&relay), [("state", word("open"))]);
    let twin = twin_of(&relay);
    assert_eq!(texts(&twin.groups), ["readback", "pulse"]);
    assert!(twin.rating.is_empty());
    assert_eq!(verb_entries(&relay), ["close", "open", "pulse"]);
    assert_eq!(
        sets(&relay, "close"),
        [assignment("state", literal("closed"))]
    );
    assert_eq!(sets(&relay, "open"), [assignment("state", literal("open"))]);
    assert_eq!(
        sets(&relay, "pulse"),
        [assignment("state", literal("closed"))]
    );
    let Some(pulse) = twin
        .verbs
        .iter()
        .find(|entry| entry.verb.as_str() == "pulse")
    else {
        panic!("no pulse entry");
    };
    let [later] = pulse.later.as_slice() else {
        panic!("one later block: {:?}", pulse.later);
    };
    assert_eq!(later.after, param("width"));
    assert_eq!(later.set, [assignment("state", literal("open"))]);
    assert!(later.emit.is_empty() && pulse.emit.is_empty() && pulse.put.is_empty());
    assert_eq!(
        verb_params(&relay, "pulse"),
        [(
            "width",
            ValueType::Quantity(Dimension::Duration),
            None,
            None
        )]
    );
}

/// Tables 13.9 and 13.14: the debugger twin's state machine, its two tables, the event of
/// `halt`, the `reset` entry with the rules `Dh` and `Dr` (13.6), the expressions of the
/// memory and symbol readings, and their parameters.
#[test]
fn the_debugger_twin_has_the_state_machine_tables_and_halted_event() {
    let debugger = std_debugger_v1();
    assert!(!debugger.per_channel);
    assert_eq!(
        state_of(&debugger),
        [
            ("state", word("disconnected")),
            ("image", word("none")),
            ("reset_mode", word("none"))
        ]
    );
    let twin = twin_of(&debugger);
    let tables: Vec<(&str, ValueType, ValueType)> = twin
        .tables
        .iter()
        .map(|table| (table.name.as_str(), table.key.clone(), table.value.clone()))
        .collect();
    assert_eq!(
        tables,
        [
            ("memory", ValueType::Address, ValueType::Int),
            ("symbol", ValueType::Text, ValueType::Int)
        ]
    );
    assert_eq!(texts(&twin.groups), ["flash", "symbols"]);
    assert_eq!(
        verb_entries(&debugger),
        ["connect", "disconnect", "reset", "halt", "go", "load"]
    );
    assert_eq!(
        sets(&debugger, "connect"),
        [assignment("state", literal("halted"))]
    );
    assert_eq!(
        sets(&debugger, "reset"),
        [assignment("reset_mode", param("mode"))]
    );
    let Some(reset) = twin
        .verbs
        .iter()
        .find(|entry| entry.verb.as_str() == "reset")
    else {
        panic!("no reset entry");
    };
    assert!(reset.emit.is_empty() && reset.put.is_empty() && reset.later.is_empty());
    assert_eq!(
        verb_params(&debugger, "reset"),
        [(
            "mode",
            ValueType::Enum(vec![name("halt"), name("run")]),
            None,
            None
        )]
    );
    let reset_rule = |mode: &str, reached: &str| TwinRule {
        when: vec![condition(
            &format!("reset_mode == {mode}"),
            &["reset_mode"],
            compare(CompareOp::Eq, written_word(mode)),
        )],
        set: vec![
            assignment("state", literal(reached)),
            assignment("reset_mode", literal("none")),
        ],
        emit: Vec::new(),
    };
    assert_eq!(
        twin.rules,
        [reset_rule("halt", "halted"), reset_rule("run", "running")],
        "Dh and Dr in file order"
    );
    assert_eq!(
        sets(&debugger, "halt"),
        [assignment("state", literal("halted"))]
    );
    assert_eq!(
        sets(&debugger, "go"),
        [assignment("state", literal("running"))]
    );
    assert_eq!(
        sets(&debugger, "load"),
        [assignment("image", literal("loaded"))]
    );
    let Some(halt) = twin
        .verbs
        .iter()
        .find(|entry| entry.verb.as_str() == "halt")
    else {
        panic!("no halt entry");
    };
    let [halted] = halt.emit.as_slice() else {
        panic!("one event: {:?}", halt.emit);
    };
    assert_eq!(halted.reading.as_str(), "halted");
    assert_eq!(halted.fields, [assignment("reason", literal("request"))]);
    let (class, origin, fields, default_field) = reading_shape(&debugger, "halted");
    assert_eq!((class, origin), (ReadingClass::Event, Origin::Measured));
    let field_names: Vec<&str> = fields.iter().map(|(field, _)| field.as_str()).collect();
    assert_eq!(field_names, ["reason", "pc"]);
    assert_eq!(default_field.as_deref(), Some("reason"));

    assert_eq!(
        reading_entries(&debugger),
        [
            "state", "read8", "read16", "read32", "read64", "image", "var"
        ]
    );
    let masked = TwinExpr::Masked {
        value: Box::new(TwinExpr::Lookup {
            table: name("memory"),
            key: Box::new(param("addr")),
        }),
        mask: Box::new(param("mask")),
    };
    for reading in ["read8", "read16", "read32", "read64"] {
        assert_eq!(value_of(&debugger, reading), &masked, "{reading}");
    }
    assert_eq!(
        value_of(&debugger, "var"),
        &TwinExpr::Lookup {
            table: name("symbol"),
            key: Box::new(param("name")),
        }
    );
    let Some(read32) = debugger.reading(&name("read32")) else {
        panic!("no read32");
    };
    assert_eq!(
        params_of(&read32.params),
        [
            ("addr", ValueType::Address, None, None),
            ("mask", ValueType::Int, None, Some(Value::Int(0xFFFF_FFFF)))
        ]
    );
    let Some(var) = debugger.reading(&name("var")) else {
        panic!("no var");
    };
    assert_eq!(
        params_of(&var.params),
        [("name", ValueType::Text, None, None)]
    );
    assert_eq!(
        verb_params(&debugger, "load"),
        [
            ("image", ValueType::Image, None, None),
            ("verify", ValueType::Bool, None, Some(Value::Bool(true)))
        ]
    );
    for member in ["wait_halt", "write32", "step"] {
        assert!(
            debugger.verb(&name(member)).is_some(),
            "{member} is a member"
        );
        assert!(
            !verb_entries(&debugger).contains(&member),
            "{member} has no entry"
        );
    }
}

/// Tables 13.8 and 13.10: the console and CAN twins, their safe verbs and their events.
#[test]
fn the_console_and_can_twins_have_the_states_and_events_of_the_tables() {
    let console = std_console_v1();
    assert!(!console.per_channel);
    assert_eq!(state_of(&console), [("state", word("open"))]);
    assert_eq!(
        sets(&console, "close"),
        [assignment("state", literal("closed"))]
    );
    assert_eq!(
        reading_shape(&console, "line"),
        (
            ReadingClass::Event,
            Origin::Measured,
            vec![("text".to_owned(), ValueType::Text)],
            None
        )
    );
    assert!(twin_of(&console).groups.is_empty());

    let can = std_can_v1();
    assert!(!can.per_channel);
    assert_eq!(state_of(&can), [("state", word("on"))]);
    assert_eq!(sets(&can, "bus_off"), [assignment("state", literal("off"))]);
    assert!(sets(&can, "send").is_empty());
    assert_eq!(
        reading_shape(&can, "frame"),
        (
            ReadingClass::Event,
            Origin::Measured,
            vec![
                ("id".to_owned(), ValueType::Int),
                ("data".to_owned(), ValueType::Bytes),
                ("dlc".to_owned(), ValueType::Int),
            ],
            Some("data".to_owned())
        )
    );
    assert!(twin_of(&can).groups.is_empty());
}

/// The origins the tables give the readings (13.6).
#[test]
fn the_origins_are_those_of_the_tables() {
    let origin = |kind: &DeviceType, reading: &str| match kind.reading(&name(reading)) {
        Some(found) => found.origin,
        None => panic!("{:?} has no reading {reading}", kind.id),
    };
    let supply = std_supply_v1();
    let debugger = std_debugger_v1();
    for (kind, reading, expected) in [
        (&supply, "voltage", Origin::Measured),
        (&supply, "current", Origin::Measured),
        (&supply, "setpoint", Origin::SetpointReadback),
        (&supply, "output", Origin::SetpointReadback),
        (&debugger, "state", Origin::Measured),
        (&debugger, "read32", Origin::Measured),
        (&debugger, "var", Origin::Measured),
        (&debugger, "image", Origin::Commanded),
    ] {
        assert_eq!(origin(kind, reading), expected, "{reading}");
    }
    for kind in [std_relay_v1(), std_console_v1(), std_can_v1()] {
        assert_eq!(
            origin(&kind, "state"),
            Origin::SetpointReadback,
            "{:?}",
            kind.id
        );
    }
}

/// Tables 13.7 to 13.11: the eight rules of `M` with their delays and their kinds of effect.
/// That each rule is what the file says is `hbs_bench`'s test (`tests/ecu_a_model`).
#[test]
fn the_example_model_has_the_eight_rules_of_the_tables() {
    let model = sim_ecu_a();
    assert!(model.initial.is_empty());
    let shape: Vec<(usize, Nanos, Vec<&str>)> = model
        .rules
        .iter()
        .map(|rule| {
            let effects = rule
                .effects
                .iter()
                .map(|effect| match effect {
                    RuleEffect::Draw { .. } => "draw",
                    RuleEffect::Emit { .. } => "emit",
                    RuleEffect::Put { .. } => "put",
                    _ => "other",
                })
                .collect();
            (rule.when.len(), rule.after, effects)
        })
        .collect();
    let ms = |n: u64| Nanos(n * 1_000_000);
    assert_eq!(
        shape,
        [
            (4, ms(300), vec!["emit", "draw"]),
            (4, ms(300), vec!["emit", "draw"]),
            (0, Nanos(0), vec!["put"]),
            (0, Nanos(0), vec!["put"]),
            (4, ms(400), vec!["put"]),
            (4, ms(500), vec!["put"]),
            (2, Nanos(0), vec!["emit"]),
            (2, ms(100), vec!["emit"]),
        ]
    );
    let targets: Vec<(&str, &str)> = model
        .rules
        .iter()
        .flat_map(|rule| rule.effects.iter())
        .filter_map(|effect| match effect {
            RuleEffect::Emit { role, reading, .. } => Some((role.as_str(), reading.as_str())),
            RuleEffect::Put { role, table, .. } => Some((role.as_str(), table.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        targets,
        [
            ("uart", "line"),
            ("uart", "line"),
            ("probe", "memory"),
            ("probe", "symbol"),
            ("probe", "memory"),
            ("probe", "symbol"),
            ("bus", "frame"),
            ("bus", "frame"),
        ]
    );
}
