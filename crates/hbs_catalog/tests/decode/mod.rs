//! `decode_type` on the std type file and on files of the subset that differ from it: the type
//! is the one written by hand, the conditions are those of `hbs_script::parse_condition`, and
//! a decode makes up nothing the file does not declare.

use hbs_catalog::fixtures::{TEXT_SUPPLY_V1, supply_v1, tree_supply_v1};
use hbs_catalog::{DeviceType, Param, ReadingField, TwinExpr, decode_type};
use hbs_schema::fixtures::{TreeItem, amps, decimal, name, type_id, unit, volts};
use hbs_schema::{Decoded, Dimension, Nanos, Quantity, TreeKind, UnitTable, Value, ValueType};
use hbs_script::parse_condition;

use crate::cases::{Case, blank, header, inline, pair, supply, text, texts};
use crate::support::{fixed_safe, twin_of, twin_of_mut};

/// ACC-1.9, type part: the type file is loaded.
#[test]
fn the_std_type_file_decodes_to_the_hand_written_type_without_a_finding() {
    let decoded = decode_type(&tree_supply_v1(), &UnitTable::product());
    assert_eq!(
        decoded,
        Decoded {
            value: Some(supply_v1()),
            diagnostics: Vec::new(),
        }
    );
}

/// The conditions of the type are read by the condition grammar of contract 15, with ranges
/// into the condition's own string.
#[test]
fn the_conditions_are_those_the_condition_grammar_reads() {
    let Some(supply) = decode_type(&tree_supply_v1(), &UnitTable::product()).value else {
        panic!("the std type file does not decode");
    };
    assert_eq!(
        Ok(fixed_safe(&supply).confirm.clone()),
        parse_condition("output == off")
    );
    for reading in &twin_of(&supply).readings[..2] {
        assert_eq!(reading.when.len(), 1);
        assert_eq!(Ok(reading.when[0].clone()), parse_condition("output == on"));
    }
}

/// Section 9, guarantee 6: one tree and one unit table give one result.
#[test]
fn one_tree_decodes_the_same_each_time() {
    let tree = tree_supply_v1();
    let first = decode_type(&tree, &UnitTable::product());
    for _ in 0..3 {
        assert_eq!(decode_type(&tree, &UnitTable::product()), first);
    }
}

/// The lines of the cases are the std file and its tree, so a case differs from the std file
/// only where it is edited.
#[test]
fn the_lines_of_the_cases_are_the_std_file_and_its_tree() {
    let case = supply().build("supply");
    assert_eq!(case.text, TEXT_SUPPLY_V1);
    assert_eq!(case.tree, tree_supply_v1());
}

fn decoded(case: &Case) -> DeviceType {
    let decoded = case.decode();
    match decoded.value {
        Some(value) if decoded.diagnostics.is_empty() => value,
        _ => panic!(
            "the case does not decode: {:?}\n{}",
            decoded.diagnostics, case.text
        ),
    }
}

/// OD-21: `schema = 1` is the format the file has without the line.
#[test]
fn schema_one_is_the_format_of_a_file_without_it() {
    let case = supply()
        .insert_before(
            "",
            "type = \"supply@1\"",
            vec![pair("schema", "1", TreeItem::integer(1))],
        )
        .build("schema_one");
    assert_eq!(decoded(&case), supply_v1());
}

/// A table is the same as an inline table or as a header table: the tree is the same.
#[test]
fn the_safe_table_may_be_a_header_table() {
    let case = supply()
        .remove("", "safe = { verb = \"off\", confirm = \"output == off\" }")
        .insert_after(
            "",
            "limit_kinds = [\"voltage\", \"current\"]",
            vec![
                header(&["safe"]),
                text("verb", "off"),
                text("confirm", "output == off"),
            ],
        )
        .build("safe_header");
    assert!(matches!(
        case.tree.root.get("safe").map(|entry| &entry.value.kind),
        Some(TreeKind::Table(_))
    ));
    assert_eq!(decoded(&case), supply_v1());
}

/// An optional key that is absent is "none", never a default (section 5.1, principle 6). The
/// twin entry left out is that of `on`: the safe verb `off` needs its entry (16.9).
#[test]
fn an_absent_optional_key_is_an_empty_list() {
    let case = supply()
        .remove("[verb.on]", "requires_fresh = [\"setpoint\"]")
        .remove("[twin.verb.on]", "set = { output = \"on\" }")
        .remove("[twin.verb.on]", "[twin.verb.on]")
        .build("optional_absent");
    let mut expected = supply_v1();
    expected.verbs[1].requires_fresh.clear();
    twin_of_mut(&mut expected).verbs.remove(1);
    assert_eq!(decoded(&case), expected);
}

/// Without `limit_kinds`, `verb`, `reading` and the twin's tables, a type has none of them. The
/// type declares no safe state: a twin with no entry is complete only then (16.9).
#[test]
fn a_type_may_declare_no_limit_kind_no_verb_and_no_reading() {
    let case = supply()
        .cut_from("", "limit_kinds = [\"voltage\", \"current\"]")
        .replace(
            "",
            "safe = { verb = \"off\", confirm = \"output == off\" }",
            vec![text("safe", "none")],
        )
        .append(vec![
            header(&["verb", "off"]),
            text("effect", "de_energize"),
            header(&["reading", "output"]),
            text("class", "level"),
            texts("values", &["off"]),
            text("origin", "setpoint_readback"),
            text("poll_period", "1 s"),
            header(&["twin"]),
        ])
        .build("minimal");
    let value = decoded(&case);
    assert!(value.limit_kinds.is_empty());
    assert_eq!(value.verbs.len(), 1);
    assert!(value.verbs[0].params.is_empty());
    assert!(value.verbs[0].requires_fresh.is_empty());
    assert_eq!(value.readings.len(), 1);
    assert_eq!(value.readings[0].poll_period, Some(Nanos(1_000_000_000)));
    assert_eq!(
        value.readings[0].fields,
        [ReadingField {
            name: name("output"),
            value_type: ValueType::Enum(vec![name("off")]),
            unit: None,
            limit: None,
            not_known: Vec::new(),
        }]
    );
    assert!(twin_of(&value).state.is_empty());
    assert!(twin_of(&value).inputs.is_empty());
    assert!(twin_of(&value).verbs.is_empty());
    assert!(twin_of(&value).readings.is_empty());
}

/// The ten type words of section 4.3, each to its value type, in file order.
#[test]
fn every_type_word_of_stage_one_is_its_value_type() {
    let words = [
        ("voltage", ValueType::Quantity(Dimension::Voltage)),
        ("current", ValueType::Quantity(Dimension::Current)),
        ("power", ValueType::Quantity(Dimension::Power)),
        ("resistance", ValueType::Quantity(Dimension::Resistance)),
        ("frequency", ValueType::Quantity(Dimension::Frequency)),
        ("duration", ValueType::Quantity(Dimension::Duration)),
        ("ratio", ValueType::Quantity(Dimension::Ratio)),
        ("int", ValueType::Int),
        ("bool", ValueType::Bool),
        ("text", ValueType::Text),
    ];
    let mut lines = Vec::new();
    for (index, (word, _)) in words.iter().enumerate() {
        let param = format!("p{index}");
        lines.push(header(&["verb", "on", "param", &param]));
        lines.push(text("type", word));
    }
    // On `on`: the safe verb `off` takes no parameter (`hbs_catalog.md` 26.1).
    let case = supply()
        .insert_after("[verb.on]", "requires_fresh = [\"setpoint\"]", lines)
        .build("type_words");
    let value = decoded(&case);
    let expected: Vec<Param> = words
        .into_iter()
        .enumerate()
        .map(|(index, (_, value_type))| Param {
            name: name(&format!("p{index}")),
            value_type,
            limit: None,
            required: true,
            default: None,
            primary: false,
            range: None,
            filter: None,
            help: None,
        })
        .collect();
    assert_eq!(value.verbs[1].params, expected);
}

/// The type id may carry a pack namespace (hbs_schema 5), and any major.
#[test]
fn a_type_id_with_a_namespace_is_taken_as_written() {
    let case = supply()
        .replace(
            "",
            "type = \"supply@1\"",
            vec![text("type", "acme.supply@30")],
        )
        .build("namespace");
    assert_eq!(
        decoded(&case),
        DeviceType {
            id: type_id("acme.supply", 30),
            ..supply_v1()
        }
    );
}

/// The three forms of a twin expression (section 4.4) and the two forms of a literal: a
/// parameter, a state variable, an input, a word that names nothing, and quantities kept as
/// written, in the unit written.
#[test]
fn the_twin_reads_parameters_variables_words_and_quantities_as_written() {
    let case = supply()
        .replace(
            "[twin]",
            "state = { voltage = \"0 V\", limit = \"0 A\", output = \"off\" }",
            vec![inline(
                "state",
                &[
                    ("voltage", "1.50 V"),
                    ("limit", "250 mA"),
                    ("output", "off"),
                ],
            )],
        )
        .replace(
            "[twin.verb.on]",
            "set = { output = \"on\" }",
            vec![inline("set", &[("output", "on"), ("limit", "current")])],
        )
        .replace(
            "[twin.reading.voltage]",
            "otherwise = \"0 V\"",
            vec![text("otherwise", "0V")],
        )
        .replace(
            "[twin.reading.output]",
            "value = \"output\"",
            vec![text("value", "outputs")],
        )
        .build("twin_forms");
    let value = decoded(&case);
    let twin = twin_of(&value);
    assert_eq!(twin.state[0].initial, Value::Quantity(volts(150, 2)));
    assert_eq!(
        twin.state[1].initial,
        Value::Quantity(Quantity {
            value: decimal(250, 0),
            unit: unit("mA"),
        })
    );
    assert_eq!(twin.state[2].initial, Value::Word(name("off")));
    assert_eq!(
        twin.verbs[0].set[0],
        (name("voltage"), TwinExpr::Param(name("voltage")))
    );
    assert_eq!(
        twin.verbs[1].set,
        [
            (name("output"), TwinExpr::Literal(Value::Word(name("on")))),
            // `current` is an input of the twin: a name of one is the variable.
            (name("limit"), TwinExpr::Var(name("current"))),
        ]
    );
    assert_eq!(
        twin.readings[0].otherwise,
        Some(Value::Quantity(volts(0, 0)))
    );
    // A misspelt variable is a word: the decoder does not guess a variable (section 4.4).
    assert_eq!(
        twin.readings[3].values,
        [(
            name("output"),
            TwinExpr::Literal(Value::Word(name("outputs")))
        )]
    );
    assert_eq!(twin.inputs[0].initial, Value::Quantity(amps(0, 0)));
}

/// The lists of the type are in file order: verbs and readings written in another order come
/// out in that order.
#[test]
fn verbs_and_readings_keep_the_order_of_the_file() {
    let case = supply()
        .remove("[verb.off]", "[verb.off]")
        .remove("[verb.on]", "effect = \"de_energize\"")
        .insert_before(
            "[verb.set]",
            "[verb.set]",
            vec![
                header(&["verb", "off"]),
                text("effect", "de_energize"),
                blank(),
            ],
        )
        .build("order");
    let value = decoded(&case);
    let verbs: Vec<&str> = value.verbs.iter().map(|verb| verb.name.as_str()).collect();
    assert_eq!(verbs, ["off", "set", "on"]);
    let mut expected = supply_v1();
    expected.verbs.rotate_right(1);
    assert_eq!(value, expected);
}

#[test]
fn per_channel_false_is_a_type_of_one_channel() {
    let case = supply()
        .replace(
            "",
            "per_channel = true",
            vec![pair("per_channel", "false", TreeItem::boolean(false))],
        )
        .build("per_channel_false");
    assert_eq!(
        decoded(&case),
        DeviceType {
            per_channel: false,
            ..supply_v1()
        }
    );
}

/// `value` is `fields` with the one field named after the reading (section 4.2).
#[test]
fn value_is_fields_with_the_reading_s_own_name() {
    let case = supply()
        .replace(
            "[twin.reading.output]",
            "value = \"output\"",
            vec![inline("fields", &[("output", "output")])],
        )
        .build("fields_own_name");
    assert_eq!(decoded(&case), supply_v1());
}
