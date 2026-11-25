//! What a capability group protects (judgment D-26, GEN-R-12, `hbs_catalog.md` 16.5.1): the
//! keys `protects` and `armed` of `[group.<g>]`, their forms and references, the model
//! (`DeviceType::protections`, `DeviceType::protects`), and the supply type file of the std
//! pack this build ships against its hand-made type.
//!
//! Nothing is read from a group's name: a group named `protection` or `watchdog` that declares
//! nothing is an ordinary group, and a group of another name that declares is a protecting
//! group. The trees are declared line by line from the text (`support::tree_of`).

use hbs_catalog::fixtures::{
    TEXT_PRODUCT_SUPPLY, TEXT_STD_SUPPLY, digest_product_supply, product_supply_v1, std_supply_v1,
};
use hbs_catalog::{DeviceType, GroupProtection, Protects, WatchdogArmed, decode_type};
use hbs_schema::fixtures::name;
use hbs_schema::{Digest, UnitTable};

use crate::support::{covered, lines, tree_of};

/// A type with one group of each kind under names that say nothing (`guard` protects the
/// hardware, `dog` is a watchdog), and two ordinary groups whose names are the std supply's.
const BASE: &str = r#"type = "acme.psu@1"
per_channel = false
safe = "none"
limit_kinds = ["voltage"]
twin = "none"

[group.guard]
protects = "hardware"
[group.guard.verb.cap]
effect = "setpoint"
confirmed_by = "guard_state"
[group.guard.verb.cap.param.voltage]
type = "voltage"
limit = "voltage"
[group.guard.reading.guard_state]
class = "level"
origin = "setpoint_readback"
poll_period = "100 ms"
[group.guard.reading.guard_state.field.voltage]
unit = "V"
limit = "voltage"
[group.guard.reading.trip]
class = "event"
origin = "measured"
[group.guard.reading.trip.field.cause]
values = ["ovp", "unknown"]

[group.dog]
protects = "watchdog"
armed = { reading = "dog_state", field = "mode", word = "running" }
[group.dog.verb.start]
effect = "setpoint"
confirmed_by = "dog_state"
[group.dog.verb.start.param.period]
type = "duration"
[group.dog.reading.dog_state]
class = "level"
origin = "setpoint_readback"
poll_period = "100 ms"
[group.dog.reading.dog_state.field.mode]
values = ["running", "stopped", "unknown"]
not_known = ["unknown"]
[group.dog.reading.dog_state.field.period]
unit = "s"
[group.dog.reading.dog_state.field.count]
type = "int"

[group.protection.verb.trim]
effect = "setpoint"
[group.protection.verb.trim.param.voltage]
type = "voltage"
limit = "voltage"

[group.watchdog.verb.feed]
effect = "stimulate"
"#;

/// The text of [`BASE`] with each `from` (standing in it once) replaced by `to`.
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

fn decoded(text: &str) -> DeviceType {
    let decoded = decode_type(&tree_of("case", text), &UnitTable::product());
    match decoded.value {
        Some(value) if decoded.diagnostics.is_empty() => value,
        _ => panic!("does not decode: {:?}\n{text}", decoded.diagnostics),
    }
}

/// The findings of a case: kind and covered text, in order; a finding leaves no type.
fn found(text: &str) -> Vec<(&'static str, String)> {
    let decoded = decode_type(&tree_of("case", text), &UnitTable::product());
    assert_eq!(decoded.value.is_some(), decoded.diagnostics.is_empty());
    decoded
        .diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.kind.0,
                covered(text, diagnostic.range).to_owned(),
            )
        })
        .collect()
}

fn check(edits: &[(&str, &str)], expected: &[(&str, &str)]) {
    let text = edit(edits);
    let expected: Vec<(&str, String)> = expected
        .iter()
        .map(|(kind, covered)| (*kind, (*covered).to_owned()))
        .collect();
    assert_eq!(found(&text), expected, "\n{text}");
}

fn dog(armed: Option<(&str, &str, &str)>) -> GroupProtection {
    GroupProtection {
        group: name("dog"),
        protects: Protects::Watchdog {
            armed: armed.map(|(reading, field, word)| WatchdogArmed {
                reading: name(reading),
                field: name(field),
                word: name(word),
            }),
        },
    }
}

/// The two declarations decode to the groups that protect, in file order, and the lookup
/// answers by the declaration: the groups named `protection` and `watchdog` are ordinary
/// groups of the type (they are in `groups`) and protect nothing. Mutations caught: a group
/// taken as protecting by its name, a declaration dropped, `armed` not carried.
#[test]
fn a_group_protects_what_it_declares_and_nothing_by_its_name() {
    let kind = decoded(BASE);
    let groups: Vec<&str> = kind.groups.iter().map(|group| group.as_str()).collect();
    assert_eq!(groups, ["guard", "dog", "protection", "watchdog"]);
    assert_eq!(
        kind.protections,
        [
            GroupProtection {
                group: name("guard"),
                protects: Protects::Hardware,
            },
            dog(Some(("dog_state", "mode", "running"))),
        ]
    );
    assert_eq!(kind.protects(&name("guard")), Some(&Protects::Hardware));
    assert!(matches!(
        kind.protects(&name("dog")),
        Some(Protects::Watchdog { armed: Some(_) })
    ));
    for ordinary in ["protection", "watchdog", "absent"] {
        assert_eq!(kind.protects(&name(ordinary)), None, "{ordinary}");
    }
}

/// A watchdog group without `armed` decodes: the type file says nothing of the armed state,
/// and that is a value (`armed: None`), not a finding. Arming refuses it (`hbs_engine.md`
/// 17.5). Mutation caught: an absent `armed` filled with a guessed field or word.
#[test]
fn a_watchdog_without_armed_decodes_with_no_armed_state() {
    let kind = decoded(&edit(&[(
        "armed = { reading = \"dog_state\", field = \"mode\", word = \"running\" }\n",
        "",
    )]));
    assert_eq!(kind.protections[1], dog(None));
}

/// The form of each key: `protects` is one of two words; `armed` is a key of a watchdog group
/// only, a table of the three names, each required.
#[test]
fn protects_and_armed_take_their_forms() {
    check(
        &[("protects = \"hardware\"", "protects = \"fuse\"")],
        &[("value-type", "\"fuse\"")],
    );
    check(
        &[("protects = \"hardware\"", "protects = true")],
        &[("value-type", "true")],
    );
    // `armed` beside `protects = "hardware"`, and in a group that declares nothing.
    check(
        &[(
            "protects = \"hardware\"",
            "protects = \"hardware\"\narmed = { reading = \"guard_state\", field = \"voltage\", word = \"on\" }",
        )],
        &[("key-unknown", "armed")],
    );
    check(
        &[(
            "[group.watchdog.verb.feed]",
            "[group.watchdog]\narmed = { reading = \"dog_state\", field = \"mode\", word = \"running\" }\n[group.watchdog.verb.feed]",
        )],
        &[("key-unknown", "armed")],
    );
    check(
        &[(", word = \"running\" }", " }")],
        &[(
            "key-missing",
            "{ reading = \"dog_state\", field = \"mode\" }",
        )],
    );
    check(
        &[("word = \"running\" }", "word = \"running\", when = \"x\" }")],
        &[("key-unknown", "when")],
    );
    check(
        &[(
            "armed = { reading = \"dog_state\", field = \"mode\", word = \"running\" }",
            "armed = \"running\"",
        )],
        &[("value-type", "\"running\"")],
    );
    check(
        &[("word = \"running\"", "word = \"run-ning\"")],
        &[("name-invalid", "\"run-ning\"")],
    );
    // A `protects` with a finding: its `armed` is not looked at (principle 3).
    check(
        &[("protects = \"watchdog\"", "protects = \"timer\"")],
        &[("value-type", "\"timer\"")],
    );
}

/// What `armed` names: a level reading of the type, a field of it, and a word of that field's
/// `values` that does not mean "not known". Mutations caught: an event reading taken, a field
/// or word not held against the declaration, a not-known word taken as armed, a field without
/// words taken.
#[test]
fn armed_names_a_level_its_field_and_a_word_that_is_known() {
    check(
        &[("reading = \"dog_state\"", "reading = \"dog_level\"")],
        &[("member-unknown", "\"dog_level\"")],
    );
    check(
        &[("reading = \"dog_state\"", "reading = \"trip\"")],
        &[("member-unknown", "\"trip\"")],
    );
    check(
        &[("field = \"mode\"", "field = \"speed\"")],
        &[("field-unknown", "\"speed\"")],
    );
    check(
        &[("word = \"running\"", "word = \"halted\"")],
        &[("word-unknown", "\"halted\"")],
    );
    check(
        &[("word = \"running\"", "word = \"unknown\"")],
        &[("word-unknown", "\"unknown\"")],
    );
    check(
        &[("field = \"mode\"", "field = \"count\"")],
        &[("word-unknown", "\"running\"")],
    );
    check(
        &[("field = \"mode\"", "field = \"period\"")],
        &[("word-unknown", "\"running\"")],
    );
    // A reading of the root is a reading of the type as well.
    let root = edit(&[
        (
            "[group.guard]",
            "[reading.alive]\nclass = \"level\"\nvalues = [\"yes\", \"no\"]\norigin = \"setpoint_readback\"\npoll_period = \"100 ms\"\n\n[group.guard]",
        ),
        (
            "armed = { reading = \"dog_state\", field = \"mode\", word = \"running\" }",
            "armed = { reading = \"alive\", field = \"alive\", word = \"yes\" }",
        ),
    ]);
    assert_eq!(
        decoded(&root).protections[1],
        dog(Some(("alive", "alive", "yes")))
    );
}

/// The frozen std supply (0.3.0) declares nothing: its groups `protection` and `watchdog` are
/// ordinary groups. The supply this build ships (`packs/std`) has the five lines of the two
/// declarations (0.6.0), each right before its group's first table, and it decodes, without a
/// finding, to its hand-made type, whose declarations are the two. Its other lines are the frozen
/// file's but for the current limit of its twin (0.7.0): `std_limit` holds the whole file line by
/// line. Mutations caught: a declaration dropped or misspelt in the pack, a protection read from
/// a group's name.
#[test]
fn the_shipped_supply_declares_its_two_protecting_groups() {
    let frozen = std_supply_v1();
    assert!(frozen.protections.is_empty());
    for group in ["protection", "watchdog"] {
        assert!(frozen.groups.contains(&name(group)));
        assert_eq!(frozen.protects(&name(group)), None);
    }

    let added = [
        "[group.protection]",
        "protects = \"hardware\"",
        "[group.watchdog]",
        "protects = \"watchdog\"",
        "armed = { reading = \"watchdog_state\", field = \"state\", word = \"armed\" }",
    ];
    let shipped = lines(TEXT_PRODUCT_SUPPLY);
    for line in added {
        assert_eq!(
            shipped.iter().filter(|written| **written == line).count(),
            1,
            "{line}"
        );
        assert!(!lines(TEXT_STD_SUPPLY).contains(&line), "{line}");
    }
    let at = |line: &str| {
        shipped
            .iter()
            .position(|written| *written == line)
            .unwrap_or_else(|| panic!("`{line}` is not in the shipped file"))
    };
    let protection = at("[group.protection]");
    assert_eq!(
        shipped[protection..protection + 3],
        [added[0], added[1], "[group.protection.verb.set_ovp]"]
    );
    let watchdog = at("[group.watchdog]");
    assert_eq!(
        shipped[watchdog..watchdog + 4],
        [added[2], added[3], added[4], "[group.watchdog.verb.arm]"]
    );

    let decoded = decode_type(
        &tree_of("shipped supply", TEXT_PRODUCT_SUPPLY),
        &UnitTable::product(),
    );
    assert_eq!(decoded.diagnostics, []);
    assert_eq!(decoded.value, Some(product_supply_v1()));
    assert_eq!(
        DeviceType {
            protections: Vec::new(),
            twin: frozen.twin.clone(),
            ..product_supply_v1()
        },
        frozen
    );
}

/// The digest of the shipped supply file is the one `fixtures/s7/csv/std.digests` lists for it
/// (the bytes are hashed against that file by `hbs_files`' `tests/product_check`). Mutation
/// caught: a fixture digest left at the frozen file's, or at the file of 0.6.0.
#[test]
fn the_shipped_supply_digest_is_the_listed_one() {
    let listed = include_str!("../../../../fixtures/s7/csv/std.digests")
        .lines()
        .find_map(|line| line.strip_prefix("file|packs/std/types/supply.type.toml|"))
        .and_then(Digest::new);
    assert_eq!(listed, Some(digest_product_supply()));
    for earlier in [
        "sha256:7bab472fe7684813d5b2d46039ce1b77cc6c780e1f5214ad511666eb5528cc37",
        "sha256:f22c9f8f1f5844062b4eabda6d46a987aece7c3cb489bb907b07903190152b08",
    ] {
        assert_ne!(Some(digest_product_supply()), Digest::new(earlier));
    }
}
