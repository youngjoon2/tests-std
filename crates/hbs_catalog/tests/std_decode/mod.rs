//! `hbs_catalog.md` 20: the six type files of the stage-2 std pack and the demo pack's type file
//! decode to their fixtures with no finding. This replaces the stage-1 answer for the same
//! files (16.12, the former `tests/std_stage_one`). The trees are declared line by line from
//! the file text (`support::tree_of`, 19.1).

use hbs_catalog::fixtures::{
    TEXT_DEMO_FAN_TYPE, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_RAW,
    TEXT_STD_RELAY, TEXT_STD_SUPPLY, demo_fan_v1, std_can_v1, std_console_v1, std_debugger_v1,
    std_raw_v1, std_relay_v1, std_supply_v1, units_demo,
};
use hbs_catalog::{DeviceType, decode_type};
use hbs_schema::fixtures::name;
use hbs_schema::{EffectClass, Name, UnitTable};

use crate::support::{covered, tree_of};

/// The six stage-2 std files with the types the contract writes for them.
pub fn std_files() -> [(&'static str, &'static str, DeviceType); 6] {
    [
        ("supply", TEXT_STD_SUPPLY, std_supply_v1()),
        ("relay", TEXT_STD_RELAY, std_relay_v1()),
        ("debugger", TEXT_STD_DEBUGGER, std_debugger_v1()),
        ("console", TEXT_STD_CONSOLE, std_console_v1()),
        ("can", TEXT_STD_CAN, std_can_v1()),
        ("raw", TEXT_STD_RAW, std_raw_v1()),
    ]
}

/// `decode_type(<the file's tree>, &UnitTable::product()).value == Some(std_<type>_v1())`, no
/// finding (20). Each file is compared on its own, so a failing file names itself.
#[test]
fn every_std_file_decodes_to_its_fixture_without_a_finding() {
    for (label, text, expected) in std_files() {
        let decoded = decode_type(&tree_of(label, text), &UnitTable::product());
        let found: Vec<(&str, &str)> = decoded
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.kind.0, covered(text, diagnostic.range)))
            .collect();
        assert_eq!(found, [], "{label}");
        assert_eq!(decoded.value, Some(expected), "{label}");
    }
}

/// The demo pack's type file with a table that holds its unit `rpm` is `demo_fan_v1()`
/// (`demo-pack.md` 9).
#[test]
fn the_demo_type_file_decodes_to_its_fixture_with_its_unit_in_the_table() {
    let decoded = decode_type(&tree_of("demo", TEXT_DEMO_FAN_TYPE), &units_demo());
    assert_eq!(decoded.diagnostics, []);
    assert_eq!(decoded.value, Some(demo_fan_v1()));
}

/// With the product units alone, `rpm` is no unit of the table: every place that writes it is
/// `unit-unknown`, and the pack dimension it would make is no type word (`demo-pack.md` 9,
/// `hbs_catalog.md` 16.7 and 23.4).
#[test]
fn the_demo_type_file_with_the_product_units_alone_does_not_know_rpm() {
    let decoded = decode_type(&tree_of("demo", TEXT_DEMO_FAN_TYPE), &UnitTable::product());
    assert_eq!(decoded.value, None);
    let found: Vec<(&str, &str)> = decoded
        .diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.kind.0,
                covered(TEXT_DEMO_FAN_TYPE, diagnostic.range),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("value-type", "\"demo.rotation\""),
            ("unit-unknown", "\"rpm\""),
            ("unit-unknown", "\"0 rpm\""),
            ("unit-unknown", "\"0 rpm\""),
            ("unit-unknown", "\"5000 rpm\""),
        ]
    );
}

/// 20: the decoded `relay` and `debugger` give the answers of the tables of 16.2 that the
/// fixtures give, for every verb and every word a role may write (and some it may not).
#[test]
fn the_decoded_relay_and_debugger_answer_the_safe_and_effect_tables_as_their_fixtures() {
    let words: Vec<Option<Name>> = [
        None,
        Some("open"),
        Some("closed"),
        Some("leave"),
        Some("halt"),
        Some("disconnect"),
        Some("half"),
    ]
    .into_iter()
    .map(|word| word.map(name))
    .collect();
    for (label, text, fixture) in std_files() {
        let decoded = decode_type(&tree_of(label, text), &UnitTable::product())
            .value
            .unwrap_or_else(|| panic!("{label} does not decode"));
        for word in &words {
            assert_eq!(
                decoded.safe_for(word.as_ref()),
                fixture.safe_for(word.as_ref()),
                "{label} {word:?}"
            );
            for verb in &fixture.verbs {
                assert_eq!(
                    decoded.effect_of(&verb.name, word.as_ref()),
                    fixture.effect_of(&verb.name, word.as_ref()),
                    "{label} {} {word:?}",
                    verb.name.as_str()
                );
            }
        }
    }
    // The answers themselves, for the two types whose safe state the role chooses.
    let relay = decode_type(&tree_of("relay", TEXT_STD_RELAY), &UnitTable::product())
        .value
        .unwrap_or_else(|| panic!("relay does not decode"));
    let at = |word: &str| Some(name(word));
    assert_eq!(
        relay.effect_of(&name("close"), at("open").as_ref()),
        Some(EffectClass::Energize)
    );
    assert_eq!(
        relay.effect_of(&name("close"), at("closed").as_ref()),
        Some(EffectClass::DeEnergize)
    );
    assert_eq!(relay.effect_of(&name("open"), None), None);
    let debugger = decode_type(
        &tree_of("debugger", TEXT_STD_DEBUGGER),
        &UnitTable::product(),
    )
    .value
    .unwrap_or_else(|| panic!("debugger does not decode"));
    assert_eq!(
        debugger.safe_for(None),
        hbs_catalog::SafeLookup::Nothing,
        "the default position `leave` sends nothing"
    );
    assert_eq!(
        debugger.effect_of(&name("power_on"), at("halt").as_ref()),
        Some(EffectClass::Energize)
    );
}
