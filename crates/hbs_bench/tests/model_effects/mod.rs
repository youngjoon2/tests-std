//! The rule effects `emit` and `put` and the model conditions of contract 24 (`hbs_bench.md`
//! 5.1), row by row: what decodes, and each finding with its kind, layer and range. Each text
//! is TOML written here; its tree is built by hand with `TreeBuilder` over that text.

use hbs_bench::{RuleEffect, SimModel, decode_sim_model};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, amps, name};
use hbs_schema::{Decoded, Layer, Spanned, Tree, UnitTable};
use hbs_script::fixtures::{
    bytes, compare, condition, condition_of, in_range, integer, quantity, raw, reading,
    text as text_value,
};
use hbs_script::{CompareOp, Radix};
use hbs_text::ByteRange;

use crate::support::{assert_findings, cut, error, only, prefix};

fn decode(tree: &Tree) -> Decoded<SimModel> {
    decode_sim_model(tree, &UnitTable::product())
}

/// A text of one `[[rule]]` with an empty `when`, `after = "1 s"`, and `effects` (written as
/// they follow), with its tree: `declare` declares `effects`.
fn one_rule(
    fixture: &'static str,
    effects: &str,
    declare: impl FnOnce(TreeBuilder<'_>) -> TreeBuilder<'_>,
) -> (String, Decoded<SimModel>) {
    let text = format!("[[rule]]\nwhen = []\nafter = \"1 s\"\n{effects}");
    let tree = declare(
        TreeBuilder::new(fixture, &text)
            .array_header(&["rule"])
            .pair("when", TreeItem::array(Vec::new()))
            .pair("after", TreeItem::text("1 s")),
    )
    .finish();
    let decoded = decode(&tree);
    (text, decoded)
}

/// One more `[[rule]]` with an empty `when` and `after = "1 s"`, and the effect `key`.
fn another_rule<'a>(builder: TreeBuilder<'a>, key: &str, effect: TreeItem) -> TreeBuilder<'a> {
    builder
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("1 s"))
        .pair(key, effect)
}

/// The text of [`another_rule`].
fn another_rule_text(effect: &str) -> String {
    format!("\n[[rule]]\nwhen = []\nafter = \"1 s\"\n{effect}\n")
}

/// The effects of the one rule of a model that decodes without a finding.
fn effects_of(decoded: Decoded<SimModel>) -> Vec<RuleEffect> {
    assert!(
        decoded.diagnostics.is_empty(),
        "findings: {:#?}",
        decoded.diagnostics
    );
    let mut model = decoded.value.unwrap_or_else(|| panic!("no model"));
    assert_eq!(model.rules.len(), 1);
    model.rules.remove(0).effects
}

fn written(value: &str, at: ByteRange) -> Spanned<String> {
    Spanned {
        value: value.to_owned(),
        range: at,
    }
}

fn inline(members: Vec<(&str, &str)>) -> TreeItem {
    TreeItem::inline(
        members
            .into_iter()
            .map(|(key, value)| (key, TreeItem::text(value)))
            .collect(),
    )
}

// ---- emit ----

/// `emit` with a string is the default field's text; with a table, a text per field in file
/// order. The texts keep the ranges of their values, quotes included; a literal string's value
/// is the text inside its quotes.
#[test]
fn emit_gives_the_default_field_or_a_text_per_field() {
    let effects = "emit = { role = \"uart\", line = \"BOOT OK\" }\n";
    let (text, decoded) = one_rule("emit_line", effects, |b| {
        b.pair("emit", inline(vec![("role", "uart"), ("line", "BOOT OK")]))
    });
    assert_eq!(
        effects_of(decoded),
        vec![RuleEffect::Emit {
            role: name("uart"),
            reading: name("line"),
            fields: vec![(None, written("BOOT OK", only(&text, "\"BOOT OK\"")))],
        }]
    );

    let effects = "emit = { role = \"bus\", frame = { id = \"0x123\", data = 'hex\"0102\"' } }\n";
    let (text, decoded) = one_rule("emit_frame", effects, |b| {
        b.pair(
            "emit",
            TreeItem::inline(vec![
                ("role", TreeItem::text("bus")),
                (
                    "frame",
                    TreeItem::inline(vec![
                        ("id", TreeItem::text("0x123")),
                        ("data", TreeItem::text_as("'hex\"0102\"'", "hex\"0102\"")),
                    ]),
                ),
            ]),
        )
    });
    assert_eq!(
        effects_of(decoded),
        vec![RuleEffect::Emit {
            role: name("bus"),
            reading: name("frame"),
            fields: vec![
                (Some(name("id")), written("0x123", only(&text, "\"0x123\""))),
                (
                    Some(name("data")),
                    written("hex\"0102\"", only(&text, "'hex\"0102\"'")),
                ),
            ],
        }]
    );
}

/// `role` is required; one reading key, a second is `key-conflict`; names are names; a field
/// text is a string; an empty field table has no field.
#[test]
fn emit_has_the_findings_of_its_form() {
    let mut effects = "emit = { line = \"BOOT OK\" }\n".to_owned();
    for one in [
        "emit = { role = \"uart\" }",
        "emit = { role = \"uart\", line = \"A\", frame = \"B\" }",
        "emit = { role = \"u-art\", \"li-ne\" = 3 }",
        "emit = { role = \"bus\", frame = { \"i-d\" = \"1\", dlc = 2 } }",
        "emit = { role = \"bus\", frame = {} }",
        "emit = \"uart\"",
    ] {
        effects.push_str(&another_rule_text(one));
    }
    let (text, decoded) = one_rule("emit_refused", &effects, |b| {
        let b = b.pair("emit", inline(vec![("line", "BOOT OK")]));
        let b = another_rule(b, "emit", inline(vec![("role", "uart")]));
        let b = another_rule(
            b,
            "emit",
            inline(vec![("role", "uart"), ("line", "A"), ("frame", "B")]),
        );
        let b = another_rule(
            b,
            "emit",
            TreeItem::inline(vec![
                ("role", TreeItem::text("u-art")),
                ("\"li-ne\"", TreeItem::integer(3)),
            ]),
        );
        let b = another_rule(
            b,
            "emit",
            TreeItem::inline(vec![
                ("role", TreeItem::text("bus")),
                (
                    "frame",
                    TreeItem::inline(vec![
                        ("\"i-d\"", TreeItem::text("1")),
                        ("dlc", TreeItem::integer(2)),
                    ]),
                ),
            ]),
        );
        let b = another_rule(
            b,
            "emit",
            TreeItem::inline(vec![
                ("role", TreeItem::text("bus")),
                ("frame", TreeItem::inline(Vec::new())),
            ]),
        );
        another_rule(b, "emit", TreeItem::text("uart"))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "key-missing",
                Layer::Structure,
                only(&text, "{ line = \"BOOT OK\" }"),
            ),
            error(
                "effect-missing",
                Layer::Structure,
                only(&text, "{ role = \"uart\" }"),
            ),
            error(
                "key-conflict",
                Layer::Structure,
                prefix(only(&text, "frame = \"B\""), "frame".len()),
            ),
            error("name-invalid", Layer::Syntax, only(&text, "\"u-art\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"li-ne\"")),
            error("value-type", Layer::Structure, cut(only(&text, "3 }"), 2)),
            error("name-invalid", Layer::Syntax, only(&text, "\"i-d\"")),
            error("value-type", Layer::Structure, cut(only(&text, "2 }"), 2)),
            error("effect-missing", Layer::Structure, only(&text, "{}")),
            error(
                "value-type",
                Layer::Structure,
                cut(only(&text, "\"uart\"\n"), 1),
            ),
        ],
    );
}

// ---- put ----

/// `put` writes a key of a table of the role's twin; the key and the value are the texts as
/// written. A rule with `put` alone has an effect (in stage 1 it was `key-unknown` and
/// `effect-missing`).
#[test]
fn put_gives_a_table_key_and_value_as_written() {
    let effects = "put = { role = \"probe\", table = \"memory\", key = \"0x20000000\", value = \"0xCAFE0001\" }\n";
    let (text, decoded) = one_rule("put", effects, |b| {
        b.pair(
            "put",
            inline(vec![
                ("role", "probe"),
                ("table", "memory"),
                ("key", "0x20000000"),
                ("value", "0xCAFE0001"),
            ]),
        )
    });
    assert_eq!(
        effects_of(decoded),
        vec![RuleEffect::Put {
            role: name("probe"),
            table: name("memory"),
            key: written("0x20000000", only(&text, "\"0x20000000\"")),
            value: written("0xCAFE0001", only(&text, "\"0xCAFE0001\"")),
        }]
    );
}

/// The four keys of `put` are required, no other key is taken, `role` and `table` are names,
/// `key` and `value` strings.
#[test]
fn put_has_the_findings_of_its_form() {
    let mut effects = "put = {}\n".to_owned();
    effects.push_str(&another_rule_text(
        "put = { role = \"p-robe\", table = \"m-em\", key = 1, value = true, size = \"1\" }",
    ));
    effects.push_str(&another_rule_text("put = \"probe\""));
    let (text, decoded) = one_rule("put_refused", &effects, |b| {
        let b = b.pair("put", TreeItem::inline(Vec::new()));
        let b = another_rule(
            b,
            "put",
            TreeItem::inline(vec![
                ("role", TreeItem::text("p-robe")),
                ("table", TreeItem::text("m-em")),
                ("key", TreeItem::integer(1)),
                ("value", TreeItem::boolean(true)),
                ("size", TreeItem::text("1")),
            ]),
        );
        another_rule(b, "put", TreeItem::text("probe"))
    });
    assert!(decoded.value.is_none());
    let missing = error("key-missing", Layer::Structure, only(&text, "{}"));
    assert_findings(
        &decoded.diagnostics,
        &[
            missing.clone(),
            missing.clone(),
            missing.clone(),
            missing,
            error("name-invalid", Layer::Syntax, only(&text, "\"p-robe\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"m-em\"")),
            error(
                "value-type",
                Layer::Structure,
                cut(only(&text, "1, value"), 7),
            ),
            error("value-type", Layer::Structure, only(&text, "true")),
            error("key-unknown", Layer::Structure, only(&text, "size")),
            error("value-type", Layer::Structure, only(&text, "\"probe\"")),
        ],
    );
}

/// The effects of a rule are in the file order of their keys: here `put`, then the inputs of
/// `draw` at its place, then `emit`.
#[test]
fn the_effects_follow_the_order_of_their_keys() {
    let effects = "put = { role = \"probe\", table = \"symbol\", key = \"s\", value = \"1\" }\ndraw = { role = \"main\", current = \"1 A\", voltage = \"2 A\" }\nemit = { role = \"uart\", line = \"L\" }\n";
    let (text, decoded) = one_rule("order", effects, |b| {
        b.pair(
            "put",
            inline(vec![
                ("role", "probe"),
                ("table", "symbol"),
                ("key", "s"),
                ("value", "1"),
            ]),
        )
        .pair(
            "draw",
            inline(vec![
                ("role", "main"),
                ("current", "1 A"),
                ("voltage", "2 A"),
            ]),
        )
        .pair("emit", inline(vec![("role", "uart"), ("line", "L")]))
    });
    let draw = |input: &str, value| RuleEffect::Draw {
        role: name("main"),
        input: name(input),
        value,
    };
    assert_eq!(
        effects_of(decoded),
        vec![
            RuleEffect::Put {
                role: name("probe"),
                table: name("symbol"),
                key: written("s", only(&text, "\"s\"")),
                value: written("1", only(&text, "\"1\"")),
            },
            draw("current", amps(1, 0)),
            draw("voltage", amps(2, 0)),
            RuleEffect::Emit {
                role: name("uart"),
                reading: name("line"),
                fields: vec![(None, written("L", only(&text, "\"L\"")))],
            },
        ]
    );
}

// ---- conditions ----

/// A model condition reads a reading of a role, with arguments or without; its values and
/// argument values are numbers, quantities, words, `0x`/`0b` integers, strings or bytes (5.1).
#[test]
fn a_model_condition_takes_reading_arguments_and_the_values_of_contract_24() {
    let read32 = "probe.read32 addr=0x20000000 == 0xCAFE0001";
    let quoted = "uart.line == \"BOOT OK\"";
    let rawly = "uart.line == 'raw'";
    let data = "bus.frame.data == hex\"0102\"";
    let band = "main.voltage in 1 V .. 2 V";
    let flags = "main.flags == 0b101";
    let effects = "draw = { role = \"main\", current = \"1 A\" }\n";
    let text = format!(
        "[[rule]]\nwhen = [\"{read32}\", '{quoted}', \"{rawly}\", '{data}', \"{band}\", \"{flags}\"]\nafter = \"1 s\"\n{effects}"
    );
    let tree = TreeBuilder::new("conditions", &text)
        .array_header(&["rule"])
        .pair(
            "when",
            TreeItem::array(vec![
                TreeItem::text(read32),
                TreeItem::text_as(&format!("'{quoted}'"), quoted),
                TreeItem::text(rawly),
                TreeItem::text_as(&format!("'{data}'"), data),
                TreeItem::text(band),
                TreeItem::text(flags),
            ]),
        )
        .pair("after", TreeItem::text("1 s"))
        .pair("draw", inline(vec![("role", "main"), ("current", "1 A")]))
        .finish();
    let decoded = decode(&tree);
    assert!(decoded.diagnostics.is_empty(), "{:#?}", decoded.diagnostics);
    let model = decoded.value.expect("a model");
    assert_eq!(
        model.rules[0].when,
        vec![
            condition_of(
                read32,
                reading(
                    &["probe", "read32"],
                    vec![("addr", integer("0x20000000", 0x2000_0000, Radix::Hex))],
                ),
                compare(
                    CompareOp::Eq,
                    integer("0xCAFE0001", 0xCAFE_0001, Radix::Hex)
                ),
            ),
            condition(
                quoted,
                &["uart", "line"],
                compare(CompareOp::Eq, text_value("\"BOOT OK\"", "BOOT OK")),
            ),
            condition(
                rawly,
                &["uart", "line"],
                compare(CompareOp::Eq, raw("'raw'", "raw")),
            ),
            condition(
                data,
                &["bus", "frame", "data"],
                compare(CompareOp::Eq, bytes("hex\"0102\"", &[0x01, 0x02])),
            ),
            condition(
                band,
                &["main", "voltage"],
                in_range(quantity("1 V", 1, 0, "V"), quantity("2 V", 2, 0, "V")),
            ),
            condition(
                flags,
                &["main", "flags"],
                compare(CompareOp::Eq, integer("0b101", 5, Radix::Binary)),
            ),
        ]
    );
}

/// A source that is no reading, or a source alone, is `operand-not-allowed`; a text test or a
/// value a model does not read is `condition-invalid`; each on the whole string (5.1).
#[test]
fn a_model_condition_of_another_form_is_refused_by_its_side() {
    let refused = [
        (
            "operand-not-allowed",
            Layer::Structure,
            "call power_up == 1",
        ),
        ("operand-not-allowed", Layer::Structure, "$level == 1"),
        ("operand-not-allowed", Layer::Structure, "uart.event"),
        ("condition-invalid", Layer::Syntax, "uart.line matches B*"),
        (
            "condition-invalid",
            Layer::Syntax,
            "uart.line contains BOOT",
        ),
        (
            "condition-invalid",
            Layer::Syntax,
            "main.voltage == $dut.rail.vbat.nominal",
        ),
        (
            "condition-invalid",
            Layer::Syntax,
            "probe.read32 addr=$at == 1",
        ),
        (
            "condition-invalid",
            Layer::Syntax,
            "main.voltage == 12 V +- 1 V",
        ),
    ];
    let written: Vec<String> = refused
        .iter()
        .map(|(_, _, condition)| format!("\"{condition}\""))
        .collect();
    let text = format!(
        "[[rule]]\nwhen = [{}]\nafter = \"1 s\"\ndraw = {{ role = \"main\", current = \"1 A\" }}\n",
        written.join(", ")
    );
    let tree = TreeBuilder::new("conditions_refused", &text)
        .array_header(&["rule"])
        .pair(
            "when",
            TreeItem::array(
                refused
                    .iter()
                    .map(|(_, _, condition)| TreeItem::text(condition))
                    .collect(),
            ),
        )
        .pair("after", TreeItem::text("1 s"))
        .pair("draw", inline(vec![("role", "main"), ("current", "1 A")]))
        .finish();
    let decoded = decode(&tree);
    assert!(decoded.value.is_none());
    let expected: Vec<_> = refused
        .iter()
        .zip(&written)
        .map(|((kind, layer, _), written)| error(kind, *layer, only(&text, written)))
        .collect();
    assert_findings(&decoded.diagnostics, &expected);
}
