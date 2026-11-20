//! Helpers of the tests: the lines of a text, walks over a hand-built tree, and the stage-1
//! shapes of three members contract 24 widened. Nothing here is the code under test.

use hbs_catalog::{DeviceType, EffectDecl, SafeDecl, SafeState, Twin, Verb};
use hbs_schema::{EffectClass, TreeEntry, TreeKind, TreeTable, TreeValue};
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
