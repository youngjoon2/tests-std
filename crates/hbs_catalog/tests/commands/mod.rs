//! `member_commands` (`hbs_catalog.md` 23.5): the member commands of `supply@1` and `relay@1`
//! against the tables of the document, written by hand; the rules of the table on every std
//! type and on the stage-1 type; and the stub answer of `group_command`.

use hbs_catalog::fixtures::{
    registry_std, std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1,
    std_supply_v1, supply_v1,
};
use hbs_catalog::{
    CommandDef, CommandId, CommandKind, CommandOrigin, DeviceType, EffectDecl, Effects,
    GroupCommandError, Output, ReadingClass, Timing, group_command, member_commands,
};
use hbs_schema::fixtures::{name, type_name};
use hbs_schema::{EffectClass, Nanos, Origin};
use hbs_text::TextDocument;

use EffectClass::{DeEnergize, Energize, Setpoint, Stimulate};
use Origin::{Measured, SetpointReadback};
use ReadingClass::{Event, Level};

/// One row of the tables of 23.5: what a member command is, apart from its parameters.
struct Row {
    id: &'static str,
    reading: bool,
    effects: &'static [EffectClass],
    group: Option<&'static str>,
    params: &'static [&'static str],
    pair: Option<&'static str>,
    timed_by: Option<&'static str>,
    poll_ms: Option<u64>,
    /// Field name, origin, class.
    outputs: &'static [(&'static str, Origin, ReadingClass)],
}

const fn verb(
    id: &'static str,
    effects: &'static [EffectClass],
    group: Option<&'static str>,
    params: &'static [&'static str],
) -> Row {
    Row {
        id,
        reading: false,
        effects,
        group,
        params,
        pair: None,
        timed_by: None,
        poll_ms: None,
        outputs: &[],
    }
}

const fn reading(
    id: &'static str,
    group: Option<&'static str>,
    poll_ms: Option<u64>,
    outputs: &'static [(&'static str, Origin, ReadingClass)],
) -> Row {
    Row {
        id,
        reading: true,
        effects: &[EffectClass::Observe],
        group,
        params: &[],
        pair: None,
        timed_by: None,
        poll_ms,
        outputs,
    }
}

/// The table of `supply@1` in 23.5, in the order `member_commands` gives (verbs, then
/// readings, each in the type's order).
const SUPPLY: [Row; 15] = [
    verb("supply.set@1", &[Setpoint], None, &["voltage", "limit"]),
    Row {
        pair: Some("output"),
        ..verb("supply.on@1", &[Energize], None, &[])
    },
    Row {
        pair: Some("output"),
        ..verb("supply.off@1", &[DeEnergize], None, &[])
    },
    verb(
        "supply.set_ovp@1",
        &[Setpoint],
        Some("protection"),
        &["voltage"],
    ),
    verb(
        "supply.set_ocp@1",
        &[Setpoint],
        Some("protection"),
        &["current"],
    ),
    Row {
        pair: Some("output"),
        ..verb("supply.clear_trip@1", &[Energize], Some("protection"), &[])
    },
    verb("supply.arm@1", &[Setpoint], Some("watchdog"), &["period"]),
    verb("supply.kick@1", &[Stimulate], Some("watchdog"), &[]),
    verb(
        "supply.sense@1",
        &[Setpoint],
        Some("remote_sense"),
        &["mode"],
    ),
    Row {
        timed_by: Some("time"),
        ..verb(
            "supply.ramp@1",
            &[Setpoint],
            Some("ramp"),
            &["voltage", "time"],
        )
    },
    reading(
        "supply.voltage@1",
        None,
        Some(100),
        &[("voltage", Measured, Level)],
    ),
    reading(
        "supply.current@1",
        None,
        Some(100),
        &[("current", Measured, Level)],
    ),
    reading(
        "supply.setpoint@1",
        None,
        Some(100),
        &[
            ("voltage", SetpointReadback, Level),
            ("limit", SetpointReadback, Level),
        ],
    ),
    reading(
        "supply.output@1",
        None,
        Some(100),
        &[("output", SetpointReadback, Level)],
    ),
    reading(
        "supply.trip@1",
        Some("protection"),
        None,
        &[("cause", Measured, Event)],
    ),
];

/// The table of `relay@1` in 23.5. An effect by safe side lists the class toward safe first.
const RELAY: [Row; 5] = [
    Row {
        pair: Some("contact"),
        ..verb("relay.close@1", &[DeEnergize, Energize], None, &[])
    },
    Row {
        pair: Some("contact"),
        ..verb("relay.open@1", &[DeEnergize, Energize], None, &[])
    },
    Row {
        pair: Some("contact"),
        timed_by: Some("width"),
        ..verb("relay.pulse@1", &[Energize], Some("pulse"), &["width"])
    },
    reading(
        "relay.state@1",
        None,
        Some(100),
        &[("state", SetpointReadback, Level)],
    ),
    reading(
        "relay.current@1",
        Some("metering"),
        Some(100),
        &[("current", Measured, Level)],
    ),
];

fn check_table(kind: &DeviceType, rows: &[Row]) {
    let commands = member_commands(kind);
    let ids: Vec<String> = commands
        .iter()
        .map(|command| command.id.as_text())
        .collect();
    let expected: Vec<&str> = rows.iter().map(|row| row.id).collect();
    assert_eq!(ids, expected);
    for (command, row) in commands.iter().zip(rows) {
        let CommandKind::Member {
            type_id: of,
            member,
            reading,
        } = &command.kind
        else {
            panic!("{}: not a member: {:?}", row.id, command.kind);
        };
        assert_eq!(of, &kind.id, "{}", row.id);
        assert_eq!(*reading, row.reading, "{}", row.id);
        assert_eq!(
            format!(
                "{}.{}@{}",
                kind.id.name.as_str(),
                member.as_str(),
                kind.id.major
            ),
            row.id
        );
        assert_eq!(
            command.origin,
            CommandOrigin::Type(kind.id.clone()),
            "{}",
            row.id
        );
        assert_eq!(
            command.effects,
            Effects::Declared(row.effects.to_vec()),
            "{}",
            row.id
        );
        let groups: Vec<&str> = command
            .needs_groups
            .iter()
            .map(|group| group.as_str())
            .collect();
        assert_eq!(
            groups,
            row.group.into_iter().collect::<Vec<_>>(),
            "{}",
            row.id
        );
        let params: Vec<&str> = command
            .params
            .iter()
            .map(|param| param.name.as_str())
            .collect();
        assert_eq!(params, row.params, "{}", row.id);
        assert_eq!(command.pair, row.pair.map(name), "{}", row.id);
        let timing = row
            .timed_by
            .map(|by| Timing::DeviceTimed { by: Some(name(by)) });
        assert_eq!(command.timing, timing, "{}", row.id);
        assert_eq!(command.typical, None, "{}", row.id);
        assert_eq!(
            command.poll_period,
            row.poll_ms.map(|ms| Nanos(ms * 1_000_000)),
            "{}",
            row.id
        );
        let outputs: Vec<(&str, Option<Origin>, Option<ReadingClass>)> = command
            .outputs
            .iter()
            .map(|output| (output.name.as_str(), output.origin, output.class))
            .collect();
        let expected: Vec<(&str, Option<Origin>, Option<ReadingClass>)> = row
            .outputs
            .iter()
            .map(|(field, origin, class)| (*field, Some(*origin), Some(*class)))
            .collect();
        assert_eq!(outputs, expected, "{}", row.id);
        assert_eq!(
            (&command.title, &command.help),
            (&None, &None),
            "{}",
            row.id
        );
    }
}

#[test]
fn the_member_commands_of_supply_are_the_table_of_the_document() {
    check_table(&std_supply_v1(), &SUPPLY);
}

#[test]
fn the_member_commands_of_relay_are_the_table_of_the_document() {
    check_table(&std_relay_v1(), &RELAY);
}

fn every_type() -> Vec<DeviceType> {
    vec![
        std_supply_v1(),
        std_relay_v1(),
        std_debugger_v1(),
        std_console_v1(),
        std_can_v1(),
        std_raw_v1(),
        supply_v1(),
    ]
}

/// One command per verb and per reading, verbs first, each in the type's order; the
/// parameters, title, help, timing, typical latency and pair of a verb and the parameters,
/// title, help and poll period of a reading are the member's own, copied.
#[test]
fn every_member_is_one_command_that_copies_what_the_member_declares() {
    for kind in every_type() {
        let commands = member_commands(&kind);
        assert_eq!(
            commands.len(),
            kind.verbs.len() + kind.readings.len(),
            "{}",
            kind.id
        );
        let (verbs, readings) = commands.split_at(kind.verbs.len());
        for (command, verb) in verbs.iter().zip(&kind.verbs) {
            assert_eq!(command.id, member_id(&kind, verb.name.as_str()));
            assert_eq!(command.params, verb.params, "{}", verb.name.as_str());
            assert_eq!(command.title, verb.title);
            assert_eq!(command.help, verb.help);
            assert_eq!(command.timing, verb.timing);
            assert_eq!(command.typical, verb.typical);
            assert_eq!(command.pair, verb.pair);
            assert_eq!(command.poll_period, None);
            let outputs: Vec<Output> = verb
                .outputs
                .iter()
                .map(|field| Output {
                    name: field.name.clone(),
                    value_type: field.value_type.clone(),
                    unit: field.unit.clone(),
                    origin: None,
                    class: None,
                })
                .collect();
            assert_eq!(command.outputs, outputs, "{}", verb.name.as_str());
        }
        for (command, reading) in readings.iter().zip(&kind.readings) {
            assert_eq!(command.id, member_id(&kind, reading.name.as_str()));
            assert_eq!(command.params, reading.params);
            assert_eq!(command.title, reading.title);
            assert_eq!(command.help, reading.help);
            assert_eq!(command.poll_period, reading.poll_period);
            assert_eq!(
                command.effects,
                Effects::Declared(vec![EffectClass::Observe])
            );
            assert_eq!(
                (&command.timing, command.typical, &command.pair),
                (&None, None, &None)
            );
            let outputs: Vec<Output> = reading
                .fields
                .iter()
                .map(|field| Output {
                    name: field.name.clone(),
                    value_type: field.value_type.clone(),
                    unit: field.unit.clone(),
                    origin: Some(reading.origin),
                    class: Some(reading.class),
                })
                .collect();
            assert_eq!(command.outputs, outputs, "{}", reading.name.as_str());
        }
    }
}

fn member_id(kind: &DeviceType, member: &str) -> CommandId {
    CommandId {
        name: type_name(&format!("{}.{member}", kind.id.name.as_str())),
        major: Some(kind.id.major),
    }
}

/// `raw@1` has an output on `query`; a derived reading (`console.number`) has none.
#[test]
fn outputs_are_the_declared_fields_and_none_is_made_up() {
    let raw = member_commands(&std_raw_v1());
    let query = raw
        .iter()
        .find(|command| command.id.as_text() == "raw.query@1")
        .unwrap_or_else(|| panic!("no raw.query: {raw:?}"));
    let names: Vec<&str> = query
        .outputs
        .iter()
        .map(|output| output.name.as_str())
        .collect();
    assert_eq!(names, ["reply"]);
    let console = member_commands(&std_console_v1());
    let number: &CommandDef = console
        .iter()
        .find(|command| command.id.as_text() == "console.number@1")
        .unwrap_or_else(|| panic!("no console.number: {console:?}"));
    assert!(number.outputs.is_empty());
}

/// 23.5, the row `effects`: an effect by safe side lists each class once. When the two classes
/// are the same the command declares that class alone, not twice; when they differ, the class
/// toward safe and then the other. No std type has one class on both sides, so the relay's
/// `close` is given one here.
#[test]
fn an_effect_by_safe_side_with_one_class_on_both_sides_is_declared_once() {
    let mut relay = std_relay_v1();
    let Some(close) = relay
        .verbs
        .iter_mut()
        .find(|verb| verb.name.as_str() == "close")
    else {
        panic!("no relay.close");
    };
    close.effect = EffectDecl::BySafeSide {
        toward_safe: Stimulate,
        otherwise: Stimulate,
    };
    let commands = member_commands(&relay);
    let effects_of = |id: &str| {
        commands
            .iter()
            .find(|command| command.id.as_text() == id)
            .map(|command| command.effects.clone())
            .unwrap_or_else(|| panic!("no {id}"))
    };
    assert_eq!(
        effects_of("relay.close@1"),
        Effects::Declared(vec![Stimulate])
    );
    assert_eq!(
        effects_of("relay.open@1"),
        Effects::Declared(vec![DeEnergize, Energize])
    );
}

#[test]
fn a_type_with_neither_verbs_nor_readings_makes_no_command() {
    let empty = DeviceType {
        verbs: Vec::new(),
        readings: Vec::new(),
        ..std_raw_v1()
    };
    assert!(member_commands(&empty).is_empty());
}

#[test]
fn the_id_text_has_the_major_when_there_is_one() {
    let id = CommandId {
        name: type_name("supply.on"),
        major: Some(1),
    };
    assert_eq!(id.as_text(), "supply.on@1");
    let bare = CommandId {
        name: type_name("power_up"),
        major: None,
    };
    assert_eq!(bare.as_text(), "power_up");
}

/// The order of ids is the bytes of the name, then the major; not the bytes of the text
/// (`supply.on` before `supply.on0` and `x@9` before `x@10`).
#[test]
fn ids_are_ordered_by_name_and_then_major() {
    let id = |text: &str, major: Option<u32>| CommandId {
        name: type_name(text),
        major,
    };
    assert!(id("supply.on", Some(1)) < id("supply.on0", Some(1)));
    assert!(id("x", Some(9)) < id("x", Some(10)));
    assert!(id("x", None) < id("x", Some(0)));
    assert!(id("a.b", Some(1)) < id("a.b.c", Some(1)));
}

/// Stage stub: any node, any registry.
#[test]
fn group_command_answers_its_stage_stub() {
    let document = TextDocument::parse(b"uses supply main\n")
        .unwrap_or_else(|error| panic!("not a document: {error:?}"));
    let script = hbs_script::parse(&document);
    let node = &script.nodes[0];
    let id = CommandId {
        name: type_name("power_up"),
        major: None,
    };
    assert_eq!(
        group_command(id, node, CommandOrigin::ProjectFile, &registry_std()),
        Err(GroupCommandError::NotInThisStage)
    );
}
