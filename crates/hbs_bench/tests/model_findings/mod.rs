//! `decode_sim_model` on models written here (contract 16, sections 5 and 6): the kinds of
//! the model decoder with their severity, layer and range, and what decodes. Each text is TOML
//! written in the test; its tree is built by hand with `TreeBuilder` over that text.

use hbs_bench::{InitialState, Rule, RuleEffect, SimModel, decode_sim_model};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, amps, decimal, name, unit, volts};
use hbs_schema::{Decoded, Layer, Nanos, Quantity, Spanned, Tree, UnitTable, Value};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, in_range, quantity, word};

use crate::support::{assert_findings, error, nth, only};

fn decode(tree: &Tree) -> Decoded<SimModel> {
    decode_sim_model(tree, &UnitTable::product())
}

/// `draw = { role = "main", current = "1 A" }`.
fn draw_main() -> TreeItem {
    TreeItem::inline(vec![
        ("role", TreeItem::text("main")),
        ("current", TreeItem::text("1 A")),
    ])
}

/// A rule of `[[rule]]` with an empty `when`, `after = "1 s"` and [`draw_main`].
fn plain_rule(builder: TreeBuilder<'_>) -> TreeBuilder<'_> {
    builder
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("1 s"))
        .pair("draw", draw_main())
}

const PLAIN_RULE: &str =
    "[[rule]]\nwhen = []\nafter = \"1 s\"\ndraw = { role = \"main\", current = \"1 A\" }\n";

/// An empty file is the empty model of schema 1 (OD-21: `schema` is optional and 1 by
/// default), and so is a file with `schema = 1` only.
#[test]
fn an_empty_model_decodes_without_a_finding() {
    let empty = SimModel {
        initial: Vec::new(),
        rules: Vec::new(),
    };
    let tree = TreeBuilder::new("empty", "").finish();
    assert_eq!(
        decode(&tree),
        Decoded {
            value: Some(empty.clone()),
            diagnostics: Vec::new(),
        }
    );
    let tree = TreeBuilder::new("schema_only", "schema = 1\n")
        .pair("schema", TreeItem::integer(1))
        .finish();
    assert_eq!(
        decode(&tree),
        Decoded {
            value: Some(empty),
            diagnostics: Vec::new(),
        }
    );
}

/// Rules in file order. An empty `when` always holds. A condition may test a field and may
/// be a range. A `draw` with two inputs is two effects of its role, in file order. A start
/// value that is a name is a word, any other is a quantity as written.
#[test]
fn rules_and_start_states_decode_as_written() {
    let text = "schema = 1\n\n[initial.main]\noutput = \"on\"\nvoltage = \"12V\"\n\n[initial.load]\n\n[[rule]]\nwhen = []\nafter = \"1 s\"\ndraw = { role = \"main\", current = \"1 A\" }\n\n[[rule]]\nwhen = [\"main.status.mode == ready\", \"main.current in 0.1 A .. 0.5 A\"]\nafter = \"1.5 ms\"\ndraw = { role = \"load\", current = \"250 mA\", voltage = \"5 V\" }\n";
    let tree = plain_rule(
        TreeBuilder::new("rules", text)
            .pair("schema", TreeItem::integer(1))
            .header(&["initial", "main"])
            .pair("output", TreeItem::text("on"))
            .pair("voltage", TreeItem::text("12V"))
            .header(&["initial", "load"]),
    )
    .array_header(&["rule"])
    .pair(
        "when",
        TreeItem::array(vec![
            TreeItem::text("main.status.mode == ready"),
            TreeItem::text("main.current in 0.1 A .. 0.5 A"),
        ]),
    )
    .pair("after", TreeItem::text("1.5 ms"))
    .pair(
        "draw",
        TreeItem::inline(vec![
            ("role", TreeItem::text("load")),
            ("current", TreeItem::text("250 mA")),
            ("voltage", TreeItem::text("5 V")),
        ]),
    )
    .finish();
    let milliamps = Quantity {
        value: decimal(250, 0),
        unit: unit("mA"),
    };
    assert_eq!(
        decode(&tree),
        Decoded {
            value: Some(SimModel {
                initial: vec![
                    InitialState {
                        role: name("main"),
                        values: vec![
                            (name("output"), Value::Word(name("on"))),
                            (name("voltage"), Value::Quantity(volts(12, 0))),
                        ],
                    },
                    InitialState {
                        role: name("load"),
                        values: Vec::new(),
                    },
                ],
                rules: vec![
                    Rule {
                        when: Vec::new(),
                        after: Nanos(1_000_000_000),
                        effects: vec![RuleEffect::Draw {
                            role: name("main"),
                            input: name("current"),
                            value: amps(1, 0),
                        }],
                    },
                    Rule {
                        when: vec![
                            condition(
                                "main.status.mode == ready",
                                &["main", "status", "mode"],
                                compare(CompareOp::Eq, word("ready")),
                            ),
                            condition(
                                "main.current in 0.1 A .. 0.5 A",
                                &["main", "current"],
                                in_range(
                                    quantity("0.1 A", 1, 1, "A"),
                                    quantity("0.5 A", 5, 1, "A"),
                                ),
                            ),
                        ],
                        after: Nanos(1_500_000),
                        effects: vec![
                            RuleEffect::Draw {
                                role: name("load"),
                                input: name("current"),
                                value: milliamps,
                            },
                            RuleEffect::Draw {
                                role: name("load"),
                                input: name("voltage"),
                                value: volts(5, 0),
                            },
                        ],
                    },
                ],
            }),
            diagnostics: Vec::new(),
        }
    );
}

/// The rules may also be written as an array of inline tables.
#[test]
fn rules_written_as_an_inline_array_decode_the_same() {
    let text =
        "rule = [{ when = [], after = \"1 s\", draw = { role = \"main\", current = \"1 A\" } }]\n";
    let tree = TreeBuilder::new("inline_rules", text)
        .pair(
            "rule",
            TreeItem::array(vec![TreeItem::inline(vec![
                ("when", TreeItem::array(Vec::new())),
                ("after", TreeItem::text("1 s")),
                ("draw", draw_main()),
            ])]),
        )
        .finish();
    let decoded = decode(&tree);
    assert_findings(&decoded.diagnostics, &[]);
    let Some(model) = decoded.value else {
        panic!("no model");
    };
    assert_eq!(model.rules.len(), 1);
    assert_eq!(model.rules[0].after, Nanos(1_000_000_000));
}

#[test]
fn a_key_no_schema_knows_is_key_unknown_on_the_key() {
    let text = "schema = 1\nrules = []\n\n[[rule]]\nwhen = []\nafter = \"1 s\"\ndelay = \"1 s\"\ndraw = { role = \"main\", current = \"1 A\" }\n";
    let tree = TreeBuilder::new("key_unknown", text)
        .pair("schema", TreeItem::integer(1))
        .pair("rules", TreeItem::array(Vec::new()))
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("1 s"))
        .pair("delay", TreeItem::text("1 s"))
        .pair("draw", draw_main())
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-unknown", Layer::Structure, only(text, "rules")),
            error("key-unknown", Layer::Structure, only(text, "delay")),
        ],
    );
}

/// A rule without `when` or `after` is reported on the rule's table (its header), a `draw`
/// without `role` on the `draw` table.
#[test]
fn a_missing_required_key_is_key_missing_on_the_table_without_it() {
    let text = "[[rule]]\ndraw = { current = \"1 A\" }\n\n".to_owned() + PLAIN_RULE;
    let tree = plain_rule(
        TreeBuilder::new("key_missing", &text)
            .array_header(&["rule"])
            .pair(
                "draw",
                TreeItem::inline(vec![("current", TreeItem::text("1 A"))]),
            ),
    )
    .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-missing", Layer::Structure, nth(&text, "[[rule]]", 1)),
            error("key-missing", Layer::Structure, nth(&text, "[[rule]]", 1)),
            error(
                "key-missing",
                Layer::Structure,
                only(&text, "{ current = \"1 A\" }"),
            ),
        ],
    );
}

#[test]
fn a_root_value_of_another_kind_is_value_type_on_the_value() {
    let text = "schema = \"1\"\ninitial = 3\nrule = \"fast\"\n";
    let tree = TreeBuilder::new("value_type_root", text)
        .pair("schema", TreeItem::text("1"))
        .pair("initial", TreeItem::integer(3))
        .pair("rule", TreeItem::text("fast"))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("value-type", Layer::Structure, only(text, "\"1\"")),
            error("value-type", Layer::Structure, only(text, "3")),
            error("value-type", Layer::Structure, only(text, "\"fast\"")),
        ],
    );
}

/// An element of `rule` that is not a table, a `when` that is not an array, an `after` that
/// is not a string, a `draw` that is not a table.
#[test]
fn a_rule_value_of_another_kind_is_value_type_on_the_value() {
    let text = "rule = [7, { when = \"main.output == on\", after = 300, draw = \"main\" }]\n";
    let tree = TreeBuilder::new("value_type_rule", text)
        .pair(
            "rule",
            TreeItem::array(vec![
                TreeItem::integer(7),
                TreeItem::inline(vec![
                    ("when", TreeItem::text("main.output == on")),
                    ("after", TreeItem::integer(300)),
                    ("draw", TreeItem::text("main")),
                ]),
            ]),
        )
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("value-type", Layer::Structure, only(text, "7")),
            error(
                "value-type",
                Layer::Structure,
                only(text, "\"main.output == on\""),
            ),
            error("value-type", Layer::Structure, only(text, "300")),
            error("value-type", Layer::Structure, only(text, "\"main\"")),
        ],
    );
}

/// A start value that is not a string or not a quantity, a `when` element that is not a
/// string, an `after` that is not whole nanoseconds or is negative or beyond `u64`, a `draw`
/// role or input that is not a string.
#[test]
fn a_value_inside_a_state_or_rule_of_another_kind_is_value_type_on_the_value() {
    let text = "[initial.main]\nvoltage = 30\nlimit = \"5 A x\"\n\n[[rule]]\nwhen = [99, \"main.output == on\"]\nafter = \"0.5 ns\"\ndraw = { role = \"main\", current = \"1 A\" }\n\n[[rule]]\nwhen = []\nafter = \"-1 s\"\ndraw = { role = false, current = 250 }\n\n[[rule]]\nwhen = []\nafter = \"18446744073709551616 ns\"\ndraw = { role = \"main\", current = \"1 A\" }\n";
    let tree = TreeBuilder::new("value_type_inside", text)
        .header(&["initial", "main"])
        .pair("voltage", TreeItem::integer(30))
        .pair("limit", TreeItem::text("5 A x"))
        .array_header(&["rule"])
        .pair(
            "when",
            TreeItem::array(vec![
                TreeItem::integer(99),
                TreeItem::text("main.output == on"),
            ]),
        )
        .pair("after", TreeItem::text("0.5 ns"))
        .pair("draw", draw_main())
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("-1 s"))
        .pair(
            "draw",
            TreeItem::inline(vec![
                ("role", TreeItem::boolean(false)),
                ("current", TreeItem::integer(250)),
            ]),
        )
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("18446744073709551616 ns"))
        .pair("draw", draw_main())
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("value-type", Layer::Structure, only(text, "30")),
            error("value-type", Layer::Structure, only(text, "\"5 A x\"")),
            error("value-type", Layer::Structure, only(text, "99")),
            error("value-type", Layer::Structure, only(text, "\"0.5 ns\"")),
            error("value-type", Layer::Structure, only(text, "\"-1 s\"")),
            error("value-type", Layer::Structure, only(text, "false")),
            error("value-type", Layer::Structure, only(text, "250")),
            error(
                "value-type",
                Layer::Structure,
                only(text, "\"18446744073709551616 ns\""),
            ),
        ],
    );
}

#[test]
fn a_schema_other_than_one_is_schema_unknown_on_the_value() {
    let text = "schema = 2\n";
    let tree = TreeBuilder::new("schema_unknown", text)
        .pair("schema", TreeItem::integer(2))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error("schema-unknown", Layer::Structure, only(text, "2"))],
    );
}

/// A role or state key that is not a name, a `draw` role that is not a name, an input key
/// that is not a name.
#[test]
fn a_text_that_must_be_a_name_and_is_not_is_name_invalid() {
    let text = "[initial.main-psu]\nout-put = \"on\"\n\n[[rule]]\nwhen = []\nafter = \"1 s\"\ndraw = { role = \"main psu\", cur-rent = \"1 A\" }\n";
    let tree = TreeBuilder::new("name_invalid", text)
        .header(&["initial", "main-psu"])
        .pair("out-put", TreeItem::text("on"))
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("1 s"))
        .pair(
            "draw",
            TreeItem::inline(vec![
                ("role", TreeItem::text("main psu")),
                ("cur-rent", TreeItem::text("1 A")),
            ]),
        )
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("name-invalid", Layer::Syntax, only(text, "main-psu")),
            error("name-invalid", Layer::Syntax, only(text, "out-put")),
            error("name-invalid", Layer::Syntax, only(text, "\"main psu\"")),
            error("name-invalid", Layer::Syntax, only(text, "cur-rent")),
        ],
    );
}

/// A start value, an `after` and a drawn value without a unit or with a unit the table does
/// not have; an `after` that is not a duration. A drawn value of any dimension is taken: the
/// type knows the input's dimension.
#[test]
fn a_quantity_without_its_unit_or_dimension_has_the_unit_kinds() {
    let text = "[initial.main]\nvoltage = \"30\"\nlimit = \"5 Amp\"\n\n[[rule]]\nwhen = []\nafter = \"300\"\ndraw = { role = \"main\", current = \"250 mAmp\" }\n\n[[rule]]\nwhen = []\nafter = \"300 mV\"\ndraw = { role = \"main\", current = \"12 V\" }\n";
    let tree = TreeBuilder::new("units", text)
        .header(&["initial", "main"])
        .pair("voltage", TreeItem::text("30"))
        .pair("limit", TreeItem::text("5 Amp"))
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("300"))
        .pair(
            "draw",
            TreeItem::inline(vec![
                ("role", TreeItem::text("main")),
                ("current", TreeItem::text("250 mAmp")),
            ]),
        )
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("300 mV"))
        .pair(
            "draw",
            TreeItem::inline(vec![
                ("role", TreeItem::text("main")),
                ("current", TreeItem::text("12 V")),
            ]),
        )
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("unit-missing", Layer::Syntax, only(text, "\"30\"")),
            error("unit-unknown", Layer::Syntax, only(text, "\"5 Amp\"")),
            error("unit-missing", Layer::Syntax, only(text, "\"300\"")),
            error("unit-unknown", Layer::Syntax, only(text, "\"250 mAmp\"")),
            error(
                "dimension-mismatch",
                Layer::Structure,
                only(text, "\"300 mV\""),
            ),
        ],
    );
}

/// Each `when` string read by the condition grammar, every finding on the whole string: a
/// bare name on the left, text the grammar refuses (a missing value, a number the format
/// refuses, a hold `for D`, which belongs to a judging line of `.hbt` and is no part of a
/// condition: `hbs_script.md` 21), and forms of contract 22 a model does not read (`contains`,
/// `+-`: `condition-invalid` since S2-N7, `hbs_bench.md` 5.1; handed over to S2-N7, which
/// changed the two from `not-supported-yet`).
#[test]
fn when_strings_are_read_by_the_condition_grammar_with_findings_on_the_string() {
    let refused = [
        ("operand-not-allowed", Layer::Structure, "output == on"),
        ("condition-invalid", Layer::Syntax, "main.output =="),
        ("condition-invalid", Layer::Syntax, "main.voltage >= 012 V"),
        ("condition-invalid", Layer::Syntax, ""),
        (
            "condition-invalid",
            Layer::Syntax,
            "main.text contains BOOT",
        ),
        (
            "condition-invalid",
            Layer::Syntax,
            "main.voltage == 12 V +- 1 V",
        ),
        (
            "condition-invalid",
            Layer::Syntax,
            "main.output == on for 1 s",
        ),
    ];
    let written: Vec<String> = refused
        .iter()
        .map(|(_, _, condition)| format!("\"{condition}\""))
        .collect();
    let text = format!(
        "[[rule]]\nwhen = [\"main.output == on\", {}]\nafter = \"1 s\"\ndraw = {{ role = \"main\", current = \"1 A\" }}\n",
        written.join(", ")
    );
    let mut items = vec![TreeItem::text("main.output == on")];
    items.extend(
        refused
            .iter()
            .map(|(_, _, condition)| TreeItem::text(condition)),
    );
    let tree = TreeBuilder::new("conditions", &text)
        .array_header(&["rule"])
        .pair("when", TreeItem::array(items))
        .pair("after", TreeItem::text("1 s"))
        .pair("draw", draw_main())
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    let expected: Vec<_> = refused
        .iter()
        .zip(&written)
        .map(|((kind, layer, _), written)| error(kind, *layer, only(&text, written)))
        .collect();
    assert_findings(&decoded.diagnostics, &expected);
}

/// A rule with none of `draw`, `emit` and `put` is reported on its table; a `draw` with
/// `role` only is reported on the `draw` table.
#[test]
fn a_rule_or_draw_without_an_effect_is_effect_missing_on_its_table() {
    let text = "[[rule]]\nwhen = []\nafter = \"1 s\"\n\n[[rule]]\nwhen = []\nafter = \"1 s\"\ndraw = { role = \"main\" }\n";
    let tree = TreeBuilder::new("effect_missing", text)
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("1 s"))
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("1 s"))
        .pair(
            "draw",
            TreeItem::inline(vec![("role", TreeItem::text("main"))]),
        )
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("effect-missing", Layer::Structure, nth(text, "[[rule]]", 1)),
            error(
                "effect-missing",
                Layer::Structure,
                only(text, "{ role = \"main\" }"),
            ),
        ],
    );
}

/// An empty `draw` lacks its role and has no input: both findings, on the `draw` table.
#[test]
fn an_empty_draw_is_key_missing_and_effect_missing_on_its_table() {
    let text = "[[rule]]\nwhen = []\nafter = \"1 s\"\ndraw = {}\n";
    let tree = TreeBuilder::new("empty_draw", text)
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("1 s"))
        .pair("draw", TreeItem::inline(Vec::new()))
        .finish();
    let decoded = decode(&tree);
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-missing", Layer::Structure, only(text, "{}")),
            error("effect-missing", Layer::Structure, only(text, "{}")),
        ],
    );
}

/// `emit` (contract 24) decodes alone or beside `draw` as in design 14, the effects in the
/// file order of their keys (`hbs_bench.md` 5.1; handed over to S2-N7, which changed the answer
/// from `not-supported-yet` on the key and no model).
#[test]
fn emit_decodes_alone_or_beside_draw_in_the_order_of_its_keys() {
    let text = "[[rule]]\nwhen = []\nafter = \"1 s\"\nemit = { role = \"uart\", line = \"BOOT OK\" }\n\n[[rule]]\nwhen = []\nafter = \"300 ms\"\nemit = { role = \"uart\", line = \"BOOT OK\" }\ndraw = { role = \"main\", current = \"1 A\" }\n";
    let emit = || {
        TreeItem::inline(vec![
            ("role", TreeItem::text("uart")),
            ("line", TreeItem::text("BOOT OK")),
        ])
    };
    let tree = TreeBuilder::new("emit", text)
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("1 s"))
        .pair("emit", emit())
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("300 ms"))
        .pair("emit", emit())
        .pair("draw", draw_main())
        .finish();
    let decoded = decode(&tree);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let banner = |nth_one: usize| RuleEffect::Emit {
        role: name("uart"),
        reading: name("line"),
        fields: vec![(
            None,
            Spanned {
                value: "BOOT OK".to_owned(),
                range: nth(text, "\"BOOT OK\"", nth_one),
            },
        )],
    };
    let draw = RuleEffect::Draw {
        role: name("main"),
        input: name("current"),
        value: amps(1, 0),
    };
    assert_eq!(
        decoded.value,
        Some(SimModel {
            initial: Vec::new(),
            rules: vec![
                Rule {
                    when: Vec::new(),
                    after: Nanos(1_000_000_000),
                    effects: vec![banner(1)],
                },
                Rule {
                    when: Vec::new(),
                    after: Nanos(300_000_000),
                    effects: vec![banner(2), draw],
                },
            ],
        })
    );
}
