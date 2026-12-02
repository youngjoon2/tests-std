//! Byte cases of the row patches of the key file (`hbs_files.md` 42): the hand-made key file
//! `fixtures/s12/keymap/mixed.keymap.toml` in its LF and CRLF forms, with and without its last
//! line break and after a byte order mark, every range and text counted by hand with the bytes it
//! leaves and the rows read back; the first write of a key file, which gives the hand files
//! `version-only.keymap.toml`, `chord.keymap.toml` and `unbind.keymap.toml` byte for byte and the
//! hand tree; the comments, blank lines, dotted pairs and values over several lines a removal
//! takes and leaves; exactly one blank line before an appended row, and the last row removed and
//! appended again giving the bytes back (ruling J139); and every refusal with its error. The
//! locality property over generated documents, and that of the round trip, is in `locality`.

use hbs_files::{
    PatchError, TomlScalar, parse_toml, patch_append_row, patch_insert_key, patch_remove_row,
    patch_set_row_value,
};
use hbs_schema::TreeKind;
use hbs_text::{ByteRange, Patch};

use crate::support::{array, entry, integer, table, text, toml, tree};

const MIXED: &[u8] = include_bytes!("../../../../fixtures/s12/keymap/mixed.keymap.toml");
const EMPTY: &[u8] = include_bytes!("../../../../fixtures/s12/keymap/empty.keymap.toml");
const VERSION_ONLY: &[u8] =
    include_bytes!("../../../../fixtures/s12/keymap/version-only.keymap.toml");
const CHORD: &[u8] = include_bytes!("../../../../fixtures/s12/keymap/chord.keymap.toml");
const UNBIND: &[u8] = include_bytes!("../../../../fixtures/s12/keymap/unbind.keymap.toml");
const SHAPE: &[u8] = include_bytes!("../../../../fixtures/s12/keymap/shape.keymap.toml");

const BOM: &str = "\u{feff}";

/// The lines of `mixed.keymap.toml`, written out by hand. Their byte ranges in the LF form
/// (the line break follows at the end):
///
/// | line | range | | line | range |
/// |---|---|---|---|---|
/// | 0 | 0..54 | | 10 | 233..253 |
/// | 1 | 55..84 | | 11 | 254..284 |
/// | 2 | 85..85 | | 12 | 285..302 |
/// | 3 | 86..113 | | 13 | 303..303 |
/// | 4 | 114..122 | | 14 | 304..339 |
/// | 5 | 123..163 | | 15 | 340..348 |
/// | 6 | 164..190 | | 16 | 349..367 |
/// | 7 | 191..191 | | 17 | 368..392 |
/// | 8 | 192..221 | | 18 | 393..413 |
/// | 9 | 222..232 | | | |
///
/// In the CRLF form line `n` starts `n` bytes later.
const MIXED_LINES: [&str; 19] = [
    "# hbstudio key file, a hand-made example with comments",
    "version = 1 # the one version",
    "",
    "# Start a run with a chord.",
    "[[bind]]",
    "key = \"ctrl-k ctrl-r\"   # two keystrokes",
    "action = \"shell.run.start\"",
    "",
    "# The problems key goes away.",
    "[[unbind]]",
    "key = \"ctrl-shift-m\"",
    "action = \"shell.problems.show\"",
    "context = \"Shell\"",
    "",
    "# Zoom in the settings window only.",
    "[[bind]]",
    "key = \"ctrl-alt-=\"",
    "action = \"shell.zoom.in\"",
    "context = \"Settings\"",
];

/// The lines joined, each with `line_break`, the last one only when `last_break`.
fn joined(lines: &[&str], line_break: &str, last_break: bool) -> Vec<u8> {
    let mut text = lines.join(line_break);
    if last_break {
        text.push_str(line_break);
    }
    text.into_bytes()
}

fn patch(start: usize, end: usize, text: &str) -> Patch {
    Patch {
        range: ByteRange { start, end },
        text: text.to_owned(),
    }
}

/// The bytes after the patch: everything outside its range as it was.
fn applied(source: &[u8], patch: &Patch) -> Vec<u8> {
    let mut bytes = source[..patch.range.start].to_vec();
    bytes.extend(patch.text.as_bytes());
    bytes.extend(&source[patch.range.end..]);
    bytes
}

fn scalar(value: &str) -> TomlScalar {
    TomlScalar::Text(value.to_owned())
}

fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, TomlScalar)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), scalar(value)))
        .collect()
}

/// A row as its keys and text values.
type Row = Vec<(String, String)>;

fn row(pairs: &[(&str, &str)]) -> Row {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// The root keys of the tree of `bytes`, and the rows of `array` read back from it.
fn rows(bytes: &[u8], array: &str) -> (Vec<String>, Vec<Row>) {
    let tree = toml(bytes);
    let keys = tree
        .root
        .entries
        .iter()
        .map(|entry| entry.key.clone())
        .collect();
    let Some(found) = tree.root.entries.iter().find(|entry| entry.key == array) else {
        return (keys, Vec::new());
    };
    let TreeKind::Array(items) = &found.value.kind else {
        panic!("{array} is not an array");
    };
    let rows = items
        .iter()
        .map(|item| {
            let TreeKind::Table(table) = &item.kind else {
                panic!("a row of {array} is not a table");
            };
            table
                .entries
                .iter()
                .map(|entry| {
                    let value = match &entry.value.kind {
                        TreeKind::Text(value) => value.clone(),
                        other => format!("{other:?}"),
                    };
                    (entry.key.clone(), value)
                })
                .collect()
        })
        .collect();
    (keys, rows)
}

/// The patch made, its exact range and text, and the result it gives.
fn check(source: &[u8], made: Result<Patch, PatchError>, expected: &Patch, result: &[u8]) {
    assert_eq!(
        made.as_ref(),
        Ok(expected),
        "{:?}",
        String::from_utf8_lossy(source)
    );
    assert_eq!(
        String::from_utf8_lossy(&applied(source, expected)),
        String::from_utf8_lossy(result),
        "{:?}",
        String::from_utf8_lossy(source)
    );
}

/// One edit of a row.
enum Edit {
    Remove(&'static str, usize),
    Set(&'static str, usize, &'static str, &'static str),
    Append(&'static str, &'static [(&'static str, &'static str)]),
}

fn made(source: &[u8], edit: &Edit) -> Result<Patch, PatchError> {
    let tree = toml(source);
    match edit {
        Edit::Remove(array, index) => patch_remove_row(source, &tree, array, *index),
        Edit::Set(array, index, key, value) => {
            patch_set_row_value(source, &tree, array, *index, key, &scalar(value))
        }
        Edit::Append(array, entries) => patch_append_row(source, &tree, array, &pairs(entries)),
    }
}

/// One edit of `mixed.keymap.toml`: the edit; its patch in the LF and in the CRLF form; the
/// lines after it; the root keys and the rows of `bind` and `unbind` read back.
type MixedCase = (
    Edit,
    Patch,
    Patch,
    Vec<&'static str>,
    Vec<&'static str>,
    Vec<Row>,
    Vec<Row>,
);

/// The rows of `mixed.keymap.toml`.
fn bind_0() -> Row {
    row(&[("key", "ctrl-k ctrl-r"), ("action", "shell.run.start")])
}

fn bind_1() -> Row {
    row(&[
        ("key", "ctrl-alt-="),
        ("action", "shell.zoom.in"),
        ("context", "Settings"),
    ])
}

fn unbind_0() -> Row {
    row(&[
        ("key", "ctrl-shift-m"),
        ("action", "shell.problems.show"),
        ("context", "Shell"),
    ])
}

/// The lines of `mixed.keymap.toml` with `range` taken out and `insert` put in its place.
fn edited(range: std::ops::Range<usize>, insert: &[&'static str]) -> Vec<&'static str> {
    let mut lines = MIXED_LINES.to_vec();
    lines.splice(range, insert.iter().copied());
    lines
}

#[test]
fn the_line_table_is_the_fixture() {
    assert_eq!(MIXED, joined(&MIXED_LINES, "\n", true).as_slice());
    assert_eq!(MIXED.len(), 414);
    assert!(!MIXED.contains(&b'\r'));
    assert!(EMPTY.is_empty());
}

/// Each row removed, a value of each array set, a row appended to each array; the LF form and
/// the CRLF form, each with its last line break: the patch, the bytes and the rows read back.
#[test]
fn rows_of_the_mixed_key_file() {
    let new_bind: &[(&str, &str)] = &[("key", "ctrl-alt-k"), ("action", "shell.problems.show")];
    let new_unbind: &[(&str, &str)] = &[
        ("key", "f1"),
        ("action", "shell.problems.show"),
        ("context", "Shell"),
    ];
    let cases: Vec<MixedCase> = vec![
        // From `[[bind]]` to the line break of `action`: the comment above the header and the
        // blank line below stay.
        (
            Edit::Remove("bind", 0),
            patch(114, 191, ""),
            patch(118, 198, ""),
            edited(4..7, &[]),
            vec!["version", "unbind", "bind"],
            vec![bind_1()],
            vec![unbind_0()],
        ),
        (
            Edit::Remove("bind", 1),
            patch(340, 414, ""),
            patch(355, 433, ""),
            edited(15..19, &[]),
            vec!["version", "bind", "unbind"],
            vec![bind_0()],
            vec![unbind_0()],
        ),
        // The only row of `unbind`: the array goes.
        (
            Edit::Remove("unbind", 0),
            patch(222, 303, ""),
            patch(231, 316, ""),
            edited(9..13, &[]),
            vec!["version", "bind"],
            vec![bind_0(), bind_1()],
            vec![],
        ),
        // The value token only: the comment after it stays.
        (
            Edit::Set("bind", 0, "key", "ctrl-k ctrl-t"),
            patch(129, 144, "\"ctrl-k ctrl-t\""),
            patch(134, 149, "\"ctrl-k ctrl-t\""),
            edited(5..6, &["key = \"ctrl-k ctrl-t\"   # two keystrokes"]),
            vec!["version", "bind", "unbind"],
            vec![
                row(&[("key", "ctrl-k ctrl-t"), ("action", "shell.run.start")]),
                bind_1(),
            ],
            vec![unbind_0()],
        ),
        (
            Edit::Set("bind", 1, "context", "Shell"),
            patch(403, 413, "\"Shell\""),
            patch(421, 431, "\"Shell\""),
            edited(18..19, &["context = \"Shell\""]),
            vec!["version", "bind", "unbind"],
            vec![
                bind_0(),
                row(&[
                    ("key", "ctrl-alt-="),
                    ("action", "shell.zoom.in"),
                    ("context", "Shell"),
                ]),
            ],
            vec![unbind_0()],
        ),
        (
            Edit::Set("unbind", 0, "action", "shell.zoom.out"),
            patch(263, 284, "\"shell.zoom.out\""),
            patch(274, 295, "\"shell.zoom.out\""),
            edited(11..12, &["action = \"shell.zoom.out\""]),
            vec!["version", "bind", "unbind"],
            vec![bind_0(), bind_1()],
            vec![row(&[
                ("key", "ctrl-shift-m"),
                ("action", "shell.zoom.out"),
                ("context", "Shell"),
            ])],
        ),
        // At the end, after a blank line.
        (
            Edit::Append("bind", new_bind),
            patch(
                414,
                414,
                "\n[[bind]]\nkey = \"ctrl-alt-k\"\naction = \"shell.problems.show\"\n",
            ),
            patch(
                433,
                433,
                "\r\n[[bind]]\r\nkey = \"ctrl-alt-k\"\r\naction = \"shell.problems.show\"\r\n",
            ),
            edited(
                19..19,
                &[
                    "",
                    "[[bind]]",
                    "key = \"ctrl-alt-k\"",
                    "action = \"shell.problems.show\"",
                ],
            ),
            vec!["version", "bind", "unbind"],
            vec![
                bind_0(),
                bind_1(),
                row(&[("key", "ctrl-alt-k"), ("action", "shell.problems.show")]),
            ],
            vec![unbind_0()],
        ),
        (
            Edit::Append("unbind", new_unbind),
            patch(
                414,
                414,
                "\n[[unbind]]\nkey = \"f1\"\naction = \"shell.problems.show\"\ncontext = \"Shell\"\n",
            ),
            patch(
                433,
                433,
                "\r\n[[unbind]]\r\nkey = \"f1\"\r\naction = \"shell.problems.show\"\r\ncontext = \"Shell\"\r\n",
            ),
            edited(
                19..19,
                &[
                    "",
                    "[[unbind]]",
                    "key = \"f1\"",
                    "action = \"shell.problems.show\"",
                    "context = \"Shell\"",
                ],
            ),
            vec!["version", "bind", "unbind"],
            vec![bind_0(), bind_1()],
            vec![
                unbind_0(),
                row(&[
                    ("key", "f1"),
                    ("action", "shell.problems.show"),
                    ("context", "Shell"),
                ]),
            ],
        ),
    ];
    for (edit, lf, crlf, lines, keys, binds, unbinds) in cases {
        for (line_break, expected) in [("\n", lf), ("\r\n", crlf)] {
            let source = joined(&MIXED_LINES, line_break, true);
            let result = joined(&lines, line_break, true);
            check(&source, made(&source, &edit), &expected, &result);
            let (root, bind_rows) = rows(&result, "bind");
            let (_, unbind_rows) = rows(&result, "unbind");
            assert_eq!(root, keys, "{line_break:?} {expected:?}");
            assert_eq!(bind_rows, binds, "{line_break:?} {expected:?}");
            assert_eq!(unbind_rows, unbinds, "{line_break:?} {expected:?}");
        }
    }
}

/// The key file without its last line break: removing the last row takes the line break before
/// its header (rule (c)), an appended row comes after two line breaks and ends without one, and
/// the file still ends without one after every edit.
#[test]
fn the_mixed_key_file_without_its_last_line_break() {
    let new_bind: &[(&str, &str)] = &[("key", "ctrl-alt-k"), ("action", "shell.problems.show")];
    let cases: Vec<(Edit, Patch, Patch, Vec<&str>)> = vec![
        (
            Edit::Remove("bind", 1),
            patch(339, 413, ""),
            patch(353, 431, ""),
            edited(15..19, &[]),
        ),
        (
            Edit::Remove("bind", 0),
            patch(114, 191, ""),
            patch(118, 198, ""),
            edited(4..7, &[]),
        ),
        (
            Edit::Set("bind", 1, "context", "Shell"),
            patch(403, 413, "\"Shell\""),
            patch(421, 431, "\"Shell\""),
            edited(18..19, &["context = \"Shell\""]),
        ),
        (
            Edit::Append("bind", new_bind),
            patch(
                413,
                413,
                "\n\n[[bind]]\nkey = \"ctrl-alt-k\"\naction = \"shell.problems.show\"",
            ),
            patch(
                431,
                431,
                "\r\n\r\n[[bind]]\r\nkey = \"ctrl-alt-k\"\r\naction = \"shell.problems.show\"",
            ),
            edited(
                19..19,
                &[
                    "",
                    "[[bind]]",
                    "key = \"ctrl-alt-k\"",
                    "action = \"shell.problems.show\"",
                ],
            ),
        ),
    ];
    for (edit, lf, crlf, lines) in cases {
        for (line_break, expected) in [("\n", lf), ("\r\n", crlf)] {
            let source = joined(&MIXED_LINES, line_break, false);
            check(
                &source,
                made(&source, &edit),
                &expected,
                &joined(&lines, line_break, false),
            );
        }
    }
}

/// A byte order mark stays and every range counts it.
#[test]
fn the_mixed_key_file_after_a_byte_order_mark() {
    let mut source = BOM.as_bytes().to_vec();
    source.extend(MIXED);
    let with_bom = |lines: &[&str]| {
        let mut bytes = BOM.as_bytes().to_vec();
        bytes.extend(joined(lines, "\n", true));
        bytes
    };
    check(
        &source,
        made(&source, &Edit::Remove("bind", 0)),
        &patch(117, 194, ""),
        &with_bom(&edited(4..7, &[])),
    );
    check(
        &source,
        made(&source, &Edit::Set("bind", 0, "key", "ctrl-k ctrl-t")),
        &patch(132, 147, "\"ctrl-k ctrl-t\""),
        &with_bom(&edited(
            5..6,
            &["key = \"ctrl-k ctrl-t\"   # two keystrokes"],
        )),
    );
    check(
        &source,
        made(&source, &Edit::Append("unbind", &[("key", "f2")])),
        &patch(417, 417, "\n[[unbind]]\nkey = \"f2\"\n"),
        &with_bom(&edited(19..19, &["", "[[unbind]]", "key = \"f2\""])),
    );
}

/// The first write of a key file (`hbs_files.md` 42): the empty document takes `version = 1`,
/// then the row. The bytes are the hand files, and the tree is the hand tree.
#[test]
fn the_first_write_gives_the_hand_files() {
    let version = patch_insert_key(EMPTY, &toml(EMPTY), &[], "version", &TomlScalar::Integer(1));
    check(EMPTY, version, &patch(0, 0, "version = 1\n"), VERSION_ONLY);
    let chord = pairs(&[("key", "ctrl-k ctrl-r"), ("action", "shell.run.start")]);
    check(
        VERSION_ONLY,
        patch_append_row(VERSION_ONLY, &toml(VERSION_ONLY), "bind", &chord),
        &patch(
            12,
            12,
            "\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n",
        ),
        CHORD,
    );
    let problems = pairs(&[("key", "ctrl-shift-m"), ("action", "shell.problems.show")]);
    check(
        VERSION_ONLY,
        patch_append_row(VERSION_ONLY, &toml(VERSION_ONLY), "unbind", &problems),
        &patch(
            12,
            12,
            "\n[[unbind]]\nkey = \"ctrl-shift-m\"\naction = \"shell.problems.show\"\n",
        ),
        UNBIND,
    );
    // `version = 1␊␊[[bind]]␊key = "ctrl-k ctrl-r"␊action = "shell.run.start"␊`, counted by hand.
    assert_eq!(
        parse_toml(CHORD),
        Ok(tree(
            71,
            vec![
                entry("version", (0, 7), integer((10, 11), 1)),
                entry(
                    "bind",
                    (15, 19),
                    array(
                        (13, 21),
                        vec![table(
                            (13, 21),
                            vec![
                                entry("key", (22, 25), text((28, 43), "ctrl-k ctrl-r")),
                                entry("action", (44, 50), text((53, 70), "shell.run.start")),
                            ],
                        )],
                    ),
                ),
            ],
        ))
    );
    // Removing the only row leaves the blank line before it; the array goes.
    let removed = applied(CHORD, &patch(13, 71, ""));
    assert_eq!(
        patch_remove_row(CHORD, &toml(CHORD), "bind", 0),
        Ok(patch(13, 71, ""))
    );
    assert_eq!(removed, b"version = 1\n\n");
    assert_eq!(
        parse_toml(&removed),
        Ok(tree(
            13,
            vec![entry("version", (0, 7), integer((10, 11), 1))]
        ))
    );
}

/// The lines a removal takes: from the header line to the line break of the last key/value line
/// (the line on which the value that ends last ends, its comment included), with the comment
/// and blank lines in between; the blank lines, comments and next header after it stay. A row
/// without a pair is its header line. At the end of a document without a last line break the
/// line break before the header goes too (rule (c)).
#[test]
fn a_removal_takes_the_row_s_lines() {
    let inside = b"[[r]]  # row\n# inside\nk = 1\n\n# also\nl = [\n  2,\n]  # end\n\n# after\n[[r]]\nk = 2\n";
    let empty_row = b"a = 1\n[[r]] # empty\n\n[[r]]\nk = 1\n";
    let dotted_last = b"[[r]]\nc = 2\na.b = 1  # d\n\n[[r]]\n";
    let indented = b"x = 1\n  [[r]]\n  a.b = 1\n  c = 2 # c\n[t]\n";
    let multi = b"[[r]]\ns = \"\"\"\na\n\"\"\"\nk = 1\n";
    let cases: [(&[u8], usize, Patch, &[u8]); 14] = [
        (inside, 0, patch(0, 56, ""), b"\n# after\n[[r]]\nk = 2\n"),
        (
            inside,
            1,
            patch(65, 77, ""),
            b"[[r]]  # row\n# inside\nk = 1\n\n# also\nl = [\n  2,\n]  # end\n\n# after\n",
        ),
        (empty_row, 0, patch(6, 20, ""), b"a = 1\n\n[[r]]\nk = 1\n"),
        (empty_row, 1, patch(21, 33, ""), b"a = 1\n[[r]] # empty\n\n"),
        // The dotted pair ends last: its line goes too.
        (dotted_last, 0, patch(0, 25, ""), b"\n[[r]]\n"),
        (indented, 0, patch(6, 36, ""), b"x = 1\n[t]\n"),
        (multi, 0, patch(0, 26, ""), b""),
        // Rule (c).
        (b"a = 1\n\n[[r]]\nk = 1", 0, patch(6, 18, ""), b"a = 1\n"),
        (b"a = 1\r\n[[r]]\r\nk = 1", 0, patch(5, 19, ""), b"a = 1"),
        (b"a = 1\n[[r]] # e", 0, patch(5, 15, ""), b"a = 1"),
        (b"[[r]]\nk = 1", 0, patch(0, 11, ""), b""),
        (
            b"\xEF\xBB\xBF[[r]]\nk = 1",
            0,
            patch(3, 14, ""),
            b"\xEF\xBB\xBF",
        ),
        (
            b"\xEF\xBB\xBF[[r]]\r\nk = 1\r\n",
            0,
            patch(3, 17, ""),
            b"\xEF\xBB\xBF",
        ),
        (
            b"[[r]]\nk = 1\n[x]\ny = 2",
            0,
            patch(0, 12, ""),
            b"[x]\ny = 2",
        ),
    ];
    for (source, index, expected, result) in cases {
        check(
            source,
            patch_remove_row(source, &toml(source), "r", index),
            &expected,
            result,
        );
        assert!(parse_toml(result).is_ok());
    }
}

/// A removal: the source, the array and the row; the patch and the bytes it leaves.
type RemovalCase = (&'static [u8], &'static str, usize, Patch, &'static [u8]);

/// Ruling J144: one gap of blank lines stays where a row was. When a blank line follows the
/// removed lines, the blank lines right above the header go too (all of them: the gap is the
/// one after the row); when none follows, they stay. Blank lines hold nothing but spaces and
/// tabs; comments and pairs outside the row stay. In the file the app writes, a middle row
/// removed and appended again leaves one blank line before each row.
#[test]
fn a_removal_leaves_one_gap_of_blank_lines() {
    let three: &[u8] =
        b"version = 1\n\n[[bind]]\nkey = \"a\"\n\n[[bind]]\nkey = \"b\"\n\n[[bind]]\nkey = \"c\"\n";
    let cases: [RemovalCase; 12] = [
        (
            three,
            "bind",
            1,
            patch(32, 52, ""),
            b"version = 1\n\n[[bind]]\nkey = \"a\"\n\n[[bind]]\nkey = \"c\"\n",
        ),
        (
            three,
            "bind",
            0,
            patch(12, 32, ""),
            b"version = 1\n\n[[bind]]\nkey = \"b\"\n\n[[bind]]\nkey = \"c\"\n",
        ),
        // The last row: nothing follows, the blank line above stays.
        (
            three,
            "bind",
            2,
            patch(53, 72, ""),
            b"version = 1\n\n[[bind]]\nkey = \"a\"\n\n[[bind]]\nkey = \"b\"\n\n",
        ),
        // Two blank lines above, one after: the one after is the gap; and the other way.
        (
            b"a = 1\n\n\n[[r]]\nk = 1\n\n[[r]]\nk = 2\n",
            "r",
            0,
            patch(6, 20, ""),
            b"a = 1\n\n[[r]]\nk = 2\n",
        ),
        (
            b"a = 1\n\n[[r]]\nk = 1\n\n\n[[r]]\nk = 2\n",
            "r",
            0,
            patch(6, 19, ""),
            b"a = 1\n\n\n[[r]]\nk = 2\n",
        ),
        // The comments above and after stay.
        (
            b"a = 1\n# c\n\n[[r]]\nk = 1\n\n# d\n[[r]]\n",
            "r",
            0,
            patch(10, 23, ""),
            b"a = 1\n# c\n\n# d\n[[r]]\n",
        ),
        // No blank line after: the blank line above stays.
        (
            b"a = 1\n\n[[r]]\nk = 1\n# d\n[[r]]\n",
            "r",
            0,
            patch(7, 19, ""),
            b"a = 1\n\n# d\n[[r]]\n",
        ),
        // Lines of spaces and tabs are blank lines.
        (
            b"a = 1\n  \n[[r]]\nk = 1\n\t\n[[r]]\n",
            "r",
            0,
            patch(6, 21, ""),
            b"a = 1\n\t\n[[r]]\n",
        ),
        (
            b"a = 1\n\n[[r]]\nk = 1\n  ",
            "r",
            0,
            patch(6, 19, ""),
            b"a = 1\n  ",
        ),
        // After a byte order mark; each line with its own line break.
        (
            b"\xEF\xBB\xBF\n[[r]]\nk = 1\n\n[[r]]\n",
            "r",
            0,
            patch(3, 16, ""),
            b"\xEF\xBB\xBF\n[[r]]\n",
        ),
        (
            b"a = 1\r\n\r\n[[r]]\nk = 1\n\n[[r]]\n",
            "r",
            0,
            patch(7, 21, ""),
            b"a = 1\r\n\n[[r]]\n",
        ),
        // A row without a pair.
        (
            b"a = 1\n\n[[r]] # e\n\n[[r]]\n",
            "r",
            0,
            patch(6, 17, ""),
            b"a = 1\n\n[[r]]\n",
        ),
    ];
    for (source, array, index, expected, result) in cases {
        check(
            source,
            patch_remove_row(source, &toml(source), array, index),
            &expected,
            result,
        );
        assert!(parse_toml(result).is_ok());
    }
    // The CRLF form: line `n` starts `n` bytes later.
    let crlf = String::from_utf8_lossy(three).replace('\n', "\r\n");
    check(
        crlf.as_bytes(),
        patch_remove_row(crlf.as_bytes(), &toml(crlf.as_bytes()), "bind", 1),
        &patch(36, 59, ""),
        b"version = 1\r\n\r\n[[bind]]\r\nkey = \"a\"\r\n\r\n[[bind]]\r\nkey = \"c\"\r\n",
    );
    // The middle row moved to the end: one blank line before each row, as before.
    let removed: &[u8] = b"version = 1\n\n[[bind]]\nkey = \"a\"\n\n[[bind]]\nkey = \"c\"\n";
    check(
        removed,
        patch_append_row(removed, &toml(removed), "bind", &pairs(&[("key", "b")])),
        &patch(52, 52, "\n[[bind]]\nkey = \"b\"\n"),
        b"version = 1\n\n[[bind]]\nkey = \"a\"\n\n[[bind]]\nkey = \"c\"\n\n[[bind]]\nkey = \"b\"\n",
    );
}

/// A value over several lines is one token; a key or an array name that is not bare is a basic
/// string, and an array written as a literal string is the same array.
#[test]
fn values_and_names_as_written() {
    let multi = b"[[r]]\ns = \"\"\"\na\n\"\"\"\nk = 1\n";
    check(
        multi,
        patch_set_row_value(multi, &toml(multi), "r", 0, "s", &scalar("x")),
        &patch(10, 19, "\"x\""),
        b"[[r]]\ns = \"x\"\nk = 1\n",
    );
    let quoted = "[[\"팩 행\"]]\nk = 1\n".as_bytes();
    check(
        quoted,
        patch_set_row_value(
            quoted,
            &toml(quoted),
            "팩 행",
            0,
            "k",
            &TomlScalar::Integer(2),
        ),
        &patch(18, 19, "2"),
        "[[\"팩 행\"]]\nk = 2\n".as_bytes(),
    );
    let entries = [
        ("k".to_owned(), TomlScalar::Integer(3)),
        ("새 칸".to_owned(), scalar("a\"b\\")),
        ("on".to_owned(), TomlScalar::Bool(false)),
    ];
    let result =
        "[[\"팩 행\"]]\nk = 1\n\n[[\"팩 행\"]]\nk = 3\n\"새 칸\" = \"a\\\"b\\\\\"\non = false\n";
    check(
        quoted,
        patch_append_row(quoted, &toml(quoted), "팩 행", &entries),
        &patch(
            20,
            20,
            "\n[[\"팩 행\"]]\nk = 3\n\"새 칸\" = \"a\\\"b\\\\\"\non = false\n",
        ),
        result.as_bytes(),
    );
    let (_, read) = rows(result.as_bytes(), "팩 행");
    assert_eq!(read.len(), 2);
    assert_eq!(read[1][1], ("새 칸".to_owned(), "a\"b\\".to_owned()));
    // `[[ '팩 행' ]]` names the same array: the new row is its second.
    let literal = "[[ '팩 행' ]]\nk = 1\n".as_bytes();
    let expected = patch(22, 22, "\n[[\"팩 행\"]]\nk = 3\n");
    assert_eq!(
        patch_append_row(literal, &toml(literal), "팩 행", &entries[..1]),
        Ok(expected.clone())
    );
    let (keys, read) = rows(&applied(literal, &expected), "팩 행");
    assert_eq!(keys, ["팩 행"]);
    assert_eq!(read.len(), 2);
}

/// The end of the document as rules (a) and (b), and exactly one blank line right before the
/// new header (ruling J139): an empty document (a byte order mark alone included) gets the lines
/// with LF and no blank line; after a last line break, a blank line, none when the last line is
/// already blank (empty, or only spaces and tabs; blank lines already there stay); after a last
/// line without one, two line breaks first (one when that line is blank) and none at the end.
/// The line break is the document's: that of its first line with one.
#[test]
fn an_appended_row_keeps_the_end_of_the_document() {
    let entry = [("key".to_owned(), scalar("f1"))];
    let cases: [(&[u8], usize, Patch, &[u8]); 19] = [
        // Already blank at the end: no blank line more.
        (
            b"a = 1\n\n",
            1,
            patch(7, 7, "[[bind]]\nkey = \"f1\"\n"),
            b"a = 1\n\n[[bind]]\nkey = \"f1\"\n",
        ),
        (
            b"a = 1\r\n\r\n",
            1,
            patch(9, 9, "[[bind]]\r\nkey = \"f1\"\r\n"),
            b"a = 1\r\n\r\n[[bind]]\r\nkey = \"f1\"\r\n",
        ),
        (
            b"\n",
            1,
            patch(1, 1, "[[bind]]\nkey = \"f1\"\n"),
            b"\n[[bind]]\nkey = \"f1\"\n",
        ),
        (
            b"\xEF\xBB\xBF\r\n",
            1,
            patch(5, 5, "[[bind]]\r\nkey = \"f1\"\r\n"),
            b"\xEF\xBB\xBF\r\n[[bind]]\r\nkey = \"f1\"\r\n",
        ),
        (
            b"a = 1\n \t\n",
            1,
            patch(9, 9, "[[bind]]\nkey = \"f1\"\n"),
            b"a = 1\n \t\n[[bind]]\nkey = \"f1\"\n",
        ),
        (
            b"a = 1\n\n\n",
            1,
            patch(8, 8, "[[bind]]\nkey = \"f1\"\n"),
            b"a = 1\n\n\n[[bind]]\nkey = \"f1\"\n",
        ),
        (
            b"# c\n\n",
            0,
            patch(5, 5, "[[bind]]\n"),
            b"# c\n\n[[bind]]\n",
        ),
        // A last line of blanks without a line break: it becomes the blank line.
        (
            b"a = 1\n  ",
            1,
            patch(8, 8, "\n[[bind]]\nkey = \"f1\""),
            b"a = 1\n  \n[[bind]]\nkey = \"f1\"",
        ),
        (
            b"",
            1,
            patch(0, 0, "[[bind]]\nkey = \"f1\"\n"),
            b"[[bind]]\nkey = \"f1\"\n",
        ),
        (
            b"\xEF\xBB\xBF",
            1,
            patch(3, 3, "[[bind]]\nkey = \"f1\"\n"),
            b"\xEF\xBB\xBF[[bind]]\nkey = \"f1\"\n",
        ),
        (b"", 0, patch(0, 0, "[[bind]]\n"), b"[[bind]]\n"),
        (
            b"a = 1",
            1,
            patch(5, 5, "\n\n[[bind]]\nkey = \"f1\""),
            b"a = 1\n\n[[bind]]\nkey = \"f1\"",
        ),
        (
            b"a = 1",
            0,
            patch(5, 5, "\n\n[[bind]]"),
            b"a = 1\n\n[[bind]]",
        ),
        (
            b"a = 1\n",
            0,
            patch(6, 6, "\n[[bind]]\n"),
            b"a = 1\n\n[[bind]]\n",
        ),
        (
            b"a = 1\r\n",
            1,
            patch(7, 7, "\r\n[[bind]]\r\nkey = \"f1\"\r\n"),
            b"a = 1\r\n\r\n[[bind]]\r\nkey = \"f1\"\r\n",
        ),
        (
            b"x = 0\r\na = 1",
            1,
            patch(12, 12, "\r\n\r\n[[bind]]\r\nkey = \"f1\""),
            b"x = 0\r\na = 1\r\n\r\n[[bind]]\r\nkey = \"f1\"",
        ),
        // The first line's line break, not the last's.
        (
            b"a = 1\nb = 2\r\n",
            1,
            patch(13, 13, "\n[[bind]]\nkey = \"f1\"\n"),
            b"a = 1\nb = 2\r\n\n[[bind]]\nkey = \"f1\"\n",
        ),
        (
            b"# c",
            1,
            patch(3, 3, "\n\n[[bind]]\nkey = \"f1\""),
            b"# c\n\n[[bind]]\nkey = \"f1\"",
        ),
        // After a table with its own header: the row is the root's.
        (
            b"[t]\nk = 1\n",
            1,
            patch(10, 10, "\n[[bind]]\nkey = \"f1\"\n"),
            b"[t]\nk = 1\n\n[[bind]]\nkey = \"f1\"\n",
        ),
    ];
    for (source, count, expected, result) in cases {
        check(
            source,
            patch_append_row(source, &toml(source), "bind", &entry[..count]),
            &expected,
            result,
        );
        // A root array of one row, the last root key.
        let (keys, read) = rows(result, "bind");
        assert_eq!(keys.last().map(String::as_str), Some("bind"));
        assert_eq!(read.len(), 1);
    }
}

/// Ruling J139: the last row removed and the same row appended again gives the bytes back, its
/// blank line included: the hand file `chord.keymap.toml`, and a row appended to the LF and the
/// CRLF form of `mixed.keymap.toml`. Without a last line break the removal takes one of the two
/// line breaks before the row (rule (c)), and the row appended again ends with a line break.
#[test]
fn a_removed_row_appended_again_gives_the_bytes_back() {
    let chord = pairs(&[("key", "ctrl-k ctrl-r"), ("action", "shell.run.start")]);
    let removed: &[u8] = b"version = 1\n\n";
    check(
        CHORD,
        patch_remove_row(CHORD, &toml(CHORD), "bind", 0),
        &patch(13, 71, ""),
        removed,
    );
    check(
        removed,
        patch_append_row(removed, &toml(removed), "bind", &chord),
        &patch(
            13,
            13,
            "[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n",
        ),
        CHORD,
    );

    let new_bind: &[(&str, &str)] = &[("key", "ctrl-alt-k"), ("action", "shell.problems.show")];
    let appended_lines = edited(
        19..19,
        &[
            "",
            "[[bind]]",
            "key = \"ctrl-alt-k\"",
            "action = \"shell.problems.show\"",
        ],
    );
    let cases = [
        (
            "\n",
            patch(
                414,
                414,
                "\n[[bind]]\nkey = \"ctrl-alt-k\"\naction = \"shell.problems.show\"\n",
            ),
            patch(415, 474, ""),
            patch(
                415,
                415,
                "[[bind]]\nkey = \"ctrl-alt-k\"\naction = \"shell.problems.show\"\n",
            ),
        ),
        (
            "\r\n",
            patch(
                433,
                433,
                "\r\n[[bind]]\r\nkey = \"ctrl-alt-k\"\r\naction = \"shell.problems.show\"\r\n",
            ),
            patch(435, 497, ""),
            patch(
                435,
                435,
                "[[bind]]\r\nkey = \"ctrl-alt-k\"\r\naction = \"shell.problems.show\"\r\n",
            ),
        ),
    ];
    for (line_break, append, remove, again) in cases {
        let source = joined(&MIXED_LINES, line_break, true);
        let appended = joined(&appended_lines, line_break, true);
        // The removal leaves the blank line the row brought: the last line is blank.
        let left = joined(&edited(19..19, &[""]), line_break, true);
        check(
            &source,
            made(&source, &Edit::Append("bind", new_bind)),
            &append,
            &appended,
        );
        check(
            &appended,
            made(&appended, &Edit::Remove("bind", 2)),
            &remove,
            &left,
        );
        check(
            &left,
            made(&left, &Edit::Append("bind", new_bind)),
            &again,
            &appended,
        );
    }

    // Without a last line break.
    let source = joined(&MIXED_LINES, "\n", false);
    let appended = joined(&appended_lines, "\n", false);
    check(
        &source,
        made(&source, &Edit::Append("bind", new_bind)),
        &patch(
            413,
            413,
            "\n\n[[bind]]\nkey = \"ctrl-alt-k\"\naction = \"shell.problems.show\"",
        ),
        &appended,
    );
    check(
        &appended,
        made(&appended, &Edit::Remove("bind", 2)),
        &patch(414, 473, ""),
        MIXED,
    );
    check(
        MIXED,
        made(MIXED, &Edit::Append("bind", new_bind)),
        &patch(
            414,
            414,
            "\n[[bind]]\nkey = \"ctrl-alt-k\"\naction = \"shell.problems.show\"\n",
        ),
        &joined(&appended_lines, "\n", true),
    );
}

/// A name that is not an array of tables, a row that is not there, a key that is not in the
/// row; a row that is an inline table; a value that is not a scalar; a row with a part under a
/// later header; an existing name that is not an array of tables; a key given twice.
#[test]
fn every_refusal_says_why() {
    let source = b"n = 1\nbind = \"ctrl-k\"\nlist = [1]\nempty = []\ninline = [{ key = \"x\" }]\nmixed = [{ key = \"x\" }, 2]\nd.x = 1\n[h]\ny = 2\n[p.q]\n[[r]]\nk = 1\nopt.a = 1\narr = [1]\nt = { a = 1 }\n[r.sub]\nz = 1\n[[r]]\nk = 2\n";
    let tree = toml(source);
    let one = TomlScalar::Integer(1);
    let set = |array: &str, index: usize, key: &str| {
        patch_set_row_value(source, &tree, array, index, key, &one)
    };
    let remove = |array: &str, index: usize| patch_remove_row(source, &tree, array, index);
    for (array, index) in [
        ("zz", 0),
        ("n", 0),
        ("bind", 0),
        ("list", 0),
        ("empty", 0),
        ("h", 0),
        ("d", 0),
        ("p", 0),
        ("inline", 1),
        ("mixed", 1),
        ("r", 2),
    ] {
        assert_eq!(
            set(array, index, "k"),
            Err(PatchError::NoSuchPath),
            "{array} {index}"
        );
        assert_eq!(
            remove(array, index),
            Err(PatchError::NoSuchPath),
            "{array} {index}"
        );
    }
    for array in ["inline", "mixed"] {
        assert_eq!(set(array, 0, "key"), Err(PatchError::NotATable), "{array}");
        assert_eq!(remove(array, 0), Err(PatchError::NotATable), "{array}");
    }
    assert_eq!(set("r", 0, "zz"), Err(PatchError::NoSuchPath));
    assert_eq!(set("r", 1, "opt"), Err(PatchError::NoSuchPath));
    for key in ["opt", "arr", "t", "sub"] {
        assert_eq!(set("r", 0, key), Err(PatchError::NotAScalar), "{key}");
    }
    assert!(set("r", 0, "k").is_ok());
    assert!(set("r", 1, "k").is_ok());
    // `[r.sub]` belongs to the first row; its lines would stay behind.
    assert_eq!(remove("r", 0), Err(PatchError::NotATable));
    assert!(remove("r", 1).is_ok());

    let twice = pairs(&[("key", "a"), ("key", "b")]);
    let append = |array: &str, entries: &[(String, TomlScalar)]| {
        patch_append_row(source, &tree, array, entries)
    };
    for array in [
        "n", "bind", "list", "empty", "inline", "mixed", "d", "h", "p",
    ] {
        assert_eq!(append(array, &[]), Err(PatchError::NotATable), "{array}");
        assert_eq!(append(array, &twice), Err(PatchError::NotATable), "{array}");
    }
    assert_eq!(append("r", &twice), Err(PatchError::KeyExists));
    assert_eq!(append("new", &twice), Err(PatchError::KeyExists));
    assert!(append("r", &[]).is_ok());
    assert!(append("new", &pairs(&[("key", "a")])).is_ok());

    // The hand file whose `bind` is a text.
    let shape = toml(SHAPE);
    assert_eq!(
        patch_append_row(SHAPE, &shape, "bind", &[]),
        Err(PatchError::NotATable)
    );
    assert_eq!(
        patch_remove_row(SHAPE, &shape, "bind", 0),
        Err(PatchError::NoSuchPath)
    );

    // A part under a later header, also below a dotted key or as an array of tables.
    for source in [
        &b"[[r]]\nsub.x = 1\n[r.sub.y]\nz = 1\n"[..],
        b"[[r]]\nk = 1\n[[r.sub]]\nz = 1\n",
        b"[[r]]\nk = 1\n[r.sub]\n",
    ] {
        assert_eq!(
            patch_remove_row(source, &toml(source), "r", 0),
            Err(PatchError::NotATable),
            "{:?}",
            String::from_utf8_lossy(source)
        );
        assert_eq!(
            patch_set_row_value(source, &toml(source), "r", 0, "sub", &one),
            Err(PatchError::NotAScalar)
        );
    }
}

/// A tree that is not the tree of the source is stale, whatever the edit.
#[test]
fn a_tree_of_other_bytes_is_stale() {
    for (source, other) in [
        (&b"[[r]]\nk = 1\n"[..], &b"[[r]]\nk = 2\n"[..]),
        (b"[[r]]\nk = 1\n", b"[[r]]\nk = 1\n[[r]]\n"),
        (b"[[r]]\nk = ", b"[[r]]\nk = 1\n"),
    ] {
        let stale = toml(other);
        assert_eq!(
            patch_remove_row(source, &stale, "r", 0),
            Err(PatchError::StaleTree)
        );
        assert_eq!(
            patch_set_row_value(source, &stale, "r", 0, "k", &TomlScalar::Integer(3)),
            Err(PatchError::StaleTree)
        );
        assert_eq!(
            patch_append_row(source, &stale, "r", &[]),
            Err(PatchError::StaleTree)
        );
    }
}
