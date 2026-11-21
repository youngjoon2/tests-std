//! The stage-1 std pack's type file (its frozen copy `fixtures/s1/types/supply.type.toml`) and
//! its digest file (`fixtures/s1/digests/types.txt`): the byte properties the contract fixes,
//! the content plan 1.2 lists, and the digest the fixtures carry.

use hbs_catalog::fixtures::{TEXT_DIGESTS_TYPES, TEXT_SUPPLY_V1, digest_supply_v1};
use hbs_schema::Digest;

use crate::support::lines;

/// The file, line by line, written by hand from plan 1.2 (design 14 plus the keys design 14
/// does not show).
const EXPECTED: [&str; 71] = [
    "type = \"supply@1\"",
    "per_channel = true",
    "safe = { verb = \"off\", confirm = \"output == off\" }",
    "limit_kinds = [\"voltage\", \"current\"]",
    "",
    "[verb.set]",
    "effect = \"setpoint\"",
    "[verb.set.param.voltage]",
    "type = \"voltage\"",
    "limit = \"voltage\"",
    "[verb.set.param.limit]",
    "type = \"current\"",
    "limit = \"current\"",
    "",
    "[verb.on]",
    "effect = \"energize\"",
    "requires_fresh = [\"setpoint\"]",
    "",
    "[verb.off]",
    "effect = \"de_energize\"",
    "",
    "[reading.voltage]",
    "class = \"level\"",
    "unit = \"V\"",
    "origin = \"measured\"",
    "poll_period = \"100 ms\"",
    "",
    "[reading.current]",
    "class = \"level\"",
    "unit = \"A\"",
    "origin = \"measured\"",
    "poll_period = \"100 ms\"",
    "",
    "[reading.setpoint]",
    "class = \"level\"",
    "origin = \"setpoint_readback\"",
    "poll_period = \"100 ms\"",
    "[reading.setpoint.field.voltage]",
    "unit = \"V\"",
    "limit = \"voltage\"",
    "[reading.setpoint.field.limit]",
    "unit = \"A\"",
    "limit = \"current\"",
    "",
    "[reading.output]",
    "class = \"level\"",
    "values = [\"on\", \"off\", \"tripped\", \"unknown\"]",
    "origin = \"setpoint_readback\"",
    "poll_period = \"100 ms\"",
    "",
    "[twin]",
    "state = { voltage = \"0 V\", limit = \"0 A\", output = \"off\" }",
    "input = { current = \"0 A\" }",
    "[twin.verb.set]",
    "set = { voltage = \"{voltage}\", limit = \"{limit}\" }",
    "[twin.verb.on]",
    "set = { output = \"on\" }",
    "[twin.verb.off]",
    "set = { output = \"off\" }",
    "[twin.reading.voltage]",
    "when = [\"output == on\"]",
    "value = \"voltage\"",
    "otherwise = \"0 V\"",
    "[twin.reading.current]",
    "when = [\"output == on\"]",
    "value = \"current\"",
    "otherwise = \"0 A\"",
    "[twin.reading.setpoint]",
    "fields = { voltage = \"voltage\", limit = \"limit\" }",
    "[twin.reading.output]",
    "value = \"output\"",
];

#[test]
fn the_type_file_is_lf_text_without_byte_order_mark_that_ends_with_one_line_feed() {
    assert!(!TEXT_SUPPLY_V1.starts_with('\u{feff}'));
    assert!(!TEXT_SUPPLY_V1.contains('\r'));
    assert!(TEXT_SUPPLY_V1.ends_with('\n'));
    assert!(!TEXT_SUPPLY_V1.ends_with("\n\n"));
    assert!(TEXT_SUPPLY_V1.is_ascii());
}

#[test]
fn the_type_file_has_no_tab_no_indentation_no_trailing_space_and_no_comment() {
    assert!(!TEXT_SUPPLY_V1.contains('\t'));
    assert!(!TEXT_SUPPLY_V1.contains('#'));
    for (line, number) in lines(TEXT_SUPPLY_V1).into_iter().zip(1..) {
        assert!(!line.starts_with(' '), "line {number}: indentation");
        assert!(!line.ends_with(' '), "line {number}: trailing space");
    }
}

#[test]
fn the_type_file_is_the_content_of_the_plan() {
    assert_eq!(lines(TEXT_SUPPLY_V1), EXPECTED);
    assert_eq!(lines(TEXT_SUPPLY_V1).len(), 71);
    assert_eq!(TEXT_SUPPLY_V1.len(), 1411);
}

/// Plan 1.2: the type file declares no group, no event, no rating and no `schema` line
/// (absent means format 1), and the twin does not model a trip.
#[test]
fn the_type_file_holds_nothing_outside_the_stage_one_subset() {
    for absent in [
        "protection",
        "watchdog",
        "remote_sense",
        "ramp",
        "telemetry",
        "rating",
        "group",
        "event",
        "schema",
        "default",
    ] {
        assert!(!TEXT_SUPPLY_V1.contains(absent), "{absent}");
    }
    // `tripped` is one of the words of `output`; no twin entry produces it.
    let twin = TEXT_SUPPLY_V1
        .split_once("[twin]")
        .map(|(_, twin)| twin)
        .unwrap_or_else(|| panic!("no [twin] table"));
    assert!(!twin.contains("tripped"));
}

/// `fixtures/s1/digests/types.txt`: the version line, then one line,
/// `sha256:<64 hex>`, two spaces, the path from the root of the repository.
#[test]
fn the_digest_file_lists_the_type_file_with_the_digest_of_the_fixture() {
    assert!(!TEXT_DIGESTS_TYPES.contains('\r'));
    assert!(!TEXT_DIGESTS_TYPES.starts_with('\u{feff}'));
    assert!(TEXT_DIGESTS_TYPES.ends_with('\n'));
    let listed = lines(TEXT_DIGESTS_TYPES);
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0], "hbs-digests 1");
    let (digest, path) = listed[1]
        .split_once("  ")
        .unwrap_or_else(|| panic!("no two spaces in `{}`", listed[1]));
    assert_eq!(path, "fixtures/s1/types/supply.type.toml");
    assert_eq!(Digest::new(digest), Some(digest_supply_v1()));
}
