//! The principles of section 5.1, the references of 5.3 and the order of 5.4, each on a case
//! made for it: the parts that are not read, findings that do not trail one another,
//! references by the table key as written, one finding per key or value, the first written
//! of a group, and the order on one range. The messages that must carry the text as written.

use hbs_catalog::CatalogKind::{
    EffectUnknown, FreshUnknown, KeyConflict, KeyMissing, KeyUnknown, NameInvalid, OriginUnknown,
    TwinNameUnknown, ValueType,
};
use hbs_schema::fixtures::TreeItem;
use hbs_schema::language::Language;

use crate::cases::{assert_found, found, header, inline, pair, supply, text, texts};
use crate::diagnostics::{INPUT, LIMIT_KINDS, PER_CHANNEL, POLL, SETPOINT_FIELDS, STATE};

/// A group is read like the root (`hbs_catalog.md` 16.5): a key the group table does not take
/// is `key-unknown`, and its verbs are verb tables. Until this package nothing below `group`
/// was read (16.12).
#[test]
fn a_group_is_read_like_the_root() {
    let case = supply()
        .append(vec![
            header(&["group", "watchdog"]),
            text("kick", "{bogus}"),
            pair("x-y", "1.5", TreeItem::other("1.5")),
            header(&["group", "watchdog", "verb", "feed"]),
            text("effect", "nonsense"),
        ])
        .build("group_read");
    assert_found(
        &case,
        &[
            found(
                KeyUnknown,
                case.token("[group.watchdog]", "kick = \"{bogus}\"", "kick"),
            ),
            found(
                KeyUnknown,
                case.token("[group.watchdog]", "x-y = 1.5", "x-y"),
            ),
            found(
                EffectUnknown,
                case.token(
                    "[group.watchdog.verb.feed]",
                    "effect = \"nonsense\"",
                    "\"nonsense\"",
                ),
            ),
        ],
    );
}

/// An event reading is read to its end (16.5): a level's key on it (`poll_period` is gone,
/// `burst` was never a key) and the default field an event of several fields needs are its
/// findings. What refers to the reading still finds it by its key, and a reference that needs a
/// level does not take it (`requires_fresh`, 16.10).
#[test]
fn an_event_reading_is_read_to_its_end() {
    let case = supply()
        .replace(
            "[reading.setpoint]",
            "class = \"level\"",
            vec![text("class", "event")],
        )
        .remove("[reading.setpoint]", POLL)
        .insert_after(
            "[reading.setpoint]",
            "class = \"event\"",
            vec![text("burst", "x")],
        )
        .build("event_read");
    assert_found(
        &case,
        &[
            found(
                FreshUnknown,
                case.token(
                    "[verb.on]",
                    "requires_fresh = [\"setpoint\"]",
                    "\"setpoint\"",
                ),
            ),
            found(
                KeyMissing,
                case.line("[reading.setpoint]", "[reading.setpoint]"),
            ),
            found(
                KeyUnknown,
                case.token("[reading.setpoint]", "burst = \"x\"", "burst"),
            ),
        ],
    );
}

/// A twin entry under a key that names nothing has that one finding: the field names of a
/// reading that is not there and the parameters of a verb that is not there are not looked
/// at (principle 3).
#[test]
fn a_finding_on_a_twin_key_does_not_trail_into_its_table() {
    let case = supply()
        .append(vec![
            header(&["twin", "verb", "reset"]),
            inline("set", &[("voltage", "{volts}")]),
            header(&["twin", "reading", "power"]),
            inline("fields", &[("watts", "voltage")]),
        ])
        .build("no_trail");
    assert_found(
        &case,
        &[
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

/// A name refers to the table key as written: a verb or reading whose own table has a
/// finding is still declared (principle 4).
#[test]
fn a_reference_resolves_by_the_key_even_when_its_table_has_findings() {
    let case = supply()
        .replace(
            "[verb.off]",
            "effect = \"de_energize\"",
            vec![text("effect", "safe_off")],
        )
        .replace(
            "[reading.output]",
            "origin = \"setpoint_readback\"",
            vec![text("origin", "readback")],
        )
        .build("reference_by_key");
    assert_found(
        &case,
        &[
            found(
                EffectUnknown,
                case.token("[verb.off]", "effect = \"safe_off\"", "\"safe_off\""),
            ),
            found(
                OriginUnknown,
                case.token("[reading.output]", "origin = \"readback\"", "\"readback\""),
            ),
        ],
    );
}

/// Where a place of declarations is itself broken, nothing is held against it: the limits of
/// the parameters and fields are not checked when `limit_kinds` is not an array, nor the
/// targets of `set` and the names of `when` when `state` is not a table.
#[test]
fn nothing_is_held_against_a_broken_place_of_declarations() {
    let case = supply()
        .replace("", LIMIT_KINDS, vec![text("limit_kinds", "voltage")])
        .replace("[twin]", STATE, vec![text("state", "off")])
        .build("broken_declarations");
    assert_found(
        &case,
        &[
            found(
                ValueType,
                case.token("", "limit_kinds = \"voltage\"", "\"voltage\""),
            ),
            found(
                ValueType,
                case.token("[twin]", "state = \"off\"", "\"off\""),
            ),
        ],
    );
}

/// One key, one finding: a key the earlier rule already found is not found again by a
/// later rule. A name that is not a name is not also a duplicate or an unknown reference.
#[test]
fn a_key_or_value_has_one_finding_at_most() {
    let line = "set = { output = \"on\", \"out-put\" = \"on\" }";
    let case = supply()
        .replace(
            "[twin.verb.on]",
            "set = { output = \"on\" }",
            vec![inline("set", &[("output", "on"), ("\"out-put\"", "on")])],
        )
        .replace(
            "[verb.on]",
            "requires_fresh = [\"setpoint\"]",
            vec![texts("requires_fresh", &["volts", "volts"])],
        )
        .build("one_finding");
    let fresh = "requires_fresh = [\"volts\", \"volts\"]";
    assert_found(
        &case,
        &[
            // Two unknown readings are each `fresh-unknown`, not also a duplicate.
            found(
                hbs_catalog::CatalogKind::FreshUnknown,
                case.token_n("[verb.on]", fresh, "\"volts\"", 1),
            ),
            found(
                hbs_catalog::CatalogKind::FreshUnknown,
                case.token_n("[verb.on]", fresh, "\"volts\"", 2),
            ),
            found(
                NameInvalid,
                case.token("[twin.verb.on]", line, "\"out-put\""),
            ),
        ],
    );
}

/// Of `unit`, `values` and `field`, the first written is kept. With `unit` before the field
/// tables, the reading has one field, its own name, and the twin's field names are held
/// against that.
#[test]
fn the_first_written_of_unit_values_and_field_is_kept() {
    let case = supply()
        .insert_after(
            "[reading.setpoint]",
            "origin = \"setpoint_readback\"",
            vec![text("unit", "V")],
        )
        .build("unit_then_field");
    assert_found(
        &case,
        &[
            found(
                KeyConflict,
                case.token(
                    "[reading.setpoint.field.voltage]",
                    "[reading.setpoint.field.voltage]",
                    "field",
                ),
            ),
            found(
                TwinNameUnknown,
                case.token("[twin.reading.setpoint]", SETPOINT_FIELDS, "voltage"),
            ),
            found(
                TwinNameUnknown,
                case.token("[twin.reading.setpoint]", SETPOINT_FIELDS, "limit"),
            ),
        ],
    );
}

/// The other way round: a `field` table written before `unit` is kept, and `unit` is the
/// conflict. The fields are those of the kept table.
#[test]
fn a_field_table_written_before_unit_is_kept() {
    let case = supply()
        .remove(
            "[reading.setpoint.field.voltage]",
            "[reading.setpoint.field.voltage]",
        )
        .remove("[reading.setpoint]", "unit = \"V\"")
        .remove("[reading.setpoint]", "limit = \"voltage\"")
        .remove(
            "[reading.setpoint.field.limit]",
            "[reading.setpoint.field.limit]",
        )
        .remove("[reading.setpoint]", "unit = \"A\"")
        .remove("[reading.setpoint]", "limit = \"current\"")
        .insert_after(
            "[reading.setpoint]",
            "class = \"level\"",
            vec![
                pair(
                    "field",
                    "{ voltage = { unit = \"V\" } }",
                    TreeItem::inline(vec![(
                        "voltage",
                        TreeItem::inline(vec![("unit", TreeItem::text("V"))]),
                    )]),
                ),
                text("unit", "V"),
            ],
        )
        .build("field_then_unit");
    assert_found(
        &case,
        &[
            found(
                KeyConflict,
                case.token("[reading.setpoint]", "unit = \"V\"", "unit"),
            ),
            found(
                TwinNameUnknown,
                case.token("[twin.reading.setpoint]", SETPOINT_FIELDS, "limit"),
            ),
        ],
    );
}

/// A key that is a conflict still has its value read: the key and the value have a finding
/// each.
#[test]
fn the_value_of_a_conflicting_key_is_still_read() {
    let case = supply()
        .insert_after(
            "[reading.voltage]",
            "unit = \"V\"",
            vec![texts("values", &[])],
        )
        .build("conflict_value");
    assert_found(
        &case,
        &[
            found(
                KeyConflict,
                case.token("[reading.voltage]", "values = []", "values"),
            ),
            found(
                ValueType,
                case.token("[reading.voltage]", "values = []", "[]"),
            ),
        ],
    );
}

/// Section 5.4 on one range: a table that exists only as a parent has the range of its key,
/// so the key and the table share a range; then the kind decides (`key-missing` before
/// `name-invalid`), whatever the decoder looked at first.
#[test]
fn findings_on_one_range_come_in_the_order_of_the_kinds() {
    let case = supply()
        .insert_after(
            "[verb.off]",
            "effect = \"de_energize\"",
            vec![header(&["verb", "2nd", "param", "p"]), text("type", "int")],
        )
        .build("one_range");
    let key = case.token("[verb.2nd.param.p]", "[verb.2nd.param.p]", "2nd");
    assert_found(&case, &[found(KeyMissing, key), found(NameInvalid, key)]);
}

/// Section 5.4 inside one table: missing keys in the order of the table of keys. The pair
/// `when`, `otherwise` takes the place of the missing one, the group `value`, `fields` the
/// place of `value`, so a lone `otherwise` gives `when` before the group.
#[test]
fn missing_keys_of_one_table_come_in_the_order_of_the_table_of_keys() {
    let case = supply()
        .remove("[reading.current]", "unit = \"A\"")
        .remove("[reading.current]", "origin = \"measured\"")
        .remove("[reading.current]", POLL)
        .remove("[twin.reading.voltage]", "when = [\"output == on\"]")
        .remove("[twin.reading.voltage]", "value = \"voltage\"")
        .build("missing_order");
    let current = case.line("[reading.current]", "[reading.current]");
    let twin = case.line("[twin.reading.voltage]", "[twin.reading.voltage]");
    assert_found(
        &case,
        &[
            found(KeyMissing, current),
            found(KeyMissing, current),
            found(KeyMissing, current),
            found(KeyMissing, twin),
            found(KeyMissing, twin),
        ],
    );
    // The findings look alike but for the message, which names the missing keys.
    let decoded = case.decode();
    let names = ["`origin`", "`poll_period`", "`unit`", "`when`", "`value`"];
    for (diagnostic, name) in decoded.diagnostics.iter().zip(names) {
        let korean = diagnostic.message_in(hbs_schema::language::Language::Korean);
        assert!(korean.contains(name), "{korean}");
    }
}

/// Section 5.4 across the file: the order is by range, not by the order the decoder looks
/// at things. The duplicate of a verb and a reading is known only after all readings are
/// read, yet it comes before a finding in a later reading.
#[test]
fn findings_come_in_the_order_of_their_ranges() {
    let case = supply()
        .replace(
            "[twin]",
            INPUT,
            vec![inline("input", &[("current", "0 Amps")])],
        )
        .insert_after(
            "[verb.off]",
            "effect = \"de_energize\"",
            vec![header(&["verb", "voltage"]), text("effect", "observe")],
        )
        .replace(
            "[reading.current]",
            "origin = \"measured\"",
            vec![text("origin", "measure")],
        )
        .replace(
            "",
            PER_CHANNEL,
            vec![pair("per_channel", "\"each\"", TreeItem::text("each"))],
        )
        .build("file_order");
    let decoded = case.decode();
    let starts: Vec<usize> = decoded.diagnostics.iter().map(|d| d.range.start).collect();
    let mut sorted = starts.clone();
    sorted.sort_unstable();
    assert_eq!(starts, sorted);
    assert_found(
        &case,
        &[
            found(
                ValueType,
                case.token("", "per_channel = \"each\"", "\"each\""),
            ),
            found(
                hbs_catalog::CatalogKind::MemberDuplicate,
                case.token("[reading.voltage]", "[reading.voltage]", "voltage"),
            ),
            found(
                OriginUnknown,
                case.token("[reading.current]", "origin = \"measure\"", "\"measure\""),
            ),
            found(
                hbs_catalog::CatalogKind::UnitUnknown,
                case.token("[twin]", "input = { current = \"0 Amps\" }", "\"0 Amps\""),
            ),
        ],
    );
}

/// FB-2: the message of an unknown key or spelling carries the text as written.
#[test]
fn the_message_of_an_unknown_spelling_carries_the_text_as_written() {
    let case = supply()
        .insert_after("", LIMIT_KINDS, vec![text("ratingx", "1 V")])
        .replace(
            "[verb.on]",
            "effect = \"energize\"",
            vec![text("effect", "energise")],
        )
        .replace(
            "[reading.voltage]",
            "origin = \"measured\"",
            vec![text("origin", "measure")],
        )
        .replace(
            "[reading.current]",
            "unit = \"A\"",
            vec![text("unit", "Amps")],
        )
        .replace(
            "[verb.set.param.voltage]",
            "type = \"voltage\"",
            vec![text("type", "byte")],
        )
        .build("messages");
    let decoded = case.decode();
    let written = ["ratingx", "byte", "energise", "measure", "Amps"];
    assert_eq!(decoded.diagnostics.len(), written.len());
    for (diagnostic, text) in decoded.diagnostics.iter().zip(written) {
        assert!(
            diagnostic.message_in(Language::English).contains(text),
            "{}: {}",
            diagnostic.kind.0,
            diagnostic.message_in(Language::English)
        );
    }
}
