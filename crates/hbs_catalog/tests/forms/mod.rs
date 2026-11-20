//! The two hand-made forms of the type file agree with the file and with each other: the
//! tree fixture's ranges cover what is written, and the model fixture holds what the tree
//! holds, piece by piece, against tables written by hand from the description document.
//! Nothing here decodes: each piece is compared with its hand-written counterpart.

use hbs_catalog::fixtures::{TEXT_SUPPLY_V1, supply_v1, tree_supply_v1};
use hbs_catalog::{ReadingClass, TwinExpr};
use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Dimension, EffectClass, Nanos, Origin, TreeKind, TypeId, Value, ValueType};
use hbs_script::{CompareOp, ConditionTest, Operand, ValueExpr};
use hbs_text::ByteRange;

use crate::support::{
    all_entries, all_leaves, covered, entry, fixed_effect, fixed_safe, keys, table, table_at, text,
    texts, twin_of,
};

#[test]
fn the_root_of_the_tree_is_the_whole_file_in_the_order_of_the_file() {
    let tree = tree_supply_v1();
    assert_eq!(
        tree.root.range,
        ByteRange {
            start: 0,
            end: TEXT_SUPPLY_V1.len()
        }
    );
    assert_eq!(
        keys(&tree.root),
        [
            "type",
            "per_channel",
            "safe",
            "limit_kinds",
            "verb",
            "reading",
            "twin"
        ]
    );
}

/// Every key of the file is a bare key, so its range covers exactly the key. Every string
/// value's range covers the string with its quotes, and the one boolean covers `true`.
#[test]
fn every_range_of_the_tree_covers_what_is_written() {
    let tree = tree_supply_v1();
    for found in all_entries(&tree.root) {
        assert_eq!(covered(TEXT_SUPPLY_V1, found.key_range), found.key);
    }
    let mut strings = 0;
    for leaf in all_leaves(&tree.root) {
        let written = covered(TEXT_SUPPLY_V1, leaf.range);
        match &leaf.kind {
            TreeKind::Text(value) => {
                strings += 1;
                assert_eq!(written, format!("\"{value}\""));
            }
            TreeKind::Bool(value) => assert_eq!(written, value.to_string()),
            TreeKind::Array(_) => {
                assert!(
                    written.starts_with('[') && written.ends_with(']'),
                    "{written}"
                );
            }
            other => panic!("the file holds no {other:?}"),
        }
    }
    // Counted by hand in the file, table by table: root 5, verbs 8, readings 22, twin 17.
    assert_eq!(strings, 52);
}

#[test]
fn the_type_id_and_the_flags_of_the_root_are_the_model() {
    let tree = tree_supply_v1();
    let supply = supply_v1();
    assert_eq!(
        TypeId::parse(text(&entry(&tree.root, "type").value)),
        Some(supply.id.clone())
    );
    assert_eq!(
        entry(&tree.root, "per_channel").value.kind,
        TreeKind::Bool(supply.per_channel)
    );
    let limit_kinds: Vec<&str> = supply
        .limit_kinds
        .iter()
        .map(|kind| kind.as_str())
        .collect();
    assert_eq!(texts(&entry(&tree.root, "limit_kinds").value), limit_kinds);
}

/// The safe entry: the verb by name, and the confirm condition's ranges are offsets into the
/// string the tree holds.
#[test]
fn the_safe_entry_is_the_model() {
    let tree = tree_supply_v1();
    let supply = supply_v1();
    let safe = table(entry(&tree.root, "safe"));
    assert_eq!(keys(safe), ["verb", "confirm"]);
    assert_eq!(
        text(&entry(safe, "verb").value),
        fixed_safe(&supply).verb.as_str()
    );
    let confirm = text(&entry(safe, "confirm").value);
    assert_eq!(confirm, "output == off");
    assert_eq!(
        fixed_safe(&supply).confirm.range,
        ByteRange {
            start: 0,
            end: confirm.len()
        }
    );
    match &fixed_safe(&supply).confirm.left {
        Operand::Bare(operand) => {
            assert_eq!(operand.value, name("output"));
            assert_eq!(covered(confirm, operand.range), "output");
        }
        other => panic!("the confirm operand is {other:?}"),
    }
    match &fixed_safe(&supply).confirm.test {
        ConditionTest::Compare { op, value } => {
            assert_eq!(op.value, CompareOp::Eq);
            assert_eq!(covered(confirm, op.range), "==");
            assert_eq!(value.value, ValueExpr::Word(name("off")));
            assert_eq!(covered(confirm, value.range), "off");
        }
        other => panic!("the confirm test is {other:?}"),
    }
}

/// The type words of the description document for the parameters of the file.
fn type_word(word: &str) -> ValueType {
    match word {
        "voltage" => ValueType::Quantity(Dimension::Voltage),
        "current" => ValueType::Quantity(Dimension::Current),
        other => panic!("the file uses no type word `{other}`"),
    }
}

#[test]
fn the_verbs_are_the_model() {
    let tree = tree_supply_v1();
    let supply = supply_v1();
    let verbs = table(entry(&tree.root, "verb"));
    let names: Vec<&str> = supply.verbs.iter().map(|verb| verb.name.as_str()).collect();
    assert_eq!(keys(verbs), names);
    for verb in &supply.verbs {
        let written = table(entry(verbs, verb.name.as_str()));
        assert_eq!(
            EffectClass::parse(text(&entry(written, "effect").value)),
            Some(fixed_effect(verb)),
            "{}",
            verb.name.as_str()
        );
        let fresh: Vec<&str> = verb.requires_fresh.iter().map(|r| r.as_str()).collect();
        match written.get("requires_fresh") {
            Some(listed) => assert_eq!(texts(&listed.value), fresh),
            None => assert!(fresh.is_empty()),
        }
        let params: Vec<&str> = verb
            .params
            .iter()
            .map(|param| param.name.as_str())
            .collect();
        match written.get("param") {
            Some(listed) => assert_eq!(keys(table(listed)), params),
            None => assert!(params.is_empty()),
        }
        for param in &verb.params {
            let declared = table_at(written, &["param", param.name.as_str()]);
            assert_eq!(
                type_word(text(&entry(declared, "type").value)),
                param.value_type
            );
            assert_eq!(
                declared.get("limit").map(|limit| text(&limit.value)),
                param.limit.as_ref().map(|limit| limit.as_str())
            );
            // Stage 1: no key declares a default, so every parameter is required.
            assert!(param.required);
        }
    }
}

/// The unit symbols of the file and the dimension each one has in the product table.
fn unit_word(symbol: &str) -> Dimension {
    match symbol {
        "V" => Dimension::Voltage,
        "A" => Dimension::Current,
        other => panic!("the file uses no unit `{other}`"),
    }
}

#[test]
fn the_readings_are_the_model() {
    let tree = tree_supply_v1();
    let supply = supply_v1();
    let readings = table(entry(&tree.root, "reading"));
    let names: Vec<&str> = supply.readings.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(keys(readings), names);
    for reading in &supply.readings {
        let label = reading.name.as_str();
        let written = table(entry(readings, label));
        assert_eq!(text(&entry(written, "class").value), "level", "{label}");
        assert_eq!(reading.class, ReadingClass::Level, "{label}");
        assert_eq!(
            Origin::parse(text(&entry(written, "origin").value)),
            Some(reading.origin),
            "{label}"
        );
        assert_eq!(text(&entry(written, "poll_period").value), "100 ms");
        assert_eq!(reading.poll_period, Some(Nanos(100_000_000)), "{label}");
        match written.get("field") {
            // A reading with field tables: one field per table, in order.
            Some(fields) => {
                let fields = table(fields);
                let field_names: Vec<&str> =
                    reading.fields.iter().map(|f| f.name.as_str()).collect();
                assert_eq!(keys(fields), field_names, "{label}");
                for field in &reading.fields {
                    let declared = table(entry(fields, field.name.as_str()));
                    let symbol = text(&entry(declared, "unit").value);
                    assert_eq!(field.unit.as_ref().map(|u| u.symbol.as_str()), Some(symbol));
                    assert_eq!(field.value_type, ValueType::Quantity(unit_word(symbol)));
                    assert_eq!(
                        declared.get("limit").map(|limit| text(&limit.value)),
                        field.limit.as_ref().map(|limit| limit.as_str())
                    );
                }
            }
            // A single-valued reading: one field with the reading's own name.
            None => {
                assert_eq!(reading.fields.len(), 1, "{label}");
                let field = &reading.fields[0];
                assert_eq!(field.name, reading.name);
                assert_eq!(field.limit, None);
                match (written.get("unit"), written.get("values")) {
                    (Some(symbol), None) => {
                        let symbol = text(&symbol.value);
                        assert_eq!(field.unit.as_ref().map(|u| u.symbol.as_str()), Some(symbol));
                        assert_eq!(field.value_type, ValueType::Quantity(unit_word(symbol)));
                    }
                    (None, Some(words)) => {
                        assert_eq!(field.unit, None);
                        let words = texts(&words.value).into_iter().map(name).collect();
                        assert_eq!(field.value_type, ValueType::Enum(words));
                    }
                    other => panic!("{label}: unit and values are {other:?}"),
                }
            }
        }
    }
}

/// The string forms of the twin, read by the rule of the description document: `{p}` is a
/// parameter, a name of a state variable or input is that variable, a name of nothing is a
/// word, the two quantities of the file are written out by hand.
fn twin_expr(written: &str, variables: &[&str]) -> TwinExpr {
    if let Some(param) = written
        .strip_prefix('{')
        .and_then(|rest| rest.strip_suffix('}'))
    {
        return TwinExpr::Param(name(param));
    }
    if variables.contains(&written) {
        return TwinExpr::Var(name(written));
    }
    TwinExpr::Literal(literal(written))
}

fn literal(written: &str) -> Value {
    match written {
        "0 V" => Value::Quantity(volts(0, 0)),
        "0 A" => Value::Quantity(amps(0, 0)),
        word => Value::Word(name(word)),
    }
}

#[test]
fn the_twin_is_the_model() {
    let tree = tree_supply_v1();
    let supply = supply_v1();
    let twin = twin_of(&supply);
    let written = table(entry(&tree.root, "twin"));
    assert_eq!(keys(written), ["state", "input", "verb", "reading"]);

    let state = table(entry(written, "state"));
    let inputs = table(entry(written, "input"));
    for (declared, vars) in [(state, &twin.state), (inputs, &twin.inputs)] {
        let var_names: Vec<&str> = vars.iter().map(|var| var.name.as_str()).collect();
        assert_eq!(keys(declared), var_names);
        for var in vars {
            let value = text(&entry(declared, var.name.as_str()).value);
            assert_eq!(literal(value), var.initial, "{}", var.name.as_str());
        }
    }
    let mut variables = keys(state);
    variables.extend(keys(inputs));

    let verbs = table(entry(written, "verb"));
    let verb_names: Vec<&str> = twin.verbs.iter().map(|verb| verb.verb.as_str()).collect();
    assert_eq!(keys(verbs), verb_names);
    for twin_verb in &twin.verbs {
        let set = table(entry(table(entry(verbs, twin_verb.verb.as_str())), "set"));
        let expected: Vec<(hbs_schema::Name, TwinExpr)> = set
            .entries
            .iter()
            .map(|target| {
                (
                    name(&target.key),
                    twin_expr(text(&target.value), &variables),
                )
            })
            .collect();
        assert_eq!(twin_verb.set, expected, "{}", twin_verb.verb.as_str());
    }

    let readings = table(entry(written, "reading"));
    let reading_names: Vec<&str> = twin.readings.iter().map(|r| r.reading.as_str()).collect();
    assert_eq!(keys(readings), reading_names);
    for twin_reading in &twin.readings {
        let label = twin_reading.reading.as_str();
        let declared = table(entry(readings, label));
        let expected: Vec<(hbs_schema::Name, TwinExpr)> = match declared.get("value") {
            // `value` is the one field with the reading's own name.
            Some(value) => vec![(
                twin_reading.reading.clone(),
                twin_expr(text(&value.value), &variables),
            )],
            None => table(entry(declared, "fields"))
                .entries
                .iter()
                .map(|field| (name(&field.key), twin_expr(text(&field.value), &variables)))
                .collect(),
        };
        assert_eq!(twin_reading.values, expected, "{label}");
        assert_eq!(
            declared
                .get("otherwise")
                .map(|value| literal(text(&value.value))),
            twin_reading.otherwise,
            "{label}"
        );
        let when: Vec<&str> = declared
            .get("when")
            .map(|when| texts(&when.value))
            .unwrap_or_default();
        assert_eq!(when.len(), twin_reading.when.len(), "{label}");
        for (condition_text, condition) in when.into_iter().zip(&twin_reading.when) {
            assert_eq!(condition_text, "output == on");
            assert_eq!(
                condition.range,
                ByteRange {
                    start: 0,
                    end: condition_text.len()
                }
            );
            assert!(
                matches!(&condition.left, Operand::Bare(operand) if operand.value == name("output"))
            );
        }
        // `when` and `otherwise` come together.
        assert_eq!(
            twin_reading.when.is_empty(),
            twin_reading.otherwise.is_none()
        );
    }
}

/// The model's own invariants (description document, section 3) hold for the fixture.
#[test]
fn the_model_keeps_the_invariants_of_a_decoded_type() {
    let supply = supply_v1();
    let mut members: Vec<&str> = supply.verbs.iter().map(|v| v.name.as_str()).collect();
    members.extend(supply.readings.iter().map(|r| r.name.as_str()));
    for (index, member) in members.iter().enumerate() {
        assert!(!members[index + 1..].contains(member), "{member}");
    }
    for verb in &supply.verbs {
        for param in &verb.params {
            if let Some(limit) = &param.limit {
                assert!(supply.limit_kinds.contains(limit));
            }
        }
        for fresh in &verb.requires_fresh {
            assert!(supply.reading(fresh).is_some());
        }
    }
    for reading in &supply.readings {
        for field in &reading.fields {
            if let Some(limit) = &field.limit {
                assert!(supply.limit_kinds.contains(limit));
            }
        }
    }
    assert!(supply.verb(&fixed_safe(&supply).verb).is_some());
}
