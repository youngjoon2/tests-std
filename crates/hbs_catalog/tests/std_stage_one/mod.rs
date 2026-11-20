//! `hbs_catalog.md` 16.12: the stage-1 decoder gives no value for any of the six type files of
//! the staged std pack, and the findings it gives are the reasons the section names. The
//! wave package of this crate (S2-N6) replaces this answer with the fixtures' types.
//!
//! The trees are declared to `TreeBuilder` line by line from the file text ([`tree_of`]). The
//! six files hold the narrow form that allows: one `key = value` per line with a string, a
//! boolean, a one-line array or a one-line inline table, `[a.b]` and `[[a.b]]` headers, empty
//! lines, no comment, no escape and no dotted key. A line of another form stops the test.

use hbs_catalog::decode_type;
use hbs_catalog::fixtures::{
    TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_RAW, TEXT_STD_RELAY,
    TEXT_STD_SUPPLY,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem};
use hbs_schema::{Tree, UnitTable};

use crate::support::{covered, lines};

/// The tree of a file of the narrow form, with the byte range of every key and value.
fn tree_of(fixture: &str, text: &'static str) -> Tree {
    let mut builder = TreeBuilder::new(fixture, text);
    for line in lines(text) {
        if line.is_empty() {
            continue;
        }
        if let Some(inner) = line
            .strip_prefix("[[")
            .and_then(|rest| rest.strip_suffix("]]"))
        {
            let path: Vec<&str> = inner.split('.').collect();
            builder = builder.array_header(&path);
        } else if let Some(inner) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            let path: Vec<&str> = inner.split('.').collect();
            builder = builder.header(&path);
        } else {
            let (key, value) = line
                .split_once(" = ")
                .unwrap_or_else(|| panic!("{fixture}: not a `key = value` line: `{line}`"));
            let (item, rest) = item(value);
            assert!(
                rest.is_empty(),
                "{fixture}: `{rest}` after the value of `{key}`"
            );
            builder = builder.pair(key, item);
        }
    }
    builder.finish()
}

/// The value at the start of `text` and what follows it.
fn item(text: &'static str) -> (TreeItem, &'static str) {
    if let Some(rest) = text.strip_prefix('"') {
        let end = rest
            .find('"')
            .unwrap_or_else(|| panic!("an open string: `{text}`"));
        return (TreeItem::text(&rest[..end]), &rest[end + 1..]);
    }
    if let Some(rest) = text.strip_prefix("true") {
        return (TreeItem::boolean(true), rest);
    }
    if let Some(rest) = text.strip_prefix("false") {
        return (TreeItem::boolean(false), rest);
    }
    if let Some(mut rest) = text.strip_prefix('[') {
        let mut items = Vec::new();
        while !rest.starts_with(']') {
            let (next, after) = item(rest);
            items.push(next);
            rest = after.strip_prefix(", ").unwrap_or(after);
        }
        return (TreeItem::array(items), &rest[1..]);
    }
    if let Some(rest) = text.strip_prefix('{') {
        if let Some(after) = rest.strip_prefix('}') {
            return (TreeItem::inline(Vec::new()), after);
        }
        let mut rest = rest
            .strip_prefix(' ')
            .unwrap_or_else(|| panic!("no space after `{{`: `{text}`"));
        let mut members = Vec::new();
        loop {
            let (key, after) = rest
                .split_once(" = ")
                .unwrap_or_else(|| panic!("no `key = ` in `{rest}`"));
            let (value, after) = item(after);
            members.push((key, value));
            if let Some(next) = after.strip_prefix(", ") {
                rest = next;
            } else if let Some(end) = after.strip_prefix(" }") {
                return (TreeItem::inline(members), end);
            } else {
                panic!("neither `, ` nor ` }}` after a member: `{after}`");
            }
        }
    }
    panic!("a value of another form: `{text}`")
}

/// A finding as the test compares it: the kind and the text its range covers.
type Finding = (&'static str, &'static str);

const KEY_UNKNOWN: &str = "key-unknown";
const KEY_MISSING: &str = "key-missing";
const VALUE_TYPE: &str = "value-type";
const NOT_YET: &str = "not-supported-yet";
const TWIN_NAME: &str = "twin-name-unknown";

/// The value of an effect by safe side as the relay file writes it.
const BY_SIDE: &str = "{ toward_safe = \"de_energize\", otherwise = \"energize\" }";

/// Each file, with every finding of the stage-1 decoder in the decoder's order (the order of
/// their ranges, `hbs_catalog.md` 5.4). Nothing below a `[group.*]` table is read, so the
/// group members are not among them; a twin entry of a member the decoder did not read is
/// `twin-name-unknown`.
fn answers() -> [(&'static str, &'static str, Vec<Finding>); 6] {
    let masked = "\"memory[{addr}] & {mask}\"";
    let mut debugger = vec![
        // The safe declaration by position: no `verb` and no `confirm` in `[safe]`.
        (KEY_MISSING, "[safe]"),
        (KEY_MISSING, "[safe]"),
        (KEY_UNKNOWN, "default"),
        (KEY_UNKNOWN, "position"),
        (KEY_UNKNOWN, "confirmed_by"),
        (KEY_UNKNOWN, "confirmed_by"),
        (KEY_UNKNOWN, "confirmed_by"),
        (NOT_YET, "\"(halt|run)\""),
        (KEY_UNKNOWN, "confirmed_by"),
        (KEY_UNKNOWN, "confirmed_by"),
        (KEY_UNKNOWN, "timing"),
        (KEY_UNKNOWN, "timed_by"),
    ];
    // The `address` parameters of the four writes and the two breakpoints.
    debugger.extend([(NOT_YET, "\"address\""); 6]);
    debugger.push((KEY_UNKNOWN, "not_known"));
    // A level of one value written with `type`, and its parameters.
    for reading in [
        "[reading.read8]",
        "[reading.read16]",
        "[reading.read32]",
        "[reading.read64]",
        "[reading.reg]",
    ] {
        debugger.extend([
            (KEY_MISSING, reading),
            (KEY_UNKNOWN, "type"),
            (KEY_UNKNOWN, "param"),
        ]);
    }
    debugger.extend([
        (NOT_YET, "\"event\""),
        (NOT_YET, "group"),
        (KEY_UNKNOWN, "groups"),
        (KEY_UNKNOWN, "table"),
        (KEY_UNKNOWN, "emit"),
        (TWIN_NAME, "load"),
        (VALUE_TYPE, masked),
        (VALUE_TYPE, masked),
        (VALUE_TYPE, masked),
        (VALUE_TYPE, masked),
        (TWIN_NAME, "image"),
        (TWIN_NAME, "var"),
        (VALUE_TYPE, "\"symbol[{name}]\""),
    ]);
    [
        (
            "supply",
            TEXT_STD_SUPPLY,
            vec![
                (KEY_UNKNOWN, "confirmed_by"),
                (KEY_UNKNOWN, "confirmed_by"),
                (KEY_UNKNOWN, "pair"),
                (KEY_UNKNOWN, "confirmed_by"),
                (KEY_UNKNOWN, "pair"),
                (KEY_UNKNOWN, "not_known"),
                (NOT_YET, "group"),
                (KEY_UNKNOWN, "groups"),
                (TWIN_NAME, "set_ovp"),
                (TWIN_NAME, "set_ocp"),
                (TWIN_NAME, "clear_trip"),
                (TWIN_NAME, "arm"),
                (TWIN_NAME, "kick"),
                (TWIN_NAME, "sense"),
                (KEY_UNKNOWN, "rating"),
                (KEY_UNKNOWN, "rule"),
            ],
        ),
        (
            "relay",
            TEXT_STD_RELAY,
            vec![
                (KEY_MISSING, "safe"),
                (KEY_MISSING, "safe"),
                (KEY_UNKNOWN, "position"),
                (VALUE_TYPE, BY_SIDE),
                (KEY_UNKNOWN, "confirmed_by"),
                (KEY_UNKNOWN, "pair"),
                (VALUE_TYPE, BY_SIDE),
                (KEY_UNKNOWN, "confirmed_by"),
                (KEY_UNKNOWN, "pair"),
                (KEY_UNKNOWN, "not_known"),
                (NOT_YET, "group"),
                (KEY_UNKNOWN, "groups"),
                (TWIN_NAME, "pulse"),
                (KEY_UNKNOWN, "later"),
            ],
        ),
        ("debugger", TEXT_STD_DEBUGGER, debugger),
        (
            "console",
            TEXT_STD_CONSOLE,
            vec![
                (NOT_YET, "\"bytes\""),
                (KEY_UNKNOWN, "confirmed_by"),
                (NOT_YET, "\"event\""),
                (NOT_YET, "\"event\""),
                (KEY_UNKNOWN, "stream"),
                (NOT_YET, "group"),
                (KEY_UNKNOWN, "streams"),
            ],
        ),
        (
            "can",
            TEXT_STD_CAN,
            vec![
                (NOT_YET, "\"bytes\""),
                (KEY_UNKNOWN, "confirmed_by"),
                (NOT_YET, "\"event\""),
                (KEY_UNKNOWN, "stream"),
                (NOT_YET, "group"),
                (KEY_UNKNOWN, "streams"),
            ],
        ),
        (
            "raw",
            TEXT_STD_RAW,
            vec![
                // `safe = "none"` and `twin = "none"`.
                (VALUE_TYPE, "\"none\""),
                (VALUE_TYPE, "\"none\""),
                (NOT_YET, "\"bytes\""),
                (NOT_YET, "\"bytes\""),
                (KEY_UNKNOWN, "output"),
            ],
        ),
    ]
}

/// 16.12: no file gives a value with a part left out; the findings are the keys of contract 24
/// the stage-1 decoder does not take, each with its stage-1 answer.
#[test]
fn the_stage_one_decoder_gives_no_std_type_and_says_why() {
    let mut found = Vec::new();
    let mut expected = Vec::new();
    for (label, text, findings) in answers() {
        let decoded = decode_type(&tree_of(label, text), &UnitTable::product());
        assert_eq!(decoded.value, None, "{label}");
        let given: Vec<Finding> = decoded
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.kind.0, covered(text, diagnostic.range)))
            .collect();
        found.push((label, given));
        expected.push((label, findings));
    }
    assert_eq!(found, expected);
}
