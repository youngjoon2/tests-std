//! The further cases of a twin reading (`case`, package FX-TWIN, GEN-V-12, `hbs_catalog.md`
//! 16.6.1): a single-valued reading entry with `when` and `otherwise` may list cases, each with
//! conditions and a value or none, looked at in file order while `when` does not hold. The
//! file is the supply type of the fixture project `fixtures/s9/twin` (the pack `rig`), whose
//! twin holds its load at its current limit; the trees are declared line by line from the text
//! (`support::tree_of`).

use hbs_catalog::{DeviceType, TwinCase, TwinExpr, TwinReading, decode_type};
use hbs_schema::fixtures::name;
use hbs_schema::{UnitTable, Value};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word};

use crate::support::{covered, tree_of};

/// `fixtures/s9/twin/.hbstudio/packs/rig/types/psu.type.toml`.
const PSU: &str =
    include_str!("../../../../fixtures/s9/twin/.hbstudio/packs/rig/types/psu.type.toml");

/// The text of [`PSU`] with each `from` (standing in it once) replaced by `to`.
fn edit(edits: &[(&str, &str)]) -> String {
    let mut text = PSU.to_owned();
    for (from, to) in edits {
        assert_eq!(
            text.matches(from).count(),
            1,
            "`{from}` is not in the file once"
        );
        text = text.replacen(from, to, 1);
    }
    text
}

fn decoded(text: &str) -> DeviceType {
    let decoded = decode_type(&tree_of("twin_cases", text), &UnitTable::product());
    match decoded.value {
        Some(value) if decoded.diagnostics.is_empty() => value,
        _ => panic!("does not decode: {:?}\n{text}", decoded.diagnostics),
    }
}

/// The findings of a case, kind and covered text, sorted (the order of findings on one range is
/// not this test's); a finding leaves no type.
fn found(text: &str) -> Vec<(&'static str, String)> {
    let decoded = decode_type(&tree_of("twin_cases", text), &UnitTable::product());
    assert_eq!(decoded.value.is_some(), decoded.diagnostics.is_empty());
    let mut found: Vec<(&'static str, String)> = decoded
        .diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.kind.0,
                covered(text, diagnostic.range).to_owned(),
            )
        })
        .collect();
    found.sort();
    found
}

fn check(edits: &[(&str, &str)], expected: &[(&str, &str)]) {
    let text = edit(edits);
    let mut expected: Vec<(&str, String)> = expected
        .iter()
        .map(|(kind, covered)| (*kind, (*covered).to_owned()))
        .collect();
    expected.sort();
    assert_eq!(found(&text), expected, "\n{text}");
}

fn entry<'t>(kind: &'t DeviceType, reading: &str) -> &'t TwinReading {
    let Some(twin) = &kind.twin else {
        panic!("no twin");
    };
    twin.readings
        .iter()
        .find(|entry| entry.reading.as_str() == reading)
        .unwrap_or_else(|| panic!("no twin entry {reading}"))
}

/// `output == on`, as a twin condition.
fn powered() -> hbs_script::Condition {
    condition(
        "output == on",
        &["output"],
        compare(CompareOp::Eq, word("on")),
    )
}

/// The fixture decodes without a finding, and its three limited readings keep their cases in
/// file order: `voltage` has one case without a value (the twin does not know the voltage while
/// it limits the current), `current` one whose value is the state variable `limit`, `mode` one
/// whose value is the word `cc` of the field's list (section 16.6, "열거 필드의 낱말"); the
/// entry's own `when`, `value` and `otherwise` are those of a reading without cases. The other
/// readings have none. Catches: `case` taken as an unknown key, a case without a value read as a
/// value, `cc` read as a variable, cases put on readings that have none.
#[test]
fn the_fixture_supply_keeps_its_cases_in_file_order() {
    let psu = decoded(PSU);
    let case = |value: Option<TwinExpr>| TwinCase {
        when: vec![powered()],
        value,
    };
    assert_eq!(entry(&psu, "voltage").cases, [case(None)]);
    assert_eq!(
        entry(&psu, "current").cases,
        [case(Some(TwinExpr::Var(name("limit"))))]
    );
    assert_eq!(
        entry(&psu, "mode").cases,
        [case(Some(TwinExpr::Literal(Value::Word(name("cc")))))]
    );
    let current = entry(&psu, "current");
    assert_eq!(current.when.len(), 2);
    assert_eq!(
        current.values,
        [(name("current"), TwinExpr::Var(name("current")))]
    );
    assert!(current.otherwise.is_some());
    for reading in ["setpoint", "output"] {
        assert_eq!(entry(&psu, reading).cases, [], "{reading}");
    }
}

/// Two cases stay in the order they are written. Catches cases sorted or merged.
#[test]
fn two_cases_stay_in_the_order_written() {
    let text = edit(&[(
        "case = [{ when = [\"output == on\"], value = \"limit\" }]",
        "case = [{ when = [\"output == on\"], value = \"limit\" }, { when = [\"output == off\"] }]",
    )]);
    let psu = decoded(&text);
    let off = condition(
        "output == off",
        &["output"],
        compare(CompareOp::Eq, word("off")),
    );
    assert_eq!(
        entry(&psu, "current").cases,
        [
            TwinCase {
                when: vec![powered()],
                value: Some(TwinExpr::Var(name("limit"))),
            },
            TwinCase {
                when: vec![off],
                value: None,
            },
        ]
    );
}

/// The findings of the form: `case` goes with `value` only (beside `fields` it is the later key
/// of a conflict and not read further); it takes `when` and `otherwise` (each missing is
/// `key-missing` on the entry's header); it is an array of one table or more (an empty one and
/// an element that is no table are `value-type`); a case has `when` (`key-missing` on the case)
/// and no other key than `when` and `value` (`key-unknown`). Catches: a case beside `fields`
/// taken, a case without the pair of the entry taken, a case that always holds.
#[test]
fn a_case_has_the_findings_of_its_form() {
    let setpoint = "fields = { voltage = \"voltage\", limit = \"limit\" }";
    check(
        &[(
            setpoint,
            "fields = { voltage = \"voltage\", limit = \"limit\" }\ncase = [{ when = [\"output == on\"] }]",
        )],
        &[("key-conflict", "case")],
    );
    check(
        &[(
            "[twin.reading.output]\nvalue = \"output\"",
            "[twin.reading.output]\nvalue = \"output\"\ncase = [{ when = [\"output == on\"], value = \"on\" }]",
        )],
        &[
            ("key-missing", "[twin.reading.output]"),
            ("key-missing", "[twin.reading.output]"),
        ],
    );
    let current = "case = [{ when = [\"output == on\"], value = \"limit\" }]";
    check(&[(current, "case = []")], &[("value-type", "[]")]);
    check(&[(current, "case = [\"x\"]")], &[("value-type", "\"x\"")]);
    check(
        &[(current, "case = [{ value = \"limit\" }]")],
        &[("key-missing", "{ value = \"limit\" }")],
    );
    check(
        &[(
            current,
            "case = [{ when = [\"output == on\"], value = \"limit\", unless = \"x\" }]",
        )],
        &[("key-unknown", "unless")],
    );
    check(
        &[(current, "case = [{ when = [], value = \"limit\" }]")],
        &[("value-type", "[]")],
    );
}
