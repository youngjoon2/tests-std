//! `TreeTable::get`, on a table written out by hand.

use hbs_schema::{TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

fn integer(key: &str, key_range: ByteRange, value_range: ByteRange, value: i128) -> TreeEntry {
    TreeEntry {
        key: key.to_owned(),
        key_range,
        value: TreeValue {
            range: value_range,
            kind: TreeKind::Integer(value),
        },
    }
}

/// The table of `max = 1\nMax = 2\nmin = 3\n`.
fn table() -> TreeTable {
    TreeTable {
        range: range(0, 24),
        entries: vec![
            integer("max", range(0, 3), range(6, 7), 1),
            integer("Max", range(8, 11), range(14, 15), 2),
            integer("min", range(16, 19), range(22, 23), 3),
        ],
    }
}

#[test]
fn get_finds_the_entry_with_exactly_that_key() {
    let table = table();
    assert_eq!(table.get("max"), table.entries.first());
    assert_eq!(table.get("Max"), table.entries.get(1));
    assert_eq!(table.get("min"), table.entries.get(2));
    assert_eq!(
        table.get("Max").map(|entry| &entry.value.kind),
        Some(&TreeKind::Integer(2))
    );
}

#[test]
fn get_has_nothing_for_a_key_the_table_does_not_hold() {
    let table = table();
    for key in ["", "MAX", "ma", "max ", "maxi", "nominal"] {
        assert_eq!(table.get(key), None, "{key:?}");
    }
    let empty = TreeTable {
        range: range(0, 0),
        entries: Vec::new(),
    };
    assert_eq!(empty.get("max"), None);
}

#[test]
fn get_does_not_look_into_tables_below() {
    // `[rail]\nmax = 1\n`: `max` is a key of the table `rail`, not of the root.
    let rail = TreeTable {
        range: range(0, 6),
        entries: vec![integer("max", range(7, 10), range(13, 14), 1)],
    };
    let root = TreeTable {
        range: range(0, 15),
        entries: vec![TreeEntry {
            key: "rail".to_owned(),
            key_range: range(1, 5),
            value: TreeValue {
                range: range(0, 6),
                kind: TreeKind::Table(rail.clone()),
            },
        }],
    };
    assert_eq!(root.get("max"), None);
    assert_eq!(rail.get("max"), rail.entries.first());
    assert_eq!(
        root.get("rail").map(|entry| &entry.value.kind),
        Some(&TreeKind::Table(rail))
    );
}
