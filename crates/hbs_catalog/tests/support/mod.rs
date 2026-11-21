//! Helpers of the tests: the lines of a text, walks over a hand-built tree, the stage-1
//! shapes of three members contract 24 widened, and the trees of the stage-2 type files
//! declared line by line. Nothing here is the code under test.

use hbs_catalog::{DeviceType, EffectDecl, SafeDecl, SafeState, Twin, Verb};
use hbs_schema::fixtures::{TreeBuilder, TreeItem};
use hbs_schema::{EffectClass, Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

/// The twin of a type that has one. Every stage-1 type has one; contract 24 made the member
/// optional (`twin = "none"`).
pub fn twin_of(kind: &DeviceType) -> &Twin {
    kind.twin
        .as_ref()
        .unwrap_or_else(|| panic!("{:?} has no twin", kind.id))
}

/// The twin of a type that has one, to change it.
pub fn twin_of_mut(kind: &mut DeviceType) -> &mut Twin {
    let id = kind.id.clone();
    kind.twin
        .as_mut()
        .unwrap_or_else(|| panic!("{id:?} has no twin"))
}

/// The one safe state of a type with a fixed safe state: the stage-1 shape of `safe`.
pub fn fixed_safe(kind: &DeviceType) -> &SafeState {
    match &kind.safe {
        SafeDecl::Fixed(state) => state,
        other => panic!("{:?} has the safe declaration {other:?}", kind.id),
    }
}

/// The one effect class of a verb whose effect does not depend on the role: the stage-1
/// shape of `effect`.
pub fn fixed_effect(verb: &Verb) -> EffectClass {
    match verb.effect {
        EffectDecl::Always(effect) => effect,
        other => panic!("{} has the effect {other:?}", verb.name.as_str()),
    }
}

/// The lines of a text, cut after each line feed, without the line feed.
pub fn lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

/// The text a range covers.
pub fn covered(text: &str, range: ByteRange) -> &str {
    text.get(range.start..range.end)
        .unwrap_or_else(|| panic!("{range:?} is not a range of the text"))
}

/// The entry `key` of a table.
pub fn entry<'t>(table: &'t TreeTable, key: &str) -> &'t TreeEntry {
    table
        .get(key)
        .unwrap_or_else(|| panic!("the table has no key `{key}`"))
}

/// The table an entry holds.
pub fn table(entry: &TreeEntry) -> &TreeTable {
    match &entry.value.kind {
        TreeKind::Table(table) => table,
        other => panic!("`{}` holds {other:?}, not a table", entry.key),
    }
}

/// The table at a path of keys from `root`.
pub fn table_at<'t>(root: &'t TreeTable, path: &[&str]) -> &'t TreeTable {
    path.iter()
        .fold(root, |table_so_far, key| table(entry(table_so_far, key)))
}

/// The string a value holds.
pub fn text(value: &TreeValue) -> &str {
    match &value.kind {
        TreeKind::Text(text) => text,
        other => panic!("{other:?} is not a string"),
    }
}

/// The strings an array holds.
pub fn texts(value: &TreeValue) -> Vec<&str> {
    match &value.kind {
        TreeKind::Array(items) => items.iter().map(text).collect(),
        other => panic!("{other:?} is not an array"),
    }
}

/// The keys of a table, in order.
pub fn keys(table: &TreeTable) -> Vec<&str> {
    table
        .entries
        .iter()
        .map(|entry| entry.key.as_str())
        .collect()
}

/// Every entry of a table and of the tables below it, parents first, in order.
pub fn all_entries(table: &TreeTable) -> Vec<&TreeEntry> {
    fn collect<'t>(table: &'t TreeTable, into: &mut Vec<&'t TreeEntry>) {
        for entry in &table.entries {
            into.push(entry);
            collect_value(&entry.value, into);
        }
    }
    fn collect_value<'t>(value: &'t TreeValue, into: &mut Vec<&'t TreeEntry>) {
        match &value.kind {
            TreeKind::Table(table) => collect(table, into),
            TreeKind::Array(items) => {
                for item in items {
                    collect_value(item, into);
                }
            }
            _ => {}
        }
    }
    let mut all = Vec::new();
    collect(table, &mut all);
    all
}

/// Every value of a table and of the tables and arrays below it that is not a table.
pub fn all_leaves(table: &TreeTable) -> Vec<&TreeValue> {
    fn collect<'t>(value: &'t TreeValue, into: &mut Vec<&'t TreeValue>) {
        match &value.kind {
            TreeKind::Table(table) => {
                for entry in &table.entries {
                    collect(&entry.value, into);
                }
            }
            TreeKind::Array(items) => {
                into.push(value);
                for item in items {
                    collect(item, into);
                }
            }
            _ => into.push(value),
        }
    }
    let mut all = Vec::new();
    for entry in &table.entries {
        collect(&entry.value, &mut all);
    }
    all
}

/// The tree of a type file of the narrow form, declared to `TreeBuilder` line by line from its
/// text (`hbs_catalog.md` 19.1: the trees of the stage-2 files are the tests'). The stage-2 files
/// hold the form this allows: one `key = value` per line with a string, a boolean, a decimal
/// integer, a one-line array or a one-line inline table, `[a.b]` and `[[a.b]]` headers, empty lines, no comment, no
/// escape and no dotted key. A line of another form stops the test.
pub fn tree_of(fixture: &str, text: &str) -> Tree {
    let mut builder = TreeBuilder::new(fixture, text);
    for line in lines(text) {
        if line.is_empty() {
            continue;
        }
        if let Some(inner) = line
            .strip_prefix("[[")
            .and_then(|rest| rest.strip_suffix("]]"))
        {
            let path: Vec<&str> = inner.split('.').collect();
            builder = builder.array_header(&path);
        } else if let Some(inner) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            let path: Vec<&str> = inner.split('.').collect();
            builder = builder.header(&path);
        } else {
            let (key, value) = line
                .split_once(" = ")
                .unwrap_or_else(|| panic!("{fixture}: not a `key = value` line: `{line}`"));
            let (item, rest) = item(value);
            assert!(
                rest.is_empty(),
                "{fixture}: `{rest}` after the value of `{key}`"
            );
            builder = builder.pair(key, item);
        }
    }
    builder.finish()
}

/// The value at the start of `text` and what follows it.
fn item(text: &str) -> (TreeItem, &str) {
    if let Some(rest) = text.strip_prefix('"') {
        let end = rest
            .find('"')
            .unwrap_or_else(|| panic!("an open string: `{text}`"));
        return (TreeItem::text(&rest[..end]), &rest[end + 1..]);
    }
    let digits = text
        .char_indices()
        .take_while(|(at, letter)| letter.is_ascii_digit() || (*at == 0 && *letter == '-'))
        .count();
    if digits > 0 && text[..digits].bytes().any(|byte| byte.is_ascii_digit()) {
        let number = text[..digits]
            .parse()
            .unwrap_or_else(|_| panic!("not an integer: `{text}`"));
        return (TreeItem::integer(number), &text[digits..]);
    }
    if let Some(rest) = text.strip_prefix("true") {
        return (TreeItem::boolean(true), rest);
    }
    if let Some(rest) = text.strip_prefix("false") {
        return (TreeItem::boolean(false), rest);
    }
    if let Some(mut rest) = text.strip_prefix('[') {
        let mut items = Vec::new();
        while !rest.starts_with(']') {
            let (next, after) = item(rest);
            items.push(next);
            rest = after.strip_prefix(", ").unwrap_or(after);
        }
        return (TreeItem::array(items), &rest[1..]);
    }
    if let Some(rest) = text.strip_prefix('{') {
        if let Some(after) = rest.strip_prefix('}') {
            return (TreeItem::inline(Vec::new()), after);
        }
        let mut rest = rest
            .strip_prefix(' ')
            .unwrap_or_else(|| panic!("no space after `{{`: `{text}`"));
        let mut members = Vec::new();
        loop {
            let (key, after) = rest
                .split_once(" = ")
                .unwrap_or_else(|| panic!("no `key = ` in `{rest}`"));
            let (value, after) = item(after);
            members.push((key, value));
            if let Some(next) = after.strip_prefix(", ") {
                rest = next;
            } else if let Some(end) = after.strip_prefix(" }") {
                return (TreeItem::inline(members), end);
            } else {
                panic!("neither `, ` nor ` }}` after a member: `{after}`");
            }
        }
    }
    panic!("a value of another form: `{text}`")
}
