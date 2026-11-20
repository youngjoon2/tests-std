//! One case or more for every kind of section 5.2: the std file with a few lines changed, a
//! tree built over it by hand, and the findings written by hand with their kinds, layers,
//! ranges and order. A file with a finding gives no type.

use hbs_catalog::CatalogKind::{
    ConditionInvalid, DimensionMismatch, EffectUnknown, FreshUnknown, KeyConflict, KeyMissing,
    KeyUnknown, LimitKindUndeclared, MemberDuplicate, MemberUnknown, NameInvalid, NotSupportedYet,
    OperandNotAllowed, OriginUnknown, SchemaUnknown, TwinNameUnknown, TypeIdInvalid, UnitMissing,
    UnitUnknown, ValueType,
};
use hbs_schema::fixtures::TreeItem;

use crate::cases::{assert_found, blank, found, header, inline, pair, supply, text, texts};

pub const TYPE: &str = "type = \"supply@1\"";
pub const PER_CHANNEL: &str = "per_channel = true";
pub const SAFE: &str = "safe = { verb = \"off\", confirm = \"output == off\" }";
pub const LIMIT_KINDS: &str = "limit_kinds = [\"voltage\", \"current\"]";
pub const OUTPUT_VALUES: &str = "values = [\"on\", \"off\", \"tripped\", \"unknown\"]";
pub const STATE: &str = "state = { voltage = \"0 V\", limit = \"0 A\", output = \"off\" }";
pub const INPUT: &str = "input = { current = \"0 A\" }";
pub const WHEN_ON: &str = "when = [\"output == on\"]";
pub const SETPOINT_FIELDS: &str = "fields = { voltage = \"voltage\", limit = \"limit\" }";
pub const POLL: &str = "poll_period = \"100 ms\"";

#[test]
fn a_key_no_table_takes_is_key_unknown_on_the_key() {
    let case = supply()
        .insert_after("", LIMIT_KINDS, vec![text("rating", "30 V")])
        .insert_after(
            "[reading.setpoint.field.voltage]",
            "limit = \"voltage\"",
            vec![text("max", "30 V")],
        )
        .insert_after(
            "[twin.reading.output]",
            "value = \"output\"",
            vec![text("help", "x")],
        )
        .build("key_unknown");
    assert_found(
        &case,
        &[
            found(KeyUnknown, case.token("", "rating = \"30 V\"", "rating")),
            found(
                KeyUnknown,
                case.token("[reading.setpoint.field.voltage]", "max = \"30 V\"", "max"),
            ),
            found(
                KeyUnknown,
                case.token("[twin.reading.output]", "help = \"x\"", "help"),
            ),
        ],
    );
}

/// The range of a missing key is the table it is missing from: an inline table from `{` to
/// `}`, a header table its header.
#[test]
fn a_required_key_that_is_absent_is_key_missing_on_its_table() {
    let case = supply()
        .replace("", SAFE, vec![inline("safe", &[("verb", "off")])])
        .remove("[verb.set]", "effect = \"setpoint\"")
        .remove("[verb.set.param.limit]", "type = \"current\"")
        .remove("[reading.setpoint.field.limit]", "unit = \"A\"")
        .remove("[twin.verb.on]", "set = { output = \"on\" }")
        .build("key_missing");
    assert_found(
        &case,
        &[
            found(
                KeyMissing,
                case.token("", "safe = { verb = \"off\" }", "{ verb = \"off\" }"),
            ),
            found(KeyMissing, case.line("[verb.set]", "[verb.set]")),
            found(
                KeyMissing,
                case.line("[verb.set.param.limit]", "[verb.set.param.limit]"),
            ),
            found(
                KeyMissing,
                case.line(
                    "[reading.setpoint.field.limit]",
                    "[reading.setpoint.field.limit]",
                ),
            ),
            found(KeyMissing, case.line("[twin.verb.on]", "[twin.verb.on]")),
        ],
    );
}

/// The root: `type`, `per_channel`, `safe` and `twin` are required; the range is the whole
/// file.
#[test]
fn the_required_keys_of_the_root_are_key_missing_on_the_whole_file() {
    let case = supply()
        .remove("", TYPE)
        .remove("", PER_CHANNEL)
        .remove("", SAFE)
        .cut_from("[twin]", "[twin]")
        .build("root_missing");
    let decoded = case.decode();
    let expected = vec![found(KeyMissing, case.whole()); 4];
    assert_found(&case, &expected);
    let messages: Vec<&str> = decoded
        .diagnostics
        .iter()
        .map(|d| d.message.as_str())
        .collect();
    for (message, key) in messages.iter().zip(["type", "per_channel", "safe", "twin"]) {
        assert!(message.contains(&format!("`{key}`")), "{message}");
    }
}

/// `unit`, `values`, `field`: none is `key-missing` on the reading table.
#[test]
fn a_reading_without_unit_values_or_field_is_key_missing() {
    let case = supply()
        .remove("[reading.voltage]", "unit = \"V\"")
        .build("no_values");
    assert_found(
        &case,
        &[found(
            KeyMissing,
            case.line("[reading.voltage]", "[reading.voltage]"),
        )],
    );
}

/// `when` and `otherwise` come together: one alone is `key-missing` of the other.
#[test]
fn when_without_otherwise_is_key_missing_of_otherwise() {
    let case = supply()
        .remove("[twin.reading.current]", "otherwise = \"0 A\"")
        .build("no_otherwise");
    let decoded = case.decode();
    assert_found(
        &case,
        &[found(
            KeyMissing,
            case.line("[twin.reading.current]", "[twin.reading.current]"),
        )],
    );
    assert!(decoded.diagnostics[0].message.contains("`otherwise`"));
}

#[test]
fn keys_that_exclude_each_other_are_key_conflict_on_the_later_key() {
    let case = supply()
        .insert_after(
            "[reading.voltage]",
            "unit = \"V\"",
            vec![texts("values", &["on"])],
        )
        .insert_before(
            "[twin.reading.setpoint]",
            SETPOINT_FIELDS,
            vec![texts("when", &["output == on"])],
        )
        .insert_after(
            "[twin.reading.setpoint]",
            SETPOINT_FIELDS,
            vec![text("otherwise", "0 V")],
        )
        .insert_after(
            "[twin.reading.output]",
            "value = \"output\"",
            vec![inline("fields", &[("output", "output")])],
        )
        .build("key_conflict");
    assert_found(
        &case,
        &[
            found(
                KeyConflict,
                case.token("[reading.voltage]", "values = [\"on\"]", "values"),
            ),
            // `otherwise` is one value, so `when` and `otherwise` go with `value` only.
            found(
                KeyConflict,
                case.token("[twin.reading.setpoint]", WHEN_ON, "when"),
            ),
            found(
                KeyConflict,
                case.token(
                    "[twin.reading.setpoint]",
                    "otherwise = \"0 V\"",
                    "otherwise",
                ),
            ),
            found(
                KeyConflict,
                case.token(
                    "[twin.reading.output]",
                    "fields = { output = \"output\" }",
                    "fields",
                ),
            ),
        ],
    );
}

/// The TOML kind, then the form of the string: an array item, a boolean for a string, a type
/// word, a class word, durations that are no number, zero or a part of a nanosecond, empty
/// `values` and `when`, a float for `schema`, a literal that is neither a name nor a quantity,
/// a string for a table.
#[test]
fn a_value_of_another_kind_or_form_is_value_type_on_the_value() {
    let case = supply()
        .insert_before(
            "",
            TYPE,
            vec![pair("schema", "1.0", TreeItem::other("1.0"))],
        )
        .replace(
            "",
            LIMIT_KINDS,
            vec![pair(
                "limit_kinds",
                "[\"voltage\", \"current\", 2]",
                TreeItem::array(vec![
                    TreeItem::text("voltage"),
                    TreeItem::text("current"),
                    TreeItem::integer(2),
                ]),
            )],
        )
        .replace(
            "[verb.set.param.voltage]",
            "type = \"voltage\"",
            vec![text("type", "volts")],
        )
        .replace(
            "[verb.on]",
            "effect = \"energize\"",
            vec![pair("effect", "true", TreeItem::boolean(true))],
        )
        .replace(
            "[reading.voltage]",
            "class = \"level\"",
            vec![text("class", "lvl")],
        )
        .replace("[reading.voltage]", POLL, vec![text("poll_period", "fast")])
        .replace("[reading.current]", POLL, vec![text("poll_period", "0 ms")])
        .replace(
            "[reading.setpoint]",
            POLL,
            vec![text("poll_period", "0.5 ns")],
        )
        .replace(
            "[reading.output]",
            OUTPUT_VALUES,
            vec![texts("values", &[])],
        )
        .replace(
            "[twin]",
            STATE,
            vec![inline(
                "state",
                &[("voltage", "0 V"), ("limit", "0 A"), ("output", "of-f")],
            )],
        )
        .replace("[twin]", INPUT, vec![text("input", "0 A")])
        .replace("[twin.reading.voltage]", WHEN_ON, vec![texts("when", &[])])
        .build("value_type");
    let state = "state = { voltage = \"0 V\", limit = \"0 A\", output = \"of-f\" }";
    assert_found(
        &case,
        &[
            found(ValueType, case.token("", "schema = 1.0", "1.0")),
            found(
                ValueType,
                case.token("", "limit_kinds = [\"voltage\", \"current\", 2]", "2"),
            ),
            found(
                ValueType,
                case.token("[verb.set.param.voltage]", "type = \"volts\"", "\"volts\""),
            ),
            found(ValueType, case.token("[verb.on]", "effect = true", "true")),
            found(
                ValueType,
                case.token("[reading.voltage]", "class = \"lvl\"", "\"lvl\""),
            ),
            found(
                ValueType,
                case.token("[reading.voltage]", "poll_period = \"fast\"", "\"fast\""),
            ),
            found(
                ValueType,
                case.token("[reading.current]", "poll_period = \"0 ms\"", "\"0 ms\""),
            ),
            found(
                ValueType,
                case.token(
                    "[reading.setpoint]",
                    "poll_period = \"0.5 ns\"",
                    "\"0.5 ns\"",
                ),
            ),
            found(
                ValueType,
                case.token("[reading.output]", "values = []", "[]"),
            ),
            found(ValueType, case.token("[twin]", state, "\"of-f\"")),
            found(
                ValueType,
                case.token("[twin]", "input = \"0 A\"", "\"0 A\""),
            ),
            found(
                ValueType,
                case.token("[twin.reading.voltage]", "when = []", "[]"),
            ),
        ],
    );
}

#[test]
fn a_format_version_other_than_one_is_schema_unknown() {
    let case = supply()
        .insert_before("", TYPE, vec![pair("schema", "2", TreeItem::integer(2))])
        .build("schema_unknown");
    assert_found(
        &case,
        &[found(SchemaUnknown, case.token("", "schema = 2", "2"))],
    );
}

/// The forms of the design outside the stage-1 subset: a `per_channel` that is not a
/// boolean, the type words of later contracts, an event, conditions the grammar answers with
/// `not-supported-yet`, and a capability group (its range is the key).
#[test]
fn a_form_outside_the_subset_is_not_supported_yet() {
    let case = supply()
        .replace(
            "",
            PER_CHANNEL,
            vec![pair("per_channel", "2", TreeItem::integer(2))],
        )
        .replace(
            "",
            SAFE,
            vec![inline("safe", &[("verb", "off"), ("confirm", "output")])],
        )
        .replace(
            "[verb.set.param.voltage]",
            "type = \"voltage\"",
            vec![text("type", "temperature")],
        )
        .replace(
            "[verb.set.param.limit]",
            "type = \"current\"",
            vec![text("type", "(fast|slow)")],
        )
        .replace(
            "[reading.current]",
            "class = \"level\"",
            vec![text("class", "event")],
        )
        .replace(
            "[twin.reading.voltage]",
            WHEN_ON,
            vec![texts("when", &["output == 0x30"])],
        )
        .append(vec![header(&["group", "protection"]), text("ovp", "31 V")])
        .build("not_supported_yet");
    assert_found(
        &case,
        &[
            found(NotSupportedYet, case.token("", "per_channel = 2", "2")),
            found(
                NotSupportedYet,
                case.token(
                    "",
                    "safe = { verb = \"off\", confirm = \"output\" }",
                    "\"output\"",
                ),
            ),
            found(
                NotSupportedYet,
                case.token(
                    "[verb.set.param.voltage]",
                    "type = \"temperature\"",
                    "\"temperature\"",
                ),
            ),
            found(
                NotSupportedYet,
                case.token(
                    "[verb.set.param.limit]",
                    "type = \"(fast|slow)\"",
                    "\"(fast|slow)\"",
                ),
            ),
            found(
                NotSupportedYet,
                case.token("[reading.current]", "class = \"event\"", "\"event\""),
            ),
            found(
                NotSupportedYet,
                case.token(
                    "[twin.reading.voltage]",
                    "when = [\"output == 0x30\"]",
                    "\"output == 0x30\"",
                ),
            ),
            found(
                NotSupportedYet,
                case.token("[group.protection]", "[group.protection]", "group"),
            ),
        ],
    );
}

#[test]
fn a_poll_period_that_is_no_duration_is_dimension_mismatch() {
    let case = supply()
        .replace(
            "[reading.voltage]",
            POLL,
            vec![text("poll_period", "100 V")],
        )
        .build("dimension_mismatch");
    assert_found(
        &case,
        &[found(
            DimensionMismatch,
            case.token("[reading.voltage]", "poll_period = \"100 V\"", "\"100 V\""),
        )],
    );
}

/// A condition of a type file reads a bare name; a reading of a role is not one.
#[test]
fn a_condition_on_a_role_reading_is_operand_not_allowed() {
    let case = supply()
        .replace(
            "",
            SAFE,
            vec![inline(
                "safe",
                &[("verb", "off"), ("confirm", "main.output == off")],
            )],
        )
        .replace(
            "[twin.reading.current]",
            WHEN_ON,
            vec![texts("when", &["main.output == on"])],
        )
        .build("operand_not_allowed");
    assert_found(
        &case,
        &[
            found(
                OperandNotAllowed,
                case.token(
                    "",
                    "safe = { verb = \"off\", confirm = \"main.output == off\" }",
                    "\"main.output == off\"",
                ),
            ),
            found(
                OperandNotAllowed,
                case.token(
                    "[twin.reading.current]",
                    "when = [\"main.output == on\"]",
                    "\"main.output == on\"",
                ),
            ),
        ],
    );
}

/// Every place that must hold a name: a string value, an array item, a key of a header, a
/// quoted key of an inline table, the inside of `{…}`. The name form comes before the
/// reference, so `safe.verb` is not also `member-unknown`.
#[test]
fn a_string_or_key_that_must_be_a_name_and_is_not_is_name_invalid() {
    let input = "input = { current = \"0 A\", \"in put\" = \"0 V\" }";
    let set = "set = { voltage = \"{voltage}\", limit = \"{1limit}\" }";
    let case = supply()
        .replace(
            "",
            SAFE,
            vec![inline(
                "safe",
                &[("verb", "o-ff"), ("confirm", "output == off")],
            )],
        )
        .replace(
            "[verb.set.param.voltage]",
            "limit = \"voltage\"",
            vec![text("limit", "volt age")],
        )
        .replace(
            "[verb.on]",
            "requires_fresh = [\"setpoint\"]",
            vec![texts("requires_fresh", &["set point"])],
        )
        .insert_after(
            "[verb.off]",
            "effect = \"de_energize\"",
            vec![
                header(&["verb", "off", "param", "2nd"]),
                text("type", "int"),
            ],
        )
        .replace(
            "[reading.output]",
            OUTPUT_VALUES,
            vec![texts("values", &["on", "off", "tripped", "un-known"])],
        )
        .replace(
            "[twin]",
            INPUT,
            vec![inline(
                "input",
                &[("current", "0 A"), ("\"in put\"", "0 V")],
            )],
        )
        .replace(
            "[twin.verb.set]",
            "set = { voltage = \"{voltage}\", limit = \"{limit}\" }",
            vec![inline(
                "set",
                &[("voltage", "{voltage}"), ("limit", "{1limit}")],
            )],
        )
        .build("name_invalid");
    assert_found(
        &case,
        &[
            found(
                NameInvalid,
                case.token(
                    "",
                    "safe = { verb = \"o-ff\", confirm = \"output == off\" }",
                    "\"o-ff\"",
                ),
            ),
            found(
                NameInvalid,
                case.token(
                    "[verb.set.param.voltage]",
                    "limit = \"volt age\"",
                    "\"volt age\"",
                ),
            ),
            found(
                NameInvalid,
                case.token(
                    "[verb.on]",
                    "requires_fresh = [\"set point\"]",
                    "\"set point\"",
                ),
            ),
            found(
                NameInvalid,
                case.token("[verb.off.param.2nd]", "[verb.off.param.2nd]", "2nd"),
            ),
            found(
                NameInvalid,
                case.token(
                    "[reading.output]",
                    "values = [\"on\", \"off\", \"tripped\", \"un-known\"]",
                    "\"un-known\"",
                ),
            ),
            found(NameInvalid, case.token("[twin]", input, "\"in put\"")),
            found(
                NameInvalid,
                case.token("[twin.verb.set]", set, "\"{1limit}\""),
            ),
        ],
    );
}

#[test]
fn a_type_that_is_not_name_at_major_is_type_id_invalid() {
    for written in ["supply", "supply@01", "supply@", "1supply@1"] {
        let line = format!("type = \"{written}\"");
        let case = supply()
            .replace("", TYPE, vec![text("type", written)])
            .build("type_id_invalid");
        assert_found(
            &case,
            &[found(
                TypeIdInvalid,
                case.token("", &line, &format!("\"{written}\"")),
            )],
        );
    }
}

/// The grammar's other answers: a line that is not a condition, a number the format refuses.
#[test]
fn a_string_outside_the_condition_grammar_is_condition_invalid() {
    let case = supply()
        .replace(
            "",
            SAFE,
            vec![inline("safe", &[("verb", "off"), ("confirm", "output ==")])],
        )
        .replace(
            "[twin.reading.voltage]",
            WHEN_ON,
            vec![texts("when", &["output == on", "output == 5."])],
        )
        .build("condition_invalid");
    assert_found(
        &case,
        &[
            found(
                ConditionInvalid,
                case.token(
                    "",
                    "safe = { verb = \"off\", confirm = \"output ==\" }",
                    "\"output ==\"",
                ),
            ),
            found(
                ConditionInvalid,
                case.token(
                    "[twin.reading.voltage]",
                    "when = [\"output == on\", \"output == 5.\"]",
                    "\"output == 5.\"",
                ),
            ),
        ],
    );
}

#[test]
fn an_effect_class_the_product_does_not_spell_is_effect_unknown() {
    let case = supply()
        .replace(
            "[verb.on]",
            "effect = \"energize\"",
            vec![text("effect", "energise")],
        )
        .build("effect_unknown");
    assert_found(
        &case,
        &[found(
            EffectUnknown,
            case.token("[verb.on]", "effect = \"energise\"", "\"energise\""),
        )],
    );
}

#[test]
fn an_origin_the_product_does_not_spell_is_origin_unknown() {
    let case = supply()
        .replace(
            "[reading.voltage]",
            "origin = \"measured\"",
            vec![text("origin", "Measured")],
        )
        .build("origin_unknown");
    assert_found(
        &case,
        &[found(
            OriginUnknown,
            case.token("[reading.voltage]", "origin = \"Measured\"", "\"Measured\""),
        )],
    );
}

#[test]
fn a_duration_or_literal_without_a_unit_is_unit_missing() {
    let case = supply()
        .replace("[reading.current]", POLL, vec![text("poll_period", "100")])
        .replace(
            "[twin.reading.voltage]",
            "otherwise = \"0 V\"",
            vec![text("otherwise", "0")],
        )
        .build("unit_missing");
    assert_found(
        &case,
        &[
            found(
                UnitMissing,
                case.token("[reading.current]", "poll_period = \"100\"", "\"100\""),
            ),
            found(
                UnitMissing,
                case.token("[twin.reading.voltage]", "otherwise = \"0\"", "\"0\""),
            ),
        ],
    );
}

/// Unit symbols are compared as written: `v` is not `V`.
#[test]
fn a_symbol_the_unit_table_does_not_have_is_unit_unknown() {
    let case = supply()
        .replace("[reading.voltage]", "unit = \"V\"", vec![text("unit", "v")])
        .replace(
            "[reading.current]",
            POLL,
            vec![text("poll_period", "100 msec")],
        )
        .replace(
            "[reading.setpoint.field.limit]",
            "unit = \"A\"",
            vec![text("unit", "amp")],
        )
        .replace(
            "[twin]",
            INPUT,
            vec![inline("input", &[("current", "0 Amp")])],
        )
        .build("unit_unknown");
    assert_found(
        &case,
        &[
            found(
                UnitUnknown,
                case.token("[reading.voltage]", "unit = \"v\"", "\"v\""),
            ),
            found(
                UnitUnknown,
                case.token(
                    "[reading.current]",
                    "poll_period = \"100 msec\"",
                    "\"100 msec\"",
                ),
            ),
            found(
                UnitUnknown,
                case.token(
                    "[reading.setpoint.field.limit]",
                    "unit = \"amp\"",
                    "\"amp\"",
                ),
            ),
            found(
                UnitUnknown,
                case.token("[twin]", "input = { current = \"0 Amp\" }", "\"0 Amp\""),
            ),
        ],
    );
}

/// The later of two equal names: in `limit_kinds`, `requires_fresh` and `values`, a verb and
/// a reading of one name (here the reading is later), a state variable and an input.
#[test]
fn a_name_declared_twice_is_member_duplicate_on_the_later() {
    let limit_kinds = "limit_kinds = [\"voltage\", \"current\", \"voltage\"]";
    let fresh = "requires_fresh = [\"setpoint\", \"setpoint\"]";
    let values = "values = [\"on\", \"off\", \"tripped\", \"unknown\", \"off\"]";
    let input = "input = { current = \"0 A\", output = \"off\" }";
    let case = supply()
        .replace(
            "",
            LIMIT_KINDS,
            vec![texts("limit_kinds", &["voltage", "current", "voltage"])],
        )
        .replace(
            "[verb.on]",
            "requires_fresh = [\"setpoint\"]",
            vec![texts("requires_fresh", &["setpoint", "setpoint"])],
        )
        .insert_after(
            "[verb.off]",
            "effect = \"de_energize\"",
            vec![
                blank(),
                header(&["verb", "output"]),
                text("effect", "observe"),
            ],
        )
        .replace(
            "[reading.output]",
            OUTPUT_VALUES,
            vec![texts("values", &["on", "off", "tripped", "unknown", "off"])],
        )
        .replace(
            "[twin]",
            INPUT,
            vec![inline("input", &[("current", "0 A"), ("output", "off")])],
        )
        .build("member_duplicate");
    assert_found(
        &case,
        &[
            found(
                MemberDuplicate,
                case.token_n("", limit_kinds, "\"voltage\"", 2),
            ),
            found(
                MemberDuplicate,
                case.token_n("[verb.on]", fresh, "\"setpoint\"", 2),
            ),
            found(
                MemberDuplicate,
                case.token("[reading.output]", "[reading.output]", "output"),
            ),
            found(
                MemberDuplicate,
                case.token_n("[reading.output]", values, "\"off\"", 2),
            ),
            found(MemberDuplicate, case.token("[twin]", input, "output")),
        ],
    );
}

/// `safe.verb` names no verb; `safe.confirm` names a reading with field tables.
#[test]
fn a_safe_entry_that_names_no_such_member_is_member_unknown() {
    let line = "safe = { verb = \"stop\", confirm = \"setpoint == off\" }";
    let case = supply()
        .replace(
            "",
            SAFE,
            vec![inline(
                "safe",
                &[("verb", "stop"), ("confirm", "setpoint == off")],
            )],
        )
        .build("member_unknown");
    assert_found(
        &case,
        &[
            found(MemberUnknown, case.token("", line, "\"stop\"")),
            found(MemberUnknown, case.token("", line, "\"setpoint == off\"")),
        ],
    );
}

/// `safe.confirm` names nothing the type reads: a verb is not a reading.
#[test]
fn a_safe_condition_on_a_verb_is_member_unknown() {
    let line = "safe = { verb = \"off\", confirm = \"off == on\" }";
    let case = supply()
        .replace(
            "",
            SAFE,
            vec![inline("safe", &[("verb", "off"), ("confirm", "off == on")])],
        )
        .build("confirm_verb");
    assert_found(
        &case,
        &[found(MemberUnknown, case.token("", line, "\"off == on\""))],
    );
}

#[test]
fn a_limit_outside_the_limit_kinds_is_limit_kind_undeclared() {
    let case = supply()
        .replace(
            "[verb.set.param.limit]",
            "limit = \"current\"",
            vec![text("limit", "power")],
        )
        .replace(
            "[reading.setpoint.field.voltage]",
            "limit = \"voltage\"",
            vec![text("limit", "Voltage")],
        )
        .build("limit_kind_undeclared");
    assert_found(
        &case,
        &[
            found(
                LimitKindUndeclared,
                case.token("[verb.set.param.limit]", "limit = \"power\"", "\"power\""),
            ),
            found(
                LimitKindUndeclared,
                case.token(
                    "[reading.setpoint.field.voltage]",
                    "limit = \"Voltage\"",
                    "\"Voltage\"",
                ),
            ),
        ],
    );
}

/// A verb is not a reading: `requires_fresh` may not name one.
#[test]
fn a_fresh_entry_that_names_no_reading_is_fresh_unknown() {
    let fresh = "requires_fresh = [\"setpoint\", \"power\", \"set\"]";
    let case = supply()
        .replace(
            "[verb.on]",
            "requires_fresh = [\"setpoint\"]",
            vec![texts("requires_fresh", &["setpoint", "power", "set"])],
        )
        .build("fresh_unknown");
    assert_found(
        &case,
        &[
            found(FreshUnknown, case.token("[verb.on]", fresh, "\"power\"")),
            found(FreshUnknown, case.token("[verb.on]", fresh, "\"set\"")),
        ],
    );
}

/// The twin names only what is declared: a verb and a reading of the type, a state variable
/// for `set` (an input is driven, not set), a field of the reading, a parameter of the verb
/// (a reading has none), a variable for `when`.
#[test]
fn a_twin_entry_that_names_nothing_declared_is_twin_name_unknown() {
    let on = "set = { output = \"on\", current = \"1 A\" }";
    let off = "set = { output = \"{output}\" }";
    let fields = "fields = { voltage = \"voltage\", limits = \"limit\" }";
    let case = supply()
        .replace(
            "[twin.verb.on]",
            "set = { output = \"on\" }",
            vec![inline("set", &[("output", "on"), ("current", "1 A")])],
        )
        .replace(
            "[twin.verb.off]",
            "set = { output = \"off\" }",
            vec![inline("set", &[("output", "{output}")])],
        )
        .replace(
            "[twin.reading.voltage]",
            WHEN_ON,
            vec![texts("when", &["outpt == on"])],
        )
        .replace(
            "[twin.reading.setpoint]",
            SETPOINT_FIELDS,
            vec![inline(
                "fields",
                &[("voltage", "voltage"), ("limits", "limit")],
            )],
        )
        .replace(
            "[twin.reading.output]",
            "value = \"output\"",
            vec![text("value", "{output}")],
        )
        .append(vec![
            header(&["twin", "verb", "reset"]),
            inline("set", &[("output", "off")]),
            header(&["twin", "reading", "power"]),
            text("value", "voltage"),
        ])
        .build("twin_name_unknown");
    assert_found(
        &case,
        &[
            found(TwinNameUnknown, case.token("[twin.verb.on]", on, "current")),
            found(
                TwinNameUnknown,
                case.token("[twin.verb.off]", off, "\"{output}\""),
            ),
            found(
                TwinNameUnknown,
                case.token(
                    "[twin.reading.voltage]",
                    "when = [\"outpt == on\"]",
                    "\"outpt == on\"",
                ),
            ),
            found(
                TwinNameUnknown,
                case.token("[twin.reading.setpoint]", fields, "limits"),
            ),
            found(
                TwinNameUnknown,
                case.token(
                    "[twin.reading.output]",
                    "value = \"{output}\"",
                    "\"{output}\"",
                ),
            ),
            found(
                TwinNameUnknown,
                case.token("[twin.verb.reset]", "[twin.verb.reset]", "reset"),
            ),
            found(
                TwinNameUnknown,
                case.token("[twin.reading.power]", "[twin.reading.power]", "power"),
            ),
        ],
    );
}

/// `value` is the expression of the field named after the reading, so a reading with field
/// tables has none; the key `value` carries the finding. A reading without field tables has
/// that one field and no other.
#[test]
fn value_on_a_reading_of_fields_and_another_field_of_a_single_reading_are_twin_name_unknown() {
    let case = supply()
        .replace(
            "[twin.reading.setpoint]",
            SETPOINT_FIELDS,
            vec![text("value", "voltage")],
        )
        .replace(
            "[twin.reading.output]",
            "value = \"output\"",
            vec![inline("fields", &[("state", "output")])],
        )
        .build("value_and_fields");
    assert_found(
        &case,
        &[
            found(
                TwinNameUnknown,
                case.token("[twin.reading.setpoint]", "value = \"voltage\"", "value"),
            ),
            found(
                TwinNameUnknown,
                case.token(
                    "[twin.reading.output]",
                    "fields = { state = \"output\" }",
                    "state",
                ),
            ),
        ],
    );
}
