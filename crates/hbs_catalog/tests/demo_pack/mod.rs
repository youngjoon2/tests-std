//! The pack `demo` of contract 30 (`docs/interfaces/demo-pack.md`): the bytes of its type file
//! and the table structure of that file against `demo_fan_v1()`, the declarations the document
//! lists, the digest file `fixtures/s2/digests/demo.txt` against the digest fixtures, the group
//! command against the pack's command file read by the rule of `hbs_catalog.md` 23.6, and the
//! registry of the demo project against the document and the other fixtures.
//!
//! The SHA-256 of the bytes and of the hashed texts are `hbs_files`' test (`demo_files`).

use hbs_catalog::fixtures::{
    TEXT_DEMO_FAN_TYPE, TEXT_DIGESTS_DEMO, demo_fan_v1, demo_pack_entry, demo_snapshot,
    demo_spin_up, digest_demo_fan_type, digest_demo_pack, digest_demo_registry, digest_std_pack,
    registry_demo, std_pack_entry, units_demo,
};
use hbs_catalog::{
    CommandId, CommandKind, CommandLookup, CommandOrigin, DeviceType, EffectDecl, Effects,
    Generation, PackPlace, PackState, ReadingClass, RegistryProblem, SafeDecl, SafeLookup,
    TypeLookup,
};
use hbs_schema::fixtures::{decimal, name, type_id, type_name};
use hbs_schema::{Dimension, EffectClass, Origin, Unit, UnitTable, Value, ValueType};
use hbs_script::fixtures::{document_demo_spin_up, script_demo_spin_up};
use hbs_script::{NodeKind, ParamType};

use crate::std_files::check_type_file;
use crate::support::lines;

/// The type file: UTF-8 text with LF, no byte order mark, one final line feed, no tab, no
/// comment, no trailing space and no indentation (`hbs_catalog.md` 17.3 for the std files);
/// 1344 bytes and 65 lines as counted with `wc -lc`. Only the title and the two help texts
/// hold letters outside ASCII.
#[test]
fn the_type_file_is_lf_text_whose_only_non_ascii_lines_are_its_texts() {
    let text = TEXT_DEMO_FAN_TYPE;
    assert!(!text.starts_with('\u{feff}') && !text.contains('\r') && !text.contains('\t'));
    assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
    assert!(!text.contains('#'));
    assert_eq!(text.len(), 1344);
    assert_eq!(lines(text).len(), 65);
    let mut non_ascii = Vec::new();
    for (line, number) in lines(text).into_iter().zip(1..) {
        assert!(
            !line.ends_with(' ') && !line.starts_with(' '),
            "line {number}"
        );
        if !line.is_ascii() {
            non_ascii.push(line.split_once(" = ").map(|(key, _)| key));
        }
    }
    assert_eq!(non_ascii, [Some("title"), Some("help"), Some("help")]);
    assert_eq!(lines(text)[0], "type = \"demo.fan@1\"");
}

/// Every table of the type file is a member, parameter, field, unit or twin entry of
/// `demo_fan_v1()`, in the same order, with the keys written as the type holds them.
#[test]
fn the_type_file_has_the_structure_of_its_fixture() {
    check_type_file(TEXT_DEMO_FAN_TYPE, &demo_fan_v1());
}

/// Annex B D-5.1 and the description document: what the type declares.
#[test]
fn the_demo_type_declares_what_the_contract_lists() {
    let fan = demo_fan_v1();
    assert_eq!(fan.id, type_id("demo.fan", 1));
    assert!(!fan.per_channel);
    assert_eq!(fan.limit_kinds, [name("speed")]);
    let rotation = ValueType::Quantity(Dimension::Pack(type_name("demo.rotation")));
    // The unit `rpm` of the pack dimension `demo.rotation`, factor 1: declared by this file.
    assert_eq!(fan.units.len(), 1);
    let unit = &fan.units[0];
    assert_eq!(
        (unit.symbol.as_str(), unit.dimension.as_str()),
        ("rpm", "demo.rotation")
    );
    assert_eq!(unit.factor.to_string(), "1");
    // `set_speed(speed)` is a setpoint held against the limit kind `speed`.
    let set_speed = fan.verb(&name("set_speed")).unwrap();
    assert_eq!(set_speed.effect, EffectDecl::Always(EffectClass::Setpoint));
    assert_eq!(set_speed.params.len(), 1);
    assert_eq!(set_speed.params[0].value_type, rotation);
    assert_eq!(set_speed.params[0].limit, Some(name("speed")));
    // `start` energizes and `stop` de-energizes; both are the state pair `running`.
    for (verb, effect) in [
        ("start", EffectClass::Energize),
        ("stop", EffectClass::DeEnergize),
    ] {
        let verb = fan.verb(&name(verb)).unwrap();
        assert_eq!(verb.effect, EffectDecl::Always(effect));
        assert_eq!(verb.pair, Some(name("running")));
        assert_eq!(verb.confirmed_by, Some(name("state")));
    }
    // The levels `speed` (rpm, measured) and `state`, the event `alarm` (code and text).
    let speed = fan.reading(&name("speed")).unwrap();
    assert_eq!(
        (speed.class, speed.origin),
        (ReadingClass::Level, Origin::Measured)
    );
    assert_eq!(speed.fields[0].value_type, rotation);
    let alarm = fan.reading(&name("alarm")).unwrap();
    assert_eq!(alarm.class, ReadingClass::Event);
    assert_eq!(alarm.default_field, Some(name("code")));
    let fields: Vec<(&str, &ValueType)> = alarm
        .fields
        .iter()
        .map(|field| (field.name.as_str(), &field.value_type))
        .collect();
    assert_eq!(
        fields,
        [("code", &ValueType::Int), ("text", &ValueType::Text)]
    );
    // The fixed safe state `stop`, and so the effect of each verb on any role.
    let SafeDecl::Fixed(_) = &fan.safe else {
        panic!("the fan has a fixed safe state");
    };
    let SafeLookup::Reach(safe) = fan.safe_for(None) else {
        panic!("a role of the fan reaches its safe state");
    };
    assert_eq!(safe.verb, name("stop"));
    assert_eq!(
        fan.effect_of(&name("start"), None),
        Some(EffectClass::Energize)
    );
    // The twin: rated to 5000 rpm, with an entry for every verb and level, none for the event
    // (the DUT model `rig_a` raises it).
    let twin = fan.twin.as_ref().unwrap();
    assert_eq!(twin.rating.len(), 1);
    assert_eq!(twin.rating[0].kind, name("speed"));
    assert_eq!(twin.rating[0].max.value.to_string(), "5000");
    assert_eq!(twin.rating[0].max.unit.symbol, "rpm");
    let entries: Vec<&str> = twin.verbs.iter().map(|entry| entry.verb.as_str()).collect();
    assert_eq!(entries, ["set_speed", "start", "stop"]);
    let entries: Vec<&str> = twin
        .readings
        .iter()
        .map(|entry| entry.reading.as_str())
        .collect();
    assert_eq!(entries, ["speed", "state"]);
}

/// One block of `demo.txt`: the digest, the label, and the hashed lines (none for a file).
struct Block<'t> {
    digest: &'t str,
    label: &'t str,
    hashed: Vec<&'t str>,
}

/// `demo.txt` (`docs/interfaces/demo-pack.md`): after the first line, a line `sha256:<hex>`,
/// two spaces, a label starts a block; the lines after it that start with two spaces are the
/// hashed text. A block without hashed text is the digest of the file its label names.
fn blocks() -> Vec<Block<'static>> {
    let all = lines(TEXT_DIGESTS_DEMO);
    assert_eq!(all[0], "hbs-digests 1");
    let mut blocks: Vec<Block<'static>> = Vec::new();
    for line in &all[1..] {
        if let Some(hashed) = line.strip_prefix("  ") {
            let Some(block) = blocks.last_mut() else {
                panic!("a hashed line before any digest: `{line}`");
            };
            block.hashed.push(hashed);
            continue;
        }
        let (digest, label) = line
            .split_once("  ")
            .unwrap_or_else(|| panic!("no two spaces in `{line}`"));
        blocks.push(Block {
            digest,
            label,
            hashed: Vec::new(),
        });
    }
    blocks
}

#[test]
fn the_digest_file_lists_the_eight_files_then_the_pack_and_the_registry() {
    assert!(TEXT_DIGESTS_DEMO.ends_with('\n') && !TEXT_DIGESTS_DEMO.contains('\r'));
    let blocks = blocks();
    let labels: Vec<&str> = blocks.iter().map(|block| block.label).collect();
    let pack = "fixtures/s2/demo/.hbstudio/packs/demo/";
    assert_eq!(
        labels,
        [
            "fixtures/s2/demo/hbstudio.toml".to_owned(),
            format!("{pack}pack.toml"),
            format!("{pack}types/fan.type.toml"),
            format!("{pack}commands/fan.hbt"),
            "fixtures/s2/demo/duts/rig_a.dut.toml".to_owned(),
            "fixtures/s2/demo/duts/rig_a.sim.toml".to_owned(),
            "fixtures/s2/demo/tests/fan.hbt".to_owned(),
            "fixtures/s2/demo/tests/fan_limit.hbt".to_owned(),
            "pack demo 0.1.0".to_owned(),
            "registry demo".to_owned(),
        ]
    );
    for block in &blocks[..8] {
        assert!(block.hashed.is_empty(), "{}", block.label);
    }
    assert_eq!(blocks[2].digest, digest_demo_fan_type().as_str());
    // The pack digest hashes the `file` line of each listed file with the digest the file's
    // block gives, sorted by bytes.
    let digest_of = |path: &str| {
        blocks
            .iter()
            .find(|block| block.label == format!("{pack}{path}"))
            .unwrap()
            .digest
    };
    let mut files: Vec<String> = ["pack.toml", "types/fan.type.toml", "commands/fan.hbt"]
        .iter()
        .map(|path| format!("file {path} {}", digest_of(path)))
        .collect();
    files.sort();
    assert_eq!(blocks[8].hashed, files);
    assert_eq!(blocks[8].digest, digest_demo_pack().as_str());
    // The registry content: both selected packs and the project's one pin, sorted by bytes.
    assert_eq!(
        blocks[9].hashed,
        [
            format!("pack demo 0.1.0 {}", digest_demo_pack().as_str()),
            format!("pack std 0.3.0 {}", digest_std_pack().as_str()),
            "pin demo.fan 1".to_owned(),
        ]
    );
    assert_eq!(blocks[9].digest, digest_demo_registry().as_str());
}

/// `hbs_catalog.md` 23.6 applied by hand to the pack's command file: the help is the `about`
/// line, one parameter per `param` line in order (the role parameter typed by the pack type,
/// the other by the pack dimension, with its range and default), and the effects of the
/// lines' verbs on the parameter's type, in line order.
#[test]
fn the_group_command_is_the_command_file_read_by_the_group_rule() {
    let document = document_demo_spin_up();
    let script = script_demo_spin_up();
    let command = demo_spin_up();
    assert_eq!(
        command.id,
        CommandId {
            name: type_name("demo.spin_up"),
            major: Some(1),
        }
    );
    assert_eq!(command.kind, CommandKind::Group);
    assert_eq!(command.origin, CommandOrigin::Pack(type_name("demo")));
    let group = &script.nodes[0];
    let NodeKind::Group(group_name) = &group.kind else {
        panic!("the command file is one group");
    };
    assert_eq!(group_name.value.as_str(), "spin_up");
    let about = group
        .children
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::About(text) => Some(text.value.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(command.help, Some(about));
    assert_eq!(command.title, None);
    let fan = demo_fan_v1();
    let lines: Vec<&hbs_script::Param> = group
        .children
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Param(param) => Some(param),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), command.params.len());
    for (line, param) in lines.iter().zip(&command.params) {
        assert_eq!(param.name, line.name.value);
        assert_eq!(param.required, line.default.is_none());
        assert_eq!(param.default.is_some(), line.default.is_some());
        assert_eq!(param.range.is_some(), line.range.is_some());
        assert_eq!((param.limit.as_ref(), param.filter.as_ref()), (None, None));
        let ParamType::TypeName(written) = &line.type_word.value else {
            panic!("{:?} is typed by a qualified name", param.name);
        };
        let expected = if written.as_str() == "demo.fan" {
            ValueType::Role(type_name("demo.fan"))
        } else {
            // The pack dimension: the type of the verb parameter the type declares with it.
            fan.verb(&name("set_speed")).unwrap().params[0]
                .value_type
                .clone()
        };
        assert_eq!(param.value_type, expected);
    }
    let speed = &command.params[1];
    let rpm = |value: &Value| match value {
        Value::Quantity(quantity) => (quantity.value.to_string(), quantity.unit.symbol.clone()),
        other => panic!("{other:?} is no quantity"),
    };
    assert_eq!(
        rpm(speed.default.as_ref().unwrap()),
        ("1000".to_owned(), "rpm".to_owned())
    );
    let (low, high) = speed.range.as_ref().unwrap();
    assert_eq!(rpm(low), ("0".to_owned(), "rpm".to_owned()));
    assert_eq!(rpm(high), ("5000".to_owned(), "rpm".to_owned()));
    // Effects: each action line's verb on the type of its role parameter, first time first.
    let mut derived: Vec<EffectClass> = Vec::new();
    for node in &group.children {
        if let NodeKind::Action(action) = &node.kind {
            assert_eq!(
                action.role.value,
                name("fan"),
                "{:?}",
                document.line(node.line)
            );
            let effect = fan.effect_of(&action.verb.value, None).unwrap();
            if !derived.contains(&effect) {
                derived.push(effect);
            }
        }
    }
    assert_eq!(command.effects, Effects::Derived(derived));
}

/// The registry of the demo project (`hbs_catalog.md` 23.2 to 23.4): the packs in id order
/// with their places and states, the types in type id order with `demo.fan@1` between the std
/// types, the project's pin, the group command found by its qualified name, the user place not
/// read; and its first snapshot.
#[test]
fn the_demo_registry_holds_both_packs_the_pin_and_the_group() {
    let registry = registry_demo();
    assert_eq!(registry.packs(), [demo_pack_entry(), std_pack_entry()]);
    let demo = demo_pack_entry();
    assert_eq!(
        (demo.places.as_slice(), demo.state, demo.selected),
        (&[PackPlace::Project][..], PackState::NotEnabled, true)
    );
    assert_eq!(demo.digest, digest_demo_pack());
    assert_eq!(demo.types, [type_id("demo.fan", 1)]);
    let ids: Vec<String> = registry
        .types()
        .iter()
        .map(|kind: &DeviceType| format!("{}@{}", kind.id.name.as_str(), kind.id.major))
        .collect();
    assert_eq!(
        ids,
        [
            "can@1",
            "console@1",
            "debugger@1",
            "demo.fan@1",
            "raw@1",
            "relay@1",
            "supply@1"
        ]
    );
    assert_eq!(registry.pins(), [(type_name("demo.fan"), 1)]);
    assert_eq!(
        registry.problems(),
        [RegistryProblem::PlaceNotRead {
            place: PackPlace::User
        }]
    );
    let TypeLookup::Found(fan) = registry.lookup(&type_name("demo.fan")) else {
        panic!("the pinned pack type is found");
    };
    assert_eq!(*fan, demo_fan_v1());
    assert_eq!(
        registry.pack_of_type(&type_id("demo.fan", 1)),
        Some(&demo_pack_entry())
    );
    assert_eq!(
        registry.command(&type_name("demo.spin_up")),
        CommandLookup::Found(&demo_spin_up())
    );
    let members: Vec<String> = registry
        .members_of(&type_id("demo.fan", 1))
        .iter()
        .map(|command| command.id.as_text())
        .collect();
    assert_eq!(
        members,
        [
            "demo.fan.alarm@1",
            "demo.fan.set_speed@1",
            "demo.fan.speed@1",
            "demo.fan.start@1",
            "demo.fan.state@1",
            "demo.fan.stop@1",
        ]
    );
    let snapshot = demo_snapshot();
    assert_eq!(snapshot.generation, Generation(1));
    assert_eq!(snapshot.content, digest_demo_registry());
    assert_eq!(*snapshot.registry, registry);
}

/// `demo-pack.md` 7: the unit table of the demo project is the product table with the pack's
/// `rpm` appended, the base unit of `demo.rotation`; it is the registry's table, the unit of
/// the type's `speed`, and the one unit `units_of` gives for the pack dimension.
/// `units_demo()` stops when `with_units` refuses the declaration; this is what it holds when
/// it does not.
#[test]
fn the_demo_unit_table_is_the_product_table_with_rpm_appended() {
    let rotation = Dimension::Pack(type_name("demo.rotation"));
    let rpm = Unit {
        symbol: "rpm".to_owned(),
        dimension: rotation.clone(),
        factor: decimal(1, 0),
    };
    let mut expected = UnitTable::product().units().to_vec();
    expected.push(rpm.clone());
    assert_eq!(units_demo().units(), expected.as_slice());
    let registry = registry_demo();
    assert_eq!(registry.units(), &units_demo());
    assert_eq!(registry.units_of(&rotation), [&rpm]);
    let Some(speed) = demo_fan_v1().reading(&name("speed")).cloned() else {
        panic!("no demo.fan.speed");
    };
    assert_eq!(speed.fields[0].unit.as_ref(), Some(&rpm));
}
