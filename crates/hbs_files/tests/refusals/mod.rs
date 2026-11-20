//! Documents that are not read: bytes that are not UTF-8 (`InvalidUtf8`, before the parser),
//! and documents the parser refuses (`Syntax`), a key written twice above all (FB-9).

use hbs_files::{TomlError, parse_toml};
use hbs_text::ByteRange;

/// `a = 1␊b = 2␊a = 3␊`: the range is the second `a` (`hbs_files.md` 3.4). The message is
/// the parser's and not part of the contract.
#[test]
fn a_key_written_twice_is_refused_at_the_second_key() {
    match parse_toml(b"a = 1\nb = 2\na = 3\n") {
        Err(TomlError::Syntax { range, .. }) => {
            assert_eq!(range, Some(ByteRange { start: 12, end: 13 }));
        }
        other => panic!("not refused as a syntax error: {other:?}"),
    }
}

/// Every way of naming one key or table twice is refused; no value is picked.
#[test]
fn every_repeated_key_or_table_is_refused() {
    let documents: [&[u8]; 12] = [
        b"[t]\nk = 1\nk = 2\n",
        b"\"a\" = 1\na = 2\n",
        b"'a' = 1\n\"a\" = 2\n",
        b"a.b = 1\na.b = 2\n",
        b"p = { x = 1, x = 2 }\n",
        b"p = { a.b = 1, a.b = 2 }\n",
        b"[a]\nx = 1\n[a]\n",
        b"[a]\n[\"a\"]\n",
        b"a = 1\n[a]\n",
        b"a = 1\na.b = 2\n",
        b"[[r]]\n[r]\n",
        b"a.b = 1\n[a]\n",
    ];
    for bytes in documents {
        refused(bytes);
    }
}

/// What TOML 1.0 does not take: a missing value, a bare word, an integer beyond 64 bits,
/// an unclosed header, a key/value line without a line ending between, a stray byte order
/// mark after the start.
#[test]
fn documents_that_are_not_toml_are_refused() {
    let documents: [&[u8]; 9] = [
        b"k = \n",
        b"k = word\n",
        b"i = 9223372036854775808\n",
        b"j = -9223372036854775809\n",
        b"[a\n",
        b"a = 1 b = 2\n",
        b"\xEF\xBB\xBF\xEF\xBB\xBFk = 1\n",
        b"k = 1\r",
        b"x = 1.\n",
    ];
    for bytes in documents {
        refused(bytes);
    }
}

/// The parser's range lies inside the document, and the refusal is the same each time. The
/// message is the parser's and not looked at.
fn refused(bytes: &[u8]) {
    let shown = String::from_utf8_lossy(bytes);
    match parse_toml(bytes) {
        Err(TomlError::Syntax { range, .. }) => {
            if let Some(range) = range {
                assert!(
                    range.start <= range.end && range.end <= bytes.len(),
                    "{shown:?}: {range:?}"
                );
            }
        }
        other => panic!("{shown:?} is not refused as a syntax error: {other:?}"),
    }
    assert_eq!(parse_toml(bytes), parse_toml(bytes), "{shown:?}");
}

/// Not UTF-8: the length of the longest valid prefix, counted by hand, and the parser is not
/// asked (a document that is also bad TOML is still `InvalidUtf8`).
#[test]
fn bytes_that_are_not_utf8_are_refused_before_parsing() {
    let cases: [(&[u8], usize); 6] = [
        (b"\xFF", 0),
        (b"a = \"\xFF\"\n", 5),
        // A byte order mark, `k = "`, then the first two bytes of the three of U+D55C.
        (b"\xEF\xBB\xBFk = \"\xED\x95\"\n", 8),
        // `[` and a byte that starts nothing: bad TOML too.
        (b"[\xC0", 1),
        // A surrogate written in UTF-8 form is not UTF-8.
        (b"k = 1 # \xED\xA0\x80\n", 8),
        // Valid text, then a truncated character at the very end.
        (b"k = 1\n\xE2\x82", 6),
    ];
    for (bytes, valid_up_to) in cases {
        assert_eq!(
            parse_toml(bytes),
            Err(TomlError::InvalidUtf8 { valid_up_to }),
            "{bytes:?}"
        );
    }
}
