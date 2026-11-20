//! Property tests of the two decoders over arbitrary trees (contract 16, guarantees 1, 3 and 5,
//! and the rules of section 6): they give a result for every tree without a panic; the value
//! is there exactly when no finding is an error; findings are in the order of their range
//! starts, each on the range of a key, a value or a table of that tree, with a fixed kind,
//! its severity and no data; the same tree gives the same result.
//!
//! Two sources of trees: trees of any shape over the words of both schemas, and the trees of
//! the four DUT files with a few keys renamed, values replaced and entries removed, which
//! reach deep into the shapes the decoders accept.

use hbs_bench::fixtures::{
    tree_dut_board_a, tree_dut_board_a_foreign, tree_sim_board_a, tree_sim_board_a_foreign,
};
use hbs_bench::{decode_dut_profile, decode_sim_model};
use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, Layer, Severity, Tree, TreeEntry, TreeKind, TreeTable,
    TreeValue, UnitTable,
};
use hbs_text::ByteRange;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

/// Every kind with its severity and layer, written by hand from the description document.
const KINDS: [(&str, Severity, Layer); 16] = [
    ("key-unknown", Severity::Error, Layer::Structure),
    ("key-missing", Severity::Error, Layer::Structure),
    ("value-type", Severity::Error, Layer::Structure),
    ("schema-unknown", Severity::Error, Layer::Structure),
    ("name-invalid", Severity::Error, Layer::Syntax),
    ("name-mismatch", Severity::Error, Layer::Binding),
    ("unit-missing", Severity::Error, Layer::Syntax),
    ("unit-unknown", Severity::Error, Layer::Syntax),
    ("dimension-mismatch", Severity::Error, Layer::Structure),
    ("rail-unknown", Severity::Error, Layer::Binding),
    ("rail-order", Severity::Error, Layer::Structure),
    ("condition-invalid", Severity::Error, Layer::Syntax),
    ("operand-not-allowed", Severity::Error, Layer::Structure),
    ("effect-missing", Severity::Error, Layer::Structure),
    ("sim-model-missing", Severity::Warning, Layer::Structure),
    ("not-supported-yet", Severity::Error, Layer::Structure),
];

/// The keys of both schemas, keys outside the subset, and keys that are no names.
const KEYS: &[&str] = &[
    "schema",
    "name",
    "sim",
    "rail",
    "role",
    "vbat",
    "main",
    "nominal",
    "min",
    "max",
    "max_current",
    "type",
    "feeds",
    "needs",
    "initial",
    "rule",
    "when",
    "after",
    "draw",
    "emit",
    "current",
    "voltage",
    "extends",
    "target",
    "limit",
    "colour",
    "v-bat",
    "2nd",
    "",
];

/// Texts the decoders read as names, type names, quantities, durations and conditions, and
/// texts they refuse.
const TEXTS: &[&str] = &[
    "board_a",
    "b",
    "vbat",
    "main",
    "on",
    "supply",
    "supply@1",
    "acme.chamber",
    "acme..psu",
    "12 V",
    "6 V",
    "16 V",
    "3 A",
    "250 mA",
    "4500 mV",
    "0.005 kV",
    "300 ms",
    "1.5 ms",
    "0.5 ns",
    "-1 s",
    "18446744073709551616 ns",
    "12",
    "12 Volt",
    "12 V x",
    "V",
    "1e3 V",
    "0.000000000000000000000000000001 uV",
    "170141183460469231731687303715884105727 kV",
    "main.output == on",
    "main.voltage >= 9 V",
    "main.status.mode == ready",
    "main.current in 0.1 A .. 0.5 A",
    "output == on",
    "main.output ==",
    "main.voltage >= 012 V",
    "main.text contains BOOT",
    "main.voltage == 12 V +- 1 V",
    "main.output\tz",
    "",
    " ",
    "a b",
    "\u{3000}",
];

fn any_range() -> impl Strategy<Value = ByteRange> {
    (0usize..400, 0usize..400).prop_map(|(start, end)| ByteRange { start, end })
}

fn any_key() -> impl Strategy<Value = String> {
    prop_oneof![
        8 => prop::sample::select(KEYS).prop_map(str::to_owned),
        1 => "[a-z_\\-]{0,6}",
    ]
}

fn any_text() -> BoxedStrategy<String> {
    prop_oneof![
        8 => prop::sample::select(TEXTS).prop_map(str::to_owned),
        1 => any::<String>(),
    ]
    .boxed()
}

fn any_scalar() -> impl Strategy<Value = TreeKind> {
    prop_oneof![
        6 => any_text().prop_map(TreeKind::Text),
        2 => prop_oneof![Just(1i128), Just(2), Just(0), Just(-1), any::<i128>()]
            .prop_map(TreeKind::Integer),
        1 => any::<bool>().prop_map(TreeKind::Bool),
        1 => prop::sample::select(&["1.0", "1979-05-27", "inf"][..])
            .prop_map(|raw| TreeKind::Other { raw: raw.to_owned() }),
    ]
}

/// A value of any shape: scalars, arrays and tables, a few levels deep. A table value has
/// the range of its table, as in every tree `hbs_files` builds.
fn any_value() -> impl Strategy<Value = TreeValue> {
    let leaf = (any_range(), any_scalar()).prop_map(|(range, kind)| TreeValue { range, kind });
    leaf.prop_recursive(4, 48, 6, |inner| {
        prop_oneof![
            (any_range(), prop::collection::vec(inner.clone(), 0..5)).prop_map(|(range, items)| {
                TreeValue {
                    range,
                    kind: TreeKind::Array(items),
                }
            }),
            (any_range(), entries(inner)).prop_map(|(range, entries)| TreeValue {
                range,
                kind: TreeKind::Table(TreeTable { range, entries }),
            }),
        ]
    })
}

/// The entries of a table: keys appear once each, as in every tree `hbs_files` builds.
fn entries(value: impl Strategy<Value = TreeValue>) -> impl Strategy<Value = Vec<TreeEntry>> {
    prop::collection::vec((any_key(), any_range(), value), 0..6).prop_map(|entries| {
        let mut kept: Vec<TreeEntry> = Vec::new();
        for (key, key_range, value) in entries {
            if kept.iter().all(|entry| entry.key != key) {
                kept.push(TreeEntry {
                    key,
                    key_range,
                    value,
                });
            }
        }
        kept
    })
}

fn any_tree() -> impl Strategy<Value = Tree> {
    (any_range(), entries(any_value())).prop_map(|(range, entries)| Tree {
        root: TreeTable { range, entries },
    })
}

/// One change to a tree, applied at the `at`-th entry of a walk over all its entries.
#[derive(Clone, Debug)]
enum Change {
    Rename(String),
    Replace(TreeValue),
    Remove,
}

fn any_change() -> impl Strategy<Value = (usize, Change)> {
    (
        0usize..64,
        prop_oneof![
            any_key().prop_map(Change::Rename),
            any_value().prop_map(Change::Replace),
            Just(Change::Remove),
        ],
    )
}

/// One of the four DUT trees with up to three changes.
fn changed_tree() -> impl Strategy<Value = Tree> {
    (
        prop::sample::select(&[0usize, 1, 2, 3][..]),
        prop::collection::vec(any_change(), 1..4),
    )
        .prop_map(|(which, changes)| {
            let mut tree = match which {
                0 => tree_dut_board_a(),
                1 => tree_dut_board_a_foreign(),
                2 => tree_sim_board_a(),
                _ => tree_sim_board_a_foreign(),
            };
            for (at, change) in changes {
                let mut left = at;
                apply(&mut tree.root, &mut left, &change);
            }
            tree
        })
}

/// Applies `change` to the entry `left` steps further in a depth-first walk; `true` when it
/// was applied.
fn apply(table: &mut TreeTable, left: &mut usize, change: &Change) -> bool {
    let mut index = 0;
    while index < table.entries.len() {
        if *left == 0 {
            match change {
                Change::Rename(key) => table.entries[index].key = key.clone(),
                Change::Replace(value) => table.entries[index].value = value.clone(),
                Change::Remove => {
                    table.entries.remove(index);
                }
            }
            return true;
        }
        *left -= 1;
        if apply_in(&mut table.entries[index].value, left, change) {
            return true;
        }
        index += 1;
    }
    false
}

fn apply_in(value: &mut TreeValue, left: &mut usize, change: &Change) -> bool {
    match &mut value.kind {
        TreeKind::Table(table) => apply(table, left, change),
        TreeKind::Array(items) => items.iter_mut().any(|item| apply_in(item, left, change)),
        _ => false,
    }
}

/// Every range of the tree: keys, values, and tables.
fn ranges(tree: &Tree) -> Vec<ByteRange> {
    fn table(found: &mut Vec<ByteRange>, table_of: &TreeTable) {
        found.push(table_of.range);
        for entry in &table_of.entries {
            found.push(entry.key_range);
            value(found, &entry.value);
        }
    }
    fn value(found: &mut Vec<ByteRange>, value_of: &TreeValue) {
        found.push(value_of.range);
        match &value_of.kind {
            TreeKind::Table(inner) => table(found, inner),
            TreeKind::Array(items) => {
                for item in items {
                    value(found, item);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    table(&mut found, &tree.root);
    found
}

/// The rules every result of a decoder keeps.
fn check<T: PartialEq + std::fmt::Debug>(
    tree: &Tree,
    decoded: &Decoded<T>,
    again: &Decoded<T>,
) -> Result<(), TestCaseError> {
    prop_assert_eq!(decoded, again, "the same tree gave another result");
    let errors = decoded
        .diagnostics
        .iter()
        .filter(|finding| finding.severity == Severity::Error)
        .count();
    prop_assert_eq!(
        decoded.value.is_some(),
        errors == 0,
        "a value with an error, or no value without one: {:#?}",
        decoded.diagnostics
    );
    for pair in decoded.diagnostics.windows(2) {
        prop_assert!(
            pair[0].range.start <= pair[1].range.start,
            "not in the order of range starts: {:#?}",
            decoded.diagnostics
        );
    }
    let ranges = ranges(tree);
    for finding in &decoded.diagnostics {
        check_finding(finding, &ranges)?;
    }
    Ok(())
}

fn check_finding(finding: &Diagnostic, ranges: &[ByteRange]) -> Result<(), TestCaseError> {
    let known = KINDS.iter().find(|(kind, _, _)| *kind == finding.kind.0);
    let Some((_, severity, layer)) = known else {
        return Err(TestCaseError::fail(format!(
            "a kind the contract does not have: {finding:?}"
        )));
    };
    prop_assert_eq!(finding.severity, *severity, "{:?}", finding);
    prop_assert_eq!(finding.layer, *layer, "{:?}", finding);
    prop_assert_eq!(&finding.data, &DiagnosticData::None, "{:?}", finding);
    prop_assert!(!finding.message.is_empty(), "{:?}", finding);
    prop_assert!(
        ranges.contains(&finding.range),
        "a range that is no key, value or table of the tree: {:?}",
        finding
    );
    Ok(())
}

/// Both decoders on one tree, the profile decoder with and without an expected name.
fn check_both(tree: &Tree, expected: &str) -> Result<(), TestCaseError> {
    let units = UnitTable::product();
    for expected in [None, Some("board_a"), Some(expected)] {
        let decoded = decode_dut_profile(tree, &units, expected);
        let again = decode_dut_profile(tree, &units, expected);
        check(tree, &decoded, &again)?;
        if let (Some(profile), Some(expected)) = (&decoded.value, expected) {
            prop_assert_eq!(profile.name.as_str(), expected);
        }
    }
    let decoded = decode_sim_model(tree, &units);
    let again = decode_sim_model(tree, &units);
    check(tree, &decoded, &again)
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn any_tree_decodes_without_a_panic_and_keeps_the_rules(
        tree in any_tree(),
        expected in "[a-z_]{0,8}",
    ) {
        check_both(&tree, &expected)?;
    }

    #[test]
    fn a_changed_dut_tree_decodes_without_a_panic_and_keeps_the_rules(
        tree in changed_tree(),
        expected in prop::sample::select(&["board_a", "board_a_foreign", "b"][..]),
    ) {
        check_both(&tree, expected)?;
    }
}
