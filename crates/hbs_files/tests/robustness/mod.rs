//! Guarantees 1 to 3 of `hbs_files.md` 7 over many inputs: every cut, every deleted byte
//! and many replaced bytes of the five files and of the range examples. `parse_toml` answers
//! without a panic, answers the same twice, and every tree it gives keeps the range rules'
//! invariants. The inputs are enumerated, not drawn, so a failure names its input and there is
//! no failure file to keep.

use std::collections::HashSet;

use hbs_bench::fixtures::{
    TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, TEXT_SIM_BOARD_A, TEXT_SIM_BOARD_A_FOREIGN,
};
use hbs_catalog::fixtures::TEXT_SUPPLY_V1;
use hbs_files::{TomlError, parse_toml};
use hbs_schema::{TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

const EXAMPLES: [&str; 9] = [
    "[a.x]\n[b]\n[a.y]\n[a]\nk = 1\n",
    "[[rule]]\nafter = \"300 ms\"\n[[rule]]\nafter = \"1 s\"\n",
    "p = { x = 1, y = [2, 3], a.b = 'q' }\n",
    "[ \"a b\" . 'c' ]\nk = 1\n",
    "[[r]]\n[r.s.t]\n[[r]]\n[r.s.t]\n[r.s]\n",
    "[f]\na.c = 1\n[f.a.t]\ns = true\n",
    "a.b = 1\na.c = 2\nd = 1979-05-27\n",
    "\u{feff}name = \"x\" # c\r\n",
    "[a.b.c]\n[a.b]\n[a]\nm = \"\"\"\nx\n\"\"\"\n",
];

/// Bytes that change the structure most when put in place of another.
const MARKS: [u8; 12] = [
    b'[', b']', b'{', b'=', b'.', b',', b'"', b'\'', b'\n', b'#', b'a', 0xFF,
];

#[test]
fn every_cut_and_every_changed_byte_is_answered_and_keeps_the_invariants() {
    let texts: Vec<&str> = [
        TEXT_DUT_BOARD_A,
        TEXT_SIM_BOARD_A,
        TEXT_DUT_BOARD_A_FOREIGN,
        TEXT_SIM_BOARD_A_FOREIGN,
        TEXT_SUPPLY_V1,
    ]
    .into_iter()
    .chain(EXAMPLES)
    .collect();
    let mut trees = 0;
    for text in texts {
        let bytes = text.as_bytes();
        for length in 0..=bytes.len() {
            trees += check(&bytes[..length]);
        }
        for at in 0..bytes.len() {
            let mut deleted = bytes.to_vec();
            deleted.remove(at);
            trees += check(&deleted);
            for mark in MARKS {
                if bytes[at] != mark {
                    let mut replaced = bytes.to_vec();
                    replaced[at] = mark;
                    trees += check(&replaced);
                }
            }
        }
    }
    // The sweep reached trees, not only refusals.
    assert!(trees > 1000, "only {trees} inputs were read into trees");
}

/// Reads `bytes` twice and checks the answer. Returns 1 for a tree, 0 for a refusal.
fn check(bytes: &[u8]) -> usize {
    let shown = String::from_utf8_lossy(bytes);
    let answer = parse_toml(bytes);
    assert_eq!(
        answer,
        parse_toml(bytes),
        "not the same answer twice: {shown:?}"
    );
    match answer {
        Ok(tree) => {
            assert_eq!(tree.root.range, span(0, bytes.len()), "{shown:?}");
            let Ok(text) = std::str::from_utf8(bytes) else {
                panic!("a tree from bytes that are not UTF-8: {shown:?}");
            };
            table(&tree.root, text);
            1
        }
        Err(TomlError::InvalidUtf8 { valid_up_to }) => {
            let Err(error) = std::str::from_utf8(bytes) else {
                panic!("UTF-8 refused as not UTF-8: {shown:?}");
            };
            assert_eq!(valid_up_to, error.valid_up_to(), "{shown:?}");
            0
        }
        // The message is the parser's own and may be empty (a document cut after `=`).
        Err(TomlError::Syntax { range, .. }) => {
            if let Some(range) = range {
                assert!(within(range, bytes.len()), "{shown:?}: {range:?}");
            }
            0
        }
    }
}

/// One table: no key twice (FB-9), the keys in the order they are written (rule 8), each key
/// where it is written (rule 1), each value as described below.
fn table(table: &TreeTable, text: &str) {
    let mut keys = HashSet::new();
    let mut last_start = None;
    for TreeEntry {
        key,
        key_range,
        value,
    } in &table.entries
    {
        assert!(
            keys.insert(key.as_str()),
            "the key {key:?} twice in {text:?}"
        );
        assert!(within(*key_range, text.len()), "{key:?} in {text:?}");
        if let Some(last) = last_start {
            assert!(key_range.start > last, "{key:?} out of order in {text:?}");
        }
        last_start = Some(key_range.start);
        let written = &text[key_range.start..key_range.end];
        match written.as_bytes().first() {
            Some(b'"') | Some(b'\'') => {
                assert!(
                    written.len() >= 2 && written.ends_with(&written[..1]),
                    "{written:?}"
                );
            }
            _ => assert_eq!(written, key, "a bare key is written as it reads: {text:?}"),
        }
        self::value(value, *key_range, text);
    }
}

/// A value: scalars cover their token (rule 2), arrays and inline tables their brackets
/// (rule 3), header tables their header (rule 4), parents their key (rule 5), arrays of
/// tables their first header (rule 6).
fn value(value: &TreeValue, key_range: ByteRange, text: &str) {
    let range = value.range;
    assert!(within(range, text.len()), "{range:?} in {text:?}");
    let written = &text[range.start..range.end];
    match &value.kind {
        TreeKind::Text(_) => assert!(
            written.starts_with(['"', '\'']) && written.len() >= 2,
            "{written:?}"
        ),
        TreeKind::Integer(_) | TreeKind::Bool(_) => assert!(!written.is_empty()),
        TreeKind::Other { raw } => assert_eq!(raw, written),
        TreeKind::Array(items) => {
            let headers = written.starts_with("[[") && written.ends_with("]]");
            assert!(
                headers || (written.starts_with('[') && written.ends_with(']')),
                "{written:?}"
            );
            for item in items {
                self::value(item, key_range, text);
            }
        }
        TreeKind::Table(inner) => {
            assert_eq!(inner.range, range, "a table value and its table differ");
            let parent = range == key_range;
            let bracketed = (written.starts_with('[') && written.ends_with(']'))
                || (written.starts_with('{') && written.ends_with('}'));
            assert!(parent || bracketed, "{written:?} in {text:?}");
            table(inner, text);
        }
    }
}

fn within(range: ByteRange, length: usize) -> bool {
    range.start <= range.end && range.end <= length
}

fn span(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}
