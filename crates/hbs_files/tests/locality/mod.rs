//! The locality property of the range patches (ACC-2.3, `hbs_files.md` 21): for every schema of
//! contract 23 (profile, bench, manifest, project, simulation model, type file) and every
//! reachable scalar path, `parse_toml` of the patched bytes is the old tree except at the
//! target, every range after the patch moved by the length difference, and the byte order mark
//! and every line break outside the patch kept byte for byte. The same holds for an inserted
//! key in every table that takes one, every removed pair and an appended table, and every
//! table that cannot take an edit refuses it.
//!
//! The documents are generated from the key words of each schema in every written form TOML
//! has: header tables (a parent named before its own header included), arrays of tables,
//! dotted keys, inline tables, arrays over several lines, the four string forms with escapes and
//! Hangul, every integer form, floats and dates, comments after pairs and on their own lines,
//! blank lines, indentation, LF, CRLF and both mixed, a byte order mark and a missing last
//! line break. The data files of the repository are run through the same checks, every path of
//! each.
//!
//! The row patches of `hbs_files.md` 42 run over every root array of tables of the same
//! documents (and of key files made of `[[bind]]` and `[[unbind]]` rows): every row removed,
//! every scalar of every row set, a row appended to each array and to a new one. The parsed
//! result is the old tree but for the target row (the rows after a removed one move up by one);
//! and on the generated documents the bytes after the patch are the document's own lines with
//! the row's lines taken out, the value line written again or the new lines added, each line
//! with its own line break (comments, blank lines, CRLF, a byte order mark and a missing last
//! line break included). A row removed and the same row appended again gives the bytes back
//! (ruling J139).

use hbs_files::{
    PatchError, TomlScalar, parse_toml, patch_append_row, patch_append_table, patch_insert_key,
    patch_remove_key, patch_remove_row, patch_set_row_value, patch_set_value,
};
use hbs_schema::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::{ByteRange, Patch};
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

const BOM: &[u8] = b"\xEF\xBB\xBF";

// ---- the documents ----------------------------------------------------------------------

/// A value as written.
#[derive(Clone, Debug)]
enum Val {
    Basic(String),
    Literal(String),
    Multi(String),
    Raw(&'static str),
    Array(Vec<Val>, bool),
    Inline(Vec<(&'static str, Val)>),
}

/// One line of a section.
#[derive(Clone, Debug)]
enum Line {
    Pair {
        key: Vec<&'static str>,
        value: Val,
        indent: bool,
        tight: bool,
        comment: bool,
    },
    Comment,
    Blank,
}

/// A section: the root (no header), a header table or an element of an array of tables.
#[derive(Clone, Debug)]
struct Section {
    header: Option<(Vec<&'static str>, bool)>,
    comment: bool,
    lines: Vec<Line>,
}

/// A table of a schema: its name, the names of its sub-tables (none: the table has its own
/// header only) and the keys of its pairs.
#[derive(Debug)]
struct TableSpec {
    name: &'static str,
    children: &'static [&'static str],
    keys: &'static [&'static str],
}

/// The words of one schema: the root keys, the tables, and the arrays of tables with their
/// keys, and how many rows of those arrays a document may have at most. The words are chosen so
/// that no key is also a table name.
#[derive(Debug)]
struct Schema {
    root: &'static [&'static str],
    tables: &'static [TableSpec],
    arrays: &'static [(&'static str, &'static [&'static str])],
    rows: usize,
}

const PROFILE: Schema = Schema {
    root: &[
        "schema",
        "name",
        "sim",
        "extends",
        "procedures",
        "features",
        "safe_order",
        "pause_limit",
    ],
    tables: &[
        TableSpec {
            name: "rail",
            children: &["vbat", "kl30"],
            keys: &["nominal", "min", "max", "max_current"],
        },
        TableSpec {
            name: "role",
            children: &["main", "probe"],
            keys: &["type", "feeds", "switches", "safe", "flash_regions"],
        },
        TableSpec {
            name: "limit",
            children: &["fan_speed"],
            keys: &["max", "min"],
        },
        TableSpec {
            name: "image",
            children: &[],
            keys: &["app", "boot"],
        },
        TableSpec {
            name: "var",
            children: &[],
            keys: &["boot_banner", "alive_id", "이름"],
        },
        TableSpec {
            name: "identify",
            children: &[],
            keys: &["check"],
        },
    ],
    arrays: &[],
    rows: 2,
};

const BENCH: Schema = Schema {
    root: &["schema", "name"],
    tables: &[
        TableSpec {
            name: "device",
            children: &["psu1", "rel1", "can1"],
            keys: &["driver", "address", "unit"],
        },
        TableSpec {
            name: "wiring",
            children: &[],
            keys: &["main", "probe", "bus"],
        },
        TableSpec {
            name: "dut",
            children: &["ecu_a", "ecu_b"],
            keys: &["note"],
        },
    ],
    arrays: &[],
    rows: 2,
};

const MANIFEST: Schema = Schema {
    root: &["id", "version", "host_api", "license", "files"],
    tables: &[],
    arrays: &[
        ("driver", &["id", "implements", "groups", "descriptor"]),
        ("type", &["file"]),
        ("command", &["id", "file"]),
    ],
    rows: 2,
};

const PROJECT: Schema = Schema {
    root: &["schema"],
    tables: &[
        TableSpec {
            name: "pack",
            children: &[],
            keys: &["acme.relay8", "demo", "std"],
        },
        TableSpec {
            name: "type",
            children: &[],
            keys: &["supply", "relay", "demo.fan"],
        },
    ],
    arrays: &[],
    rows: 2,
};

const MODEL: Schema = Schema {
    root: &["schema"],
    tables: &[TableSpec {
        name: "initial",
        children: &["cooler", "main"],
        keys: &["state", "speed"],
    }],
    arrays: &[("rule", &["when", "after", "emit", "put"])],
    rows: 2,
};

/// The user key file (`hbs_keymap.md` 7): rows of two arrays of tables, mixed, and a root key
/// this version does not know; a table with its own header among the rows.
const KEYMAP: Schema = Schema {
    root: &["version", "theme"],
    tables: &[TableSpec {
        name: "note",
        children: &[],
        keys: &["text"],
    }],
    arrays: &[
        ("bind", &["key", "action", "context"]),
        ("unbind", &["key", "action", "context"]),
    ],
    rows: 6,
};

const TYPE_FILE: Schema = Schema {
    root: &[
        "type",
        "title",
        "help",
        "per_channel",
        "limit_kinds",
        "safe",
    ],
    tables: &[
        TableSpec {
            name: "unit",
            children: &["rpm"],
            keys: &["dimension", "factor"],
        },
        TableSpec {
            name: "verb",
            children: &["set", "on", "off"],
            keys: &["effect", "help", "confirmed_by"],
        },
        TableSpec {
            name: "reading",
            children: &["voltage", "state"],
            keys: &["unit", "origin", "class"],
        },
        TableSpec {
            name: "twin",
            children: &["state"],
            keys: &["value", "when"],
        },
    ],
    arrays: &[],
    rows: 2,
};

fn text_of(
    chars: &'static [char],
    length: std::ops::Range<usize>,
) -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(chars), length)
        .prop_map(|chars| chars.into_iter().collect())
}

fn scalar() -> impl Strategy<Value = Val> {
    prop_oneof![
        text_of(
            &[
                'a', 'Z', '0', ' ', '한', '"', '\\', '\n', '\t', 'é', '\u{1}'
            ],
            0..6
        )
        .prop_map(Val::Basic),
        text_of(&['a', ' ', '한', '"', '\\', '.'], 0..6).prop_map(Val::Literal),
        text_of(&['a', ' ', '한', '\n', 'x'], 0..8).prop_map(Val::Multi),
        prop::sample::select(
            &[
                "0",
                "42",
                "-7",
                "+3",
                "1_000",
                "0x1F",
                "0o17",
                "0b101",
                "true",
                "false",
                "1.5",
                "-0.25",
                "inf",
                "nan",
                "6.02e23",
                "1979-05-27",
                "07:32:00",
                "1979-05-27T07:32:00Z",
            ][..]
        )
        .prop_map(Val::Raw),
    ]
}

fn value() -> impl Strategy<Value = Val> {
    prop_oneof![
        4 => scalar(),
        1 => (prop::collection::vec(scalar(), 0..3), any::<bool>())
            .prop_map(|(items, lines)| Val::Array(items, lines)),
        1 => prop::sample::subsequence(&["a", "b", "c"][..], 0..=3)
            .prop_flat_map(|keys| {
                let count = keys.len();
                (Just(keys), prop::collection::vec(scalar(), count))
            })
            .prop_map(|(keys, values)| Val::Inline(keys.into_iter().zip(values).collect())),
    ]
}

/// A comment or a blank line before a pair, or nothing.
fn spacer() -> impl Strategy<Value = Option<Line>> {
    prop_oneof![
        3 => Just(None),
        1 => Just(Some(Line::Comment)),
        1 => Just(Some(Line::Blank)),
    ]
}

/// Pairs of some of `keys` in their order, each maybe after a comment or a blank line, and a
/// dotted group `opt.<k>` (the word `opt` is no key and no table of any schema).
fn pairs(keys: &'static [&'static str]) -> impl Strategy<Value = Vec<Line>> {
    let chosen = prop::sample::subsequence(keys, 0..=keys.len());
    let dotted = prop::sample::subsequence(&["a", "b"][..], 0..=2);
    (chosen, dotted).prop_flat_map(|(chosen, dotted)| {
        let mut keys: Vec<Vec<&'static str>> = chosen.into_iter().map(|key| vec![key]).collect();
        keys.extend(dotted.into_iter().map(|key| vec!["opt", key]));
        let count = keys.len();
        (
            Just(keys),
            prop::collection::vec(
                (
                    value(),
                    any::<bool>(),
                    any::<bool>(),
                    any::<bool>(),
                    spacer(),
                ),
                count,
            ),
            spacer(),
        )
            .prop_map(|(keys, decorated, trailing)| {
                let mut lines = Vec::new();
                for (key, (value, indent, tight, comment, before)) in
                    keys.into_iter().zip(decorated)
                {
                    lines.extend(before);
                    lines.push(Line::Pair {
                        key,
                        value,
                        indent,
                        tight,
                        comment,
                    });
                }
                lines.extend(trailing);
                lines
            })
    })
}

fn section(
    header: Option<(Vec<&'static str>, bool)>,
    keys: &'static [&'static str],
) -> impl Strategy<Value = Section> {
    (pairs(keys), any::<bool>()).prop_map(move |(lines, comment)| Section {
        header: header.clone(),
        comment,
        lines,
    })
}

/// The sections of one table of a schema: its sub-tables, and its own header (maybe after its
/// sub-tables: a parent named before it has its own header).
fn table_sections(spec: &'static TableSpec) -> BoxedStrategy<Vec<Section>> {
    if spec.children.is_empty() {
        return section(Some((vec![spec.name], false)), spec.keys)
            .prop_map(|section| vec![section])
            .boxed();
    }
    let children = prop::sample::subsequence(spec.children, 1..=spec.children.len());
    (children, any::<bool>())
        .prop_flat_map(move |(children, own)| {
            let mut parts: Vec<BoxedStrategy<Section>> = children
                .into_iter()
                .map(|child| section(Some((vec![spec.name, child], false)), spec.keys).boxed())
                .collect();
            if own {
                parts.push(section(Some((vec![spec.name], false)), spec.keys).boxed());
            }
            parts
        })
        .boxed()
}

fn document(schema: &'static Schema) -> impl Strategy<Value = (Vec<Section>, u8, bool, bool)> {
    let tables = prop::sample::subsequence(
        (0..schema.tables.len()).collect::<Vec<_>>(),
        0..=schema.tables.len(),
    )
    .prop_flat_map(move |chosen| {
        chosen
            .into_iter()
            .map(|index| table_sections(&schema.tables[index]))
            .collect::<Vec<_>>()
    });
    let arrays = prop::collection::vec(
        prop::sample::select((0..schema.arrays.len().max(1)).collect::<Vec<_>>()),
        0..=schema.rows,
    )
    .prop_flat_map(move |chosen| {
        chosen
            .into_iter()
            .filter(|index| *index < schema.arrays.len())
            .map(|index| {
                let (name, keys) = schema.arrays[index];
                section(Some((vec![name], true)), keys).boxed()
            })
            .collect::<Vec<_>>()
    });
    (section(None, schema.root), tables, arrays)
        .prop_flat_map(|(root, tables, arrays)| {
            let mut rest: Vec<Section> = tables.into_iter().flatten().collect();
            rest.extend(arrays);
            (Just(root), Just(rest).prop_shuffle())
        })
        .prop_map(|(root, rest)| {
            let mut sections = vec![root];
            sections.extend(rest);
            sections
        })
        .prop_flat_map(|sections| (Just(sections), 0u8..3, any::<bool>(), any::<bool>()))
}

fn key_text(segment: &str) -> String {
    let bare = !segment.is_empty()
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    if bare {
        segment.to_owned()
    } else {
        basic(segment)
    }
}

fn basic(text: &str) -> String {
    let mut written = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => written.push_str("\\\""),
            '\\' => written.push_str("\\\\"),
            '\n' => written.push_str("\\n"),
            '\t' => written.push_str("\\t"),
            '\u{1}' => written.push_str("\\u0001"),
            other => written.push(other),
        }
    }
    written.push('"');
    written
}

/// The text of a value; `line_break` is the one of the document (multi-line forms use it).
fn written(value: &Val, line_break: &str) -> String {
    match value {
        Val::Basic(text) => basic(text),
        Val::Literal(text) => format!("'{text}'"),
        Val::Multi(text) => format!("\"\"\"{line_break}{}\"\"\"", text.replace('\n', line_break)),
        Val::Raw(raw) => (*raw).to_owned(),
        Val::Array(items, false) => {
            let items: Vec<String> = items.iter().map(|item| written(item, line_break)).collect();
            format!("[{}]", items.join(", "))
        }
        Val::Array(items, true) => {
            let mut text = format!("[{line_break}");
            for item in items {
                text.push_str(&format!(
                    "  {},  # 원소{line_break}",
                    written(item, line_break)
                ));
            }
            text.push(']');
            text
        }
        Val::Inline(entries) => {
            let entries: Vec<String> = entries
                .iter()
                .map(|(key, value)| format!("{key} = {}", written(value, line_break)))
                .collect();
            if entries.is_empty() {
                "{}".to_owned()
            } else {
                format!("{{ {} }}", entries.join(", "))
            }
        }
    }
}

/// One line of a rendered document: its text (a value over several lines holds its own line
/// breaks), its line break (none for a last line without one), the section it belongs to and
/// its place among the section's lines (`None` for the header).
#[derive(Clone, Debug)]
struct Rendered {
    text: String,
    line_break: &'static str,
    section: usize,
    line: Option<usize>,
}

/// The text of a pair line with the value written as `value`.
fn pair_line(key: &[&str], value: &str, indent: bool, tight: bool, comment: bool) -> String {
    let key: Vec<String> = key.iter().map(|segment| key_text(segment)).collect();
    format!(
        "{}{}{}{}{}",
        if indent { "  " } else { "" },
        key.join("."),
        if tight { "=" } else { " = " },
        value,
        if comment { " # 끝" } else { "" }
    )
}

/// The lines of a document. `breaks`: 0 LF, 1 CRLF, 2 both, from line to line.
fn rendered(sections: &[Section], breaks: u8, final_break: bool) -> Vec<Rendered> {
    let mut lines: Vec<Rendered> = Vec::new();
    let pick = |index: usize| match (breaks, index % 2) {
        (0, _) | (2, 1) => "\n",
        _ => "\r\n",
    };
    let line_break = pick(0);
    for (index, section) in sections.iter().enumerate() {
        if let Some((names, array)) = &section.header {
            let names: Vec<String> = names.iter().map(|name| key_text(name)).collect();
            let (open, close) = if *array { ("[[", "]]") } else { ("[", "]") };
            let comment = if section.comment { "  # 머리" } else { "" };
            lines.push(Rendered {
                text: format!("{open}{}{close}{comment}", names.join(".")),
                line_break: "",
                section: index,
                line: None,
            });
        }
        for (place, line) in section.lines.iter().enumerate() {
            let text = match line {
                Line::Comment => "# 설명 c".to_owned(),
                Line::Blank => String::new(),
                Line::Pair {
                    key,
                    value,
                    indent,
                    tight,
                    comment,
                } => pair_line(key, &written(value, line_break), *indent, *tight, *comment),
            };
            lines.push(Rendered {
                text,
                line_break: "",
                section: index,
                line: Some(place),
            });
        }
    }
    let count = lines.len();
    for (index, line) in lines.iter_mut().enumerate() {
        if index + 1 < count || final_break {
            line.line_break = pick(index);
        }
    }
    lines
}

/// The bytes of rendered lines, after a byte order mark or not.
fn bytes_of(lines: &[Rendered], bom: bool) -> Vec<u8> {
    let mut bytes = if bom { BOM.to_vec() } else { Vec::new() };
    for line in lines {
        bytes.extend(line.text.as_bytes());
        bytes.extend(line.line_break.as_bytes());
    }
    bytes
}

/// The bytes of a document. `breaks`: 0 LF, 1 CRLF, 2 both, from line to line.
fn render(sections: &[Section], breaks: u8, bom: bool, final_break: bool) -> Vec<u8> {
    bytes_of(&rendered(sections, breaks, final_break), bom)
}

// ---- the checks -------------------------------------------------------------------------

fn applied(source: &[u8], patch: &Patch) -> Vec<u8> {
    let mut bytes = source[..patch.range.start].to_vec();
    bytes.extend(patch.text.as_bytes());
    bytes.extend(&source[patch.range.end..]);
    bytes
}

/// The tree with every range moved as a patch moves the bytes: a start before the patch and an
/// end at or before it stay, a start or end at or after its end moves by the length difference;
/// the root spans the new length.
fn moved(tree: &Tree, patch: &Patch, length: usize) -> Tree {
    let delta = patch.text.len() as isize - (patch.range.end - patch.range.start) as isize;
    let shift = |at: usize| (at as isize + delta) as usize;
    let start = |at: usize| {
        if at < patch.range.start {
            at
        } else if at >= patch.range.end {
            shift(at)
        } else {
            at
        }
    };
    let end = |at: usize| {
        if at <= patch.range.start {
            at
        } else if at >= patch.range.end {
            shift(at)
        } else {
            at
        }
    };
    fn range(
        range: ByteRange,
        start: &dyn Fn(usize) -> usize,
        end: &dyn Fn(usize) -> usize,
    ) -> ByteRange {
        ByteRange {
            start: start(range.start),
            end: end(range.end),
        }
    }
    fn table(
        table: &TreeTable,
        start: &dyn Fn(usize) -> usize,
        end: &dyn Fn(usize) -> usize,
    ) -> TreeTable {
        TreeTable {
            range: range(table.range, start, end),
            entries: table
                .entries
                .iter()
                .map(|entry| TreeEntry {
                    key: entry.key.clone(),
                    key_range: range(entry.key_range, start, end),
                    value: value(&entry.value, start, end),
                })
                .collect(),
        }
    }
    fn value(
        value_: &TreeValue,
        start: &dyn Fn(usize) -> usize,
        end: &dyn Fn(usize) -> usize,
    ) -> TreeValue {
        TreeValue {
            range: range(value_.range, start, end),
            kind: match &value_.kind {
                TreeKind::Table(inner) => TreeKind::Table(table(inner, start, end)),
                TreeKind::Array(items) => {
                    TreeKind::Array(items.iter().map(|item| value(item, start, end)).collect())
                }
                scalar => scalar.clone(),
            },
        }
    }
    let mut root = table(&tree.root, &start, &end);
    root.range = ByteRange {
        start: 0,
        end: length,
    };
    Tree { root }
}

fn table_at<'t>(tree: &'t mut Tree, path: &[&str]) -> &'t mut TreeTable {
    let mut table = &mut tree.root;
    for segment in path {
        let Some(entry) = table.entries.iter_mut().find(|entry| entry.key == *segment) else {
            panic!("no table {segment}");
        };
        let TreeKind::Table(inner) = &mut entry.value.kind else {
            panic!("{segment} is not a table");
        };
        table = inner;
    }
    table
}

fn kind_of(value: &TomlScalar) -> TreeKind {
    match value {
        TomlScalar::Text(text) => TreeKind::Text(text.clone()),
        TomlScalar::Integer(number) => TreeKind::Integer(*number),
        TomlScalar::Bool(flag) => TreeKind::Bool(*flag),
    }
}

/// The patch's bytes against the property: inside the source, not inside a CRLF or a UTF-8
/// sequence, after the byte order mark; the parsed result is `expected`.
fn holds(
    source: &[u8],
    patch: &Patch,
    expected: impl FnOnce(&[u8]) -> Tree,
) -> Result<(), TestCaseError> {
    let ByteRange { start, end } = patch.range;
    prop_assert!(start <= end && end <= source.len(), "{patch:?}");
    let text = std::str::from_utf8(source).map_err(|_| TestCaseError::fail("not UTF-8"))?;
    prop_assert!(text.is_char_boundary(start) && text.is_char_boundary(end));
    for at in [start, end] {
        let splits = at > 0 && source[at - 1] == b'\r' && source.get(at) == Some(&b'\n');
        prop_assert!(!splits, "the patch {patch:?} splits a CRLF");
    }
    if source.starts_with(BOM) {
        prop_assert!(
            start >= BOM.len(),
            "the patch {patch:?} touches the byte order mark"
        );
    }
    let after = applied(source, patch);
    let parsed = parse_toml(&after).map_err(|error| {
        TestCaseError::fail(format!(
            "{:?} is not TOML: {error:?}",
            String::from_utf8_lossy(&after)
        ))
    })?;
    let expected = expected(&after);
    prop_assert_eq!(
        parsed,
        expected,
        "after {:?}",
        String::from_utf8_lossy(&after)
    );
    Ok(())
}

/// Where each kind of table may take an edit: the root and a table with its own header.
fn takes_edits(source: &[u8], table: &TreeTable) -> bool {
    source.get(table.range.start) == Some(&b'[')
}

/// Whether a value is an array of tables (its elements have headers).
fn is_array_of_tables(source: &[u8], value: &TreeValue) -> bool {
    matches!(&value.kind, TreeKind::Array(items) if !items.is_empty()
        && items.iter().all(|item| matches!(item.kind, TreeKind::Table(_)) && source.get(item.range.start) == Some(&b'[')))
}

/// Every table path of the tree (through tables only) with the table, the root first.
fn tables(tree: &Tree) -> Vec<(Vec<String>, TreeTable)> {
    fn walk(path: &[String], table: &TreeTable, found: &mut Vec<(Vec<String>, TreeTable)>) {
        found.push((path.to_vec(), table.clone()));
        for entry in &table.entries {
            if let TreeKind::Table(inner) = &entry.value.kind {
                let mut below = path.to_vec();
                below.push(entry.key.clone());
                walk(&below, inner, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(&[], &tree.root, &mut found);
    found
}

const VALUES: [fn() -> TomlScalar; 4] = [
    || TomlScalar::Text("새 값 \"q\"\\".to_owned()),
    || TomlScalar::Integer(-12),
    || TomlScalar::Bool(true),
    || TomlScalar::Text(String::new()),
];

/// Every check of the property on one document.
fn every_edit_is_local(source: &[u8]) -> Result<(), TestCaseError> {
    let tree = parse_toml(source).map_err(|error| {
        TestCaseError::fail(format!(
            "{:?} is not TOML: {error:?}",
            String::from_utf8_lossy(source)
        ))
    })?;
    let mut count = 0;
    for (path, table) in tables(&tree) {
        let path: Vec<&str> = path.iter().map(String::as_str).collect();
        let editable = path.is_empty() || takes_edits(source, &table);
        for entry in &table.entries {
            let mut target = path.clone();
            target.push(&entry.key);
            // Set every scalar.
            if matches!(
                entry.value.kind,
                TreeKind::Text(_)
                    | TreeKind::Integer(_)
                    | TreeKind::Bool(_)
                    | TreeKind::Other { .. }
            ) {
                let value = VALUES[count % VALUES.len()]();
                count += 1;
                let patch = patch_set_value(source, &tree, &target, &value)
                    .map_err(|error| TestCaseError::fail(format!("set {target:?}: {error:?}")))?;
                // The value token and nothing else (a multi-line string's own line breaks are in
                // its token); the new text is one line.
                prop_assert_eq!(patch.range, entry.value.range);
                prop_assert!(!patch.text.contains('\n'));
                holds(source, &patch, |after| {
                    let mut expected = moved(&tree, &patch, after.len());
                    let (last, above) = split(&target);
                    let Some(entry) = table_at(&mut expected, above)
                        .entries
                        .iter_mut()
                        .find(|entry| entry.key == last)
                    else {
                        panic!("no {last} in the expected tree");
                    };
                    entry.value = TreeValue {
                        range: ByteRange {
                            start: patch.range.start,
                            end: patch.range.start + patch.text.len(),
                        },
                        kind: kind_of(&value),
                    };
                    expected
                })?;
            }
            // Remove every pair of the root and of a header table; refuse the rest.
            let pair = !matches!(entry.value.kind, TreeKind::Table(_))
                || source.get(entry.value.range.start) == Some(&b'{');
            let removable = editable && pair && !is_array_of_tables(source, &entry.value);
            match patch_remove_key(source, &tree, &target) {
                Ok(patch) => {
                    prop_assert!(removable, "removed {target:?}");
                    holds(source, &patch, |after| {
                        let mut expected = moved(&tree, &patch, after.len());
                        let (last, above) = split(&target);
                        table_at(&mut expected, above)
                            .entries
                            .retain(|entry| entry.key != last);
                        expected
                    })?;
                }
                Err(error) => {
                    prop_assert!(!removable, "remove {target:?}: {error:?}");
                    let wanted = if editable {
                        PatchError::NotAScalar
                    } else {
                        PatchError::NotATable
                    };
                    prop_assert_eq!(error, wanted, "remove {:?}", target);
                }
            }
        }
        // Insert a new key into every table that takes one; refuse the rest.
        let key = if count % 2 == 0 {
            "fresh_key"
        } else {
            "새 키"
        };
        let value = VALUES[count % VALUES.len()]();
        count += 1;
        match patch_insert_key(source, &tree, &path, key, &value) {
            Ok(patch) => {
                prop_assert!(editable, "inserted into {path:?}");
                holds(source, &patch, |after| {
                    let mut expected = moved(&tree, &patch, after.len());
                    let text = patch.text.as_str();
                    let lead = if text.starts_with("\r\n") {
                        2
                    } else if text.starts_with('\n') {
                        1
                    } else {
                        0
                    };
                    let key_start = patch.range.start + lead;
                    let key_end = key_start + key_text(key).len();
                    let value_end = patch.range.start + text.trim_end_matches(['\r', '\n']).len();
                    let entries = &mut table_at(&mut expected, &path).entries;
                    entries.push(TreeEntry {
                        key: key.to_owned(),
                        key_range: ByteRange {
                            start: key_start,
                            end: key_end,
                        },
                        value: TreeValue {
                            range: ByteRange {
                                start: key_end + 3,
                                end: value_end,
                            },
                            kind: kind_of(&value),
                        },
                    });
                    entries.sort_by_key(|entry| entry.key_range.start);
                    expected
                })?;
            }
            Err(error) => {
                prop_assert!(!editable, "insert into {path:?}: {error:?}");
                prop_assert_eq!(error, PatchError::NotATable);
            }
        }
    }
    // Append a new table at the end.
    let header = ["새 표", "appended"];
    let entries = [
        ("k".to_owned(), TomlScalar::Integer(7)),
        ("t".to_owned(), VALUES[0]()),
    ];
    let patch = patch_append_table(source, &tree, &header, &entries)
        .map_err(|error| TestCaseError::fail(format!("append: {error:?}")))?;
    prop_assert_eq!(
        patch.range,
        ByteRange {
            start: source.len(),
            end: source.len()
        }
    );
    holds(source, &patch, |after| {
        let mut expected = moved(&tree, &patch, after.len());
        let text = patch.text.as_str();
        let line_break = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let lead = if text.starts_with(line_break) {
            line_break.len()
        } else {
            0
        };
        let mut at = patch.range.start + lead;
        let lines: Vec<&str> = text[lead..]
            .split(line_break)
            .filter(|line| !line.is_empty())
            .collect();
        let header_range = ByteRange {
            start: at,
            end: at + lines[0].len(),
        };
        let first = key_text(header[0]);
        let first_range = ByteRange {
            start: at + 1,
            end: at + 1 + first.len(),
        };
        let second_range = ByteRange {
            start: first_range.end + 1,
            end: first_range.end + 1 + header[1].len(),
        };
        at += lines[0].len() + line_break.len();
        let mut inner = Vec::new();
        for (line, (key, value)) in lines[1..].iter().zip(&entries) {
            let key_range = ByteRange {
                start: at,
                end: at + key.len(),
            };
            inner.push(TreeEntry {
                key: key.clone(),
                key_range,
                value: TreeValue {
                    range: ByteRange {
                        start: key_range.end + 3,
                        end: at + line.len(),
                    },
                    kind: kind_of(value),
                },
            });
            at += line.len() + line_break.len();
        }
        let appended = TreeEntry {
            key: header[1].to_owned(),
            key_range: second_range,
            value: TreeValue {
                range: header_range,
                kind: TreeKind::Table(TreeTable {
                    range: header_range,
                    entries: inner,
                }),
            },
        };
        expected.root.entries.push(TreeEntry {
            key: header[0].to_owned(),
            key_range: first_range,
            value: TreeValue {
                range: first_range,
                kind: TreeKind::Table(TreeTable {
                    range: first_range,
                    entries: vec![appended],
                }),
            },
        });
        expected
    })?;
    rows_are_local(source, &tree)
}

// ---- the rows of arrays of tables (`hbs_files.md` 42) -----------------------------------

/// The entries of an appended row.
fn new_row() -> [(String, TomlScalar); 2] {
    [
        ("key".to_owned(), TomlScalar::Text("ctrl-alt-k".to_owned())),
        ("새 칸".to_owned(), VALUES[0]()),
    ]
}

/// The range of the first key segment of the header that starts at `at` (`[[`, blanks, a bare
/// key or a quoted one).
fn header_key(bytes: &[u8], at: usize) -> ByteRange {
    let mut start = at + 2;
    while matches!(bytes.get(start), Some(b' ' | b'\t')) {
        start += 1;
    }
    let mut end = start;
    match bytes.get(start) {
        Some(&quote @ (b'"' | b'\'')) => {
            end += 1;
            while bytes.get(end) != Some(&quote) {
                end += if bytes.get(end) == Some(&b'\\') && quote == b'"' {
                    2
                } else {
                    1
                };
            }
            end += 1;
        }
        _ => {
            while bytes
                .get(end)
                .is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
            {
                end += 1;
            }
        }
    }
    ByteRange { start, end }
}

/// Whether the byte `at` lies on a header line (its first byte that is not a blank is `[`).
fn on_header_line(bytes: &[u8], at: usize) -> bool {
    let start = bytes[..at]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |feed| feed + 1);
    let start = if start == 0 && bytes.starts_with(BOM) {
        BOM.len()
    } else {
        start
    };
    bytes[start..]
        .iter()
        .find(|byte| !matches!(byte, b' ' | b'\t'))
        == Some(&b'[')
}

/// Whether some key below `entries` (in tables and arrays, at any depth) is written on a
/// header line: a part of the row under a later header.
fn keys_on_headers(bytes: &[u8], entries: &[TreeEntry]) -> bool {
    fn value(bytes: &[u8], value_: &TreeValue) -> bool {
        match &value_.kind {
            TreeKind::Table(table) => keys_on_headers(bytes, &table.entries),
            TreeKind::Array(items) => items.iter().any(|item| value(bytes, item)),
            _ => false,
        }
    }
    entries
        .iter()
        .any(|entry| on_header_line(bytes, entry.key_range.start) || value(bytes, &entry.value))
}

/// The tree of the lines a row patch appended at `patch.range.start`: the header and the
/// pairs, after the line breaks it starts with.
fn appended_row(patch: &Patch, entries: &[(String, TomlScalar)]) -> (ByteRange, TreeValue) {
    let text = patch.text.as_str();
    let line_break = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let body = text.trim_start_matches(line_break);
    let mut at = patch.range.start + (text.len() - body.len());
    let lines: Vec<&str> = body
        .split(line_break)
        .filter(|line| !line.is_empty())
        .collect();
    let header = ByteRange {
        start: at,
        end: at + lines[0].len(),
    };
    at = header.end + line_break.len();
    let mut pairs = Vec::new();
    for (line, (key, value)) in lines[1..].iter().zip(entries) {
        let key_end = at + key_text(key).len();
        pairs.push(TreeEntry {
            key: key.clone(),
            key_range: ByteRange {
                start: at,
                end: key_end,
            },
            value: TreeValue {
                range: ByteRange {
                    start: key_end + 3,
                    end: at + line.len(),
                },
                kind: kind_of(value),
            },
        });
        at += line.len() + line_break.len();
    }
    let row = TreeValue {
        range: header,
        kind: TreeKind::Table(TreeTable {
            range: header,
            entries: pairs,
        }),
    };
    (header, row)
}

/// The row patches on every root array of tables of one document, against its tree: every row
/// removed (refused only for a row with a part under a later header), every scalar of every row
/// set (an array or a table refused), a key that is not there refused, a row appended to each
/// array and to a new one.
fn rows_are_local(source: &[u8], tree: &Tree) -> Result<(), TestCaseError> {
    let mut count = 0;
    let arrays: Vec<(String, Vec<TreeValue>)> = tree
        .root
        .entries
        .iter()
        .filter(|entry| is_array_of_tables(source, &entry.value))
        .filter_map(|entry| match &entry.value.kind {
            TreeKind::Array(items) => Some((entry.key.clone(), items.clone())),
            _ => None,
        })
        .collect();
    for (name, items) in &arrays {
        for (index, item) in items.iter().enumerate() {
            let TreeKind::Table(row) = &item.kind else {
                panic!("a row of {name} is not a table");
            };
            match patch_remove_row(source, tree, name, index) {
                Ok(patch) => {
                    prop_assert!(
                        !keys_on_headers(source, &row.entries),
                        "removed {name} {index}"
                    );
                    holds(source, &patch, |after| {
                        let mut expected = moved(tree, &patch, after.len());
                        let Some(at) = expected.root.entries.iter().position(|e| e.key == *name)
                        else {
                            panic!("no {name} in the expected tree");
                        };
                        let entry = &mut expected.root.entries[at];
                        let TreeKind::Array(rows) = &mut entry.value.kind else {
                            panic!("{name} is not an array");
                        };
                        rows.remove(index);
                        if let Some(first) = rows.first().map(|row| row.range) {
                            // The array spans its first header, its key is written there.
                            entry.value.range = first;
                            entry.key_range = header_key(after, first.start);
                        } else {
                            expected.root.entries.remove(at);
                        }
                        expected
                            .root
                            .entries
                            .sort_by_key(|entry| entry.key_range.start);
                        expected
                    })?;
                }
                Err(error) => {
                    prop_assert!(
                        keys_on_headers(source, &row.entries),
                        "remove {name} {index}: {error:?}"
                    );
                    prop_assert_eq!(error, PatchError::NotATable);
                }
            }
            for entry in &row.entries {
                let value = VALUES[count % VALUES.len()]();
                count += 1;
                let made = patch_set_row_value(source, tree, name, index, &entry.key, &value);
                if !matches!(
                    entry.value.kind,
                    TreeKind::Text(_)
                        | TreeKind::Integer(_)
                        | TreeKind::Bool(_)
                        | TreeKind::Other { .. }
                ) {
                    prop_assert_eq!(
                        made,
                        Err(PatchError::NotAScalar),
                        "set {} {} {}",
                        name,
                        index,
                        entry.key
                    );
                    continue;
                }
                let patch = made.map_err(|error| {
                    TestCaseError::fail(format!("set {name} {index} {}: {error:?}", entry.key))
                })?;
                prop_assert_eq!(patch.range, entry.value.range);
                holds(source, &patch, |after| {
                    let mut expected = moved(tree, &patch, after.len());
                    let Some(array) = expected.root.entries.iter_mut().find(|e| e.key == *name)
                    else {
                        panic!("no {name} in the expected tree");
                    };
                    let TreeKind::Array(rows) = &mut array.value.kind else {
                        panic!("{name} is not an array");
                    };
                    let TreeKind::Table(row) = &mut rows[index].kind else {
                        panic!("a row of {name} is not a table");
                    };
                    let Some(target) = row.entries.iter_mut().find(|e| e.key == entry.key) else {
                        panic!("no {} in the row", entry.key);
                    };
                    target.value = TreeValue {
                        range: ByteRange {
                            start: patch.range.start,
                            end: patch.range.start + patch.text.len(),
                        },
                        kind: kind_of(&value),
                    };
                    expected
                })?;
            }
            prop_assert_eq!(
                patch_set_row_value(source, tree, name, index, "no such key", &VALUES[1]()),
                Err(PatchError::NoSuchPath)
            );
        }
        prop_assert_eq!(
            patch_remove_row(source, tree, name, items.len()),
            Err(PatchError::NoSuchPath)
        );
    }
    let mut names: Vec<&str> = arrays.iter().map(|(name, _)| name.as_str()).collect();
    names.push("새 행");
    for name in names {
        let entries = new_row();
        let patch = patch_append_row(source, tree, name, &entries)
            .map_err(|error| TestCaseError::fail(format!("append to {name}: {error:?}")))?;
        prop_assert_eq!(
            patch.range,
            ByteRange {
                start: source.len(),
                end: source.len()
            }
        );
        holds(source, &patch, |after| {
            let mut expected = moved(tree, &patch, after.len());
            let (header, row) = appended_row(&patch, &entries);
            match expected
                .root
                .entries
                .iter_mut()
                .find(|entry| entry.key == name)
            {
                Some(entry) => {
                    let TreeKind::Array(rows) = &mut entry.value.kind else {
                        panic!("{name} is not an array");
                    };
                    rows.push(row);
                }
                None => expected.root.entries.push(TreeEntry {
                    key: name.to_owned(),
                    key_range: header_key(after, header.start),
                    value: TreeValue {
                        range: header,
                        kind: TreeKind::Array(vec![row]),
                    },
                }),
            }
            expected
        })?;
        round_trip(source, name, &entries)?;
    }
    Ok(())
}

/// The tree of bytes that must be TOML.
fn tree_of(bytes: &[u8]) -> Result<Tree, TestCaseError> {
    parse_toml(bytes).map_err(|error| {
        TestCaseError::fail(format!(
            "{:?} is not TOML: {error:?}",
            String::from_utf8_lossy(bytes)
        ))
    })
}

/// Removing the last row and appending the same row again gives the bytes back (ruling J139):
/// a row appended, removed and appended again. The removal leaves the document as it was, with
/// the blank line the row brought when it brought one; so the row appended again brings none and
/// the bytes are those after the first append. In a document without a last line break the row
/// came after two line breaks and without one at its end, and the removal takes one of the two
/// (rule (c)): the row appended again ends with a line break, the one byte sequence more.
fn round_trip(
    source: &[u8],
    name: &str,
    entries: &[(String, TomlScalar)],
) -> Result<(), TestCaseError> {
    let fail =
        |what: &str, error: PatchError| TestCaseError::fail(format!("{what} {name}: {error:?}"));
    let first = patch_append_row(source, &tree_of(source)?, name, entries)
        .map_err(|error| fail("append to", error))?;
    let appended = applied(source, &first);
    let appended_tree = tree_of(&appended)?;
    let rows = appended_tree
        .root
        .entries
        .iter()
        .find(|entry| entry.key == name)
        .map_or(0, |entry| match &entry.value.kind {
            TreeKind::Array(items) => items.len(),
            _ => 0,
        });
    prop_assert!(rows > 0, "no row of {name} after the append");
    let removal = patch_remove_row(&appended, &appended_tree, name, rows - 1)
        .map_err(|error| fail("remove from", error))?;
    let removed = applied(&appended, &removal);
    let content = source.strip_prefix(BOM).unwrap_or(source);
    let line_break = document_break(source);
    let mut left = source.to_vec();
    if !content.is_empty() && !ends_blank(content) {
        left.extend(line_break.as_bytes());
    }
    prop_assert_eq!(shown(&removed), shown(&left), "removed from {}", name);
    let again = patch_append_row(&removed, &tree_of(&removed)?, name, entries)
        .map_err(|error| fail("append again to", error))?;
    let mut expected = appended.clone();
    if !content.is_empty() && !content.ends_with(b"\n") {
        expected.extend(line_break.as_bytes());
    }
    prop_assert_eq!(
        shown(&applied(&removed, &again)),
        shown(&expected),
        "appended again to {}",
        name
    );
    Ok(())
}

/// The bytes a removed row leaves: the document's lines without those from the row's header to
/// its last pair line, and without the blank lines right above the header when a blank line
/// follows that line (ruling J144); when that line is the last line, without its line break,
/// the line before the header loses its own (rule (c)).
fn without_row(lines: &[Rendered], section: usize, sections: &[Section], bom: bool) -> Vec<u8> {
    let Some(header) = lines
        .iter()
        .position(|line| line.section == section && line.line.is_none())
    else {
        panic!("the section {section} has no header");
    };
    let last = lines
        .iter()
        .rposition(|line| {
            line.section == section
                && line.line.is_some_and(|place| {
                    matches!(sections[section].lines[place], Line::Pair { .. })
                })
        })
        .unwrap_or(header);
    // A blank line after the row (a line: an empty text with its line break) makes the gap.
    let blank_after = lines
        .get(last + 1)
        .is_some_and(|line| line.text.is_empty() && !line.line_break.is_empty());
    let mut first = header;
    if blank_after {
        while first > 0 && lines[first - 1].text.is_empty() {
            first -= 1;
        }
    }
    let mut kept: Vec<Rendered> = lines[..first].to_vec();
    if lines[last].line_break.is_empty()
        && let Some(before) = kept.last_mut()
    {
        before.line_break = "";
    }
    kept.extend(lines[last + 1..].iter().cloned());
    bytes_of(&kept, bom)
}

/// A scalar as the test writes it: a basic string, an integer, a boolean.
fn scalar_written(value: &TomlScalar) -> String {
    match value {
        TomlScalar::Text(text) => basic(text),
        TomlScalar::Integer(number) => number.to_string(),
        TomlScalar::Bool(flag) => flag.to_string(),
    }
}

/// The document's line break: that of the first line with one, LF when none has one.
fn document_break(source: &[u8]) -> &'static str {
    match source.iter().position(|byte| *byte == b'\n') {
        Some(feed) if feed > 0 && source[feed - 1] == b'\r' => "\r\n",
        _ => "\n",
    }
}

/// Whether a document (no line of it holds only blanks but an empty one) ends with a blank
/// line: its last line break ends an empty line.
fn ends_blank(content: &[u8]) -> bool {
    content == b"\n"
        || content == b"\r\n"
        || content.ends_with(b"\n\n")
        || content.ends_with(b"\n\r\n")
}

/// The bytes after appending a row (`hbs_files.md` 42 and 42.1, ruling J139): the document's
/// line break; exactly one blank line right before the header, so one line break more unless
/// the document ends with a blank line; after a last line break the header and each pair with a
/// line break; after a last line without one its line break first and the last line without;
/// an empty document (a byte order mark alone included) the lines with LF.
fn with_row(source: &[u8], name: &str, entries: &[(String, TomlScalar)]) -> Vec<u8> {
    let line_break = document_break(source);
    let mut lines = vec![format!("[[{}]]", key_text(name))];
    lines.extend(
        entries
            .iter()
            .map(|(key, value)| format!("{} = {}", key_text(key), scalar_written(value))),
    );
    let content = source.strip_prefix(BOM).unwrap_or(source);
    let blank = if ends_blank(content) { "" } else { line_break };
    let text = if content.is_empty() {
        lines
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>()
    } else if content.ends_with(b"\n") {
        let rows: String = lines
            .iter()
            .map(|line| format!("{line}{line_break}"))
            .collect();
        format!("{blank}{rows}")
    } else {
        format!("{line_break}{blank}{}", lines.join(line_break))
    };
    let mut bytes = source.to_vec();
    bytes.extend(text.as_bytes());
    bytes
}

/// Bytes as text, to show them when they differ.
fn shown(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The bytes of every row patch on a generated document against its own lines.
fn rows_are_exact(
    sections: &[Section],
    breaks: u8,
    bom: bool,
    final_break: bool,
) -> Result<(), TestCaseError> {
    let lines = rendered(sections, breaks, final_break);
    let source = bytes_of(&lines, bom);
    let tree = parse_toml(&source).map_err(|error| TestCaseError::fail(format!("{error:?}")))?;
    let mut count = 0;
    let mut names: Vec<&str> = Vec::new();
    for (section, part) in sections.iter().enumerate() {
        let Some((header, true)) = &part.header else {
            continue;
        };
        let name = header[0];
        let index = sections[..section]
            .iter()
            .filter(|other| matches!(&other.header, Some((words, true)) if words[0] == name))
            .count();
        if !names.contains(&name) {
            names.push(name);
        }
        let patch = patch_remove_row(&source, &tree, name, index)
            .map_err(|error| TestCaseError::fail(format!("remove {name} {index}: {error:?}")))?;
        prop_assert_eq!(
            shown(&applied(&source, &patch)),
            shown(&without_row(&lines, section, sections, bom)),
            "remove {} {}",
            name,
            index
        );
        for (place, line) in part.lines.iter().enumerate() {
            let Line::Pair {
                key,
                value: Val::Basic(_) | Val::Literal(_) | Val::Multi(_) | Val::Raw(_),
                indent,
                tight,
                comment,
            } = line
            else {
                continue;
            };
            if key.len() != 1 {
                continue;
            }
            let value = VALUES[count % VALUES.len()]();
            count += 1;
            let patch = patch_set_row_value(&source, &tree, name, index, key[0], &value)
                .map_err(|error| TestCaseError::fail(format!("set {key:?}: {error:?}")))?;
            let mut changed = lines.clone();
            let Some(target) = changed
                .iter_mut()
                .find(|line| line.section == section && line.line == Some(place))
            else {
                panic!("no line {place} in the section {section}");
            };
            target.text = pair_line(key, &scalar_written(&value), *indent, *tight, *comment);
            prop_assert_eq!(
                shown(&applied(&source, &patch)),
                shown(&bytes_of(&changed, bom)),
                "set {} {} {:?}",
                name,
                index,
                key
            );
        }
    }
    names.push("새 행");
    for name in names {
        let entries = new_row();
        let patch = patch_append_row(&source, &tree, name, &entries)
            .map_err(|error| TestCaseError::fail(format!("append to {name}: {error:?}")))?;
        prop_assert_eq!(
            shown(&applied(&source, &patch)),
            shown(&with_row(&source, name, &entries)),
            "append to {}",
            name
        );
    }
    Ok(())
}

fn schema() -> impl Strategy<Value = &'static Schema> {
    prop::sample::select(
        &[
            &PROFILE, &BENCH, &MANIFEST, &PROJECT, &MODEL, &TYPE_FILE, &KEYMAP,
        ][..],
    )
}

/// The schemas with arrays of tables, the key file most often.
fn schema_with_rows() -> impl Strategy<Value = &'static Schema> {
    prop_oneof![
        3 => Just(&KEYMAP),
        1 => prop::sample::select(&[&MANIFEST, &MODEL][..]),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 256, ..ProptestConfig::default() })]

    #[test]
    fn every_patch_of_a_generated_document_is_local(
        (sections, breaks, bom, final_break) in schema().prop_flat_map(document),
    ) {
        let source = render(&sections, breaks, bom, final_break);
        every_edit_is_local(&source)?;
    }

    #[test]
    fn every_row_patch_of_a_generated_document_is_exact(
        (sections, breaks, bom, final_break) in schema_with_rows().prop_flat_map(document),
    ) {
        rows_are_exact(&sections, breaks, bom, final_break)?;
    }

    /// Ruling J139: a row removed and the same row appended again gives the bytes back, for
    /// every array of tables of the document and a new one.
    #[test]
    fn a_removed_row_appended_again_gives_the_bytes_back(
        ((sections, breaks, bom, final_break), entries) in
            (schema_with_rows().prop_flat_map(document), row_entries()),
    ) {
        let source = render(&sections, breaks, bom, final_break);
        let tree = tree_of(&source)?;
        let mut names: Vec<&str> = tree
            .root
            .entries
            .iter()
            .filter(|entry| is_array_of_tables(&source, &entry.value))
            .map(|entry| entry.key.as_str())
            .collect();
        names.push("새 행");
        for name in names {
            round_trip(&source, name, &entries)?;
        }
    }

    /// Ruling J144 on the key file the app writes (the first write, then rows appended,
    /// removed, and moved: removed and appended again, the middle ones included): after every
    /// edit the file is `version = 1` and each row after one blank line, with one blank line at
    /// the end when the last edit took the last row. No blank line piles up.
    #[test]
    fn the_key_file_the_app_writes_keeps_one_blank_line_before_each_row(
        edits in prop::collection::vec(key_file_edit(), 1..32),
        crlf in any::<bool>(),
    ) {
        let line_break = if crlf { "\r\n" } else { "\n" };
        let mut bytes = format!("version = 1{line_break}").into_bytes();
        let mut rows: Vec<KeyRow> = Vec::new();
        let mut trailing = false;
        for edit in edits {
            let (array, chosen, again) = match edit {
                KeyFileEdit::Append(array, entries) => {
                    bytes = appended(&bytes, ARRAYS[array], &entries)?;
                    rows.push((array, entries));
                    trailing = false;
                    prop_assert_eq!(shown(&bytes), shown(&canonical(&rows, trailing, line_break)));
                    continue;
                }
                KeyFileEdit::Remove(array, chosen) => (array, chosen, false),
                KeyFileEdit::Move(array, chosen) => (array, chosen, true),
            };
            let places: Vec<usize> = (0..rows.len()).filter(|at| rows[*at].0 == array).collect();
            if places.is_empty() {
                continue;
            }
            let index = chosen % places.len();
            let tree = tree_of(&bytes)?;
            let removal = patch_remove_row(&bytes, &tree, ARRAYS[array], index)
                .map_err(|error| TestCaseError::fail(format!("remove: {error:?}")))?;
            bytes = applied(&bytes, &removal);
            let at = places[index];
            let row = rows.remove(at);
            trailing |= at == rows.len();
            prop_assert_eq!(shown(&bytes), shown(&canonical(&rows, trailing, line_break)));
            if again {
                bytes = appended(&bytes, ARRAYS[array], &row.1)?;
                rows.push(row);
                trailing = false;
                prop_assert_eq!(shown(&bytes), shown(&canonical(&rows, trailing, line_break)));
            }
        }
    }

    /// Ruling J144 on any document: a row that is not the last of the file removed and the same
    /// row (its keys with a text, an integer or a boolean) appended again, over and over. No run
    /// of blank lines grows: the longest stays within the document's longest (one, at least).
    #[test]
    fn moving_middle_rows_again_and_again_piles_up_no_blank_lines(
        (sections, breaks, bom, final_break) in schema_with_rows().prop_flat_map(document),
        choices in prop::collection::vec(any::<usize>(), 1..8),
    ) {
        let mut bytes = render(&sections, breaks, bom, final_break);
        let bound = longest_blank_run(&bytes).max(1);
        for choice in choices {
            let tree = tree_of(&bytes)?;
            let mut rows: Vec<FileRow> = Vec::new();
            for entry in &tree.root.entries {
                if !is_array_of_tables(&bytes, &entry.value) {
                    continue;
                }
                let TreeKind::Array(items) = &entry.value.kind else {
                    continue;
                };
                for (index, item) in items.iter().enumerate() {
                    let TreeKind::Table(row) = &item.kind else {
                        continue;
                    };
                    let entries = row
                        .entries
                        .iter()
                        .filter_map(|pair| {
                            let value = match &pair.value.kind {
                                TreeKind::Text(text) => TomlScalar::Text(text.clone()),
                                TreeKind::Integer(number) => TomlScalar::Integer(*number),
                                TreeKind::Bool(flag) => TomlScalar::Bool(*flag),
                                _ => return None,
                            };
                            Some((pair.key.clone(), value))
                        })
                        .collect();
                    rows.push((item.range.start, entry.key.clone(), index, entries));
                }
            }
            rows.sort_by_key(|row| row.0);
            // The middle rows: every row but the last of the file.
            rows.pop();
            if rows.is_empty() {
                break;
            }
            let (_, name, index, entries) = &rows[choice % rows.len()];
            let removal = patch_remove_row(&bytes, &tree, name, *index)
                .map_err(|error| TestCaseError::fail(format!("remove {name} {index}: {error:?}")))?;
            bytes = applied(&bytes, &removal);
            prop_assert!(
                longest_blank_run(&bytes) <= bound,
                "removing {} {} left {:?}", name, index, shown(&bytes)
            );
            bytes = appended(&bytes, name, entries)?;
            prop_assert!(
                longest_blank_run(&bytes) <= bound,
                "appending {} again left {:?}", name, shown(&bytes)
            );
        }
    }
}

/// A row of the key file the app writes: its array (in [`ARRAYS`]) and its entries.
type KeyRow = (usize, Vec<(String, TomlScalar)>);

/// A row of a document: where its header starts, its array, its index there and its keys with
/// a text, an integer or a boolean.
type FileRow = (usize, String, usize, Vec<(String, TomlScalar)>);

/// The two arrays of the key file.
const ARRAYS: [&str; 2] = ["bind", "unbind"];

/// One edit of the key editor on the key file: a row appended to an array, the row of an array
/// chosen by a number removed, or moved (removed and the same row appended again).
#[derive(Clone, Debug)]
enum KeyFileEdit {
    Append(usize, Vec<(String, TomlScalar)>),
    Remove(usize, usize),
    Move(usize, usize),
}

fn key_file_edit() -> impl Strategy<Value = KeyFileEdit> {
    prop_oneof![
        2 => (0..ARRAYS.len(), row_entries())
            .prop_map(|(array, entries)| KeyFileEdit::Append(array, entries)),
        1 => (0..ARRAYS.len(), any::<usize>())
            .prop_map(|(array, chosen)| KeyFileEdit::Remove(array, chosen)),
        2 => (0..ARRAYS.len(), any::<usize>())
            .prop_map(|(array, chosen)| KeyFileEdit::Move(array, chosen)),
    ]
}

/// The key file the app writes with `rows` in this order: `version = 1`, then each row after one
/// blank line, its header and its pairs each with the line break; one blank line more at the end
/// when `trailing`.
fn canonical(rows: &[KeyRow], trailing: bool, line_break: &str) -> Vec<u8> {
    let mut text = format!("version = 1{line_break}");
    for (array, entries) in rows {
        text.push_str(&format!(
            "{line_break}[[{}]]{line_break}",
            key_text(ARRAYS[*array])
        ));
        for (key, value) in entries {
            text.push_str(&format!(
                "{} = {}{line_break}",
                key_text(key),
                scalar_written(value)
            ));
        }
    }
    if trailing {
        text.push_str(line_break);
    }
    text.into_bytes()
}

/// The bytes after appending the row `entries` to `name`.
fn appended(
    bytes: &[u8],
    name: &str,
    entries: &[(String, TomlScalar)],
) -> Result<Vec<u8>, TestCaseError> {
    let patch = patch_append_row(bytes, &tree_of(bytes)?, name, entries)
        .map_err(|error| TestCaseError::fail(format!("append to {name}: {error:?}")))?;
    Ok(applied(bytes, &patch))
}

/// The longest run of blank lines (nothing but spaces and tabs) of a document, counted on its
/// lines as written (a line of a string over several lines counts as well).
fn longest_blank_run(bytes: &[u8]) -> usize {
    let content = bytes.strip_prefix(BOM).unwrap_or(bytes);
    let body = content.strip_suffix(b"\n").unwrap_or(content);
    if content.is_empty() {
        return 0;
    }
    let mut longest = 0;
    let mut run = 0;
    for line in body.split(|byte| *byte == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.iter().all(|byte| matches!(byte, b' ' | b'\t')) {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    longest
}

/// The entries of a row to append: some of the key file's keys and one that is not bare, each
/// with one of the values.
fn row_entries() -> impl Strategy<Value = Vec<(String, TomlScalar)>> {
    prop::sample::subsequence(&["key", "action", "context", "새 칸"][..], 0..=4)
        .prop_flat_map(|keys| {
            let count = keys.len();
            (Just(keys), prop::collection::vec(0..VALUES.len(), count))
        })
        .prop_map(|(keys, values)| {
            keys.into_iter()
                .zip(values)
                .map(|(key, value)| (key.to_owned(), VALUES[value]()))
                .collect()
        })
}

/// Every data file of contracts 16, 23, 24 and 30, every path of each.
#[test]
fn every_patch_of_every_data_file_is_local() {
    let files: [&str; 18] = [
        hbs_bench::fixtures::TEXT_PROJECT_EXAMPLE,
        hbs_bench::fixtures::TEXT_DUT_ECU_A,
        hbs_bench::fixtures::TEXT_DUT_ECU_B,
        hbs_bench::fixtures::TEXT_BENCH_DESK3,
        hbs_bench::fixtures::TEXT_MANIFEST_RELAY8,
        hbs_bench::fixtures::TEXT_DESCRIPTOR_RELAY8,
        hbs_bench::fixtures::TEXT_SIM_ECU_A,
        hbs_bench::fixtures::TEXT_PROJECT_DEMO,
        hbs_bench::fixtures::TEXT_MANIFEST_DEMO,
        hbs_bench::fixtures::TEXT_DUT_RIG_A,
        hbs_bench::fixtures::TEXT_SIM_RIG_A,
        hbs_catalog::fixtures::TEXT_DEMO_FAN_TYPE,
        hbs_catalog::fixtures::TEXT_STD_MANIFEST,
        hbs_catalog::fixtures::TEXT_STD_SUPPLY,
        hbs_catalog::fixtures::TEXT_STD_RELAY,
        hbs_catalog::fixtures::TEXT_STD_DEBUGGER,
        hbs_catalog::fixtures::TEXT_STD_CONSOLE,
        hbs_bench::fixtures::TEXT_DUT_BOARD_A,
    ];
    for file in files {
        if let Err(failure) = every_edit_is_local(file.as_bytes()) {
            panic!("{failure}");
        }
        let crlf = file.replace('\n', "\r\n");
        if let Err(failure) = every_edit_is_local(crlf.as_bytes()) {
            panic!("CRLF: {failure}");
        }
    }
}

/// The last segment of a path and the path of its table.
fn split<'s, 'p>(path: &'s [&'p str]) -> (&'p str, &'s [&'p str]) {
    match path.split_last() {
        Some((last, above)) => (last, above),
        None => panic!("an empty path"),
    }
}
