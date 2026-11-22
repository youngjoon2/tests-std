//! The whole type file (`hbs_catalog.md` 16.5 to 16.11, closed by S2-N6): one file that uses
//! every key of every table decodes to what it declares, and from it one case or more for
//! every table of 16.5, every row of 16.10 and every kind of 16.11, each with its kind, its
//! layer (the table of `tests/kind`), the text its range covers, and the order; the literals
//! and expressions of 4.4 and 16.6. A file with a finding gives no type.
//!
//! The trees are declared line by line from the text (`support::tree_of`). A case is the
//! file below with a few texts replaced; each replaced text stands in the file once.

use hbs_catalog::{
    Derived, DeviceType, EffectDecl, ReadingClass, SafeDecl, Timing, TwinExpr, decode_type,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, decimal, name, type_name};
use hbs_schema::{EffectClass, Nanos, Severity, TypeName, UnitDecl, UnitTable, Value, ValueType};

use crate::kind::NAMES;
use crate::support::{covered, tree_of, twin_of};

/// A type that uses every table and key of 16.5 and every form of 16.6, and decodes.
const BASE: &str = r#"type = "acme.box@1"
title = "Box"
help = "A box."
per_channel = false
limit_kinds = ["level"]

[safe]
default = "keep"
[safe.position.low]
verb = "rest"
confirm = "state == low"
[safe.position.keep]

[unit.tick]
dimension = "acme.time"
factor = "1"

[verb.lower]
effect = { toward_safe = "de_energize", otherwise = "setpoint" }
confirmed_by = "state"
timing = "immediate"
typical = "5 ms"
title = "Lower"
help = "Lowers it."
[verb.lower.param.to]
type = "(low|high)"
default = "low"
primary = true
help = "Where."
[verb.wait]
effect = "stimulate"
timing = "blocks"
timed_by = "time"
[verb.wait.param.time]
type = "duration"
range = "1 ms .. 2 s"
[verb.wait.param.count]
type = "int"
default = "0x10"
limit = "level"
[verb.ask]
effect = "observe"
[verb.ask.output.answer]
type = "bytes"
[verb.rest]
effect = "de_energize"

[reading.state]
class = "level"
values = ["low", "high", "unknown"]
not_known = ["unknown"]
origin = "measured"
poll_period = "100 ms"
[reading.peek]
class = "level"
type = "int"
origin = "measured"
poll_period = "1 s"
[reading.peek.param.at]
type = "address"
default = "0x20"
[reading.note]
class = "event"
origin = "measured"
default_field = "code"
[reading.note.param.code]
type = "int"
filter = "code"
[reading.note.field.code]
type = "int"
[reading.note.field.text]
type = "text"
[reading.digit]
class = "event"
origin = "measured"
from = "note"
extract = "number"
[reading.digit.param.pattern]
type = "text"

[stream.log]
records = "note"
title = "Log"

[group.extra]
title = "Extra"
[group.extra.verb.raise]
effect = "energize"
[group.extra.stream.trace]

[twin]
state = { state = "high", count = 3, flag = true, memo = "0x0F" }
input = { level = "1 V" }
groups = ["extra"]
streams = ["log"]
[twin.table.mem]
key = "address"
value = "int"
[twin.rating.level]
min = "0 V"
max = "5 V"
[twin.verb.lower]
set = { state = "{to}" }
put = [{ table = "mem", key = "0x20", value = "count & 0x0F" }]
emit = { note = { code = 7 } }
later = [{ after = "5 ms", set = { state = "low" } }]
[twin.verb.rest]
set = { state = "low" }
[twin.reading.state]
value = "state"
[twin.reading.peek]
value = "mem[{at}] & 0xFF"
[[twin.rule]]
when = ["level > $count"]
set = { flag = false }
emit = { note = "count" }
"#;

/// `BASE` with each `(from, to)` replaced; each `from` stands in it once.
fn edit(edits: &[(&str, &str)]) -> String {
    let mut text = BASE.to_owned();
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

/// The findings of a text read with `units`: kind and covered text, in order. Each is an
/// error without data, of the layer the table of kinds gives it, and a finding leaves no
/// type.
fn found_with(text: &str, units: &UnitTable) -> Vec<(&'static str, String)> {
    let decoded = decode_type(&tree_of("case", text), units);
    assert_eq!(decoded.value.is_some(), decoded.diagnostics.is_empty());
    decoded
        .diagnostics
        .iter()
        .map(|diagnostic| {
            assert_eq!(diagnostic.severity, Severity::Error);
            let layer = NAMES
                .iter()
                .find(|(_, kind, _)| *kind == diagnostic.kind.0)
                .map(|(_, _, layer)| *layer);
            assert_eq!(Some(diagnostic.layer), layer, "{}", diagnostic.kind.0);
            (
                diagnostic.kind.0,
                covered(text, diagnostic.range).to_owned(),
            )
        })
        .collect()
}

fn found(text: &str) -> Vec<(&'static str, String)> {
    found_with(text, &UnitTable::product())
}

/// The case gives exactly these findings, in this order.
fn check(edits: &[(&str, &str)], expected: &[(&str, &str)]) {
    let text = edit(edits);
    let expected: Vec<(&str, String)> = expected
        .iter()
        .map(|(kind, text)| (*kind, (*text).to_owned()))
        .collect();
    assert_eq!(found(&text), expected, "\n{text}");
}

fn decoded(text: &str, units: &UnitTable) -> DeviceType {
    let decoded = decode_type(&tree_of("case", text), units);
    match decoded.value {
        Some(value) if decoded.diagnostics.is_empty() => value,
        _ => panic!("does not decode: {:?}\n{text}", decoded.diagnostics),
    }
}

fn words(texts: &[&str]) -> Vec<hbs_schema::Name> {
    texts.iter().map(|text| name(text)).collect()
}

/// The file decodes to what it declares: the root's texts, the positions with their default,
/// the unit declaration, the members of the root and of the group in their order, every key
/// of a verb, a parameter, a reading, a field, an output and a stream, and the twin's forms.
#[test]
fn a_file_with_every_key_decodes_to_what_it_declares() {
    let kind = decoded(BASE, &UnitTable::product());
    assert_eq!(kind.title.as_deref(), Some("Box"));
    assert_eq!(kind.help.as_deref(), Some("A box."));
    let SafeDecl::ByRole { positions, default } = &kind.safe else {
        panic!("{:?}", kind.safe);
    };
    assert_eq!(default.as_ref(), Some(&name("keep")));
    let reached: Vec<(&str, Option<&str>)> = positions
        .iter()
        .map(|position| {
            (
                position.word.as_str(),
                position.reach.as_ref().map(|state| state.verb.as_str()),
            )
        })
        .collect();
    assert_eq!(reached, [("low", Some("rest")), ("keep", None)]);
    assert_eq!(
        kind.units,
        [UnitDecl {
            symbol: "tick".to_owned(),
            dimension: "acme.time".to_owned(),
            factor: decimal(1, 0),
        }]
    );
    assert_eq!(kind.groups, words(&["extra"]));
    let verbs: Vec<(&str, Option<&str>)> = kind
        .verbs
        .iter()
        .map(|verb| (verb.name.as_str(), verb.group.as_ref().map(|g| g.as_str())))
        .collect();
    assert_eq!(
        verbs,
        [
            ("lower", None),
            ("wait", None),
            ("ask", None),
            ("rest", None),
            ("raise", Some("extra"))
        ]
    );
    let lower = &kind.verbs[0];
    assert_eq!(
        lower.effect,
        EffectDecl::BySafeSide {
            toward_safe: EffectClass::DeEnergize,
            otherwise: EffectClass::Setpoint
        }
    );
    assert_eq!(lower.confirmed_by, Some(name("state")));
    assert_eq!(lower.timing, Some(Timing::Immediate));
    assert_eq!(lower.typical, Some(Nanos(5_000_000)));
    assert_eq!(
        (lower.title.as_deref(), lower.help.as_deref()),
        (Some("Lower"), Some("Lowers it."))
    );
    let to = &lower.params[0];
    assert_eq!(to.value_type, ValueType::Enum(words(&["low", "high"])));
    assert_eq!(to.default, Some(Value::Word(name("low"))));
    assert!(to.primary && !to.required);
    assert_eq!(to.help.as_deref(), Some("Where."));
    let wait = &kind.verbs[1];
    assert_eq!(wait.timing, Some(Timing::Blocks { by: name("time") }));
    let time = &wait.params[0];
    assert!(time.required);
    let (low, high) = time.range.clone().unwrap_or_else(|| panic!("no range"));
    let text = |value: Value| match value {
        Value::Quantity(quantity) => quantity.to_string(),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        (text(low), text(high)),
        ("1 ms".to_owned(), "2 s".to_owned())
    );
    let count = &wait.params[1];
    assert_eq!(count.default, Some(Value::Int(16)));
    assert_eq!(count.limit, Some(name("level")));
    assert_eq!(kind.verbs[2].outputs[0].value_type, ValueType::Bytes);
    let readings: Vec<(&str, ReadingClass)> = kind
        .readings
        .iter()
        .map(|reading| (reading.name.as_str(), reading.class))
        .collect();
    assert_eq!(
        readings,
        [
            ("state", ReadingClass::Level),
            ("peek", ReadingClass::Level),
            ("note", ReadingClass::Event),
            ("digit", ReadingClass::Event)
        ]
    );
    assert_eq!(kind.readings[0].fields[0].not_known, words(&["unknown"]));
    assert_eq!(kind.readings[1].fields[0].value_type, ValueType::Int);
    assert_eq!(
        kind.readings[1].params[0].default,
        Some(Value::Address(0x20))
    );
    let note = &kind.readings[2];
    assert_eq!(note.default_field, Some(name("code")));
    assert_eq!(note.poll_period, None);
    assert_eq!(note.params[0].filter, Some(name("code")));
    assert!(!note.params[0].required);
    let digit = &kind.readings[3];
    assert_eq!(
        digit.derived,
        Some(Derived {
            from: name("note"),
            extract: name("number")
        })
    );
    assert!(digit.fields.is_empty());
    let streams: Vec<(&str, Option<&str>, Option<&str>)> = kind
        .streams
        .iter()
        .map(|stream| {
            (
                stream.name.as_str(),
                stream.group.as_ref().map(|g| g.as_str()),
                stream.records.as_ref().map(|r| r.as_str()),
            )
        })
        .collect();
    assert_eq!(
        streams,
        [("log", None, Some("note")), ("trace", Some("extra"), None)]
    );

    let twin = twin_of(&kind);
    let starts: Vec<&Value> = twin.state.iter().map(|var| &var.initial).collect();
    assert_eq!(
        starts,
        [
            &Value::Word(name("high")),
            &Value::Int(3),
            &Value::Bool(true),
            &Value::Int(15)
        ]
    );
    assert_eq!(twin.groups, words(&["extra"]));
    assert_eq!(twin.streams, words(&["log"]));
    assert_eq!(
        (twin.tables[0].key.clone(), twin.tables[0].value.clone()),
        (ValueType::Address, ValueType::Int)
    );
    assert!(twin.rating[0].min.is_some());
    let var = |text: &str| TwinExpr::Var(name(text));
    let lower = &twin.verbs[0];
    assert_eq!(lower.set, [(name("state"), TwinExpr::Param(name("to")))]);
    assert_eq!(lower.put[0].key, TwinExpr::Literal(Value::Int(32)));
    assert_eq!(
        lower.put[0].value,
        TwinExpr::Masked {
            value: Box::new(var("count")),
            mask: Box::new(TwinExpr::Literal(Value::Int(15)))
        }
    );
    assert_eq!(
        lower.emit[0].fields,
        [(name("code"), TwinExpr::Literal(Value::Int(7)))]
    );
    assert_eq!(
        lower.later[0].set,
        [(name("state"), TwinExpr::Literal(Value::Word(name("low"))))]
    );
    assert_eq!(
        twin.readings[1].values[0].1,
        TwinExpr::Masked {
            value: Box::new(TwinExpr::Lookup {
                table: name("mem"),
                key: Box::new(TwinExpr::Param(name("at")))
            }),
            mask: Box::new(TwinExpr::Literal(Value::Int(0xFF)))
        }
    );
    let rule = &twin.rules[0];
    assert_eq!(rule.when.len(), 1);
    // The rule's `emit` string is the expression of the default field `code`.
    assert_eq!(rule.emit[0].fields, [(name("code"), var("count"))]);
    assert_eq!(
        rule.set,
        [(name("flag"), TwinExpr::Literal(Value::Bool(false)))]
    );
}

/// The root (16.5): a `per_channel` that is not a boolean, a `title` that is not a string, a
/// `safe` or `twin` string other than `"none"`.
#[test]
fn the_root_takes_its_forms_only() {
    check(
        &[("per_channel = false", "per_channel = \"no\"")],
        &[("value-type", "\"no\"")],
    );
    check(&[("title = \"Box\"", "title = 1")], &[("value-type", "1")]);
    let none = "type = \"acme.box@1\"\nper_channel = false\nsafe = \"off\"\ntwin = \"nope\"\n";
    assert_eq!(
        found(none),
        [
            ("value-type", "\"off\"".to_owned()),
            ("value-type", "\"nope\"".to_owned())
        ]
    );
}

/// The safe positions (16.5, 16.10): the default is a position's word; the keys of the fixed
/// form beside `position` conflict; a position with a verb needs its confirm; `position` that
/// is empty or absent.
#[test]
fn the_safe_positions_take_their_keys_and_words() {
    check(
        &[("default = \"keep\"", "default = \"hold\"")],
        &[("safe-word-unknown", "\"hold\"")],
    );
    check(
        &[(
            "default = \"keep\"\n",
            "default = \"keep\"\nverb = \"lower\"\n",
        )],
        &[("key-conflict", "verb")],
    );
    check(
        &[("confirm = \"state == low\"\n", "")],
        &[("key-missing", "[safe.position.low]")],
    );
    let empty = "type = \"acme.box@1\"\nper_channel = false\n[safe]\nposition = {}\n[twin]\n";
    assert_eq!(found(empty), [("value-type", "{}".to_owned())]);
    let absent = "type = \"acme.box@1\"\nper_channel = false\n[safe]\ndefault = \"x\"\n[twin]\n";
    assert_eq!(found(absent), [("key-missing", "[safe]".to_owned())]);
}

/// A verb (16.5, 16.10, 16.11): an effect by side in a type without a safe state, an effect
/// table without one side, `confirmed_by` of an event, a timing word, `timed_by` that `blocks`
/// needs, that `immediate` does not take, that names no duration parameter, a zero typical
/// latency, an output without its value key.
#[test]
fn a_verb_takes_its_keys_and_references() {
    check(
        &[(
            "[safe]\ndefault = \"keep\"\n[safe.position.low]\nverb = \"rest\"\nconfirm = \"state == low\"\n[safe.position.keep]\n",
            "safe = \"none\"\n",
        )],
        &[(
            "effect-side-unknown",
            "{ toward_safe = \"de_energize\", otherwise = \"setpoint\" }",
        )],
    );
    check(
        &[(
            "{ toward_safe = \"de_energize\", otherwise = \"setpoint\" }",
            "{ toward_safe = \"de_energize\" }",
        )],
        &[("key-missing", "{ toward_safe = \"de_energize\" }")],
    );
    check(
        &[("confirmed_by = \"state\"", "confirmed_by = \"note\"")],
        &[("member-unknown", "\"note\"")],
    );
    check(
        &[("timing = \"immediate\"", "timing = \"now\"")],
        &[("value-type", "\"now\"")],
    );
    check(
        &[("timed_by = \"time\"\n", "")],
        &[("key-missing", "[verb.wait]")],
    );
    check(
        &[(
            "timing = \"immediate\"\n",
            "timing = \"immediate\"\ntimed_by = \"to\"\n",
        )],
        &[("key-unknown", "timed_by")],
    );
    check(
        &[("timed_by = \"time\"", "timed_by = \"count\"")],
        &[("param-unknown", "\"count\"")],
    );
    check(
        &[("typical = \"5 ms\"", "typical = \"0 s\"")],
        &[("value-type", "\"0 s\"")],
    );
    check(
        &[(
            "[verb.ask.output.answer]\ntype = \"bytes\"",
            "[verb.ask.output.answer]\nlimit = \"level\"",
        )],
        &[("key-missing", "[verb.ask.output.answer]")],
    );
}

/// A parameter (16.5, 16.11): a default of another type, a `primary` that is not a boolean, a
/// primary beside a parameter of its value type and two primaries, `range` not of its form, in
/// the wrong order, of a type without order; `filter` on a verb, on a level, naming no field,
/// on a derived event.
#[test]
fn a_parameter_takes_its_keys_and_forms() {
    check(
        &[("default = \"0x10\"", "default = \"ten\"")],
        &[("value-type", "\"ten\"")],
    );
    check(
        &[("primary = true", "primary = \"yes\"")],
        &[("value-type", "\"yes\"")],
    );
    check(
        &[(
            "help = \"Where.\"\n",
            "help = \"Where.\"\n[verb.lower.param.also]\ntype = \"(low|high)\"\n",
        )],
        &[("primary-conflict", "true")],
    );
    check(
        &[
            (
                "range = \"1 ms .. 2 s\"\n",
                "range = \"1 ms .. 2 s\"\nprimary = true\n",
            ),
            (
                "limit = \"level\"\n[verb.ask]",
                "limit = \"level\"\nprimary = true\n[verb.ask]",
            ),
        ],
        &[("primary-conflict", "true")],
    );
    check(
        &[("range = \"1 ms .. 2 s\"", "range = \"1 ms to 2 s\"")],
        &[("range-invalid", "\"1 ms to 2 s\"")],
    );
    check(
        &[("range = \"1 ms .. 2 s\"", "range = \"2 s .. 1 ms\"")],
        &[("range-order", "\"2 s .. 1 ms\"")],
    );
    check(
        &[(
            "default = \"low\"\n",
            "default = \"low\"\nrange = \"low .. high\"\n",
        )],
        &[("value-type", "\"low .. high\"")],
    );
    check(
        &[(
            "limit = \"level\"\n[verb.ask]",
            "filter = \"x\"\n[verb.ask]",
        )],
        &[("key-unknown", "filter")],
    );
    check(
        &[("default = \"0x20\"", "filter = \"at\"")],
        &[("key-unknown", "filter")],
    );
    check(
        &[("filter = \"code\"", "filter = \"kode\"")],
        &[("field-unknown", "\"kode\"")],
    );
    check(
        &[(
            "[reading.digit.param.pattern]\ntype = \"text\"",
            "[reading.digit.param.pattern]\ntype = \"text\"\nfilter = \"text\"",
        )],
        &[("field-unknown", "\"text\"")],
    );
}

/// A reading (16.5, 16.10, 16.11): a level's key on an event, an event's key on a level, the
/// default field an event of several fields needs and one that names no field, the value keys
/// of a derived event, `from` without `extract`, `from` of a level, an unknown extractor,
/// `not_known` without `values` and with a word not of them, a `type` that is a quantity or an
/// enumeration.
#[test]
fn a_reading_takes_its_keys_and_references() {
    check(
        &[(
            "class = \"event\"\norigin = \"measured\"\ndefault_field",
            "class = \"event\"\norigin = \"measured\"\npoll_period = \"1 s\"\ndefault_field",
        )],
        &[("key-unknown", "poll_period")],
    );
    check(
        &[(
            "poll_period = \"1 s\"\n",
            "poll_period = \"1 s\"\ndefault_field = \"peek\"\n",
        )],
        &[("key-unknown", "default_field")],
    );
    check(
        &[("default_field = \"code\"\n", "")],
        &[("key-missing", "[reading.note]")],
    );
    check(
        &[("default_field = \"code\"", "default_field = \"body\"")],
        &[("field-unknown", "\"body\"")],
    );
    check(
        &[(
            "extract = \"number\"\n",
            "extract = \"number\"\nunit = \"V\"\n",
        )],
        &[("key-conflict", "unit")],
    );
    check(
        &[("extract = \"number\"\n", "")],
        &[("key-missing", "[reading.digit]")],
    );
    check(
        &[("from = \"note\"", "from = \"state\"")],
        &[("member-unknown", "\"state\"")],
    );
    check(
        &[("extract = \"number\"", "extract = \"digits\"")],
        &[("extract-unknown", "\"digits\"")],
    );
    check(
        &[(
            "poll_period = \"1 s\"\n",
            "poll_period = \"1 s\"\nnot_known = [\"x\"]\n",
        )],
        &[("key-unknown", "not_known")],
    );
    check(
        &[("not_known = [\"unknown\"]", "not_known = [\"maybe\"]")],
        &[("word-unknown", "\"maybe\"")],
    );
    check(
        &[(
            "[reading.note.field.text]\ntype = \"text\"",
            "[reading.note.field.text]\ntype = \"voltage\"",
        )],
        &[("value-type", "\"voltage\"")],
    );
    check(
        &[("type = \"int\"\norigin", "type = \"(a|b)\"\norigin")],
        &[("value-type", "\"(a|b)\"")],
    );
}

/// A field and a stream (16.5, 16.10): two value keys in a field, a stream that records a
/// level, a key a stream does not take; a group's key it does not take; a group member that
/// another member's name has (one name space, 16.1).
#[test]
fn fields_streams_and_groups_take_their_keys() {
    check(
        &[(
            "[reading.note.field.code]\ntype = \"int\"",
            "[reading.note.field.code]\ntype = \"int\"\nunit = \"V\"",
        )],
        &[("key-conflict", "unit")],
    );
    check(
        &[("records = \"note\"", "records = \"state\"")],
        &[("member-unknown", "\"state\"")],
    );
    check(
        &[("title = \"Log\"", "title = \"Log\"\nkind = \"x\"")],
        &[("key-unknown", "kind")],
    );
    check(
        &[("title = \"Extra\"", "title = \"Extra\"\ncolor = \"red\"")],
        &[("key-unknown", "color")],
    );
    check(
        &[("[group.extra.verb.raise]", "[group.extra.verb.state]")],
        &[("member-duplicate", "state")],
    );
}

/// A unit declaration (16.7): a key it does not take, a factor that is no decimal. What the
/// declaration says is `with_units`'s.
#[test]
fn a_unit_declaration_takes_two_strings() {
    check(
        &[("factor = \"1\"", "factor = \"1\"\nscale = \"2\"")],
        &[("key-unknown", "scale")],
    );
    check(
        &[("factor = \"1\"", "factor = \"one\"")],
        &[("value-type", "\"one\"")],
    );
}

/// The twin (16.5, 16.6, 16.10): a table without its value type, a group or a stream the type
/// does not have and one twice, a rating of no limit kind and without `max`, a `put` to no
/// table, an `emit` of a level and of no field, a later block without `after`, a lookup in no
/// table, `$` of no variable, a rule without effects, a parameter in a rule, a condition that
/// is a source alone or a value of the profile.
#[test]
fn the_twin_takes_its_keys_and_references() {
    check(
        &[("value = \"int\"\n", "")],
        &[("key-missing", "[twin.table.mem]")],
    );
    check(
        &[("groups = [\"extra\"]", "groups = [\"more\"]")],
        &[("twin-name-unknown", "\"more\"")],
    );
    check(
        &[("streams = [\"log\"]", "streams = [\"log\", \"log\"]")],
        &[("member-duplicate", "\"log\"")],
    );
    check(
        &[("[twin.rating.level]", "[twin.rating.volts]")],
        &[("limit-kind-undeclared", "volts")],
    );
    check(
        &[("max = \"5 V\"\n", "")],
        &[("key-missing", "[twin.rating.level]")],
    );
    check(
        &[("table = \"mem\"", "table = \"rom\"")],
        &[("twin-name-unknown", "\"rom\"")],
    );
    check(
        &[(
            "emit = { note = { code = 7 } }",
            "emit = { state = { code = 7 } }",
        )],
        &[("twin-name-unknown", "state")],
    );
    check(
        &[(
            "emit = { note = { code = 7 } }",
            "emit = { note = { kode = 7 } }",
        )],
        &[("twin-name-unknown", "kode")],
    );
    check(
        &[("{ after = \"5 ms\", set", "{ set")],
        &[("key-missing", "{ set = { state = \"low\" } }")],
    );
    check(
        &[("mem[{at}] & 0xFF", "rom[{at}] & 0xFF")],
        &[("twin-name-unknown", "\"rom[{at}] & 0xFF\"")],
    );
    check(
        &[("level > $count", "level > $limit")],
        &[("twin-name-unknown", "\"level > $limit\"")],
    );
    check(
        &[("set = { flag = false }\nemit = { note = \"count\" }\n", "")],
        &[("key-missing", "[[twin.rule]]")],
    );
    check(
        &[("set = { flag = false }", "set = { flag = \"{x}\" }")],
        &[("twin-name-unknown", "\"{x}\"")],
    );
    check(&[("level > $count", "flag")], &[("value-type", "\"flag\"")]);
    check(
        &[("level > $count", "level > $dut.max")],
        &[("value-type", "\"level > $dut.max\"")],
    );
}

/// 16.9: a twin without the entry of a reading the safe state confirms with is incomplete; the
/// finding is on the `twin` key.
#[test]
fn a_twin_without_an_entry_safing_needs_is_incomplete() {
    check(
        &[("[twin.reading.state]\nvalue = \"state\"\n", "")],
        &[("twin-incomplete", "twin")],
    );
    check(&[("set = { state = \"{to}\" }\nput", "set = {}\nput")], &[]);
}

/// A fan with a fixed safe state `stop` and the state pair `run`.
const FAN: &str = r#"type = "acme.fan@1"
per_channel = false
safe = { verb = "stop", confirm = "state == off" }

[verb.start]
effect = "energize"
pair = "run"
[verb.kick]
effect = "stimulate"
[verb.stop]
effect = "de_energize"
pair = "run"

[reading.state]
class = "level"
values = ["on", "off"]
origin = "measured"
poll_period = "1 s"

[twin]
state = { state = "off" }
[twin.verb.stop]
set = { state = "off" }
[twin.reading.state]
value = "state"
"#;

fn fan(edits: &[(&str, &str)]) -> String {
    let mut text = FAN.to_owned();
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

/// 16.3: a pair holds two verbs or more and the safe verb; a type whose safe state cannot end
/// a holding has none. The finding is on the pair's first `pair` value.
#[test]
fn a_state_pair_holds_two_verbs_and_the_safe_verb() {
    assert_eq!(found(&fan(&[])), []);
    let one = fan(&[(
        "effect = \"de_energize\"\npair = \"run\"",
        "effect = \"de_energize\"",
    )]);
    assert_eq!(found(&one), [("pair-incomplete", "\"run\"".to_owned())]);
    let without_safe = fan(&[
        (
            "effect = \"de_energize\"\npair = \"run\"",
            "effect = \"de_energize\"",
        ),
        (
            "effect = \"stimulate\"",
            "effect = \"stimulate\"\npair = \"run\"",
        ),
    ]);
    assert_eq!(
        found(&without_safe),
        [("pair-incomplete", "\"run\"".to_owned())]
    );
    let none = fan(&[(
        "safe = { verb = \"stop\", confirm = \"state == off\" }",
        "safe = \"none\"",
    )]);
    assert_eq!(found(&none), [("pair-incomplete", "\"run\"".to_owned())]);
    // A position that sends nothing: no pair can end there.
    let nothing = edit(&[
        (
            "effect = \"stimulate\"\ntiming",
            "effect = \"stimulate\"\npair = \"p\"\ntiming",
        ),
        (
            "effect = \"energize\"",
            "effect = \"energize\"\npair = \"p\"",
        ),
    ]);
    assert_eq!(found(&nothing), [("pair-incomplete", "\"p\"".to_owned())]);
}

/// 16.7: a type file writes the product's units and its own; a unit of the table that another
/// file declared is `unit-foreign`, on a field's `unit` and on a quantity.
#[test]
fn a_unit_another_file_declared_is_foreign() {
    let meter = "type = \"acme.meter@1\"\nper_channel = false\nsafe = \"none\"\n[reading.speed]\nclass = \"level\"\nunit = \"rpm\"\norigin = \"measured\"\npoll_period = \"1 s\"\n[twin]\nstate = { top = \"5 rpm\" }\n";
    let other: TypeName = type_name("other");
    let declared = [UnitDecl {
        symbol: "rpm".to_owned(),
        dimension: "other.speed".to_owned(),
        factor: decimal(1, 0),
    }];
    let (units, problems) = UnitTable::product().with_units(&[(&other, &declared[..])]);
    assert!(problems.is_empty());
    assert_eq!(
        found_with(meter, &units),
        [
            ("unit-foreign", "\"rpm\"".to_owned()),
            ("unit-foreign", "\"5 rpm\"".to_owned())
        ]
    );
    let own = meter.replace(
        "safe = \"none\"\n",
        "safe = \"none\"\n[unit.rpm]\ndimension = \"other.speed\"\nfactor = \"1\"\n",
    );
    assert_eq!(found_with(&own, &units), []);
    assert_eq!(
        found(meter),
        [
            ("unit-unknown", "\"rpm\"".to_owned()),
            ("unit-unknown", "\"5 rpm\"".to_owned())
        ]
    );
}

/// 16.6: the literals of the `.hbt` value forms (a text, bytes) and the typed defaults of a
/// text, a path, a boolean and an address, and a TOML boolean where a boolean is declared.
/// Their strings hold quotes, so the tree is declared by hand.
#[test]
fn the_literals_read_the_hbt_value_forms_and_the_declared_type() {
    let text = "type = \"acme.port@1\"
per_channel = false
safe = \"none\"
[verb.load]
effect = \"stimulate\"
[verb.load.param.name]
type = \"text\"
default = '\"COM\"'
[verb.load.param.image]
type = \"image\"
default = \"'app.hex'\"
[verb.load.param.verify]
type = \"bool\"
default = true
[verb.load.param.at]
type = \"address\"
default = 255
[twin]
state = { tag = '\"hi\"', raw = 'hex\"DE AD\"' }
";
    let tree = TreeBuilder::new("literals", text)
        .pair("type", TreeItem::text("acme.port@1"))
        .pair("per_channel", TreeItem::boolean(false))
        .pair("safe", TreeItem::text("none"))
        .header(&["verb", "load"])
        .pair("effect", TreeItem::text("stimulate"))
        .header(&["verb", "load", "param", "name"])
        .pair("type", TreeItem::text("text"))
        .pair("default", TreeItem::text_as("'\"COM\"'", "\"COM\""))
        .header(&["verb", "load", "param", "image"])
        .pair("type", TreeItem::text("image"))
        .pair("default", TreeItem::text("'app.hex'"))
        .header(&["verb", "load", "param", "verify"])
        .pair("type", TreeItem::text("bool"))
        .pair("default", TreeItem::boolean(true))
        .header(&["verb", "load", "param", "at"])
        .pair("type", TreeItem::text("address"))
        .pair("default", TreeItem::integer(255))
        .header(&["twin"])
        .pair(
            "state",
            TreeItem::inline(vec![
                ("tag", TreeItem::text_as("'\"hi\"'", "\"hi\"")),
                ("raw", TreeItem::text_as("'hex\"DE AD\"'", "hex\"DE AD\"")),
            ]),
        )
        .finish();
    let decoded = decode_type(&tree, &UnitTable::product());
    assert_eq!(decoded.diagnostics, []);
    let kind = decoded.value.unwrap_or_else(|| panic!("no type"));
    let defaults: Vec<Option<Value>> = kind.verbs[0]
        .params
        .iter()
        .map(|param| param.default.clone())
        .collect();
    assert_eq!(
        defaults,
        [
            Some(Value::Text("COM".to_owned())),
            Some(Value::Path("app.hex".to_owned())),
            Some(Value::Bool(true)),
            Some(Value::Address(255))
        ]
    );
    let starts: Vec<&Value> = twin_of(&kind)
        .state
        .iter()
        .map(|var| &var.initial)
        .collect();
    assert_eq!(
        starts,
        [
            &Value::Text("hi".to_owned()),
            &Value::Bytes(vec![0xDE, 0xAD])
        ]
    );
}

/// 16.6, "열거 필드의 낱말" on a twin reading: the `value` of a reading and a field of `fields`
/// that declare an enumeration read a word of it before a variable of the same name; the same
/// text for a field without an enumeration, and in a `set`, is the variable.
#[test]
fn a_twin_reading_reads_a_word_of_its_enumeration_before_a_variable() {
    let text = r#"type = "acme.cell@1"
per_channel = false
safe = "none"
[verb.flip]
effect = "setpoint"
[reading.mode]
class = "level"
values = ["auto", "manual"]
origin = "measured"
poll_period = "100 ms"
[reading.count]
class = "level"
type = "int"
origin = "measured"
poll_period = "100 ms"
[reading.pair]
class = "level"
origin = "measured"
poll_period = "100 ms"
[reading.pair.field.mode]
values = ["auto", "manual"]
[reading.pair.field.count]
type = "int"
[twin]
state = { auto = "manual", manual = "auto" }
[twin.verb.flip]
set = { auto = "manual" }
[twin.reading.mode]
value = "auto"
[twin.reading.count]
value = "auto"
[twin.reading.pair]
fields = { mode = "manual", count = "manual" }
"#;
    let kind = decoded(text, &UnitTable::product());
    let twin = twin_of(&kind);
    let word = |text: &str| TwinExpr::Literal(Value::Word(name(text)));
    let values: Vec<&[(hbs_schema::Name, TwinExpr)]> = twin
        .readings
        .iter()
        .map(|reading| reading.values.as_slice())
        .collect();
    assert_eq!(
        values,
        [
            &[(name("mode"), word("auto"))][..],
            &[(name("count"), TwinExpr::Var(name("auto")))][..],
            &[
                (name("mode"), word("manual")),
                (name("count"), TwinExpr::Var(name("manual")))
            ][..],
        ]
    );
    assert_eq!(
        twin.verbs[0].set,
        [(name("auto"), TwinExpr::Var(name("manual")))]
    );
}

/// 16.6, rule 4 and rule 5 together: a text of an `emit` field is a word of the field's
/// enumeration before it is a variable of the same name (`hbs_catalog.md` 24); a text that is
/// no word of it and names a variable is that variable.
#[test]
fn an_emit_field_reads_a_word_of_its_enumeration_before_a_variable() {
    let text = r#"type = "acme.cell@1"
per_channel = false
safe = "none"
[reading.trip]
class = "event"
origin = "measured"
[reading.trip.field.cause]
values = ["ocp", "ovp"]
[twin]
state = { ocp = "5 A", ovp = "ovp" }
[[twin.rule]]
when = ["ocp > 1 A"]
emit = { trip = { cause = "ocp" } }
[[twin.rule]]
when = ["ocp > 2 A"]
emit = { trip = "ovp" }
"#;
    let kind = decoded(text, &UnitTable::product());
    let rules = &twin_of(&kind).rules;
    assert_eq!(
        rules[0].emit[0].fields,
        [(name("cause"), TwinExpr::Literal(Value::Word(name("ocp"))))]
    );
    assert_eq!(
        rules[1].emit[0].fields,
        [(name("cause"), TwinExpr::Literal(Value::Word(name("ovp"))))]
    );
    let other = text.replace(
        "values = [\"ocp\", \"ovp\"]",
        "values = [\"high\", \"low\"]",
    );
    let kind = decoded(&other, &UnitTable::product());
    assert_eq!(
        twin_of(&kind).rules[0].emit[0].fields,
        [(name("cause"), TwinExpr::Var(name("ocp")))]
    );
}
