//! Byte cases of the four range patches (`hbs_files.md` 21): each operation's range and text
//! counted by hand, the result's bytes and its tree, the rules (a) to (d) of the line ends and
//! the root table, the line break of the line a patch goes after, the escapes of a basic string
//! and of a quoted key, and every refusal. The locality property over generated documents is in
//! `locality`.

use hbs_files::{
    PatchError, TomlScalar, parse_toml, patch_append_table, patch_insert_key, patch_remove_key,
    patch_set_value,
};
use hbs_schema::{Tree, TreeKind, TreeValue};
use hbs_text::{ByteRange, Patch};

/// The bytes of a case: a source or a result.
type Bytes = &'static [u8];
/// The keys of a case: a path, a table or a header.
type Keys = &'static [&'static str];

fn tree(source: &[u8]) -> Tree {
    match parse_toml(source) {
        Ok(tree) => tree,
        Err(error) => panic!(
            "{:?} is not TOML: {error:?}",
            String::from_utf8_lossy(source)
        ),
    }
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

fn text(value: &str) -> TomlScalar {
    TomlScalar::Text(value.to_owned())
}

/// The value at `path` of the tree of `bytes`.
fn value_at(bytes: &[u8], path: &[&str]) -> TreeValue {
    let tree = tree(bytes);
    let mut table = &tree.root;
    for (index, segment) in path.iter().enumerate() {
        let Some(entry) = table.entries.iter().find(|entry| entry.key == *segment) else {
            panic!("no {segment} in {:?}", String::from_utf8_lossy(bytes));
        };
        if index + 1 == path.len() {
            return entry.value.clone();
        }
        let TreeKind::Table(inner) = &entry.value.kind else {
            panic!("{segment} is not a table");
        };
        table = inner;
    }
    panic!("an empty path")
}

/// Each case: the patch made, its exact range and text, and the result it gives.
fn check(source: &[u8], made: Result<Patch, PatchError>, expected: Patch, result: &[u8]) {
    assert_eq!(
        made,
        Ok(expected.clone()),
        "{:?}",
        String::from_utf8_lossy(source)
    );
    let after = applied(source, &expected);
    assert_eq!(
        String::from_utf8_lossy(&after),
        String::from_utf8_lossy(result),
        "{:?}",
        String::from_utf8_lossy(source)
    );
    assert!(
        parse_toml(&after).is_ok(),
        "{:?}",
        String::from_utf8_lossy(&after)
    );
}

#[test]
fn set_value_replaces_the_value_token_only() {
    let cases: [(Bytes, Keys, TomlScalar, Patch, Bytes); 7] = [
        // `name = ` 0..7, `"a"` 7..10, the comment stays.
        (
            b"name = \"a\"  # c\nn = 1\n",
            &["name"],
            text("b\"c"),
            patch(7, 10, "\"b\\\"c\""),
            b"name = \"b\\\"c\"  # c\nn = 1\n",
        ),
        (
            b"n = 0x10\n",
            &["n"],
            TomlScalar::Integer(-5),
            patch(4, 8, "-5"),
            b"n = -5\n",
        ),
        (
            b"f = 1.5\n",
            &["f"],
            TomlScalar::Bool(true),
            patch(4, 7, "true"),
            b"f = true\n",
        ),
        // In an inline table: `"x"` at 17..20.
        (
            b"t = { a = 1, b = \"x\" }\n",
            &["t", "b"],
            text("yy"),
            patch(17, 20, "\"yy\""),
            b"t = { a = 1, b = \"yy\" }\n",
        ),
        // Under a dotted key: `1` at 6..7.
        (
            b"a.b = 1\n",
            &["a", "b"],
            TomlScalar::Integer(2),
            patch(6, 7, "2"),
            b"a.b = 2\n",
        ),
        // In a header table, over a literal string.
        (
            b"[t]\nk = 'lit'\n",
            &["t", "k"],
            text("새 값"),
            patch(8, 13, "\"새 값\""),
            "[t]\nk = \"새 값\"\n".as_bytes(),
        ),
        // A byte order mark and CRLF stay: `1` at 7..8.
        (
            b"\xEF\xBB\xBFa = 1\r\n",
            &["a"],
            TomlScalar::Integer(22),
            patch(7, 8, "22"),
            b"\xEF\xBB\xBFa = 22\r\n",
        ),
    ];
    for (source, path, value, expected, result) in cases {
        check(
            source,
            patch_set_value(source, &tree(source), path, &value),
            expected,
            result,
        );
    }
}

/// A basic string with the escapes TOML requires reads back as the same text.
#[test]
fn a_text_is_written_with_the_escapes_toml_requires() {
    let source = b"s = 'x'\n";
    let written = "q\"b\\n\nt\tc\u{1}d\u{7f}e\u{8}f\u{c}g\rh 한";
    let made = patch_set_value(source, &tree(source), &["s"], &text(written)).unwrap();
    assert_eq!(
        made.text,
        "\"q\\\"b\\\\n\\nt\\tc\\u0001d\\u007Fe\\bf\\fg\\rh 한\""
    );
    let after = applied(source, &made);
    assert_eq!(
        value_at(&after, &["s"]).kind,
        TreeKind::Text(written.to_owned())
    );
}

#[test]
fn insert_key_goes_after_the_last_pair_of_the_table_s_body() {
    let cases: [(Bytes, Keys, &str, TomlScalar, Patch, Bytes); 11] = [
        // After `x = 1 # one` (content end 15); the comment and the blank line stay above `[b]`.
        (
            b"[a]\nx = 1 # one\n# about b\n\n[b]\ny = 2\n",
            &["a"],
            "z",
            TomlScalar::Integer(3),
            patch(15, 15, "\nz = 3"),
            b"[a]\nx = 1 # one\nz = 3\n# about b\n\n[b]\ny = 2\n",
        ),
        // A header table without a pair: after its header line, comment included.
        (
            b"[a] # head\n[b]\n",
            &["a"],
            "k",
            TomlScalar::Bool(true),
            patch(10, 10, "\nk = true"),
            b"[a] # head\nk = true\n[b]\n",
        ),
        // Rule (d): after the last root pair; comment, blank line and the first header below.
        (
            b"top = 1 # c\n\n# about a\n[a]\nx = 1\n",
            &[],
            "new",
            text("v"),
            patch(11, 11, "\nnew = \"v\""),
            b"top = 1 # c\nnew = \"v\"\n\n# about a\n[a]\nx = 1\n",
        ),
        // Rule (d): no root pair: right before the first header's line, with the document's
        // line break after the new line.
        (
            b"# c\n  [a]\nx = 1\n",
            &[],
            "k",
            TomlScalar::Integer(1),
            patch(4, 4, "k = 1\n"),
            b"# c\nk = 1\n  [a]\nx = 1\n",
        ),
        (
            b"# c\r\n[a]\r\n",
            &[],
            "k",
            TomlScalar::Integer(1),
            patch(5, 5, "k = 1\r\n"),
            b"# c\r\nk = 1\r\n[a]\r\n",
        ),
        (
            b"\xEF\xBB\xBF[a]\n",
            &[],
            "k",
            TomlScalar::Integer(1),
            patch(3, 3, "k = 1\n"),
            b"\xEF\xBB\xBFk = 1\n[a]\n",
        ),
        // The line break of the line it goes after, not the document's (CRLF here).
        (
            b"a = 1\r\nb = 2\n",
            &[],
            "c",
            TomlScalar::Integer(3),
            patch(12, 12, "\nc = 3"),
            b"a = 1\r\nb = 2\nc = 3\n",
        ),
        // A pair over several lines: after the line its value ends on.
        (
            b"[t]\nl = [\n  1,\n]  # end\n[u]\n",
            &["t"],
            "m",
            TomlScalar::Bool(false),
            patch(23, 23, "\nm = false"),
            b"[t]\nl = [\n  1,\n]  # end\nm = false\n[u]\n",
        ),
        // A dotted pair is a pair of the body.
        (
            b"[t]\na.b = 1\n",
            &["t"],
            "k",
            TomlScalar::Integer(1),
            patch(11, 11, "\nk = 1"),
            b"[t]\na.b = 1\nk = 1\n",
        ),
        // A table named as a parent before its own header: its body follows `[a]`.
        (
            b"[a.x]\nq = 1\n[a]\np = 2\n",
            &["a"],
            "k",
            TomlScalar::Integer(1),
            patch(21, 21, "\nk = 1"),
            b"[a.x]\nq = 1\n[a]\np = 2\nk = 1\n",
        ),
        // A key that is not bare is written as a basic string.
        (
            b"a = 1\n",
            &[],
            "새 키.x",
            TomlScalar::Integer(2),
            patch(5, 5, "\n\"새 키.x\" = 2"),
            "a = 1\n\"새 키.x\" = 2\n".as_bytes(),
        ),
    ];
    for (source, table, key, value, expected, result) in cases {
        check(
            source,
            patch_insert_key(source, &tree(source), table, key, &value),
            expected,
            result,
        );
    }
}

/// Rules (a) and (b): an empty document gets the pair and LF; after a last line without a line
/// break the document's line break comes first and the file still ends without one.
#[test]
fn insert_key_keeps_the_end_of_the_document() {
    let cases: [(Bytes, Keys, Patch, Bytes); 6] = [
        (b"", &[], patch(0, 0, "k = 1\n"), b"k = 1\n"),
        (
            b"\xEF\xBB\xBF",
            &[],
            patch(3, 3, "k = 1\n"),
            b"\xEF\xBB\xBFk = 1\n",
        ),
        (b"a = 1", &[], patch(5, 5, "\nk = 1"), b"a = 1\nk = 1"),
        (
            b"x = 0\r\na = 1",
            &[],
            patch(12, 12, "\r\nk = 1"),
            b"x = 0\r\na = 1\r\nk = 1",
        ),
        (
            b"[t]\nx = 1",
            &["t"],
            patch(9, 9, "\nk = 1"),
            b"[t]\nx = 1\nk = 1",
        ),
        // Only comments: at the end, with the document's line break after the new line.
        (
            b"# c\r\n",
            &[],
            patch(5, 5, "k = 1\r\n"),
            b"# c\r\nk = 1\r\n",
        ),
    ];
    for (source, table, expected, result) in cases {
        check(
            source,
            patch_insert_key(source, &tree(source), table, "k", &TomlScalar::Integer(1)),
            expected,
            result,
        );
    }
    assert_eq!(
        patch_insert_key(b"# c", &tree(b"# c"), &[], "k", &TomlScalar::Integer(1)),
        Ok(patch(3, 3, "\nk = 1"))
    );
}

#[test]
fn remove_key_removes_the_whole_lines_and_one_line_break() {
    let cases: [(Bytes, Keys, Patch, Bytes); 10] = [
        (
            b"a = 1\nb = 2 # c\nc = 3\n",
            &["b"],
            patch(6, 16, ""),
            b"a = 1\nc = 3\n",
        ),
        (
            b"files = [\n  \"a\",\n]\nn = 1\n",
            &["files"],
            patch(0, 19, ""),
            b"n = 1\n",
        ),
        (
            b"[t]\r\n  k = 1\r\nm = 2\r\n",
            &["t", "k"],
            patch(5, 14, ""),
            b"[t]\r\nm = 2\r\n",
        ),
        (
            b"t = { a = 1 }\nn = 2\n",
            &["t"],
            patch(0, 14, ""),
            b"n = 2\n",
        ),
        // Rule (c): the last line without a line break goes with the line break before it.
        (b"a = 1\nb = 2", &["b"], patch(5, 11, ""), b"a = 1"),
        (b"a = 1\r\nb = 2", &["b"], patch(5, 12, ""), b"a = 1"),
        (b"[t]\nk = 1", &["t", "k"], patch(3, 9, ""), b"[t]"),
        // The only line leaves an empty document; a byte order mark stays.
        (b"a = 1", &["a"], patch(0, 5, ""), b""),
        (
            b"\xEF\xBB\xBFa = 1",
            &["a"],
            patch(3, 8, ""),
            b"\xEF\xBB\xBF",
        ),
        (
            b"\xEF\xBB\xBFa = 1\nb = 2\n",
            &["a"],
            patch(3, 9, ""),
            b"\xEF\xBB\xBFb = 2\n",
        ),
    ];
    for (source, path, expected, result) in cases {
        check(
            source,
            patch_remove_key(source, &tree(source), path),
            expected,
            result,
        );
    }
}

#[test]
fn append_table_goes_at_the_end_with_the_document_s_line_break() {
    let entries = [
        ("k".to_owned(), TomlScalar::Integer(1)),
        ("s".to_owned(), text("x")),
    ];
    let cases: [(Bytes, Keys, usize, Patch, Bytes); 7] = [
        (
            b"a = 1\n",
            &["t"],
            2,
            patch(6, 6, "[t]\nk = 1\ns = \"x\"\n"),
            b"a = 1\n[t]\nk = 1\ns = \"x\"\n",
        ),
        (
            b"a = 1",
            &["t"],
            1,
            patch(5, 5, "\n[t]\nk = 1"),
            b"a = 1\n[t]\nk = 1",
        ),
        (
            b"a = 1\r\n",
            &["t"],
            1,
            patch(7, 7, "[t]\r\nk = 1\r\n"),
            b"a = 1\r\n[t]\r\nk = 1\r\n",
        ),
        (b"", &["t"], 1, patch(0, 0, "[t]\nk = 1\n"), b"[t]\nk = 1\n"),
        (b"", &["t"], 0, patch(0, 0, "[t]\n"), b"[t]\n"),
        (
            b"",
            &["팩 자리", "a.b"],
            0,
            patch(0, 0, "[\"팩 자리\".\"a.b\"]\n"),
            "[\"팩 자리\".\"a.b\"]\n".as_bytes(),
        ),
        // Under a table with its own header, and under one only named as a parent.
        (
            b"[a]\nx = 1\n[p.q]\n",
            &["a", "b"],
            0,
            patch(16, 16, "[a.b]\n"),
            b"[a]\nx = 1\n[p.q]\n[a.b]\n",
        ),
    ];
    for (source, header, count, expected, result) in cases {
        check(
            source,
            patch_append_table(source, &tree(source), header, &entries[..count]),
            expected,
            result,
        );
    }
    let source = b"[p.q]\n";
    assert_eq!(
        patch_append_table(source, &tree(source), &["p", "r"], &[]),
        Ok(patch(6, 6, "[p.r]\n"))
    );
}

/// A path that names no key; an edit that would need another construct rewritten; a key that
/// is there. Nothing is reformatted to make an edit possible.
#[test]
fn every_refusal_says_why() {
    let source = b"n = 1\narr = [1]\nt = { a = 1 }\nd.x = 1\n[h]\ny = 2\n[p.q]\n[[r]]\nz = 3\n";
    let tree = tree(source);
    let one = TomlScalar::Integer(1);
    let set = |path: &[&str]| patch_set_value(source, &tree, path, &one);
    assert_eq!(set(&[]), Err(PatchError::NoSuchPath));
    assert_eq!(set(&["zz"]), Err(PatchError::NoSuchPath));
    assert_eq!(set(&["n", "x"]), Err(PatchError::NoSuchPath));
    assert_eq!(set(&["r", "z"]), Err(PatchError::NoSuchPath));
    assert_eq!(set(&["arr"]), Err(PatchError::NotAScalar));
    assert_eq!(set(&["h"]), Err(PatchError::NotAScalar));
    assert_eq!(set(&["t"]), Err(PatchError::NotAScalar));
    assert!(set(&["d", "x"]).is_ok());

    let insert = |table: &[&str], key: &str| patch_insert_key(source, &tree, table, key, &one);
    assert_eq!(insert(&[], "n"), Err(PatchError::KeyExists));
    assert_eq!(insert(&[], "h"), Err(PatchError::KeyExists));
    assert_eq!(insert(&["h"], "y"), Err(PatchError::KeyExists));
    assert_eq!(insert(&["zz"], "k"), Err(PatchError::NoSuchPath));
    for table in [&["t"][..], &["d"], &["p"], &["n"], &["r"], &["arr"]] {
        assert_eq!(insert(table, "k"), Err(PatchError::NotATable), "{table:?}");
    }

    let remove = |path: &[&str]| patch_remove_key(source, &tree, path);
    assert_eq!(remove(&[]), Err(PatchError::NoSuchPath));
    assert_eq!(remove(&["zz"]), Err(PatchError::NoSuchPath));
    assert_eq!(remove(&["t", "a"]), Err(PatchError::NotATable));
    assert_eq!(remove(&["d", "x"]), Err(PatchError::NotATable));
    for path in [&["h"][..], &["d"], &["p"], &["r"]] {
        assert_eq!(remove(path), Err(PatchError::NotAScalar), "{path:?}");
    }
    assert!(remove(&["h", "y"]).is_ok());
    assert!(remove(&["arr"]).is_ok());

    let append = |header: &[&str], entries: &[(String, TomlScalar)]| {
        patch_append_table(source, &tree, header, entries)
    };
    assert_eq!(append(&[], &[]), Err(PatchError::NotATable));
    assert_eq!(append(&["h"], &[]), Err(PatchError::KeyExists));
    assert_eq!(append(&["p"], &[]), Err(PatchError::KeyExists));
    assert_eq!(append(&["p", "q"], &[]), Err(PatchError::KeyExists));
    for header in [
        &["t", "x"][..],
        &["d", "y"],
        &["n", "x"],
        &["r", "x"],
        &["arr", "x"],
    ] {
        assert_eq!(
            append(header, &[]),
            Err(PatchError::NotATable),
            "{header:?}"
        );
    }
    let twice = [
        ("k".to_owned(), one.clone()),
        ("k".to_owned(), TomlScalar::Bool(true)),
    ];
    assert_eq!(append(&["new"], &twice), Err(PatchError::KeyExists));
    assert!(append(&["h", "new"], &[]).is_ok());
    assert!(append(&["p", "new"], &[]).is_ok());
}

/// A tree that is not the tree of the source is stale, whatever the edit: the tree of other
/// bytes of the same length, of a longer text, or of a source that is not TOML.
#[test]
fn a_tree_of_other_bytes_is_stale() {
    let one = TomlScalar::Integer(1);
    for (source, other) in [
        (&b"a = 1\n"[..], &b"b = 1\n"[..]),
        (b"a = 1\n", b"a = 1\nb = 2\n"),
        (b"a = ", b"a = 1\n"),
    ] {
        let stale = tree(other);
        assert_eq!(
            patch_set_value(source, &stale, &["a"], &one),
            Err(PatchError::StaleTree)
        );
        assert_eq!(
            patch_insert_key(source, &stale, &[], "c", &one),
            Err(PatchError::StaleTree)
        );
        assert_eq!(
            patch_remove_key(source, &stale, &["a"]),
            Err(PatchError::StaleTree)
        );
        assert_eq!(
            patch_append_table(source, &stale, &["u"], &[]),
            Err(PatchError::StaleTree)
        );
    }
}
