//! The range rules of contract 14 (`hbs_schema.md` 10): the six byte examples of the
//! description document, the variant without `[a]`, and the places where the parser's own
//! data differ from a rule (`hbs_files.md` 3.3). Every expected range is counted by hand from
//! the text above it; `␊` in a comment is a line feed.

use hbs_files::parse_toml;

use crate::support::{array, boolean, entry, integer, table, text, tree};

/// Rules 1, 2, 7. `name = "board_a"␊` (17 bytes).
#[test]
fn example_rules_1_2_7() {
    let expected = tree(17, vec![entry("name", (0, 4), text((7, 16), "board_a"))]);
    assert_eq!(parse_toml(b"name = \"board_a\"\n"), Ok(expected));
}

/// Rule 1, a quoted key. `"a b" = true␊` (13 bytes).
#[test]
fn example_rule_1_quoted_key() {
    let expected = tree(13, vec![entry("a b", (0, 5), boolean((8, 12), true))]);
    assert_eq!(parse_toml(b"\"a b\" = true\n"), Ok(expected));
}

/// Rules 1 and 5, dotted keys. `a.b = 1␊a.c = 2␊` (16 bytes).
#[test]
fn example_rules_1_5_dotted_keys() {
    let expected = tree(
        16,
        vec![entry(
            "a",
            (0, 1),
            table(
                (0, 1),
                vec![
                    entry("b", (2, 3), integer((6, 7), 1)),
                    entry("c", (10, 11), integer((14, 15), 2)),
                ],
            ),
        )],
    );
    assert_eq!(parse_toml(b"a.b = 1\na.c = 2\n"), Ok(expected));
}

/// Rule 3. `p = { x = 1, y = [2, 3] }␊` (26 bytes).
#[test]
fn example_rule_3() {
    let expected = tree(
        26,
        vec![entry(
            "p",
            (0, 1),
            table(
                (4, 25),
                vec![
                    entry("x", (6, 7), integer((10, 11), 1)),
                    entry(
                        "y",
                        (13, 14),
                        array((17, 23), vec![integer((18, 19), 2), integer((21, 22), 3)]),
                    ),
                ],
            ),
        )],
    );
    assert_eq!(parse_toml(b"p = { x = 1, y = [2, 3] }\n"), Ok(expected));
}

/// Rules 4 and 5. `[rail.vbat]␊max = "16 V"␊` (25 bytes).
#[test]
fn example_rules_4_5() {
    let expected = tree(
        25,
        vec![entry(
            "rail",
            (1, 5),
            table(
                (1, 5),
                vec![entry(
                    "vbat",
                    (6, 10),
                    table(
                        (0, 11),
                        vec![entry("max", (12, 15), text((18, 24), "16 V"))],
                    ),
                )],
            ),
        )],
    );
    assert_eq!(parse_toml(b"[rail.vbat]\nmax = \"16 V\"\n"), Ok(expected));
}

/// Rule 6. `[[rule]]␊after = "300 ms"␊[[rule]]␊after = "1 s"␊` (49 bytes).
#[test]
fn example_rule_6() {
    let expected = tree(
        49,
        vec![entry(
            "rule",
            (2, 6),
            array(
                (0, 8),
                vec![
                    table(
                        (0, 8),
                        vec![entry("after", (9, 14), text((17, 25), "300 ms"))],
                    ),
                    table(
                        (26, 34),
                        vec![entry("after", (35, 40), text((43, 48), "1 s"))],
                    ),
                ],
            ),
        )],
    );
    let bytes = b"[[rule]]\nafter = \"300 ms\"\n[[rule]]\nafter = \"1 s\"\n";
    assert_eq!(parse_toml(bytes), Ok(expected));
}

/// Rule 8, and a parent that gets its own header later (`hbs_files.md` 3.3 row 5).
/// `[a.x]␊[b]␊[a.y]␊[a]␊k = 1␊` (26 bytes): `a` comes first, its key is the one in `[a.x]`,
/// its range is its own header `[a]`.
#[test]
fn example_rule_8_parent_with_a_later_header() {
    let expected = tree(
        26,
        vec![
            entry(
                "a",
                (1, 2),
                table(
                    (16, 19),
                    vec![
                        entry("x", (3, 4), table((0, 5), vec![])),
                        entry("y", (13, 14), table((10, 15), vec![])),
                        entry("k", (20, 21), integer((24, 25), 1)),
                    ],
                ),
            ),
            entry("b", (7, 8), table((6, 9), vec![])),
        ],
    );
    assert_eq!(parse_toml(b"[a.x]\n[b]\n[a.y]\n[a]\nk = 1\n"), Ok(expected));
}

/// The same without the line `[a]` (16 bytes): `a` is only a parent and spans its first key
/// segment (rule 5).
#[test]
fn example_rule_8_without_the_own_header() {
    let expected = tree(
        16,
        vec![
            entry(
                "a",
                (1, 2),
                table(
                    (1, 2),
                    vec![
                        entry("x", (3, 4), table((0, 5), vec![])),
                        entry("y", (13, 14), table((10, 15), vec![])),
                    ],
                ),
            ),
            entry("b", (7, 8), table((6, 9), vec![])),
        ],
    );
    assert_eq!(parse_toml(b"[a.x]\n[b]\n[a.y]\n"), Ok(expected));
}

/// Two levels get their own header after a deeper one: `[a.b.c]␊[a.b]␊[a]␊` (18 bytes).
/// Both keys stay where `[a.b.c]` wrote them; each table spans its own header.
#[test]
fn parents_that_get_their_headers_later_keep_their_first_keys() {
    let expected = tree(
        18,
        vec![entry(
            "a",
            (1, 2),
            table(
                (14, 17),
                vec![entry(
                    "b",
                    (3, 4),
                    table((8, 13), vec![entry("c", (5, 6), table((0, 7), vec![]))]),
                )],
            ),
        )],
    );
    assert_eq!(parse_toml(b"[a.b.c]\n[a.b]\n[a]\n"), Ok(expected));
}

/// A header with blanks and quoted keys: the table spans `[` to `]` past the blanks, and each
/// key keeps its quotes. `[ "a b" . 'c' ]␊k = 1␊` (22 bytes).
#[test]
fn a_header_with_blanks_and_quoted_keys_spans_to_its_closing_bracket() {
    let expected = tree(
        22,
        vec![entry(
            "a b",
            (2, 7),
            table(
                (2, 7),
                vec![entry(
                    "c",
                    (10, 13),
                    table((0, 15), vec![entry("k", (16, 17), integer((20, 21), 1))]),
                )],
            ),
        )],
    );
    assert_eq!(parse_toml(b"[ \"a b\" . 'c' ]\nk = 1\n"), Ok(expected));
}

/// A bracket and an escaped quote inside a quoted key do not end the header, and a bracket in
/// the comment after it is not part of it. `["a\"]b"] # ]␊` (14 bytes): the key reads `a"]b`.
#[test]
fn a_bracket_inside_a_quoted_key_or_a_comment_does_not_end_the_header() {
    let expected = tree(14, vec![entry("a\"]b", (1, 8), table((0, 9), vec![]))]);
    assert_eq!(parse_toml(b"[\"a\\\"]b\"] # ]\n"), Ok(expected));
}

/// A header under an element of an array of tables belongs to the last element (the
/// document's reading of rules 4 and 6).
/// `[[r]]␊n = 1␊[r.s]␊m = 2␊[[r]]␊n = 3␊` (36 bytes).
#[test]
fn a_header_after_an_array_element_belongs_to_that_element() {
    let expected = tree(
        36,
        vec![entry(
            "r",
            (2, 3),
            array(
                (0, 5),
                vec![
                    table(
                        (0, 5),
                        vec![
                            entry("n", (6, 7), integer((10, 11), 1)),
                            entry(
                                "s",
                                (15, 16),
                                table((12, 17), vec![entry("m", (18, 19), integer((22, 23), 2))]),
                            ),
                        ],
                    ),
                    table((24, 29), vec![entry("n", (30, 31), integer((34, 35), 3))]),
                ],
            ),
        )],
    );
    let bytes = b"[[r]]\nn = 1\n[r.s]\nm = 2\n[[r]]\nn = 3\n";
    assert_eq!(parse_toml(bytes), Ok(expected));
}

/// The same path names other tables in two elements: each element's `s` keeps the key of its
/// own first header. `[[r]]␊[r.s.t]␊[[r]]␊[r.s.t]␊[r.s]␊` (34 bytes).
#[test]
fn a_parent_in_each_element_keeps_the_key_written_in_that_element() {
    let expected = tree(
        34,
        vec![entry(
            "r",
            (2, 3),
            array(
                (0, 5),
                vec![
                    table(
                        (0, 5),
                        vec![entry(
                            "s",
                            (9, 10),
                            table((9, 10), vec![entry("t", (11, 12), table((6, 13), vec![]))]),
                        )],
                    ),
                    table(
                        (14, 19),
                        vec![entry(
                            "s",
                            (23, 24),
                            table(
                                (28, 33),
                                vec![entry("t", (25, 26), table((20, 27), vec![]))],
                            ),
                        )],
                    ),
                ],
            ),
        )],
    );
    let bytes = b"[[r]]\n[r.s.t]\n[[r]]\n[r.s.t]\n[r.s]\n";
    assert_eq!(parse_toml(bytes), Ok(expected));
}

/// A header below a table made by dotted keys: the dotted parent spans its key (rule 5), the
/// header table its header. `[f]␊a.c = 1␊[f.a.t]␊s = true␊` (29 bytes).
#[test]
fn a_header_below_a_dotted_parent() {
    let expected = tree(
        29,
        vec![entry(
            "f",
            (1, 2),
            table(
                (0, 3),
                vec![entry(
                    "a",
                    (4, 5),
                    table(
                        (4, 5),
                        vec![
                            entry("c", (6, 7), integer((10, 11), 1)),
                            entry(
                                "t",
                                (17, 18),
                                table(
                                    (12, 19),
                                    vec![entry("s", (20, 21), boolean((24, 28), true))],
                                ),
                            ),
                        ],
                    ),
                )],
            ),
        )],
    );
    assert_eq!(
        parse_toml(b"[f]\na.c = 1\n[f.a.t]\ns = true\n"),
        Ok(expected)
    );
}

/// Dotted keys inside an inline table: the parent spans its first key segment (rule 5).
/// `p = { a.b = 1, a.c = 2 }␊` (25 bytes).
#[test]
fn dotted_keys_inside_an_inline_table() {
    let expected = tree(
        25,
        vec![entry(
            "p",
            (0, 1),
            table(
                (4, 24),
                vec![entry(
                    "a",
                    (6, 7),
                    table(
                        (6, 7),
                        vec![
                            entry("b", (8, 9), integer((12, 13), 1)),
                            entry("c", (17, 18), integer((21, 22), 2)),
                        ],
                    ),
                )],
            ),
        )],
    );
    assert_eq!(parse_toml(b"p = { a.b = 1, a.c = 2 }\n"), Ok(expected));
}

/// Keys in the order they are first written, whatever the table they are in: a key/value
/// line of the root after a header cannot exist, so the root holds `z` before the header
/// table `t`, and `t` holds its keys in file order.
/// `z = 1␊[t]␊y = 2␊x = 3␊` (22 bytes).
#[test]
fn entries_keep_the_order_of_the_file() {
    let expected = tree(
        22,
        vec![
            entry("z", (0, 1), integer((4, 5), 1)),
            entry(
                "t",
                (7, 8),
                table(
                    (6, 9),
                    vec![
                        entry("y", (10, 11), integer((14, 15), 2)),
                        entry("x", (16, 17), integer((20, 21), 3)),
                    ],
                ),
            ),
        ],
    );
    assert_eq!(parse_toml(b"z = 1\n[t]\ny = 2\nx = 3\n"), Ok(expected));
}

/// Comments and blank lines are part of no range. `# head␊k = 1 # tail␊␊# end␊` (27 bytes).
#[test]
fn comments_are_in_no_range() {
    let expected = tree(27, vec![entry("k", (7, 8), integer((11, 12), 1))]);
    assert_eq!(parse_toml(b"# head\nk = 1 # tail\n\n# end\n"), Ok(expected));
}

/// An empty document is an empty root; a document of only a byte order mark is a root that
/// holds it (rule 7). `\u{feff}name = "x"` puts `name` at `3..7` (`hbs_files.md` 3.3).
#[test]
fn the_root_spans_every_byte() {
    assert_eq!(parse_toml(b""), Ok(tree(0, vec![])));
    assert_eq!(parse_toml(b"\xEF\xBB\xBF"), Ok(tree(3, vec![])));
    assert_eq!(parse_toml(b"\n\n"), Ok(tree(2, vec![])));
    let expected = tree(13, vec![entry("name", (3, 7), text((10, 13), "x"))]);
    assert_eq!(parse_toml("\u{feff}name = \"x\"".as_bytes()), Ok(expected));
}
