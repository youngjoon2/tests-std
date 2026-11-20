//! The hand table of completion (`fixtures::completion_cases()`, description document,
//! section 8) against the declarations it was written from: every case's caret and patches lie
//! in its text, the candidates are in the categories of design 5, and each candidate names
//! what the staged std pack and the profile `ecu_a` declare, in their declared order. The
//! table is the reference of the wave package: nothing here calls `complete`.

use hbs_bench::DutValue;
use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::{std_relay_v1, std_supply_v1};
use hbs_catalog::{DeviceType, ReadingClass};
use hbs_plan::CandidateKind;
use hbs_plan::fixtures::{CaseProfile, completion_cases};
use hbs_schema::{Dimension, UnitTable, ValueType};

#[test]
fn every_caret_and_patch_lies_in_its_text() {
    let cases = completion_cases();
    assert!(!cases.is_empty());
    let mut names: Vec<&str> = cases.iter().map(|case| case.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), cases.len(), "two cases share a name");
    for case in &cases {
        assert!(case.offset <= case.text.len(), "{}", case.name);
        assert!(case.text.is_char_boundary(case.offset), "{}", case.name);
        assert_eq!(case.expected.omitted, 0, "{}", case.name);
        assert!(!case.expected.candidates.is_empty(), "{}", case.name);
        for candidate in &case.expected.candidates {
            assert!(!candidate.label.is_empty(), "{}", case.name);
            assert_ne!(
                candidate.kind,
                CandidateKind::NotInThisStage,
                "{}",
                case.name
            );
            assert!(!candidate.patches.is_empty(), "{}", case.name);
            let mut end = 0;
            for patch in &candidate.patches {
                assert!(patch.range.start >= end, "{}: patches ascend", case.name);
                assert!(patch.range.end <= case.offset, "{}", case.name);
                end = patch.range.end;
            }
            // The last patch writes the label (or the label and `=`) at the caret.
            let last = candidate
                .patches
                .last()
                .map(|patch| (patch.range.end, &patch.text));
            assert_eq!(last.map(|(at, _)| at), Some(case.offset), "{}", case.name);
            assert!(
                last.is_some_and(|(_, text)| text.starts_with(&candidate.label)),
                "{}",
                case.name
            );
        }
    }
}

fn labels(case_name: &str) -> Vec<String> {
    let cases = completion_cases();
    let Some(case) = cases.iter().find(|case| case.name == case_name) else {
        panic!("no case {case_name}");
    };
    case.expected
        .candidates
        .iter()
        .map(|candidate| candidate.label.clone())
        .collect()
}

/// The verbs of `supply@1` a role that needs `groups` can call, in the type's order.
fn verbs(kind: &DeviceType, groups: &[&str]) -> Vec<String> {
    kind.verbs
        .iter()
        .filter(|verb| {
            verb.group
                .as_ref()
                .is_none_or(|group| groups.contains(&group.as_str()))
        })
        .map(|verb| verb.name.as_str().to_owned())
        .collect()
}

#[test]
fn the_verbs_are_those_of_the_type_and_the_groups_the_role_needs() {
    let supply = std_supply_v1();
    let profile = dut_ecu_a();
    let needs: Vec<&str> = profile
        .roles
        .iter()
        .find(|role| role.name.as_str() == "main")
        .map(|role| role.needs.iter().map(|need| need.as_str()).collect())
        .unwrap_or_default();
    assert_eq!(needs, ["protection"]);
    let all = verbs(&supply, &needs);
    assert_eq!(labels("verbs_after_a_role"), all);
    let typed: Vec<String> = all
        .into_iter()
        .filter(|verb| verb.starts_with("se"))
        .collect();
    assert_eq!(labels("verbs_with_a_prefix"), typed);
}

#[test]
fn a_condition_outside_a_window_offers_the_levels() {
    let supply = std_supply_v1();
    let levels: Vec<String> = supply
        .readings
        .iter()
        .filter(|reading| reading.class == ReadingClass::Level)
        .map(|reading| reading.name.as_str().to_owned())
        .collect();
    assert_eq!(labels("levels_in_a_condition"), levels);
}

#[test]
fn the_arguments_words_units_and_values_are_the_declared_ones_in_order() {
    let supply = std_supply_v1();
    let Some(set) = supply.verbs.iter().find(|verb| verb.name.as_str() == "set") else {
        panic!("supply@1 has `set`");
    };
    let required: Vec<String> = set
        .params
        .iter()
        .filter(|param| param.required)
        .map(|param| param.name.as_str().to_owned())
        .collect();
    assert_eq!(labels("missing_arguments"), required);
    let Some(output) = supply.reading(&hbs_schema::fixtures::name("output")) else {
        panic!("supply@1 has `output`");
    };
    let Some(ValueType::Enum(words)) = output.fields.first().map(|field| &field.value_type) else {
        panic!("`output` is an enumeration");
    };
    let words: Vec<String> = words.iter().map(|word| word.as_str().to_owned()).collect();
    assert_eq!(labels("words_of_an_enumeration"), words);
    let volts: Vec<String> = UnitTable::product()
        .units()
        .iter()
        .filter(|unit| unit.dimension == Dimension::Voltage)
        .map(|unit| unit.symbol.clone())
        .collect();
    assert_eq!(labels("units_of_a_dimension"), volts);
    let values: Vec<String> = dut_ecu_a()
        .values()
        .into_iter()
        .filter(|(_, value)| {
            matches!(value, DutValue::Quantity(quantity) if quantity.unit.dimension == Dimension::Voltage)
        })
        .map(|(path, _)| format!("$dut.{path}"))
        .collect();
    assert_eq!(labels("dut_values_of_the_type"), values);
    // Every candidate value fits the parameter it completes.
    assert!(matches!(
        set.params.first().map(|param| &param.value_type),
        Some(ValueType::Quantity(Dimension::Voltage))
    ));
}

#[test]
fn a_role_without_a_uses_line_brings_its_uses_line() {
    let cases = completion_cases();
    let Some(case) = cases.iter().find(|case| case.name == "a_role_without_uses") else {
        panic!("no case a_role_without_uses");
    };
    assert_eq!(case.profile, CaseProfile::EcuA);
    let [candidate] = case.expected.candidates.as_slice() else {
        panic!("one role starts with `ig`");
    };
    assert_eq!(candidate.kind, CandidateKind::Role);
    // The profile's role `ign` has the type `relay`, which the std pack declares.
    let profile = dut_ecu_a();
    let declared = profile
        .roles
        .iter()
        .find(|role| role.name.as_str() == "ign")
        .map(|role| role.type_name.as_str().to_owned());
    assert_eq!(declared.as_deref(), Some("relay"));
    assert_eq!(std_relay_v1().id.name.as_str(), "relay");
    assert_eq!(candidate.patches[0].text, "uses relay ign\n");
    // The new line goes after the last `uses` line (`hbs_script.md`, `InsertUses`).
    assert_eq!(candidate.patches[0].range.start, "uses supply main\n".len());
    let without = cases
        .iter()
        .find(|case| case.name == "roles_without_a_profile")
        .unwrap_or_else(|| panic!("no case roles_without_a_profile"));
    assert_eq!(without.profile, CaseProfile::None);
    assert_eq!(labels("roles_without_a_profile"), ["main"]);
}
