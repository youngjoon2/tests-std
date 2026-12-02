//! A run suite file (contract change P2-C, ADR 0058; `hbs_bench.md` 34): `<name>.suite.toml`
//! with its entries (a test file and its selection), an optional scope file, the stop policy
//! and an optional list of DUT profiles.
//!
//! The decoder reads one file's tree and no other file: whether an entry's selection chooses a
//! test of its file is the plan's question (`suite-entry-empty`), and the paths are resolved by
//! the caller (`hbs_files::resolve_sibling`).

use hbs_schema::{Decoded, Name, Spanned, StopOn, Tree, TreeEntry, TreeTable, TreeValue};

use crate::kind::BenchKind;
use crate::read::{self, Findings, element_of, place_of};

/// The suffix of a suite file's name (`nightly.suite.toml`).
pub const SUITE_SUFFIX: &str = ".suite.toml";

/// One decoded suite file. Paths are as written, relative to the suite file's folder with
/// `/`; resolving them is the caller's (`hbs_files::resolve_sibling`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suite {
    pub name: Name,
    /// `scope`: the `.hbt` file of the suite's scope. `None`: the suite has no scope.
    pub scope: Option<Spanned<String>>,
    /// `stop_on`, in file order. Empty when not written: the suite runs to the end.
    pub stop_on: Vec<StopOn>,
    /// `duts`: the DUT profile files the suite declares. `None` when not written: the run
    /// gives `--dut`.
    pub duts: Option<Vec<Spanned<String>>>,
    /// `[[entry]]`, in file order. Never empty in a decoded value.
    pub entries: Vec<SuiteEntry>,
}

/// One entry of a suite: a test file and the selection the run gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteEntry {
    pub file: Spanned<String>,
    /// `tags`: the meaning of `--tag` for this file.
    pub tags: Vec<Name>,
    /// `test`: ids or titles, the meaning of `--test` for this file.
    pub tests: Vec<String>,
}

/// Decodes the tree of a `<name>.suite.toml`. `expected_name` is the file name without
/// [`SUITE_SUFFIX`], or `None` when the caller does not check the name rule (`hbs_bench.md`
/// 34.1).
///
/// The root takes `schema` (the integer 1), `name` (a name, the file's own), `scope` (a path),
/// `stop_on` (words of [`StopOn`], each once), `duts` (paths, each once, not empty) and
/// `entry` (one table or more, each with `file`, a path written once in the suite, and the
/// optional `tags` and `test`). A path is relative to the suite file's folder with `/` between
/// segments: a `\`, a drive or other `:`, a leading `/` or an empty segment is `path-form`; a
/// `..` segment is taken. Any other key is `key-unknown`. The value is `None` when any
/// diagnostic is an error.
pub fn decode_suite(tree: &Tree, expected_name: Option<&str>) -> Decoded<Suite> {
    let mut found = Findings::new();
    let root = &tree.root;
    let mut name = None;
    let mut scope = Some(None);
    let mut stop_on = Some(Vec::new());
    let mut duts = Some(None);
    let mut entries = None;
    for entry in &root.entries {
        let key = entry.key.as_str();
        let value = &entry.value;
        match key {
            "schema" => read::schema(&mut found, value, key),
            "name" => name = read::own_name(&mut found, entry, expected_name),
            "scope" => scope = path(&mut found, value, key).map(Some),
            "stop_on" => stop_on = stop_words(&mut found, value, key),
            "duts" => duts = profiles(&mut found, value, key).map(Some),
            "entry" => entries = suite_entries(&mut found, entry),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, key),
        }
    }
    read::require(&mut found, root, "", &["schema", "name", "entry"]);
    let suite = match (name, scope, stop_on, duts, entries) {
        (Some(name), Some(scope), Some(stop_on), Some(duts), Some(entries)) => Some(Suite {
            name,
            scope,
            stop_on,
            duts,
            entries,
        }),
        _ => None,
    };
    found.finish(suite)
}

/// A path of a suite file: relative to its folder, `/` between segments, `..` taken.
fn path(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Spanned<String>> {
    let text = read::text(found, value, place)?;
    let formed = !text.contains(['\\', ':']) && text.split('/').all(|segment| !segment.is_empty());
    if !formed {
        found.add(BenchKind::PathForm, value.range, place);
        return None;
    }
    Some(Spanned {
        value: text.to_owned(),
        range: value.range,
    })
}

/// `stop_on`: each word of [`StopOn`] once, in the order written; a word written again is
/// `member-duplicate` on that element.
fn stop_words(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<StopOn>> {
    let items = read::array(found, value, place)?;
    let mut words = Some(Vec::new());
    for (index, item) in items.iter().enumerate() {
        let at = element_of(place, index);
        let word = read::word(found, item, &at, StopOn::parse);
        match (word, &mut words) {
            (Some(word), Some(read)) if read.contains(&word) => {
                found.add(BenchKind::MemberDuplicate, item.range, &at);
                words = None;
            }
            (Some(word), Some(read)) => read.push(word),
            (Some(_), None) => {}
            (None, _) => words = None,
        }
    }
    words
}

/// `duts`: the profile files, each once, in the order written. `[]` declares a suite of no
/// profile, which cannot run: `value-out-of-range` on the value.
fn profiles(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<Spanned<String>>> {
    let items = read::array(found, value, place)?;
    if items.is_empty() {
        found.add(BenchKind::ValueOutOfRange, value.range, place);
        return None;
    }
    let mut paths: Option<Vec<Spanned<String>>> = Some(Vec::new());
    for (index, item) in items.iter().enumerate() {
        let at = element_of(place, index);
        match (path(found, item, &at), &mut paths) {
            (Some(read), Some(seen)) if seen.iter().any(|earlier| earlier.value == read.value) => {
                found.add(BenchKind::MemberDuplicate, item.range, &at);
                paths = None;
            }
            (Some(read), Some(seen)) => seen.push(read),
            (Some(_), None) => {}
            (None, _) => paths = None,
        }
    }
    paths
}

/// `[[entry]]`: one table per entry, in order. A `file` an earlier entry wrote is
/// `member-duplicate` on its value: the two runs of one line would have one step reference.
fn suite_entries(found: &mut Findings, entry: &TreeEntry) -> Option<Vec<SuiteEntry>> {
    let place = entry.key.as_str();
    let items = read::array(found, &entry.value, place)?;
    // `entry = []` writes the key and no entry: a suite of nothing, which cannot run.
    if items.is_empty() {
        found.add(BenchKind::ValueOutOfRange, entry.value.range, place);
        return None;
    }
    let mut entries = Some(Vec::new());
    let mut files: Vec<String> = Vec::new();
    for (index, element) in items.iter().enumerate() {
        let at = element_of(place, index);
        let read = read::table(found, element, &at)
            .and_then(|table| suite_entry(found, table, &at, &mut files));
        match (read, &mut entries) {
            (Some(read), Some(all)) => all.push(read),
            _ => entries = None,
        }
    }
    entries
}

/// One `[[entry]]`: `file` (required), `tags`, `test`.
fn suite_entry(
    found: &mut Findings,
    table: &TreeTable,
    place: &str,
    files: &mut Vec<String>,
) -> Option<SuiteEntry> {
    let mut file = None;
    let mut tags = Some(Vec::new());
    let mut tests = Some(Vec::new());
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        let value = &entry.value;
        match entry.key.as_str() {
            "file" => {
                file = path(found, value, &at).and_then(|read| {
                    if files.contains(&read.value) {
                        found.add(BenchKind::MemberDuplicate, value.range, &at);
                        None
                    } else {
                        files.push(read.value.clone());
                        Some(read)
                    }
                });
            }
            "tags" => tags = read::names(found, value, &at),
            "test" => tests = read::texts(found, value, &at),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["file"]);
    Some(SuiteEntry {
        file: file?,
        tags: tags?,
        tests: tests?,
    })
}
