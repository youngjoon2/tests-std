//! The hand table of completion (`fixtures::completion_cases()`, description document,
//! section 8) against the declarations it was written from: every case's caret and patches lie
//! in its text, the candidates are in the categories of design 5, and each candidate names
//! what the stage-2 std pack, the demo pack and the profile `ecu_a` declare, in their declared
//! order. The table is the reference of the wave package: nothing here calls `complete`.
//! Contract 27 row b: the line-head keywords against the catalogue's table and the places of
//! `hbs_script.md` 19.1, and the `$name`s after the `$dut.` values.

use hbs_bench::DutValue;
use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::{demo_spin_up, registry_demo, std_relay_v1, std_supply_v1};
use hbs_catalog::{CommandKind, DeviceType, KEYWORD_ENTRIES, ReadingClass, keyword_entry};
use hbs_plan::fixtures::{CaseProfile, CaseRegistry, CompletionCase, completion_cases};
use hbs_plan::{COMPLETION_ITEMS_MAX, Candidate, CandidateKind};
use hbs_schema::{Dimension, UnitTable, ValueType};
use hbs_script::Keyword;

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
        // Only the case past the bound cuts, and a cut keeps the bound's number.
        let cut = case.name == "roles_past_the_bound";
        assert_eq!(case.expected.omitted > 0, cut, "{}", case.name);
        assert!(
            case.expected.candidates.len() <= COMPLETION_ITEMS_MAX,
            "{}",
            case.name
        );
        if cut {
            assert_eq!(
                case.expected.candidates.len(),
                COMPLETION_ITEMS_MAX,
                "{}",
                case.name
            );
        }
        assert!(!case.expected.candidates.is_empty(), "{}", case.name);
        for candidate in &case.expected.candidates {
            assert!(!candidate.label.is_empty(), "{}", case.name);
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
        .filter(|reading| {
            reading
                .group
                .as_ref()
                .is_none_or(|group| group.as_str() == "protection")
        })
        .map(|reading| reading.name.as_str().to_owned())
        .collect();
    assert_eq!(labels("levels_in_a_condition"), levels);
}

/// `always` holds its condition through the span (design 6.6) and an event is an instant, so
/// an `always` in a window offers the levels only (package S2-N9c, section 8), although the
/// role needs the group of the type's one event: an `expect` in that window would offer it.
#[test]
fn an_always_in_a_window_offers_the_levels_only() {
    let supply = std_supply_v1();
    let levels: Vec<String> = supply
        .readings
        .iter()
        .filter(|reading| reading.class == ReadingClass::Level)
        .filter(|reading| {
            reading
                .group
                .as_ref()
                .is_none_or(|group| group.as_str() == "protection")
        })
        .map(|reading| reading.name.as_str().to_owned())
        .collect();
    assert_eq!(labels("levels_in_an_always_of_a_window"), levels);
    let case = case_named("levels_in_an_always_of_a_window");
    assert_eq!(case.profile, CaseProfile::EcuA);
    assert!(
        case.text.ends_with("\n    within 1 s\n      always main."),
        "{}",
        case.text
    );
    let events: Vec<(&str, Option<&str>)> = supply
        .readings
        .iter()
        .filter(|reading| reading.class == ReadingClass::Event)
        .map(|reading| {
            (
                reading.name.as_str(),
                reading.group.as_ref().map(|group| group.as_str()),
            )
        })
        .collect();
    assert_eq!(events, [("trip", Some("protection"))]);
    let needs: Vec<String> = dut_ecu_a()
        .roles
        .iter()
        .filter(|role| role.name.as_str() == "main")
        .flat_map(|role| role.needs.iter().map(|need| need.as_str().to_owned()))
        .collect();
    assert_eq!(needs, ["protection"]);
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

fn case_named(case_name: &str) -> CompletionCase {
    let found = completion_cases()
        .into_iter()
        .find(|case| case.name == case_name);
    match found {
        Some(case) => case,
        None => panic!("no case {case_name}"),
    }
}

/// The `group` lines of `text`, each name after `prefix`.
fn groups_of(text: &str, prefix: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("group "))
        .map(|group| format!("{prefix}{group}"))
        .collect()
}

#[test]
fn the_groups_after_call_are_the_file_s_its_import_s_the_procedures_and_the_registry_s() {
    let case = case_named("groups_after_call");
    assert_eq!(
        (case.registry, case.profile),
        (CaseRegistry::Demo, CaseProfile::EcuA)
    );
    // Section 15 item 65: the file's own groups, the groups of its imports, the procedures of
    // the profile with `dut.`, the group commands of the registry.
    let mut expected = groups_of(&case.text, "");
    assert_eq!(case.imports.len(), case.text.matches("import ").count());
    for imported in &case.imports {
        expected.extend(groups_of(imported, ""));
    }
    let Some(procedures) = case.procedures else {
        panic!("the case gives the profile a procedure file");
    };
    expected.extend(groups_of(procedures, "dut."));
    let registry = registry_demo();
    let commands: Vec<(String, Option<String>)> = registry
        .commands()
        .iter()
        .filter(|command| command.kind == CommandKind::Group)
        .map(|command| (command.id.name.as_str().to_owned(), command.help.clone()))
        .collect();
    assert_eq!(
        commands,
        [("demo.spin_up".to_owned(), demo_spin_up().help.clone())]
    );
    expected.extend(commands.iter().map(|(label, _)| label.clone()));
    assert_eq!(labels("groups_after_call"), expected);
    assert!(
        case.expected
            .candidates
            .iter()
            .all(|candidate| candidate.kind == CandidateKind::Group)
    );
    // The help of a group command is its declaration's; the file groups declare none (they
    // carry no `about`, whose reading as help is not decided).
    for text in [case.text.as_str()]
        .into_iter()
        .chain(case.imports.iter().copied())
        .chain([procedures])
    {
        assert!(!text.contains("about"), "{text}");
    }
    let helps: Vec<Option<String>> = case
        .expected
        .candidates
        .iter()
        .map(|candidate| candidate.help.clone())
        .collect();
    let mut expected_helps = vec![None; expected.len() - commands.len()];
    expected_helps.extend(commands.into_iter().map(|(_, help)| help));
    assert_eq!(helps, expected_helps);
}

#[test]
fn the_types_after_uses_are_the_registry_s_once_each_in_its_order_with_their_help() {
    let case = case_named("types_after_uses");
    assert_eq!(case.registry, CaseRegistry::Demo);
    let registry = registry_demo();
    let mut expected: Vec<(String, Option<String>)> = Vec::new();
    for kind in registry.types() {
        let label = kind.id.name.as_str();
        if !expected.iter().any(|(seen, _)| seen == label) {
            expected.push((label.to_owned(), kind.help.clone()));
        }
    }
    let given: Vec<(String, Option<String>)> = case
        .expected
        .candidates
        .iter()
        .map(|candidate| (candidate.label.clone(), candidate.help.clone()))
        .collect();
    assert_eq!(given, expected);
    // A pack type with its help is among them.
    assert!(
        given
            .iter()
            .any(|(label, help)| label == "demo.fan" && help.is_some())
    );
    assert!(
        case.expected
            .candidates
            .iter()
            .all(|candidate| candidate.kind == CandidateKind::Type)
    );
}

#[test]
fn the_case_past_the_bound_keeps_the_first_roles_and_counts_the_others() {
    let case = case_named("roles_past_the_bound");
    assert_eq!(case.profile, CaseProfile::None);
    let roles: Vec<&str> = case
        .text
        .lines()
        .filter_map(|line| line.strip_prefix("uses supply "))
        .collect();
    assert!(roles.len() > COMPLETION_ITEMS_MAX);
    assert_eq!(
        labels("roles_past_the_bound"),
        roles[..COMPLETION_ITEMS_MAX]
    );
    assert_eq!(case.expected.omitted, roles.len() - COMPLETION_ITEMS_MAX);
}

/// Where a label stands in the catalogue's keyword table (`hbs_catalog.md` 25), the order of
/// design 6.2; `None` for a label that is no keyword.
fn keyword_place(label: &str) -> Option<usize> {
    KEYWORD_ENTRIES
        .iter()
        .position(|entry| entry.keyword.as_str() == label)
}

/// Contract 27 row b: at a line head the keywords come first, in the order of design 6.2, each
/// with the help of its catalogue entry, and then the roles.
#[test]
fn the_keywords_of_a_line_head_come_first_in_their_order_with_their_help() {
    for name in [
        "keywords_and_roles_at_a_line_head",
        "keywords_with_a_prefix",
        "keywords_of_the_file_depth",
        "keywords_in_a_window",
        "keywords_and_roles_in_a_setup",
    ] {
        let case = case_named(name);
        let candidates = &case.expected.candidates;
        let keywords: Vec<&Candidate> = candidates
            .iter()
            .take_while(|candidate| candidate.kind == CandidateKind::Keyword)
            .collect();
        assert!(!keywords.is_empty(), "{name}");
        assert!(
            candidates[keywords.len()..]
                .iter()
                .all(|candidate| candidate.kind == CandidateKind::Role),
            "{name}: only roles after the keywords"
        );
        let places: Vec<usize> = keywords
            .iter()
            .map(|candidate| {
                keyword_place(&candidate.label)
                    .unwrap_or_else(|| panic!("{name}: {} is no keyword", candidate.label))
            })
            .collect();
        assert!(
            places.windows(2).all(|pair| pair[0] < pair[1]),
            "{name}: {places:?}"
        );
        for candidate in &keywords {
            let entry = KEYWORD_ENTRIES
                .iter()
                .find(|entry| entry.keyword.as_str() == candidate.label)
                .unwrap_or_else(|| panic!("{name}"));
            assert_eq!(
                candidate.help.as_deref(),
                Some(keyword_entry(entry.keyword).help)
            );
        }
    }
}

/// The keywords each place takes are the lines `hbs_script.md` 19.1 lets stand there, without
/// those 19.3 refuses at the place alone: a test takes its header lines, `setup`, `teardown`
/// and its body lines but not `always` and `never` outside a window; the file's depth takes
/// its seven lines; a window takes four. Only a place that takes a command line offers roles.
#[test]
fn each_place_offers_the_keywords_its_lines_may_be() {
    let test: Vec<String> = labels("keywords_and_roles_at_a_line_head");
    for absent in [
        "hbt", "uses", "import", "group", "param", "test", "always", "never", "in",
    ] {
        assert!(!test.iter().any(|label| label == absent), "{absent}");
    }
    for present in [
        "about", "id", "tags", "duts", "needs", "on", "watch", "setup", "teardown",
    ] {
        assert!(test.iter().any(|label| label == present), "{present}");
    }
    assert_eq!(test.last().map(String::as_str), Some("main"));
    let typed = labels("keywords_with_a_prefix");
    assert!(typed.iter().all(|label| label.starts_with('s')));
    assert_eq!(
        typed,
        test.iter()
            .filter(|label| label.starts_with('s'))
            .cloned()
            .collect::<Vec<String>>()
    );
    assert_eq!(labels("keywords_of_the_file_depth"), ["test", "teardown"]);
    assert_eq!(
        labels("keywords_in_a_window"),
        [
            Keyword::Expect,
            Keyword::Always,
            Keyword::Never,
            Keyword::Let
        ]
        .map(|keyword| keyword.as_str().to_owned())
    );
}

/// Package FX-ASK2: the person lines `ask` and `operator` are item lines (`hbs_script.md`
/// 19.1), so a test's body and a section offer them, after the other keywords in the order of
/// design 6.2; a window takes none (19.3: `ask-in-window`, `operator-in-window`).
#[test]
fn the_person_lines_are_offered_where_an_item_line_stands_and_not_in_a_window() {
    let person = [Keyword::Ask, Keyword::Operator].map(|keyword| keyword.as_str().to_owned());
    let offered = |name: &str| -> Vec<String> {
        labels(name)
            .into_iter()
            .filter(|label| keyword_place(label).is_some())
            .collect()
    };
    for name in [
        "keywords_and_roles_at_a_line_head",
        "keywords_and_roles_in_a_setup",
    ] {
        let keywords = offered(name);
        assert!(keywords.ends_with(&person), "{name}: {keywords:?}");
    }
    assert!(
        offered("keywords_in_a_window")
            .iter()
            .all(|label| !person.contains(label))
    );
    // A section takes the item lines without the loops (design 6.6) and without `step`, and
    // its command lines.
    let setup = labels("keywords_and_roles_in_a_setup");
    for absent in ["repeat", "for", "step", "always", "never", "about", "setup"] {
        assert!(!setup.iter().any(|label| label == absent), "{absent}");
    }
    assert_eq!(setup.last().map(String::as_str), Some("main"));
    let case = case_named("keywords_and_roles_in_a_setup");
    assert!(case.text.ends_with("\n  setup\n    "), "{}", case.text);
}

/// Contract 27 row b: after the `$dut.` values come the `$name`s in scope whose type fits, in
/// the order of their lines: a group's value parameters (not its role parameters), the `let`s
/// above the line and the loop variables around it.
#[test]
fn the_names_come_after_the_profile_values_and_fit_the_place() {
    let group = case_named("references_in_a_group");
    let kinds: Vec<CandidateKind> = group
        .expected
        .candidates
        .iter()
        .map(|candidate| candidate.kind)
        .collect();
    let first_name = kinds
        .iter()
        .position(|kind| *kind == CandidateKind::Reference)
        .unwrap_or_else(|| panic!("a name is offered"));
    assert!(
        kinds[..first_name]
            .iter()
            .all(|kind| *kind == CandidateKind::DutValue)
    );
    assert!(
        kinds[first_name..]
            .iter()
            .all(|kind| *kind == CandidateKind::Reference)
    );
    // `level` is a voltage parameter; `psu` is a role parameter and no value.
    assert!(group.text.contains("param level voltage"));
    assert!(group.text.contains("param psu supply"));
    assert_eq!(
        group.expected.candidates[first_name..]
            .iter()
            .map(|candidate| candidate.label.as_str())
            .collect::<Vec<&str>>(),
        ["$level"]
    );
    // In the test: `v` reads `main.voltage`, `level` loops over voltages, `i` reads
    // `main.current`, which does not fit the voltage of `set`.
    let supply = std_supply_v1();
    let field_type = |reading: &str| {
        supply
            .reading(&hbs_schema::fixtures::name(reading))
            .and_then(|reading| reading.fields.first())
            .map(|field| field.value_type.clone())
    };
    assert_eq!(
        field_type("voltage"),
        Some(ValueType::Quantity(Dimension::Voltage))
    );
    assert_eq!(
        field_type("current"),
        Some(ValueType::Quantity(Dimension::Current))
    );
    let test = case_named("references_in_a_test");
    assert!(test.text.contains("let v = main.voltage"));
    assert!(test.text.contains("for each level in 11 V, 12 V"));
    assert!(test.text.contains("let i = main.current"));
    assert_eq!(labels("references_in_a_test"), ["$v", "$level"]);
}
