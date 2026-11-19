//! The tree fixtures of the four DUT files: key order, the kind of each value, and byte
//! ranges counted by hand from the line table of each file (contract 14, range rules 1 to 8).

use hbs_bench::fixtures::{
    TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, TEXT_SIM_BOARD_A, TEXT_SIM_BOARD_A_FOREIGN,
    tree_dut_board_a, tree_dut_board_a_foreign, tree_sim_board_a, tree_sim_board_a_foreign,
};
use hbs_schema::{Tree, TreeKind};

use crate::support::{at, entry, keys, range, table_of, text_of};

/// One entry: the key path, the key range, the value range, and what the value range covers.
type Expected = (
    &'static [&'static str],
    (usize, usize),
    (usize, usize),
    &'static str,
);

fn check(fixture: &str, tree: &Tree, text: &str, expected: &[Expected]) {
    for (path, key, value, covers) in expected {
        let found = entry(tree, path);
        assert_eq!(
            found.key_range,
            range(key.0, key.1),
            "{fixture} {path:?} key"
        );
        assert_eq!(at(text, found.key_range), *path.last().unwrap_or(&""));
        assert_eq!(
            found.value.range,
            range(value.0, value.1),
            "{fixture} {path:?} value"
        );
        assert_eq!(at(text, found.value.range), *covers, "{fixture} {path:?}");
    }
}

/// Line starts of `board_a.dut.toml`: 0, 11, 28, 53, 54, 66, 83, 95, 108, 128, 129, 141,
/// 157; 172 bytes.
#[test]
fn board_a_dut_has_these_ranges() {
    let tree = tree_dut_board_a();
    assert_eq!(tree.root.range, range(0, 172));
    let expected: [Expected; 13] = [
        (&["schema"], (0, 6), (9, 10), "1"),
        (&["name"], (11, 15), (18, 27), "\"board_a\""),
        (&["sim"], (28, 31), (34, 52), "\"board_a.sim.toml\""),
        // Rule 5: `rail` exists only as the parent in the header.
        (&["rail"], (55, 59), (55, 59), "rail"),
        // Rule 4: the header from `[` to `]`, without the lines below it.
        (&["rail", "vbat"], (60, 64), (54, 65), "[rail.vbat]"),
        (&["rail", "vbat", "nominal"], (66, 73), (76, 82), "\"12 V\""),
        (&["rail", "vbat", "min"], (83, 86), (89, 94), "\"6 V\""),
        (&["rail", "vbat", "max"], (95, 98), (101, 107), "\"16 V\""),
        (
            &["rail", "vbat", "max_current"],
            (108, 119),
            (122, 127),
            "\"3 A\"",
        ),
        (&["role"], (130, 134), (130, 134), "role"),
        (&["role", "main"], (135, 139), (129, 140), "[role.main]"),
        (
            &["role", "main", "type"],
            (141, 145),
            (148, 156),
            "\"supply\"",
        ),
        (
            &["role", "main", "feeds"],
            (157, 162),
            (165, 171),
            "\"vbat\"",
        ),
    ];
    check("tree_dut_board_a", &tree, TEXT_DUT_BOARD_A, &expected);
}

#[test]
fn board_a_dut_holds_its_keys_in_file_order_and_these_values() {
    let tree = tree_dut_board_a();
    assert_eq!(keys(&tree.root), ["schema", "name", "sim", "rail", "role"]);
    assert_eq!(entry(&tree, &["schema"]).value.kind, TreeKind::Integer(1));
    assert_eq!(text_of(&entry(&tree, &["name"]).value), "board_a");
    assert_eq!(text_of(&entry(&tree, &["sim"]).value), "board_a.sim.toml");
    assert_eq!(keys(table_of(&entry(&tree, &["rail"]).value)), ["vbat"]);
    assert_eq!(
        keys(table_of(&entry(&tree, &["rail", "vbat"]).value)),
        ["nominal", "min", "max", "max_current"]
    );
    assert_eq!(keys(table_of(&entry(&tree, &["role"]).value)), ["main"]);
    assert_eq!(
        keys(table_of(&entry(&tree, &["role", "main"]).value)),
        ["type", "feeds"]
    );
    let rail = [
        ("nominal", "12 V"),
        ("min", "6 V"),
        ("max", "16 V"),
        ("max_current", "3 A"),
    ];
    for (key, value) in rail {
        assert_eq!(text_of(&entry(&tree, &["rail", "vbat", key]).value), value);
    }
    assert_eq!(
        text_of(&entry(&tree, &["role", "main", "type"]).value),
        "supply"
    );
    assert_eq!(
        text_of(&entry(&tree, &["role", "main", "feeds"]).value),
        "vbat"
    );
}

/// The foreign profile's tree is the tree of `board_a` with the name and the model's file
/// name changed: `_foreign` adds 8 bytes to `name` and 8 to `sim`, so line 3 starts 8 bytes
/// later and every line from line 4 on 16 bytes later.
#[test]
fn the_foreign_profile_tree_is_board_a_with_the_name_and_the_model_changed() {
    let tree = tree_dut_board_a_foreign();
    assert_eq!(tree.root.range, range(0, 188));
    assert_eq!(keys(&tree.root), ["schema", "name", "sim", "rail", "role"]);
    let expected: [Expected; 6] = [
        (&["schema"], (0, 6), (9, 10), "1"),
        (&["name"], (11, 15), (18, 35), "\"board_a_foreign\""),
        (&["sim"], (36, 39), (42, 68), "\"board_a_foreign.sim.toml\""),
        (&["rail", "vbat"], (76, 80), (70, 81), "[rail.vbat]"),
        (
            &["rail", "vbat", "max_current"],
            (124, 135),
            (138, 143),
            "\"3 A\"",
        ),
        (
            &["role", "main", "feeds"],
            (173, 178),
            (181, 187),
            "\"vbat\"",
        ),
    ];
    check(
        "tree_dut_board_a_foreign",
        &tree,
        TEXT_DUT_BOARD_A_FOREIGN,
        &expected,
    );
    assert_eq!(text_of(&entry(&tree, &["name"]).value), "board_a_foreign");
    assert_eq!(
        text_of(&entry(&tree, &["sim"]).value),
        "board_a_foreign.sim.toml"
    );
}

/// Line starts of `board_a.sim.toml`: 0, 9, 61, 78; 123 bytes.
#[test]
fn board_a_sim_has_these_ranges() {
    let tree = tree_sim_board_a();
    assert_eq!(tree.root.range, range(0, 123));
    assert_eq!(keys(&tree.root), ["rule"]);
    // Rule 6: the array of tables has the range of its first header; its one element is the
    // table of that header.
    let rule = entry(&tree, &["rule"]);
    assert_eq!(rule.key_range, range(2, 6));
    assert_eq!(rule.value.range, range(0, 8));
    let TreeKind::Array(elements) = &rule.value.kind else {
        panic!("`rule` is not an array: {rule:?}");
    };
    assert_eq!(elements.len(), 1);
    assert_eq!(elements[0].range, range(0, 8));
    assert_eq!(at(TEXT_SIM_BOARD_A, elements[0].range), "[[rule]]");
    assert_eq!(keys(table_of(&rule.value)), ["when", "after", "draw"]);

    let expected: [Expected; 3] = [
        (
            &["rule", "when"],
            (9, 13),
            (16, 60),
            "[\"main.output == on\", \"main.voltage >= 9 V\"]",
        ),
        (&["rule", "after"], (61, 66), (69, 77), "\"300 ms\""),
        (
            &["rule", "draw"],
            (78, 82),
            (85, 122),
            "{ role = \"main\", current = \"250 mA\" }",
        ),
    ];
    check("tree_sim_board_a", &tree, TEXT_SIM_BOARD_A, &expected);

    let when = &entry(&tree, &["rule", "when"]).value;
    let TreeKind::Array(conditions) = &when.kind else {
        panic!("`when` is not an array: {when:?}");
    };
    let written: Vec<(usize, usize, &str)> = conditions
        .iter()
        .map(|value| (value.range.start, value.range.end, text_of(value)))
        .collect();
    assert_eq!(
        written,
        [
            (17, 36, "main.output == on"),
            (38, 59, "main.voltage >= 9 V")
        ]
    );

    let draw = table_of(&entry(&tree, &["rule", "draw"]).value);
    assert_eq!(draw.range, range(85, 122));
    assert_eq!(keys(draw), ["role", "current"]);
    let members: Vec<(usize, usize, usize, usize, &str)> = draw
        .entries
        .iter()
        .map(|member| {
            (
                member.key_range.start,
                member.key_range.end,
                member.value.range.start,
                member.value.range.end,
                text_of(&member.value),
            )
        })
        .collect();
    assert_eq!(
        members,
        [(87, 91, 94, 100, "main"), (102, 109, 112, 120, "250 mA")]
    );
}

/// Line starts of `board_a_foreign.sim.toml`: 0, 15, 32, 46, 47, 56, 108, 125; 170 bytes.
#[test]
fn board_a_foreign_sim_has_these_ranges() {
    let tree = tree_sim_board_a_foreign();
    assert_eq!(tree.root.range, range(0, 170));
    assert_eq!(keys(&tree.root), ["initial", "rule"]);
    let expected: [Expected; 7] = [
        (&["initial"], (1, 8), (1, 8), "initial"),
        (&["initial", "main"], (9, 13), (0, 14), "[initial.main]"),
        (
            &["initial", "main", "voltage"],
            (15, 22),
            (25, 31),
            "\"30 V\"",
        ),
        (&["initial", "main", "limit"], (32, 37), (40, 45), "\"5 A\""),
        (&["rule"], (49, 53), (47, 55), "[[rule]]"),
        (&["rule", "after"], (108, 113), (116, 124), "\"300 ms\""),
        (
            &["rule", "draw"],
            (125, 129),
            (132, 169),
            "{ role = \"main\", current = \"250 mA\" }",
        ),
    ];
    check(
        "tree_sim_board_a_foreign",
        &tree,
        TEXT_SIM_BOARD_A_FOREIGN,
        &expected,
    );
    assert_eq!(
        text_of(&entry(&tree, &["initial", "main", "voltage"]).value),
        "30 V"
    );
    assert_eq!(
        text_of(&entry(&tree, &["initial", "main", "limit"]).value),
        "5 A"
    );
}

/// The rule of the foreign model is the rule of `board_a`: same keys and values, every range
/// moved by the 47 bytes of the start state in front of it.
#[test]
fn the_rule_of_the_foreign_model_is_the_rule_of_board_a_moved_by_the_start_state() {
    let board = tree_sim_board_a();
    let foreign = tree_sim_board_a_foreign();
    let board_rule = &entry(&board, &["rule"]).value;
    let foreign_rule = &entry(&foreign, &["rule"]).value;
    assert_eq!(*foreign_rule, moved(board_rule, 47));
}

/// A value with every range moved by `by` bytes.
fn moved(value: &hbs_schema::TreeValue, by: usize) -> hbs_schema::TreeValue {
    use hbs_schema::{TreeEntry, TreeTable, TreeValue};
    fn table(table: &TreeTable, by: usize) -> TreeTable {
        TreeTable {
            range: range(table.range.start + by, table.range.end + by),
            entries: table
                .entries
                .iter()
                .map(|entry| TreeEntry {
                    key: entry.key.clone(),
                    key_range: range(entry.key_range.start + by, entry.key_range.end + by),
                    value: moved(&entry.value, by),
                })
                .collect(),
        }
    }
    TreeValue {
        range: range(value.range.start + by, value.range.end + by),
        kind: match &value.kind {
            TreeKind::Array(items) => {
                TreeKind::Array(items.iter().map(|item| moved(item, by)).collect())
            }
            TreeKind::Table(inner) => TreeKind::Table(table(inner, by)),
            scalar => scalar.clone(),
        },
    }
}
