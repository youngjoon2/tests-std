//! Package SUITE-N1 (contract change P2-C, ADR 0058; `hbs_bench.md` 34): the decoder of a run
//! suite file, held against the hand files of `fixtures/s11/suites/` (their trees declared here
//! with `TreeBuilder`, token by token, over the embedded bytes) and against small trees for the
//! rules the hand files do not show. The real TOML reading of the same hand files is
//! `hbs_files`' `tests/suites`.

use hbs_bench::suite::{SUITE_SUFFIX, Suite, SuiteEntry, decode_suite};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, name};
use hbs_schema::{Layer, Spanned, StopOn, Tree};

use crate::support::{assert_findings, error, nth, only};

const NIGHTLY: &str =
    include_str!("../../../../fixtures/s11/suites/project/suites/nightly.suite.toml");
const DUPLICATE_ENTRY: &str =
    include_str!("../../../../fixtures/s11/suites/refused/duplicate_entry.suite.toml");
const NAME: &str = include_str!("../../../../fixtures/s11/suites/refused/name.suite.toml");
const PATH_FORM: &str =
    include_str!("../../../../fixtures/s11/suites/refused/path_form.suite.toml");
const STOP_WORD: &str =
    include_str!("../../../../fixtures/s11/suites/refused/stop_word.suite.toml");

fn text(value: &str) -> TreeItem {
    TreeItem::text(value)
}

fn texts(values: &[&str]) -> TreeItem {
    TreeItem::array(values.iter().map(|value| text(value)).collect())
}

/// `schema = 1` and `name = "<name>"`, the head of every suite of this module.
fn head<'a>(fixture: &'a str, bytes: &'a str, suite: &str) -> TreeBuilder<'a> {
    TreeBuilder::new(fixture, bytes)
        .pair("schema", TreeItem::integer(1))
        .pair("name", text(suite))
}

fn spanned(bytes: &str, value: &str, nth_of: usize) -> Spanned<String> {
    Spanned {
        value: value.to_owned(),
        range: nth(bytes, &format!("\"{value}\""), nth_of),
    }
}

fn nightly_tree() -> Tree {
    head("s11 nightly.suite.toml", NIGHTLY, "nightly")
        .pair("scope", text("common.hbt"))
        .pair("stop_on", texts(&["fail"]))
        .array_header(&["entry"])
        .pair("file", text("../tests/fail_current.hbt"))
        .array_header(&["entry"])
        .pair("file", text("../tests/pass.hbt"))
        .finish()
}

/// The hand suite decodes to its scope, its stop word and its two entries in file order, each
/// path as written with the range of its value; the suffix is the contract's. Catches a decoder
/// that resolves or rewrites a path (`..` is taken), that drops the order of the entries, or
/// that reads a stop word as another.
#[test]
fn the_hand_suite_decodes_to_its_parts() {
    assert_eq!(SUITE_SUFFIX, ".suite.toml");
    let decoded = decode_suite(&nightly_tree(), Some("nightly"));
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    assert_eq!(
        decoded.value,
        Some(Suite {
            name: name("nightly"),
            scope: Some(spanned(NIGHTLY, "common.hbt", 1)),
            stop_on: vec![StopOn::Fail],
            duts: None,
            entries: vec![
                SuiteEntry {
                    file: spanned(NIGHTLY, "../tests/fail_current.hbt", 1),
                    tags: Vec::new(),
                    tests: Vec::new(),
                },
                SuiteEntry {
                    file: spanned(NIGHTLY, "../tests/pass.hbt", 1),
                    tags: Vec::new(),
                    tests: Vec::new(),
                },
            ],
        })
    );
}

/// The four refused hand suites of the bench decoder (the fifth, `scope_test`, is the plan's)
/// give exactly their `.diag` finding and no value. Catches a second entry of one file taken
/// (two runs of one line under one step reference), a `\\` path taken, a stop word outside the
/// three, and a name other than the file's.
#[test]
fn the_refused_hand_suites_give_their_findings() {
    let duplicate = head("duplicate_entry", DUPLICATE_ENTRY, "duplicate_entry")
        .array_header(&["entry"])
        .pair("file", text("../tests/pass.hbt"))
        .array_header(&["entry"])
        .pair("file", text("../tests/pass.hbt"))
        .pair("tags", texts(&["smoke"]))
        .finish();
    let decoded = decode_suite(&duplicate, Some("duplicate_entry"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "member-duplicate",
            Layer::Structure,
            nth(DUPLICATE_ENTRY, "\"../tests/pass.hbt\"", 2),
        )],
    );

    let named = head("name", NAME, "nightly")
        .array_header(&["entry"])
        .pair("file", text("../tests/pass.hbt"))
        .finish();
    let decoded = decode_suite(&named, Some("name"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "name-mismatch",
            Layer::Binding,
            only(NAME, "\"nightly\""),
        )],
    );

    let backslash = head("path_form", PATH_FORM, "path_form")
        .array_header(&["entry"])
        .pair(
            "file",
            TreeItem::text_as("\"..\\\\tests\\\\pass.hbt\"", "..\\tests\\pass.hbt"),
        )
        .finish();
    let decoded = decode_suite(&backslash, Some("path_form"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "path-form",
            Layer::Syntax,
            only(PATH_FORM, "\"..\\\\tests\\\\pass.hbt\""),
        )],
    );

    let word = head("stop_word", STOP_WORD, "stop_word")
        .pair("stop_on", texts(&["warn"]))
        .array_header(&["entry"])
        .pair("file", text("../tests/pass.hbt"))
        .finish();
    let decoded = decode_suite(&word, Some("stop_word"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "word-unknown",
            Layer::Structure,
            only(STOP_WORD, "\"warn\""),
        )],
    );
}

/// The rules of `hbs_bench.md` 34.1 the hand files do not show, one small suite each: the
/// selection and the profiles of an entry and of the suite are read as written; `stop_on = []`
/// is the same as no `stop_on`; a repeated stop word and a repeated profile are
/// `member-duplicate` on the later one; `duts = []` is `value-out-of-range`; a drive, a leading
/// `/` and an empty segment are `path-form`; an entry needs `file`, a suite needs an entry, an
/// unknown key is `key-unknown` on its key; a tag that is no name is `name-invalid`. Catches a
/// decoder that fills a default `stop_on`, that takes an empty profile list as "not written",
/// or that takes a path the files layer would resolve outside the suite's folder by its form.
#[test]
fn each_rule_of_the_suite_keys_has_its_finding() {
    let bytes = "schema = 1\nname = \"s\"\nstop_on = []\nduts = [\"../duts/a.dut.toml\"]\n\n[[entry]]\nfile = \"t.hbt\"\ntags = [\"smoke\"]\ntest = [\"Boot\", \"id_2\"]\n";
    let tree = head("selection", bytes, "s")
        .pair("stop_on", TreeItem::array(Vec::new()))
        .pair("duts", texts(&["../duts/a.dut.toml"]))
        .array_header(&["entry"])
        .pair("file", text("t.hbt"))
        .pair("tags", texts(&["smoke"]))
        .pair("test", texts(&["Boot", "id_2"]))
        .finish();
    let decoded = decode_suite(&tree, Some("s"));
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let suite = decoded.value.expect("the suite decodes");
    assert_eq!(suite.stop_on, Vec::new());
    assert_eq!(suite.scope, None);
    assert_eq!(
        suite.duts,
        Some(vec![spanned(bytes, "../duts/a.dut.toml", 1)])
    );
    assert_eq!(suite.entries[0].tags, vec![name("smoke")]);
    assert_eq!(
        suite.entries[0].tests,
        vec!["Boot".to_owned(), "id_2".to_owned()]
    );

    let bytes = "schema = 1\nname = \"s\"\nstop_on = [\"error\", \"error\"]\nduts = [\"a.dut.toml\", \"a.dut.toml\"]\nscope = \"C:/x.hbt\"\n\n[[entry]]\nfile = \"/t.hbt\"\ntags = [\"no name\"]\nrepeat = 2\n\n[[entry]]\nfile = \"a//t.hbt\"\n";
    let tree = head("refused", bytes, "s")
        .pair("stop_on", texts(&["error", "error"]))
        .pair("duts", texts(&["a.dut.toml", "a.dut.toml"]))
        .pair("scope", text("C:/x.hbt"))
        .array_header(&["entry"])
        .pair("file", text("/t.hbt"))
        .pair("tags", texts(&["no name"]))
        .pair("repeat", TreeItem::integer(2))
        .array_header(&["entry"])
        .pair("file", text("a//t.hbt"))
        .finish();
    let decoded = decode_suite(&tree, Some("s"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[
            error(
                "member-duplicate",
                Layer::Structure,
                nth(bytes, "\"error\"", 2),
            ),
            error(
                "member-duplicate",
                Layer::Structure,
                nth(bytes, "\"a.dut.toml\"", 2),
            ),
            error("path-form", Layer::Syntax, only(bytes, "\"C:/x.hbt\"")),
            error("path-form", Layer::Syntax, only(bytes, "\"/t.hbt\"")),
            error("name-invalid", Layer::Syntax, only(bytes, "\"no name\"")),
            error("key-unknown", Layer::Structure, only(bytes, "repeat")),
            error("path-form", Layer::Syntax, only(bytes, "\"a//t.hbt\"")),
        ],
    );

    let bytes = "schema = 1\nname = \"s\"\nduts = []\n\n[[entry]]\ntags = [\"smoke\"]\n";
    let tree = head("empty", bytes, "s")
        .pair("duts", TreeItem::array(Vec::new()))
        .array_header(&["entry"])
        .pair("tags", texts(&["smoke"]))
        .finish();
    let decoded = decode_suite(&tree, Some("s"));
    assert_eq!(decoded.value, None);
    let entry_table = bytes.find("[[entry]]").expect("the header");
    let found: Vec<&str> = decoded
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.kind.0)
        .collect();
    assert_eq!(found, ["value-out-of-range", "key-missing"], "{decoded:?}");
    assert_eq!(decoded.diagnostics[0].range, only(bytes, "[]"));
    assert!(
        decoded.diagnostics[1].range.start >= entry_table,
        "the entry's `file` is missing on the entry: {decoded:?}"
    );

    let bytes = "schema = 1\nname = \"s\"\n";
    let tree = head("no entry", bytes, "s").finish();
    let decoded = decode_suite(&tree, Some("s"));
    assert_eq!(decoded.value, None);
    let found: Vec<&str> = decoded
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.kind.0)
        .collect();
    assert_eq!(found, ["key-missing"]);
}
