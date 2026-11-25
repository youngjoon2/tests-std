//! The answer rules of package FX-TWIN (`hbs_bench.md` 5.5): a rule whose `on` names a verb of a
//! role answers each call of it, so a model can answer what a test sends. What decodes (the role,
//! the verb, the argument texts with their ranges, `on` at the place of its key among the
//! effects), and each finding with its kind, layer and range. Each text is TOML written here;
//! its tree is built by hand with `TreeBuilder` over that text.

use hbs_bench::{RuleEffect, SimModel, decode_sim_model};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, name};
use hbs_schema::{Decoded, Layer, Spanned, Tree, UnitTable};
use hbs_text::ByteRange;

use crate::support::{assert_findings, cut, error, nth, only, prefix};

fn decode(tree: &Tree) -> Decoded<SimModel> {
    decode_sim_model(tree, &UnitTable::product())
}

fn written(value: &str, at: ByteRange) -> Spanned<String> {
    Spanned {
        value: value.to_owned(),
        range: at,
    }
}

/// `[[rule]]` with an empty `when` and `after = "10 ms"`: its head in the builder.
fn head<'a>(builder: TreeBuilder<'a>) -> TreeBuilder<'a> {
    builder
        .array_header(&["rule"])
        .pair("when", TreeItem::array(Vec::new()))
        .pair("after", TreeItem::text("10 ms"))
}

/// The text of a rule head as [`head`] builds it.
const HEAD: &str = "[[rule]]\nwhen = []\nafter = \"10 ms\"\n";

/// `{ role = "<role>", <verb> = { <arg> = "<text>", ... } }`.
fn on(role: &str, verb: &str, args: Vec<(&str, &str)>) -> TreeItem {
    TreeItem::inline(vec![
        ("role", TreeItem::text(role)),
        (
            verb,
            TreeItem::inline(
                args.into_iter()
                    .map(|(arg, text)| (arg, TreeItem::text(text)))
                    .collect(),
            ),
        ),
    ])
}

/// `emit = { role = "uart", line = "v1.0" }`.
fn line() -> TreeItem {
    TreeItem::inline(vec![
        ("role", TreeItem::text("uart")),
        ("line", TreeItem::text("v1.0")),
    ])
}

const LINE: &str = "emit = { role = \"uart\", line = \"v1.0\" }\n";

/// The rules of a model that decodes without a finding.
fn rules_of(decoded: Decoded<SimModel>) -> Vec<hbs_bench::Rule> {
    assert!(
        decoded.diagnostics.is_empty(),
        "findings: {:#?}",
        decoded.diagnostics
    );
    decoded.value.unwrap_or_else(|| panic!("no model")).rules
}

/// `on` gives the role, the verb and each argument's text as written, with the range of its
/// value, in file order; it stands among the effects at the place of its key (after an `emit`
/// written before it, before one written after it). A verb with an empty table answers every
/// call. Catches: `on` taken as an unknown key, its arguments read into another order, its
/// place moved to the front, a text read before the world knows its type.
#[test]
fn on_gives_the_role_the_verb_and_the_argument_texts_at_its_place() {
    let text = format!(
        "{HEAD}on = {{ role = \"uart\", send_line = {{ text = \"version?\" }} }}\n{LINE}\n\
         {HEAD}{LINE}on = {{ role = \"bus\", send = {{ id = \"0x7E0\", data = 'hex\"02 10\"' }} }}\n\n\
         {HEAD}on = {{ role = \"bus\", send = {{}} }}\nput = {{ role = \"bus\", table = \"t\", key = \"1\", value = \"2\" }}\n"
    );
    let put = TreeItem::inline(vec![
        ("role", TreeItem::text("bus")),
        ("table", TreeItem::text("t")),
        ("key", TreeItem::text("1")),
        ("value", TreeItem::text("2")),
    ]);
    let builder = TreeBuilder::new("answers", &text);
    let builder = head(builder)
        .pair("on", on("uart", "send_line", vec![("text", "version?")]))
        .pair("emit", line());
    let builder = head(builder).pair("emit", line()).pair(
        "on",
        TreeItem::inline(vec![
            ("role", TreeItem::text("bus")),
            (
                "send",
                TreeItem::inline(vec![
                    ("id", TreeItem::text("0x7E0")),
                    ("data", TreeItem::text_as("'hex\"02 10\"'", "hex\"02 10\"")),
                ]),
            ),
        ]),
    );
    let tree = head(builder)
        .pair("on", on("bus", "send", Vec::new()))
        .pair("put", put)
        .finish();
    let rules = rules_of(decode(&tree));
    assert_eq!(rules.len(), 3);
    let emitted = |at: ByteRange| RuleEffect::Emit {
        role: name("uart"),
        reading: name("line"),
        fields: vec![(None, written("v1.0", at))],
    };
    assert_eq!(
        rules[0].effects,
        vec![
            RuleEffect::On {
                role: name("uart"),
                verb: name("send_line"),
                args: vec![(
                    name("text"),
                    written("version?", only(&text, "\"version?\""))
                )],
            },
            emitted(nth(&text, "\"v1.0\"", 1)),
        ]
    );
    assert_eq!(
        rules[1].effects,
        vec![
            emitted(nth(&text, "\"v1.0\"", 2)),
            RuleEffect::On {
                role: name("bus"),
                verb: name("send"),
                args: vec![
                    (name("id"), written("0x7E0", only(&text, "\"0x7E0\""))),
                    (
                        name("data"),
                        written("hex\"02 10\"", only(&text, "'hex\"02 10\"'"))
                    ),
                ],
            },
        ]
    );
    assert_eq!(
        rules[2].effects[0],
        RuleEffect::On {
            role: name("bus"),
            verb: name("send"),
            args: Vec::new(),
        }
    );
    assert!(matches!(rules[2].effects[1], RuleEffect::Put { .. }));
    assert_eq!(rules[2].effects.len(), 2);
}

/// `role` is required; one verb key, a second is `key-conflict`, none is `key-missing` on the
/// `on` table; names are names; the verb's value is a table of strings; `on` is a table.
/// Catches: a verb key taken without a role, two verbs taken, a verb key that is no name
/// taken, an argument that is no string read as one.
#[test]
fn on_has_the_findings_of_its_form() {
    let forms = [
        "on = { send_line = {} }",
        "on = { role = \"uart\" }",
        "on = { role = \"uart\", send = {}, send_line = {} }",
        "on = { role = \"u-art\", \"se-nd\" = {} }",
        "on = { role = \"uart\", send = \"x\" }",
        "on = { role = \"uart\", send = { \"te-xt\" = \"a\", data = 1 } }",
        "on = \"uart\"",
    ];
    let mut text = String::new();
    for form in forms {
        text.push_str(&format!("{HEAD}{form}\n{LINE}\n"));
    }
    let items = vec![
        TreeItem::inline(vec![("send_line", TreeItem::inline(Vec::new()))]),
        TreeItem::inline(vec![("role", TreeItem::text("uart"))]),
        TreeItem::inline(vec![
            ("role", TreeItem::text("uart")),
            ("send", TreeItem::inline(Vec::new())),
            ("send_line", TreeItem::inline(Vec::new())),
        ]),
        TreeItem::inline(vec![
            ("role", TreeItem::text("u-art")),
            ("\"se-nd\"", TreeItem::inline(Vec::new())),
        ]),
        TreeItem::inline(vec![
            ("role", TreeItem::text("uart")),
            ("send", TreeItem::text("x")),
        ]),
        TreeItem::inline(vec![
            ("role", TreeItem::text("uart")),
            (
                "send",
                TreeItem::inline(vec![
                    ("\"te-xt\"", TreeItem::text("a")),
                    ("data", TreeItem::integer(1)),
                ]),
            ),
        ]),
        TreeItem::text("uart"),
    ];
    let mut builder = TreeBuilder::new("answers_refused", &text);
    for item in items {
        builder = head(builder).pair("on", item).pair("emit", line());
    }
    let decoded = decode(&builder.finish());
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "key-missing",
                Layer::Structure,
                only(&text, "{ send_line = {} }"),
            ),
            error(
                "key-missing",
                Layer::Structure,
                only(&text, "{ role = \"uart\" }"),
            ),
            error(
                "key-conflict",
                Layer::Structure,
                prefix(nth(&text, "send_line = {} }\n", 2), "send_line".len()),
            ),
            error("name-invalid", Layer::Syntax, only(&text, "\"u-art\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"se-nd\"")),
            error("value-type", Layer::Structure, only(&text, "\"x\"")),
            error("name-invalid", Layer::Syntax, only(&text, "\"te-xt\"")),
            error("value-type", Layer::Structure, cut(only(&text, "1 } }"), 4)),
            error(
                "value-type",
                Layer::Structure,
                cut(only(&text, "\"uart\"\n"), 1),
            ),
        ],
    );
}

/// An answer rule takes no `draw`: the later of `on` and `draw` is `key-conflict`. Its effects
/// are `emit` and `put`, and without one the rule table is `effect-missing` (a `draw` does not
/// count). A rule without `on` keeps its effect keys. Catches: an answer rule that also drives an
/// input taken, `draw` counted as an answer's effect, the conflict put on the earlier key.
#[test]
fn an_answer_rule_takes_no_draw_and_needs_an_emit_or_a_put() {
    let draw = "draw = { role = \"main\", current = \"1 A\" }\n";
    let trigger = "on = { role = \"uart\", send = {} }\n";
    let text = format!("{HEAD}{trigger}{draw}\n{HEAD}{draw}{trigger}\n{HEAD}{trigger}");
    let draw_item = || {
        TreeItem::inline(vec![
            ("role", TreeItem::text("main")),
            ("current", TreeItem::text("1 A")),
        ])
    };
    let trigger_item = || on("uart", "send", Vec::new());
    let builder = TreeBuilder::new("answer_draw", &text);
    let builder = head(builder)
        .pair("on", trigger_item())
        .pair("draw", draw_item());
    let builder = head(builder)
        .pair("draw", draw_item())
        .pair("on", trigger_item());
    let tree = head(builder).pair("on", trigger_item()).finish();
    let decoded = decode(&tree);
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "effect-missing",
                Layer::Structure,
                nth(&text, "[[rule]]", 1),
            ),
            error(
                "key-conflict",
                Layer::Structure,
                prefix(nth(&text, "draw = {", 1), "draw".len()),
            ),
            error(
                "effect-missing",
                Layer::Structure,
                nth(&text, "[[rule]]", 2),
            ),
            error(
                "key-conflict",
                Layer::Structure,
                prefix(nth(&text, "on = {", 2), "on".len()),
            ),
            error(
                "effect-missing",
                Layer::Structure,
                nth(&text, "[[rule]]", 3),
            ),
        ],
    );
}
