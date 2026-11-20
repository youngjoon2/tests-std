//! The kinds of values (`hbs_files.md` 3.2): the expected trees are declared by hand with
//! `TreeBuilder`, which takes each declared token's range from the text and reads nothing.

use hbs_files::parse_toml;
use hbs_schema::fixtures::{TreeBuilder, TreeItem};

/// Floats (`inf` and `nan` included) and the four date and time forms are kept as written.
#[test]
fn floats_and_dates_are_other_values_kept_as_written() {
    let text = "\
f = 1.5
g = -inf
h = nan
i = +nan
e = 6.02e23
u = 1_000.25
d = 1979-05-27
t = 07:32:00.5
l = 1979-05-27T07:32:00
o = 1979-05-27T07:32:00Z
s = 1979-05-27 07:32:00.999-07:00
";
    let expected = TreeBuilder::new("floats_and_dates", text)
        .pair("f", TreeItem::other("1.5"))
        .pair("g", TreeItem::other("-inf"))
        .pair("h", TreeItem::other("nan"))
        .pair("i", TreeItem::other("+nan"))
        .pair("e", TreeItem::other("6.02e23"))
        .pair("u", TreeItem::other("1_000.25"))
        .pair("d", TreeItem::other("1979-05-27"))
        .pair("t", TreeItem::other("07:32:00.5"))
        .pair("l", TreeItem::other("1979-05-27T07:32:00"))
        .pair("o", TreeItem::other("1979-05-27T07:32:00Z"))
        .pair("s", TreeItem::other("1979-05-27 07:32:00.999-07:00"))
        .finish();
    assert_eq!(parse_toml(text.as_bytes()), Ok(expected));
}

/// An integer in any written form is an integer; the range is the token as written.
#[test]
fn integers_in_every_written_form() {
    let text = "\
a = +1
b = 1_000
c = 0x10
d = 0o7
e = 0b1
f = -40
g = 0
h = 9223372036854775807
i = -9223372036854775808
j = 0xDEAD_beef
";
    let expected = TreeBuilder::new("integers", text)
        .pair("a", TreeItem::integer_as("+1", 1))
        .pair("b", TreeItem::integer_as("1_000", 1000))
        .pair("c", TreeItem::integer_as("0x10", 16))
        .pair("d", TreeItem::integer_as("0o7", 7))
        .pair("e", TreeItem::integer_as("0b1", 1))
        .pair("f", TreeItem::integer(-40))
        .pair("g", TreeItem::integer(0))
        .pair("h", TreeItem::integer(9_223_372_036_854_775_807))
        .pair("i", TreeItem::integer(-9_223_372_036_854_775_808))
        .pair("j", TreeItem::integer_as("0xDEAD_beef", 0xDEAD_BEEF))
        .finish();
    assert_eq!(parse_toml(text.as_bytes()), Ok(expected));
}

/// Strings read as TOML reads them: escapes undone, the first line feed of a multi-line
/// string left out. The range is the whole token, quotes included.
#[test]
fn strings_read_with_escapes_undone() {
    let text = "\
a = \"tab\\there\"
b = 'C:\\x'
c = \"\\u00e9\\U0001F600\"
d = \"\"\"
line
\"\"\"
e = '''
raw\\n
'''
f = \"\"
g = \"한글 값\"
";
    let expected = TreeBuilder::new("strings", text)
        .pair("a", TreeItem::text_as("\"tab\\there\"", "tab\there"))
        .pair("b", TreeItem::text_as("'C:\\x'", "C:\\x"))
        .pair(
            "c",
            TreeItem::text_as("\"\\u00e9\\U0001F600\"", "\u{e9}\u{1F600}"),
        )
        .pair("d", TreeItem::text_as("\"\"\"\nline\n\"\"\"", "line\n"))
        .pair("e", TreeItem::text_as("'''\nraw\\n\n'''", "raw\\n\n"))
        .pair("f", TreeItem::text_as("\"\"", ""))
        .pair("g", TreeItem::text("한글 값"))
        .finish();
    assert_eq!(parse_toml(text.as_bytes()), Ok(expected));
}

#[test]
fn booleans() {
    let text = "t = true\nf = false\n";
    let expected = TreeBuilder::new("booleans", text)
        .pair("t", TreeItem::boolean(true))
        .pair("f", TreeItem::boolean(false))
        .finish();
    assert_eq!(parse_toml(text.as_bytes()), Ok(expected));
}

/// Arrays keep their elements in written order, of mixed kinds, over several lines and with a
/// trailing comma; inline tables and arrays nest.
#[test]
fn arrays_and_inline_tables_nest() {
    let text = "\
m = [1, \"a\", 1.5, [true], { k = 2 }]
n = [
  1, # one
  2,
]
o = []
p = {}
q = { r = { s = [3] } }
";
    let expected = TreeBuilder::new("nesting", text)
        .pair(
            "m",
            TreeItem::array(vec![
                TreeItem::integer(1),
                TreeItem::text("a"),
                TreeItem::other("1.5"),
                TreeItem::array(vec![TreeItem::boolean(true)]),
                TreeItem::inline(vec![("k", TreeItem::integer(2))]),
            ]),
        )
        .pair(
            "n",
            TreeItem::array(vec![TreeItem::integer(1), TreeItem::integer(2)]),
        )
        .pair("o", TreeItem::array(vec![]))
        .pair("p", TreeItem::inline(vec![]))
        .pair(
            "q",
            TreeItem::inline(vec![(
                "r",
                TreeItem::inline(vec![("s", TreeItem::array(vec![TreeItem::integer(3)]))]),
            )]),
        )
        .finish();
    assert_eq!(parse_toml(text.as_bytes()), Ok(expected));
}

/// Keys of every written form: bare keys with digits and dashes, quoted keys of both kinds,
/// a quoted key with a dot, a dotted key mixing them.
#[test]
fn keys_of_every_written_form() {
    let text = "\
1-a_B = 1
\"x.y\" = 2
'lit' = 3
\"\" = 4
site.\"google.com\".ok = true
";
    let expected = TreeBuilder::new("keys", text)
        .pair("1-a_B", TreeItem::integer(1))
        .pair("\"x.y\"", TreeItem::integer(2))
        .pair("'lit'", TreeItem::integer(3))
        .pair("\"\"", TreeItem::integer(4))
        .dotted(&["site", "\"google.com\"", "ok"], TreeItem::boolean(true))
        .finish();
    assert_eq!(parse_toml(text.as_bytes()), Ok(expected));
}
