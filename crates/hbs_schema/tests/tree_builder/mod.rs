//! `hbs_schema::fixtures::TreeBuilder`: the eight range rules of contract 14, one by one, and
//! what the builder refuses.
//!
//! Every expected tree is written out by hand. The byte offsets are counted from the text
//! in the comment above each test; each test also reads some of its ranges back from the
//! text, so a miscounted offset fails apart from the builder.

use hbs_schema::fixtures::{TreeBuilder, TreeItem};
use hbs_schema::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

fn entry(key: &str, key_range: ByteRange, value: TreeValue) -> TreeEntry {
    TreeEntry {
        key: key.to_owned(),
        key_range,
        value,
    }
}

fn integer(range: ByteRange, value: i128) -> TreeValue {
    TreeValue {
        range,
        kind: TreeKind::Integer(value),
    }
}

fn text(range: ByteRange, value: &str) -> TreeValue {
    TreeValue {
        range,
        kind: TreeKind::Text(value.to_owned()),
    }
}

fn array(range: ByteRange, items: Vec<TreeValue>) -> TreeValue {
    TreeValue {
        range,
        kind: TreeKind::Array(items),
    }
}

/// A table as a value: the value and the table carry the same range.
fn table(range: ByteRange, entries: Vec<TreeEntry>) -> TreeValue {
    TreeValue {
        range,
        kind: TreeKind::Table(TreeTable { range, entries }),
    }
}

/// Rule 7: the root table is the whole document.
fn tree(text: &str, entries: Vec<TreeEntry>) -> Tree {
    Tree {
        root: TreeTable {
            range: range(0, text.len()),
            entries,
        },
    }
}

fn slice(text: &str, range: ByteRange) -> &str {
    &text[range.start..range.end]
}

// Rules 1, 2 and 7.
//
// name = "board_a"      name 0..4, value 7..16, line feed 16
// schema = 1            schema 17..23, value 26..27, line feed 27
// flag = true           flag 28..32, value 35..39, line feed 39
// when = 1979-05-27     when 40..44, value 47..57, line feed 57
const SCALARS: &str = "name = \"board_a\"\nschema = 1\nflag = true\nwhen = 1979-05-27\n";

#[test]
fn a_key_is_its_text_and_a_scalar_is_its_whole_token() {
    assert_eq!(SCALARS.len(), 58);
    assert_eq!(slice(SCALARS, range(7, 16)), "\"board_a\"");
    assert_eq!(slice(SCALARS, range(17, 23)), "schema");
    assert_eq!(slice(SCALARS, range(47, 57)), "1979-05-27");

    let built = TreeBuilder::new("scalars", SCALARS)
        .pair("name", TreeItem::text("board_a"))
        .pair("schema", TreeItem::integer(1))
        .pair("flag", TreeItem::boolean(true))
        .pair("when", TreeItem::other("1979-05-27"))
        .finish();

    let expected = tree(
        SCALARS,
        vec![
            // The quotes belong to the range of the value, not to the value.
            entry("name", range(0, 4), text(range(7, 16), "board_a")),
            entry("schema", range(17, 23), integer(range(26, 27), 1)),
            entry(
                "flag",
                range(28, 32),
                TreeValue {
                    range: range(35, 39),
                    kind: TreeKind::Bool(true),
                },
            ),
            // A scalar of another kind is kept as written.
            entry(
                "when",
                range(40, 44),
                TreeValue {
                    range: range(47, 57),
                    kind: TreeKind::Other {
                        raw: "1979-05-27".to_owned(),
                    },
                },
            ),
        ],
    );
    assert_eq!(built, expected);
    assert_eq!(built.root.range, range(0, 58));
}

// Rule 1, quoted keys.
//
// "a b" = 'x y'         key 0..5 with its quotes, value 8..13 with its quotes, line feed 13
// 'k.1' = 1             key 14..19 with its quotes, value 22..23, line feed 23
const QUOTED: &str = "\"a b\" = 'x y'\n'k.1' = 1\n";

#[test]
fn a_quoted_key_has_its_quotes_in_its_range_and_not_in_its_key() {
    assert_eq!(QUOTED.len(), 24);
    assert_eq!(slice(QUOTED, range(0, 5)), "\"a b\"");
    assert_eq!(slice(QUOTED, range(8, 13)), "'x y'");
    assert_eq!(slice(QUOTED, range(14, 19)), "'k.1'");

    let built = TreeBuilder::new("quoted", QUOTED)
        .pair("\"a b\"", TreeItem::text_as("'x y'", "x y"))
        // A dot inside quotes does not split the key.
        .pair("'k.1'", TreeItem::integer(1))
        .finish();

    let expected = tree(
        QUOTED,
        vec![
            entry("a b", range(0, 5), text(range(8, 13), "x y")),
            entry("k.1", range(14, 19), integer(range(22, 23), 1)),
        ],
    );
    assert_eq!(built, expected);
}

// The two one-line examples of the description document (`hbs_schema.md`, tree section), with
// the numbers printed there. The other examples of that section are the texts `DOTTED`,
// `INLINE`, `HEADER`, `TABLES` and `ORDER` of this file.
#[test]
fn the_one_line_examples_of_the_description_document_hold() {
    // name = "board_a"      17 bytes: key 0..4, value 7..16
    let named = "name = \"board_a\"
";
    assert_eq!(named.len(), 17);
    let built = TreeBuilder::new("document_example", named)
        .pair("name", TreeItem::text("board_a"))
        .finish();
    assert_eq!(
        built,
        Tree {
            root: TreeTable {
                range: range(0, 17),
                entries: vec![entry("name", range(0, 4), text(range(7, 16), "board_a"))],
            },
        }
    );

    // "a b" = true          13 bytes: key 0..5, value 8..12
    let quoted = "\"a b\" = true
";
    assert_eq!(quoted.len(), 13);
    let built = TreeBuilder::new("document_example", quoted)
        .pair("\"a b\"", TreeItem::boolean(true))
        .finish();
    assert_eq!(
        built,
        Tree {
            root: TreeTable {
                range: range(0, 13),
                entries: vec![entry(
                    "a b",
                    range(0, 5),
                    TreeValue {
                        range: range(8, 12),
                        kind: TreeKind::Bool(true),
                    },
                )],
            },
        }
    );
}

// Rules 1 and 5, dotted keys.
//
// a.b = 1               a 0..1, b 2..3, value 6..7, line feed 7
// a.c = 2               a 8..9, c 10..11, value 14..15, line feed 15
const DOTTED: &str = "a.b = 1\na.c = 2\n";

#[test]
fn a_dotted_key_gives_one_entry_per_segment_under_a_parent_only_table() {
    assert_eq!(DOTTED.len(), 16);

    let built = TreeBuilder::new("dotted", DOTTED)
        .dotted(&["a", "b"], TreeItem::integer(1))
        .dotted(&["a", "c"], TreeItem::integer(2))
        .finish();

    let expected = tree(
        DOTTED,
        vec![entry(
            "a",
            // Where `a` is first written, not where it is written again.
            range(0, 1),
            // The table exists only as a parent: its range is its key segment.
            table(
                range(0, 1),
                vec![
                    entry("b", range(2, 3), integer(range(6, 7), 1)),
                    entry("c", range(10, 11), integer(range(14, 15), 2)),
                ],
            ),
        )],
    );
    assert_eq!(built, expected);
}

// Rule 3.
//
// p = { x = 1, y = [2, 3] }
// p 0..1, `{` 4, x 6..7, 1 10..11, y 13..14, `[` 17, 2 18..19, 3 21..22, `]` 22, `}` 24
const INLINE: &str = "p = { x = 1, y = [2, 3] }\n";

#[test]
fn an_inline_table_and_an_array_run_from_their_opening_to_their_closing_bracket() {
    assert_eq!(INLINE.len(), 26);
    assert_eq!(slice(INLINE, range(4, 25)), "{ x = 1, y = [2, 3] }");
    assert_eq!(slice(INLINE, range(17, 23)), "[2, 3]");

    let built = TreeBuilder::new("inline", INLINE)
        .pair(
            "p",
            TreeItem::inline(vec![
                ("x", TreeItem::integer(1)),
                (
                    "y",
                    TreeItem::array(vec![TreeItem::integer(2), TreeItem::integer(3)]),
                ),
            ]),
        )
        .finish();

    let expected = tree(
        INLINE,
        vec![entry(
            "p",
            range(0, 1),
            table(
                range(4, 25),
                vec![
                    entry("x", range(6, 7), integer(range(10, 11), 1)),
                    entry(
                        "y",
                        range(13, 14),
                        array(
                            range(17, 23),
                            vec![integer(range(18, 19), 2), integer(range(21, 22), 3)],
                        ),
                    ),
                ],
            ),
        )],
    );
    assert_eq!(built, expected);
}

// Rule 3, an array over several lines with a comment and a comma after the last value.
//
// a = [                 a 0..1, `[` 4, line feed 5
//   1, # one            1 8..9, line feed 16
//   2,                  2 19..20, line feed 21
// ]                     `]` 22, line feed 23
// e = []                e 24..25, `[]` 28..30, line feed 30
// t = {}                t 31..32, `{}` 35..37, line feed 37
const ARRAYS: &str = "a = [\n  1, # one\n  2,\n]\ne = []\nt = {}\n";

#[test]
fn an_array_may_span_lines_and_empty_brackets_are_values() {
    assert_eq!(ARRAYS.len(), 38);
    assert_eq!(slice(ARRAYS, range(4, 23)), "[\n  1, # one\n  2,\n]");

    let built = TreeBuilder::new("arrays", ARRAYS)
        .pair(
            "a",
            TreeItem::array(vec![TreeItem::integer(1), TreeItem::integer(2)]),
        )
        .pair("e", TreeItem::array(Vec::new()))
        .pair("t", TreeItem::inline(Vec::new()))
        .finish();

    let expected = tree(
        ARRAYS,
        vec![
            entry(
                "a",
                range(0, 1),
                array(
                    range(4, 23),
                    vec![integer(range(8, 9), 1), integer(range(19, 20), 2)],
                ),
            ),
            entry("e", range(24, 25), array(range(28, 30), Vec::new())),
            entry("t", range(31, 32), table(range(35, 37), Vec::new())),
        ],
    );
    assert_eq!(built, expected);
}

// Rules 4 and 5.
//
// [rail.vbat]           header 0..11, rail 1..5, vbat 6..10, line feed 11
// max = "16 V"          max 12..15, value 18..24, line feed 24
const HEADER: &str = "[rail.vbat]\nmax = \"16 V\"\n";

#[test]
fn a_header_table_is_its_header_and_its_parent_is_its_key_segment() {
    assert_eq!(HEADER.len(), 25);
    assert_eq!(slice(HEADER, range(0, 11)), "[rail.vbat]");
    assert_eq!(slice(HEADER, range(1, 5)), "rail");
    assert_eq!(slice(HEADER, range(6, 10)), "vbat");

    let built = TreeBuilder::new("header", HEADER)
        .header(&["rail", "vbat"])
        .pair("max", TreeItem::text("16 V"))
        .finish();

    let expected = tree(
        HEADER,
        vec![entry(
            "rail",
            range(1, 5),
            // Rule 5: `rail` exists only as a parent in the header.
            table(
                range(1, 5),
                vec![entry(
                    "vbat",
                    range(6, 10),
                    // Rule 4: the header from `[` to `]`, not the lines below it.
                    table(
                        range(0, 11),
                        vec![entry("max", range(12, 15), text(range(18, 24), "16 V"))],
                    ),
                )],
            ),
        )],
    );
    assert_eq!(built, expected);
}

// Rules 4, 5 and 8.
//
// [a.x]                 header 0..5, a 1..2, x 3..4, line feed 5
// [b]                   header 6..9, b 7..8, line feed 9
// [a.y]                 header 10..15, a 11..12, y 13..14, line feed 15
// [a]                   header 16..19, a 17..18, line feed 19
// k = 1                 k 20..21, value 24..25, line feed 25
const ORDER: &str = "[a.x]\n[b]\n[a.y]\n[a]\nk = 1\n";

#[test]
fn entries_keep_the_order_of_first_appearance() {
    assert_eq!(ORDER.len(), 26);

    // The first three headers alone: `a` is still a parent only.
    let parents_only = &ORDER[..16];
    let built = TreeBuilder::new("order", parents_only)
        .header(&["a", "x"])
        .header(&["b"])
        .header(&["a", "y"])
        .finish();
    let expected = tree(
        parents_only,
        vec![
            entry(
                "a",
                range(1, 2),
                table(
                    range(1, 2),
                    vec![
                        entry("x", range(3, 4), table(range(0, 5), Vec::new())),
                        entry("y", range(13, 14), table(range(10, 15), Vec::new())),
                    ],
                ),
            ),
            // `b` comes after `a`, although `[a.y]` is written after `[b]`.
            entry("b", range(7, 8), table(range(6, 9), Vec::new())),
        ],
    );
    assert_eq!(built, expected);
}

#[test]
fn a_parent_that_gets_its_own_header_takes_the_range_of_that_header() {
    let built = TreeBuilder::new("order", ORDER)
        .header(&["a", "x"])
        .header(&["b"])
        .header(&["a", "y"])
        .header(&["a"])
        .pair("k", TreeItem::integer(1))
        .finish();

    let expected = tree(
        ORDER,
        vec![
            entry(
                "a",
                // The key keeps the place where it was first written, in `[a.x]`.
                range(1, 2),
                // The table is no longer a parent only: rule 4 gives it its header `[a]`.
                table(
                    range(16, 19),
                    vec![
                        entry("x", range(3, 4), table(range(0, 5), Vec::new())),
                        entry("y", range(13, 14), table(range(10, 15), Vec::new())),
                        entry("k", range(20, 21), integer(range(24, 25), 1)),
                    ],
                ),
            ),
            entry("b", range(7, 8), table(range(6, 9), Vec::new())),
        ],
    );
    assert_eq!(built, expected);
}

// Rule 6.
//
// [[rule]]              header 0..8, rule 2..6, line feed 8
// after = "300 ms"      after 9..14, value 17..25, line feed 25
// [[rule]]              header 26..34, line feed 34
// after = "1 s"         after 35..40, value 43..48, line feed 48
const TABLES: &str = "[[rule]]\nafter = \"300 ms\"\n[[rule]]\nafter = \"1 s\"\n";

#[test]
fn an_array_of_tables_is_its_first_header_and_each_element_its_own() {
    assert_eq!(TABLES.len(), 49);
    assert_eq!(slice(TABLES, range(0, 8)), "[[rule]]");
    assert_eq!(slice(TABLES, range(26, 34)), "[[rule]]");
    assert_eq!(slice(TABLES, range(43, 48)), "\"1 s\"");

    let built = TreeBuilder::new("tables", TABLES)
        .array_header(&["rule"])
        .pair("after", TreeItem::text("300 ms"))
        .array_header(&["rule"])
        .pair("after", TreeItem::text("1 s"))
        .finish();

    let expected = tree(
        TABLES,
        vec![entry(
            "rule",
            range(2, 6),
            array(
                range(0, 8),
                vec![
                    table(
                        range(0, 8),
                        vec![entry("after", range(9, 14), text(range(17, 25), "300 ms"))],
                    ),
                    table(
                        range(26, 34),
                        vec![entry("after", range(35, 40), text(range(43, 48), "1 s"))],
                    ),
                ],
            ),
        )],
    );
    assert_eq!(built, expected);
}

// Rule 6 with a table below each element.
//
// [[r]]                 header 0..5, r 2..3, line feed 5
// [r.s]                 header 6..11, s 9..10, line feed 11
// w = 1                 w 12..13, value 16..17, line feed 17
// [[r]]                 header 18..23, line feed 23
// [r.s]                 header 24..29, s 27..28, line feed 29
// w = 2                 w 30..31, value 34..35, line feed 35
const NESTED: &str = "[[r]]\n[r.s]\nw = 1\n[[r]]\n[r.s]\nw = 2\n";

#[test]
fn a_header_below_an_array_of_tables_goes_into_its_last_element() {
    assert_eq!(NESTED.len(), 36);

    let built = TreeBuilder::new("nested", NESTED)
        .array_header(&["r"])
        .header(&["r", "s"])
        .pair("w", TreeItem::integer(1))
        .array_header(&["r"])
        .header(&["r", "s"])
        .pair("w", TreeItem::integer(2))
        .finish();

    let expected = tree(
        NESTED,
        vec![entry(
            "r",
            range(2, 3),
            array(
                range(0, 5),
                vec![
                    table(
                        range(0, 5),
                        vec![entry(
                            "s",
                            range(9, 10),
                            table(
                                range(6, 11),
                                vec![entry("w", range(12, 13), integer(range(16, 17), 1))],
                            ),
                        )],
                    ),
                    table(
                        range(18, 23),
                        vec![entry(
                            "s",
                            range(27, 28),
                            table(
                                range(24, 29),
                                vec![entry("w", range(30, 31), integer(range(34, 35), 2))],
                            ),
                        )],
                    ),
                ],
            ),
        )],
    );
    assert_eq!(built, expected);
}

#[test]
fn a_byte_order_mark_and_crlf_are_inside_the_root_and_outside_every_token() {
    // BOM 0..3, a 3..4, value 7..8, CR 8, LF 9.
    let bytes = b"\xEF\xBB\xBFa = 1\r\n";
    let source = std::str::from_utf8(bytes).unwrap();
    assert_eq!(source.len(), 10);

    let built = TreeBuilder::new("bom", source)
        .pair("a", TreeItem::integer(1))
        .finish();

    let expected = Tree {
        root: TreeTable {
            // Rule 7: the whole document, the byte order mark included.
            range: range(0, 10),
            entries: vec![entry("a", range(3, 4), integer(range(7, 8), 1))],
        },
    };
    assert_eq!(built, expected);
}

// # 주석 a = 9          the comment line: `a` at byte 9 is not a key
// a = 1 # a = 2         a 15..16, value 19..20, the comment from byte 21
const COMMENTS: &str = "# 주석 a = 9\na = 1 # a = 2\n";

#[test]
fn what_is_written_in_a_comment_is_not_taken_for_a_key_or_a_value() {
    assert_eq!(COMMENTS.len(), 29);
    assert_eq!(slice(COMMENTS, range(9, 10)), "a");
    assert_eq!(slice(COMMENTS, range(15, 16)), "a");

    let built = TreeBuilder::new("comments", COMMENTS)
        .pair("a", TreeItem::integer(1))
        .finish();

    let expected = tree(
        COMMENTS,
        vec![entry("a", range(15, 16), integer(range(19, 20), 1))],
    );
    assert_eq!(built, expected);
}

/// A text shaped like the stage-1 data files, written for this test.
const PROFILE: &str = "\
# A profile-shaped text.
schema = 1
name = \"board_x\"
tags = [\"a\", \"b\"]

[rail.vbat]
nominal = \"12 V\"   # volts
max = \"16 V\"

[role.main]
type = \"supply\"
draw = { role = \"main\", current = \"250 mA\" }

[[rule]]
after = \"300 ms\"

[[rule]]
after = \"1 s\"
";

/// One line per key and per array element: the path, the key as written and the value as
/// written, all read back from the text through the ranges of the tree.
fn written(source: &str, table: &TreeTable, path: &str, lines: &mut Vec<String>) {
    for entry in &table.entries {
        let here = if path.is_empty() {
            entry.key.clone()
        } else {
            format!("{path}.{}", entry.key)
        };
        lines.push(format!(
            "{here} <{}> = <{}>",
            slice(source, entry.key_range),
            slice(source, entry.value.range)
        ));
        written_below(source, &entry.value, &here, lines);
    }
}

fn written_below(source: &str, value: &TreeValue, path: &str, lines: &mut Vec<String>) {
    match &value.kind {
        TreeKind::Table(table) => {
            assert_eq!(table.range, value.range, "{path}");
            written(source, table, path, lines);
        }
        TreeKind::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                let here = format!("{path}[{index}]");
                lines.push(format!("{here} = <{}>", slice(source, item.range)));
                written_below(source, item, &here, lines);
            }
        }
        TreeKind::Text(_) | TreeKind::Integer(_) | TreeKind::Bool(_) | TreeKind::Other { .. } => {}
    }
}

#[test]
fn every_range_of_a_file_shaped_text_reads_back_as_its_token() {
    let built = TreeBuilder::new("profile", PROFILE)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("board_x"))
        .pair(
            "tags",
            TreeItem::array(vec![TreeItem::text("a"), TreeItem::text("b")]),
        )
        .header(&["rail", "vbat"])
        .pair("nominal", TreeItem::text("12 V"))
        .pair("max", TreeItem::text("16 V"))
        .header(&["role", "main"])
        .pair("type", TreeItem::text("supply"))
        .pair(
            "draw",
            TreeItem::inline(vec![
                ("role", TreeItem::text("main")),
                ("current", TreeItem::text("250 mA")),
            ]),
        )
        .array_header(&["rule"])
        .pair("after", TreeItem::text("300 ms"))
        .array_header(&["rule"])
        .pair("after", TreeItem::text("1 s"))
        .finish();

    let mut lines = Vec::new();
    written(PROFILE, &built.root, "", &mut lines);
    assert_eq!(
        lines,
        [
            "schema <schema> = <1>",
            "name <name> = <\"board_x\">",
            "tags <tags> = <[\"a\", \"b\"]>",
            "tags[0] = <\"a\">",
            "tags[1] = <\"b\">",
            "rail <rail> = <rail>",
            "rail.vbat <vbat> = <[rail.vbat]>",
            "rail.vbat.nominal <nominal> = <\"12 V\">",
            "rail.vbat.max <max> = <\"16 V\">",
            "role <role> = <role>",
            "role.main <main> = <[role.main]>",
            "role.main.type <type> = <\"supply\">",
            "role.main.draw <draw> = <{ role = \"main\", current = \"250 mA\" }>",
            "role.main.draw.role <role> = <\"main\">",
            "role.main.draw.current <current> = <\"250 mA\">",
            "rule <rule> = <[[rule]]>",
            "rule[0] = <[[rule]]>",
            "rule[0].after <after> = <\"300 ms\">",
            "rule[1] = <[[rule]]>",
            "rule[1].after <after> = <\"1 s\">",
        ]
    );
    assert_eq!(built.root.range, range(0, PROFILE.len()));

    // The values are the declared ones, and the two elements are two places in the text.
    let nominal = built
        .root
        .get("rail")
        .and_then(|rail| match &rail.value.kind {
            TreeKind::Table(rail) => rail.get("vbat"),
            _ => None,
        })
        .and_then(|vbat| match &vbat.value.kind {
            TreeKind::Table(vbat) => vbat.get("nominal"),
            _ => None,
        })
        .map(|nominal| &nominal.value.kind);
    assert_eq!(nominal, Some(&TreeKind::Text("12 V".to_owned())));
    let Some(TreeKind::Array(rules)) = built.root.get("rule").map(|rule| &rule.value.kind) else {
        panic!("`rule` is not an array");
    };
    let starts: Vec<usize> = rules.iter().map(|rule| rule.range.start).collect();
    assert_eq!(starts.len(), 2);
    assert!(starts[0] < starts[1]);
    assert_eq!(
        built.root.get("rule").map(|rule| rule.value.range.start),
        Some(starts[0])
    );
}

#[test]
#[should_panic(
    expected = "left_over: TreeBuilder: the text holds more than was declared, from byte 6: `b = 2"
)]
fn a_text_with_more_than_was_declared_is_refused() {
    TreeBuilder::new("left_over", "a = 1\nb = 2\n")
        .pair("a", TreeItem::integer(1))
        .finish();
}

#[test]
#[should_panic(expected = "wrong_key: TreeBuilder: expected the key `b` at byte 0, found `a = 1")]
fn a_key_that_is_not_the_next_thing_in_the_text_is_refused() {
    TreeBuilder::new("wrong_key", "a = 1\n").pair("b", TreeItem::integer(1));
}

#[test]
#[should_panic(
    expected = "key_start: TreeBuilder: the key `max` at byte 0 does not end there; the text goes on with `_current = 1"
)]
fn the_start_of_a_longer_key_is_not_the_key() {
    TreeBuilder::new("key_start", "max_current = 1\n").pair("max", TreeItem::integer(1));
}

#[test]
#[should_panic(expected = "wrong_value: TreeBuilder: expected the value `1` at byte 4, found `2")]
fn a_value_that_is_not_the_one_in_the_text_is_refused() {
    TreeBuilder::new("wrong_value", "a = 2\n").pair("a", TreeItem::integer(1));
}

#[test]
#[should_panic(
    expected = "value_start: TreeBuilder: the value `1` at byte 4 does not end there; the text goes on with `2"
)]
fn the_start_of_a_longer_value_is_not_the_value() {
    TreeBuilder::new("value_start", "a = 12\n").pair("a", TreeItem::integer(1));
}

#[test]
#[should_panic(expected = "next_line: TreeBuilder: expected the value `1` at byte 4, found `# x")]
fn a_value_is_on_the_line_of_its_key() {
    TreeBuilder::new("next_line", "a = # x\n1\n").pair("a", TreeItem::integer(1));
}

#[test]
#[should_panic(
    expected = "twice: TreeBuilder: the key `a` at byte 6 is written twice in one table"
)]
fn a_key_declared_twice_in_one_table_is_refused() {
    TreeBuilder::new("twice", "a = 1\na = 2\n")
        .pair("a", TreeItem::integer(1))
        .pair("a", TreeItem::integer(2));
}

#[test]
#[should_panic(expected = "kind: TreeBuilder: expected the key `r` at byte 1, found `[r]]")]
fn a_table_header_is_not_an_array_of_tables_header() {
    TreeBuilder::new("kind", "[[r]]\n").header(&["r"]);
}

#[test]
#[should_panic(
    expected = "kind: TreeBuilder: expected the start of an array-of-tables header `[[` at byte 0, found `[r]"
)]
fn an_array_of_tables_header_is_not_a_table_header() {
    TreeBuilder::new("kind", "[r]\n").array_header(&["r"]);
}

#[test]
#[should_panic(expected = "again: TreeBuilder: the header at byte 4 names `a`")]
fn a_table_cannot_have_two_headers() {
    TreeBuilder::new("again", "[a]\n[a]\n")
        .header(&["a"])
        .header(&["a"]);
}

#[test]
#[should_panic(expected = "mixed: TreeBuilder: the header at byte 4 names `a`")]
fn a_table_cannot_become_an_array_of_tables() {
    TreeBuilder::new("mixed", "[a]\n[[a]]\n")
        .header(&["a"])
        .array_header(&["a"]);
}

#[test]
#[should_panic(expected = "into_value: TreeBuilder: `a` is not a table that a key can go into")]
fn a_dotted_key_cannot_go_through_a_value() {
    TreeBuilder::new("into_value", "a = 1\na.b = 2\n")
        .pair("a", TreeItem::integer(1))
        .dotted(&["a", "b"], TreeItem::integer(2));
}

#[test]
#[should_panic(expected = "escape: TreeBuilder: the quoted key \"a\\\"b\" holds an escape")]
fn a_quoted_key_with_an_escape_is_outside_the_builder() {
    TreeBuilder::new("escape", "\"a\\\"b\" = 1\n").pair("\"a\\\"b\"", TreeItem::integer(1));
}

#[test]
#[should_panic(expected = "bare: TreeBuilder: `a b` is not a key as written")]
fn a_key_with_a_space_must_be_given_with_its_quotes() {
    TreeBuilder::new("bare", "\"a b\" = 1\n").pair("a b", TreeItem::integer(1));
}

#[test]
#[should_panic(expected = "TreeItem::text: `say \"hi\"` is not written as it reads")]
fn a_string_with_a_quote_needs_its_written_form() {
    let _item = TreeItem::text("say \"hi\"");
}
