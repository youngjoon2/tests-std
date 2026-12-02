//! The expectations of `keymap.cases` run against the code (`hbs_keymap.md` 13.2, 14 item 2):
//! for each key file, the tree built by hand (`trees`) is decoded and the effective table over
//! the hand catalog is computed; the file error, each row's outcome with its header line and
//! reason, the unknown entries, the table against the base and the conflicts must be exactly
//! what the case expects, nothing more. The CRLF version of a file named by a `crlf` line has
//! the expectations of its case. The two expectations that are errors of `parse_toml`
//! (`syntax.keymap.toml` and the `literal` line) are not reachable without `hbs_files`; the
//! test checks that they are the only ones left out.

mod trees;

use std::collections::BTreeSet;

use hbs_keymap::{
    Catalog, EffectiveTable, KEYMAP_ROWS_MAX, KeymapFileError, LOCKED_KEYS, RowOutcome, UserKeymap,
    decode_keymap, effective,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem};
use hbs_schema::{Tree, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

use crate::fixtures::{CASES, FILES, Records, records};
use crate::support::{Named, hand_catalog, hand_lines, keys, named};

/// The line (from 1) that the byte `at` of `text` is on.
fn line_of(text: &str, at: usize) -> usize {
    text.as_bytes()
        .iter()
        .take(at)
        .filter(|byte| **byte == b'\n')
        .count()
        + 1
}

fn file_text(name: &str) -> &'static str {
    match FILES.iter().find(|(file, _)| *file == name) {
        Some((_, text)) => text,
        None => panic!("{name} is a key file of the folder"),
    }
}

/// A binding named by three fields of a case line.
fn binding_named(
    keys_text: &str,
    action: &str,
    context: &str,
    at: usize,
) -> (String, String, String) {
    assert_eq!(
        crate::support::keys(keys_text).canonical(),
        keys_text,
        "line {at}: the cases write canonical keys"
    );
    (keys_text.to_owned(), action.to_owned(), context.to_owned())
}

fn short(named: &Named) -> (String, String, String) {
    (named.0.clone(), named.1.clone(), named.2.name().to_owned())
}

/// The cases of `keymap.cases` with their expectation records, and the `crlf` and `literal`
/// lines.
struct ParsedCases<'a> {
    cases: Vec<(&'a str, Records<'a>)>,
    crlf: Vec<(&'a str, &'a str)>,
    literals: Vec<(&'a str, &'a str)>,
}

fn parsed_cases() -> ParsedCases<'static> {
    let mut parsed = ParsedCases {
        cases: Vec::new(),
        crlf: Vec::new(),
        literals: Vec::new(),
    };
    for (at, fields) in records(CASES, "hbs-keymap-cases 1") {
        match fields.as_slice() {
            ["catalog", _] => {}
            ["case", name] => parsed.cases.push((name, Vec::new())),
            ["crlf", file, case] => parsed.crlf.push((file, case)),
            ["literal", name, _, error] => parsed.literals.push((name, error)),
            _ => match parsed.cases.last_mut() {
                Some((_, lines)) => lines.push((at, fields)),
                None => panic!("line {at}: an expectation before the first case"),
            },
        }
    }
    parsed
}

/// Checks one case: the decoded tree of `text` and its table over `catalog` against the
/// expectation records.
fn check_case(catalog: &Catalog, case: &str, text: &str, tree: &Tree, expected: &Records) {
    let base = effective(catalog, None);
    let decoded = decode_keymap(tree, text);
    let file_lines: Vec<&(usize, Vec<&str>)> = expected
        .iter()
        .filter(|(_, fields)| fields.first() == Some(&"file"))
        .collect();
    if let [(at, fields)] = file_lines.as_slice() {
        let error = match &decoded {
            Err(error) => error,
            Ok(user) => {
                panic!("{case} (line {at}): a file error is expected, the rows are {user:?}")
            }
        };
        assert_eq!(error.as_str(), fields[1], "{case}: the file error");
        let raw = match error {
            KeymapFileError::VersionMissing | KeymapFileError::TooManyRows { .. } => "-".to_owned(),
            KeymapFileError::VersionUnknown { raw, range }
            | KeymapFileError::NotRows { raw, range, .. } => {
                assert_eq!(
                    text.get(range.start..range.end),
                    Some(raw.as_str()),
                    "{case}: the raw value is the text at its range"
                );
                raw.clone()
            }
        };
        assert_eq!(raw, fields[2], "{case}: the raw value of the file error");
        assert_eq!(
            expected.len(),
            1,
            "{case}: a file error has no other expectation"
        );
        return;
    }
    assert!(file_lines.is_empty(), "{case}: one file line at most");
    let user = match decoded {
        Ok(user) => user,
        Err(error) => panic!("{case}: decoded without a file error, got {error:?}"),
    };
    let table = effective(catalog, Some(&user));
    check_rows(case, text, &user, &table, expected);
    check_unknown(case, text, &user, expected);
    check_bindings(case, &base, &table, expected);
    check_conflicts(case, &table, expected);
}

/// The outcome of each row, with its kind, index, header line and reason, in the order of the
/// file's rows (all `bind` rows, then all `unbind` rows).
fn check_rows(
    case: &str,
    text: &str,
    user: &UserKeymap,
    table: &EffectiveTable,
    expected: &Records,
) {
    assert_eq!(
        table.rows().len(),
        user.rows.len(),
        "{case}: one outcome per row"
    );
    let actual: Vec<Vec<String>> = user
        .rows
        .iter()
        .zip(table.rows())
        .map(|(row, outcome)| {
            let (reference, word, reason) = match outcome {
                RowOutcome::Applied(reference) => (reference, "applied", "-".to_owned()),
                RowOutcome::NoEffect { row, reason } => (row, "no-effect", reason.spelling()),
                RowOutcome::NotApplied { row, reason } => (row, "not-applied", reason.spelling()),
            };
            assert_eq!(
                (reference.kind, reference.index),
                (row.kind, row.index),
                "{case}: the outcome names its row"
            );
            vec![
                row.kind.as_str().to_owned(),
                row.index.to_string(),
                line_of(text, row.range.start).to_string(),
                word.to_owned(),
                reason,
            ]
        })
        .collect();
    let wanted: Vec<Vec<String>> = expected
        .iter()
        .filter(|(_, fields)| fields.first() == Some(&"row"))
        .map(|(_, fields)| {
            fields[1..]
                .iter()
                .map(|field| (*field).to_owned())
                .collect()
        })
        .collect();
    assert_eq!(actual, wanted, "{case}: the rows");
}

/// The entries kept as unknown, at the root and in the rows, each the text at its range.
fn check_unknown(case: &str, text: &str, user: &UserKeymap, expected: &Records) {
    let mut actual = Vec::new();
    for entry in &user.unknown {
        assert_eq!(
            text.get(entry.range.start..entry.range.end),
            Some(entry.raw.as_str())
        );
        actual.push(vec![
            "root".to_owned(),
            entry.key.clone(),
            entry.raw.clone(),
        ]);
    }
    for row in &user.rows {
        for entry in &row.unknown {
            assert_eq!(
                text.get(entry.range.start..entry.range.end),
                Some(entry.raw.as_str())
            );
            actual.push(vec![
                row.kind.as_str().to_owned(),
                row.index.to_string(),
                entry.key.clone(),
                entry.raw.clone(),
            ]);
        }
    }
    let wanted: Vec<Vec<String>> = expected
        .iter()
        .filter(|(_, fields)| fields.first() == Some(&"unknown"))
        .map(|(_, fields)| {
            fields[1..]
                .iter()
                .map(|field| (*field).to_owned())
                .collect()
        })
        .collect();
    assert_eq!(actual, wanted, "{case}: the unknown entries");
}

/// The table is the base less the removed bindings, with the added ones after the kept defaults
/// and before the locked ones, in the order the case lists them.
fn check_bindings(case: &str, base: &EffectiveTable, table: &EffectiveTable, expected: &Records) {
    let mut removed = BTreeSet::new();
    let mut added = Vec::new();
    for (at, fields) in expected {
        match fields.as_slice() {
            ["removed", k, a, c] => {
                removed.insert(binding_named(k, a, c, *at));
            }
            ["added", k, a, c, "user"] => added.push(binding_named(k, a, c, *at)),
            _ => {}
        }
    }
    let base: Vec<Named> = base.bindings().iter().map(named).collect();
    let (locked, defaults): (Vec<Named>, Vec<Named>) = base
        .into_iter()
        .partition(|binding| binding.3.as_str() == "locked");
    let mut wanted: Vec<(String, String, String, String)> = Vec::new();
    let mut seen_removed = 0;
    for binding in &defaults {
        if removed.contains(&short(binding)) {
            seen_removed += 1;
            continue;
        }
        let (k, a, c) = short(binding);
        wanted.push((k, a, c, binding.3.as_str().to_owned()));
    }
    assert_eq!(
        seen_removed,
        removed.len(),
        "{case}: every removed binding is a default"
    );
    wanted.extend(
        added
            .into_iter()
            .map(|(k, a, c)| (k, a, c, "user".to_owned())),
    );
    for binding in &locked {
        let (k, a, c) = short(binding);
        wanted.push((k, a, c, "locked".to_owned()));
    }
    let actual: Vec<(String, String, String, String)> = table
        .bindings()
        .iter()
        .map(|binding| {
            let named = named(binding);
            let (k, a, c) = short(&named);
            (k, a, c, named.3.as_str().to_owned())
        })
        .collect();
    assert_eq!(actual, wanted, "{case}: the table");
}

/// A binding named by its keys, action and context name.
type Triple = (String, String, String);

/// The conflicts, as a set of kind and the two bindings named.
fn check_conflicts(case: &str, table: &EffectiveTable, expected: &Records) {
    let name_at = |at: usize| match table.bindings().get(at) {
        Some(binding) => short(&named(binding)),
        None => panic!("{case}: a conflict names binding {at}, which the table does not hold"),
    };
    let actual: BTreeSet<(String, Triple, Triple)> = table
        .conflicts()
        .iter()
        .map(|conflict| {
            (
                conflict.kind.as_str().to_owned(),
                name_at(conflict.first),
                name_at(conflict.second),
            )
        })
        .collect();
    assert_eq!(
        actual.len(),
        table.conflicts().len(),
        "{case}: a conflict twice"
    );
    let wanted: BTreeSet<(String, Triple, Triple)> = expected
        .iter()
        .filter_map(|(at, fields)| match fields.as_slice() {
            ["conflict", kind, k1, a1, c1, k2, a2, c2] => Some((
                (*kind).to_owned(),
                binding_named(k1, a1, c1, *at),
                binding_named(k2, a2, c2, *at),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(actual, wanted, "{case}: the conflicts");
}

/// Every case of `keymap.cases` holds against the code, and the CRLF version of a `crlf` file
/// holds its case's expectations. Catches a wrong reason or check order, a row decoded at the
/// wrong place, an unknown entry dropped, a binding added or removed that the case does not
/// expect (or in another order), a conflict missing, extra or with its bindings swapped, and a
/// decoder that reads the line endings.
#[test]
fn every_case_holds() {
    let catalog = hand_catalog();
    let parsed = parsed_cases();
    let mut checked = 0;
    let mut left_out = Vec::new();
    for (case, expected) in &parsed.cases {
        let text = file_text(case);
        match trees::tree(case, text) {
            Some(tree) => {
                check_case(&catalog, case, text, &tree, expected);
                checked += 1;
            }
            None => left_out.push((*case, expected.clone())),
        }
    }
    // Only the syntax error of parse_toml is left out here; hbs_files reaches it.
    assert_eq!(left_out.len(), 1, "one case is left out");
    let (case, expected) = &left_out[0];
    assert_eq!(*case, "syntax.keymap.toml");
    assert_eq!(
        expected
            .iter()
            .map(|(_, fields)| fields.clone())
            .collect::<Vec<_>>(),
        vec![vec!["file", "syntax", "-"]]
    );
    assert_eq!(checked, FILES.len() - 1);
    assert!(
        parsed.literals.iter().all(|(_, error)| *error == "syntax"),
        "the literal lines are errors of parse_toml"
    );

    assert!(!parsed.crlf.is_empty());
    for (file, case) in &parsed.crlf {
        let crlf = file_text(file).replace('\n', "\r\n");
        let Some(tree) = trees::tree(file, &crlf) else {
            panic!("{file} has a tree");
        };
        let Some((_, expected)) = parsed.cases.iter().find(|(name, _)| name == case) else {
            panic!("{case} is a case");
        };
        check_case(&catalog, case, &crlf, &tree, expected);
    }
}

/// The base table is the defaults of `catalog.lines` in their order, each `default` or
/// `fixed`, then its locked lines; the locked keys are `LOCKED_KEYS` read by the grammar.
/// Catches a catalog that reorders, drops or rewrites the declared defaults, and locked
/// bindings other than the hand lines.
#[test]
fn the_base_table_is_the_hand_catalog() {
    let lines = hand_lines();
    let table = effective(&hand_catalog(), None);
    let wanted: Vec<(String, String, String, String)> = lines
        .defaults
        .iter()
        .map(|decl| {
            (
                keys(&decl.keys).canonical(),
                decl.action.as_str().to_owned(),
                decl.context.name().to_owned(),
                if decl.fixed { "fixed" } else { "default" }.to_owned(),
            )
        })
        .chain(lines.locked.iter().map(|(k, a, c)| {
            (
                k.clone(),
                a.clone(),
                c.name().to_owned(),
                "locked".to_owned(),
            )
        }))
        .collect();
    let actual: Vec<(String, String, String, String)> = table
        .bindings()
        .iter()
        .map(|binding| {
            let named = named(binding);
            let (k, a, c) = short(&named);
            (k, a, c, named.3.as_str().to_owned())
        })
        .collect();
    assert_eq!(actual, wanted);
    assert!(table.rows().is_empty());
    assert!(
        table.conflicts().is_empty(),
        "the hand catalog has no conflict"
    );
    assert_eq!(keys(LOCKED_KEYS).canonical(), "ctrl-shift-f12");
}

/// A file of `count` rows: `binds` `[[bind]]` rows, then the rest as `[[unbind]]` rows, its
/// text and its tree built by hand.
fn many_rows(binds: usize, count: usize) -> (String, Tree) {
    let mut text = String::from("version = 1\n");
    for at in 0..count {
        let kind = if at < binds { "bind" } else { "unbind" };
        text.push_str(&format!(
            "\n[[{kind}]]\nkey = \"ctrl-alt-q\"\naction = \"shell.problems.show\"\n"
        ));
    }
    let mut builder = TreeBuilder::new("many rows", &text).pair("version", TreeItem::integer(1));
    for at in 0..count {
        let kind = if at < binds { "bind" } else { "unbind" };
        builder = builder
            .array_header(&[kind])
            .pair("key", TreeItem::text("ctrl-alt-q"))
            .pair("action", TreeItem::text("shell.problems.show"));
    }
    let tree = builder.finish();
    (text, tree)
}

/// `too-many-rows` (7.4): 2049 rows (binds and unbinds together) are refused with the count and
/// the limit; 2048 are read. Catches a limit off by one, a limit per array, and a limit that
/// counts only one kind.
#[test]
fn more_rows_than_the_limit_is_a_file_error() {
    assert_eq!(KEYMAP_ROWS_MAX, 2048);
    let (text, tree) = many_rows(1500, 2049);
    assert_eq!(
        decode_keymap(&tree, &text),
        Err(KeymapFileError::TooManyRows {
            count: 2049,
            limit: 2048
        })
    );
    let (text, tree) = many_rows(2049, 2049);
    assert!(matches!(
        decode_keymap(&tree, &text),
        Err(KeymapFileError::TooManyRows { count: 2049, .. })
    ));
    let (text, tree) = many_rows(1000, 2048);
    let Ok(user) = decode_keymap(&tree, &text) else {
        panic!("2048 rows are read");
    };
    assert_eq!(user.rows.len(), 2048);
    assert_eq!(
        user.rows
            .iter()
            .filter(|row| row.kind.as_str() == "unbind")
            .count(),
        1048
    );
}

fn value(range: (usize, usize), kind: TreeKind) -> TreeValue {
    TreeValue {
        range: ByteRange {
            start: range.0,
            end: range.1,
        },
        kind,
    }
}

/// `bind` written as an inline array (`bind = [{ .. }]`, `bind = []`) or as a table
/// (`[bind]`) is `not-rows` with the value as written: only an array of tables written with
/// headers holds rows, the form the key editor can change row by row. Catches a decoder that
/// takes any array of tables, and one that takes an empty array as no rows.
#[test]
fn rows_are_only_an_array_of_tables_with_headers() {
    // version = 1␊bind = [{ key = "ctrl-k", action = "shell.run.start" }]␊
    let text = "version = 1\nbind = [{ key = \"ctrl-k\", action = \"shell.run.start\" }]\n";
    let tree = TreeBuilder::new("inline rows", text)
        .pair("version", TreeItem::integer(1))
        .pair(
            "bind",
            TreeItem::array(vec![TreeItem::inline(vec![
                ("key", TreeItem::text("ctrl-k")),
                ("action", TreeItem::text("shell.run.start")),
            ])]),
        )
        .finish();
    let Err(KeymapFileError::NotRows { kind, raw, .. }) = decode_keymap(&tree, text) else {
        panic!("an inline array of tables is not rows");
    };
    assert_eq!(kind.as_str(), "bind");
    assert_eq!(raw, "[{ key = \"ctrl-k\", action = \"shell.run.start\" }]");

    let text = "version = 1\nunbind = []\n";
    let tree = TreeBuilder::new("empty rows", text)
        .pair("version", TreeItem::integer(1))
        .pair("unbind", TreeItem::array(Vec::new()))
        .finish();
    assert_eq!(
        decode_keymap(&tree, text).map_err(|error| error.as_str()),
        Err("not-rows")
    );

    let text = "version = 1\n[bind]\nkey = \"ctrl-k\"\n";
    let tree = TreeBuilder::new("table", text)
        .pair("version", TreeItem::integer(1))
        .header(&["bind"])
        .pair("key", TreeItem::text("ctrl-k"))
        .finish();
    let Err(KeymapFileError::NotRows { raw, .. }) = decode_keymap(&tree, text) else {
        panic!("a table is not rows");
    };
    assert_eq!(raw, "[bind]");
}

/// The file errors come in the order of 7.4: no version, a version that is not 1, `bind` then
/// `unbind` not rows, too many rows. Catches a check order that names a later error first.
#[test]
fn file_errors_come_in_their_order() {
    let text_value = |raw: &str| TreeKind::Text(raw.to_owned());
    let tree = |entries: Vec<(&str, TreeValue)>| Tree {
        root: TreeTable {
            range: ByteRange { start: 0, end: 40 },
            entries: entries
                .into_iter()
                .map(|(key, value)| hbs_schema::TreeEntry {
                    key: key.to_owned(),
                    key_range: ByteRange { start: 0, end: 0 },
                    value,
                })
                .collect(),
        },
    };
    let source = "2 \"x\" \"y\" 1";
    let version_two = value((0, 1), TreeKind::Integer(2));
    let version_one = value((10, 11), TreeKind::Integer(1));
    let bad_bind = value((2, 5), text_value("x"));
    let bad_unbind = value((6, 9), text_value("y"));
    // No version: whatever else is wrong.
    assert_eq!(
        decode_keymap(&tree(vec![("bind", bad_bind.clone())]), source),
        Err(KeymapFileError::VersionMissing)
    );
    assert_eq!(
        decode_keymap(
            &tree(vec![("bind", bad_bind.clone()), ("version", version_two)]),
            source
        )
        .map_err(|error| error.as_str()),
        Err("version-unknown")
    );
    let Err(KeymapFileError::NotRows { kind, raw, .. }) = decode_keymap(
        &tree(vec![
            ("unbind", bad_unbind.clone()),
            ("bind", bad_bind),
            ("version", version_one.clone()),
        ]),
        source,
    ) else {
        panic!("not rows");
    };
    assert_eq!((kind.as_str(), raw.as_str()), ("bind", "\"x\""));
    let Err(KeymapFileError::NotRows { kind, .. }) = decode_keymap(
        &tree(vec![("unbind", bad_unbind), ("version", version_one)]),
        source,
    ) else {
        panic!("not rows");
    };
    assert_eq!(kind.as_str(), "unbind");
    // A version written as a float or a boolean is no version 1.
    for kind in [TreeKind::Bool(true), TreeKind::Other { raw: "1.0".into() }] {
        assert_eq!(
            decode_keymap(&tree(vec![("version", value((0, 1), kind))]), source)
                .map_err(|error| error.as_str()),
            Err("version-unknown")
        );
    }
}
