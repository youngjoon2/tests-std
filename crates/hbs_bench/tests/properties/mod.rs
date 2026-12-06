//! Property tests of the decoders over arbitrary trees (contract 16, guarantees 1, 3 and 5,
//! and the rules of section 6; contract 23, guarantee 26.1 item 1 and the rules of section
//! 25): they give a result for every tree without a panic; the value is there exactly when no
//! finding is an error; findings are in the order of their range starts, each on the range of
//! a key, a value or a table of that tree, with a fixed kind, its severity and no data; the
//! same tree gives the same result.
//!
//! Two sources of trees for each set of decoders: trees of any shape over the words of the
//! schemas, and the trees of the data files with a few keys renamed, values replaced and
//! entries removed, which reach deep into the shapes the decoders accept. The decoders of
//! contract 16 run on the four DUT files of stage 1; the decoders of contract 23 and 24 (and
//! those of contract 16 again) on the stage-2 files. A chain resolves from two changed
//! profile files, its findings on the ranges of the leaf's tree.

use hbs_bench::fixtures::{
    tree_dut_board_a, tree_dut_board_a_foreign, tree_sim_board_a, tree_sim_board_a_foreign,
};
use hbs_bench::{
    decode_bench, decode_dut_layer, decode_dut_profile, decode_manifest, decode_project,
    decode_sim_model, resolve_profile,
};
use hbs_schema::language::Language;
use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, Layer, Severity, Tree, TreeEntry, TreeKind, TreeTable,
    TreeValue, UnitTable,
};
use hbs_text::ByteRange;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

use crate::example_trees;

/// Every kind with its severity and layer, written by hand from the description document
/// (sections 6 and 25). Since S2-N7 the two decoders of contract 16 read every key of
/// contracts 23 and 24 and give their kinds too; no decoder gives a stage marker.
const KINDS: [(&str, Severity, Layer); 38] = [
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
    ("member-duplicate", Severity::Error, Layer::Structure),
    ("role-unknown", Severity::Error, Layer::Binding),
    ("safe-order-empty", Severity::Error, Layer::Structure),
    ("limit-unknown", Severity::Error, Layer::Binding),
    ("limit-binding-conflict", Severity::Error, Layer::Binding),
    ("limit-order", Severity::Error, Layer::Structure),
    ("extends-invalid", Severity::Error, Layer::Binding),
    ("extends-needs-chain", Severity::Error, Layer::Binding),
    ("chain-empty", Severity::Error, Layer::Structure),
    ("value-out-of-range", Severity::Error, Layer::Structure),
    ("digest-invalid", Severity::Error, Layer::Syntax),
    ("address-range-invalid", Severity::Error, Layer::Syntax),
    ("address-range-order", Severity::Error, Layer::Structure),
    ("address-invalid", Severity::Error, Layer::Syntax),
    ("wire-invalid", Severity::Error, Layer::Syntax),
    ("path-form", Severity::Error, Layer::Syntax),
    ("file-not-listed", Severity::Error, Layer::Binding),
    ("id-namespace", Severity::Error, Layer::Binding),
    ("features-dropped", Severity::Hint, Layer::Binding),
    ("version-invalid", Severity::Error, Layer::Syntax),
    ("key-conflict", Severity::Error, Layer::Structure),
    ("unit-in-manifest", Severity::Error, Layer::Structure),
    ("word-unknown", Severity::Error, Layer::Structure),
];

/// The keys and texts a generated tree is made of.
#[derive(Clone, Copy, Debug)]
struct Words {
    keys: &'static [&'static str],
    texts: &'static [&'static str],
}

/// The words of the two schemas of contract 16.
const STAGE_1: Words = Words {
    keys: KEYS,
    texts: TEXTS,
};

/// The words of every schema of contracts 16, 23 and 24.
const STAGE_2: Words = Words {
    keys: KEYS_S2,
    texts: TEXTS_S2,
};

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

/// The keys of the profile, model, bench, project and manifest schemas, names they hold
/// against each other, and keys that are no names.
const KEYS_S2: &[&str] = &[
    "schema",
    "name",
    "extends",
    "sim",
    "procedures",
    "features",
    "safe_order",
    "pause_limit",
    "idle_limit",
    "allow_unguarded",
    "rail",
    "limit",
    "role",
    "identify",
    "image",
    "var",
    "type",
    "needs",
    "feeds",
    "switches",
    "safe",
    "flash_regions",
    "limits",
    "target",
    "check",
    "path",
    "sha256",
    "base",
    "format",
    "quantity",
    "nominal",
    "min",
    "max",
    "max_current",
    "voltage",
    "current",
    "vbat",
    "main",
    "device",
    "wiring",
    "dut",
    "driver",
    "address",
    "unit",
    "expect",
    "settings",
    "pack",
    "id",
    "version",
    "host_api",
    "license",
    "files",
    "command",
    "implements",
    "groups",
    "transports",
    "open_effects",
    "descriptor",
    "run",
    "program",
    "interpreter",
    "args",
    "file",
    "params",
    "outputs",
    "roles",
    "effects",
    "origin",
    "class",
    "range",
    "default",
    "initial",
    "rule",
    "when",
    "after",
    "draw",
    "emit",
    "put",
    "on",
    "send_line",
    "text",
    "table",
    "key",
    "value",
    "line",
    "frame",
    "ecu_a",
    "colour",
    "v-bat",
    "",
];

/// Texts the stage-2 decoders read (names, dot-qualified names, type ids, versions and
/// requirements, paths, digests, addresses, wiring targets, address ranges, quantities,
/// conditions, closed words) and texts they refuse.
const TEXTS_S2: &[&str] = &[
    "ecu_a",
    "main",
    "vbat",
    "acme.relay8",
    "std",
    "std.can",
    "relay@1",
    "acme.x@1",
    "0.1.0",
    "1.2",
    "=0.1.0",
    "^1",
    "~1",
    "pack.toml",
    "a/b.toml",
    "../x",
    "C:/x",
    "a\\b",
    "sha256:0000000000000000000000000000000000000000000000000000000000000000",
    "sha256:ab",
    "tcp:192.0.2.10:5555",
    "tcp",
    ":x",
    "psu1.ch1",
    "psu1.out.ch1",
    "psu1..x",
    "a.b.c.d",
    "0x08000000 .. 0x080FFFFF",
    "0x2 .. 0x1",
    "0x0..0x1",
    "main.on",
    "main.acme.ramp",
    "12 V",
    "6 V",
    "16 V",
    "3 A",
    "10 min",
    "0 s",
    "-1 s",
    "300 ms",
    "5",
    "3000 rpm",
    "main.voltage >= 1 V",
    "probe.read32 addr=0x10 == 1",
    "uart.line == \"OK\"",
    "output == on",
    "uart.event",
    "main.text contains BOOT",
    "main.voltage ==",
    "measured",
    "guessed",
    "stimulate",
    "host_only",
    "level",
    "elf",
    "binary",
    "BOOT OK",
    "",
    "a b",
];

fn any_range() -> impl Strategy<Value = ByteRange> {
    (0usize..400, 0usize..400).prop_map(|(start, end)| ByteRange { start, end })
}

fn any_key(words: Words) -> impl Strategy<Value = String> {
    prop_oneof![
        8 => prop::sample::select(words.keys).prop_map(str::to_owned),
        1 => "[a-z_\\-]{0,6}",
    ]
}

fn any_text(words: Words) -> BoxedStrategy<String> {
    prop_oneof![
        8 => prop::sample::select(words.texts).prop_map(str::to_owned),
        1 => any::<String>(),
    ]
    .boxed()
}

fn any_scalar(words: Words) -> impl Strategy<Value = TreeKind> {
    prop_oneof![
        6 => any_text(words).prop_map(TreeKind::Text),
        2 => prop_oneof![Just(1i128), Just(2), Just(0), Just(-1), any::<i128>()]
            .prop_map(TreeKind::Integer),
        1 => any::<bool>().prop_map(TreeKind::Bool),
        1 => prop::sample::select(&["1.0", "1979-05-27", "inf"][..])
            .prop_map(|raw| TreeKind::Other { raw: raw.to_owned() }),
    ]
}

/// A value of any shape: scalars, arrays and tables, a few levels deep. A table value has
/// the range of its table, as in every tree `hbs_files` builds.
fn any_value(words: Words) -> impl Strategy<Value = TreeValue> {
    let leaf = (any_range(), any_scalar(words)).prop_map(|(range, kind)| TreeValue { range, kind });
    leaf.prop_recursive(4, 48, 6, move |inner| {
        prop_oneof![
            (any_range(), prop::collection::vec(inner.clone(), 0..5)).prop_map(|(range, items)| {
                TreeValue {
                    range,
                    kind: TreeKind::Array(items),
                }
            }),
            (any_range(), entries(words, inner)).prop_map(|(range, entries)| TreeValue {
                range,
                kind: TreeKind::Table(TreeTable { range, entries }),
            }),
        ]
    })
}

/// The entries of a table: keys appear once each, as in every tree `hbs_files` builds.
fn entries(
    words: Words,
    value: impl Strategy<Value = TreeValue>,
) -> impl Strategy<Value = Vec<TreeEntry>> {
    prop::collection::vec((any_key(words), any_range(), value), 0..6).prop_map(|entries| {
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

fn any_tree(words: Words) -> impl Strategy<Value = Tree> {
    (any_range(), entries(words, any_value(words))).prop_map(|(range, entries)| Tree {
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

fn any_change(words: Words) -> impl Strategy<Value = (usize, Change)> {
    (
        0usize..64,
        prop_oneof![
            any_key(words).prop_map(Change::Rename),
            any_value(words).prop_map(Change::Replace),
            Just(Change::Remove),
        ],
    )
}

/// One of the four DUT trees with up to three changes.
fn changed_tree() -> impl Strategy<Value = Tree> {
    (
        prop::sample::select(&[0usize, 1, 2, 3][..]),
        prop::collection::vec(any_change(STAGE_1), 1..4),
    )
        .prop_map(|(which, changes)| {
            let tree = match which {
                0 => tree_dut_board_a(),
                1 => tree_dut_board_a_foreign(),
                2 => tree_sim_board_a(),
                _ => tree_sim_board_a_foreign(),
            };
            changed(tree, &changes)
        })
}

/// The tree with the changes applied, in order.
fn changed(mut tree: Tree, changes: &[(usize, Change)]) -> Tree {
    for (at, change) in changes {
        let mut left = *at;
        apply(&mut tree.root, &mut left, change);
    }
    tree
}

/// The trees of the stage-2 files this crate decodes.
const STAGE_2_TREES: [fn() -> Tree; 10] = [
    example_trees::tree_project_example,
    example_trees::tree_dut_ecu_a,
    example_trees::tree_dut_ecu_b,
    example_trees::tree_bench_desk3,
    example_trees::tree_manifest_relay8,
    example_trees::tree_sim_ecu_a,
    example_trees::tree_project_demo,
    example_trees::tree_manifest_demo,
    example_trees::tree_dut_rig_a,
    example_trees::tree_sim_rig_a,
];

/// One of the stage-2 trees with up to three changes.
fn changed_s2_tree() -> impl Strategy<Value = Tree> {
    (
        0..STAGE_2_TREES.len(),
        prop::collection::vec(any_change(STAGE_2), 1..4),
    )
        .prop_map(|(which, changes)| changed(STAGE_2_TREES[which](), &changes))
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
    prop_assert!(
        !finding.message_in(Language::English).is_empty(),
        "{:?}",
        finding
    );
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

/// Every decoder of contracts 16, 23 and 24 on one tree, with and without an expected name; a
/// decoded layer resolved alone keeps the rules on the same tree.
fn check_every(tree: &Tree, expected: &str) -> Result<(), TestCaseError> {
    check_both(tree, expected)?;
    let units = example_trees::units_with_rpm();
    for expected in [None, Some(expected)] {
        let decoded = decode_bench(tree, expected);
        check(tree, &decoded, &decode_bench(tree, expected))?;
        let decoded = decode_manifest(tree, expected);
        check(tree, &decoded, &decode_manifest(tree, expected))?;
        let decoded = decode_dut_layer(tree, &units, expected);
        check(tree, &decoded, &decode_dut_layer(tree, &units, expected))?;
        if let Some(layer) = decoded.value {
            let resolved = resolve_profile(std::slice::from_ref(&layer));
            check(tree, &resolved, &resolve_profile(&[layer]))?;
        }
    }
    let decoded = decode_project(tree);
    check(tree, &decoded, &decode_project(tree))?;
    let decoded = decode_sim_model(tree, &units);
    check(tree, &decoded, &decode_sim_model(tree, &units))
}

/// A chain of two changed profile files: when both decode as layers, the resolution keeps the
/// rules on the leaf's tree, and so does the chain of the ancestor alone on its own tree.
fn check_chain(leaf: &Tree, ancestor: &Tree) -> Result<(), TestCaseError> {
    let units = UnitTable::product();
    let (Some(leaf_layer), Some(ancestor_layer)) = (
        decode_dut_layer(leaf, &units, None).value,
        decode_dut_layer(ancestor, &units, None).value,
    ) else {
        return Ok(());
    };
    let chain = [leaf_layer, ancestor_layer];
    check(leaf, &resolve_profile(&chain), &resolve_profile(&chain))?;
    let alone = std::slice::from_ref(&chain[1]);
    check(ancestor, &resolve_profile(alone), &resolve_profile(alone))
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn any_tree_decodes_without_a_panic_and_keeps_the_rules(
        tree in any_tree(STAGE_1),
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

    #[test]
    fn any_tree_of_the_stage_2_schemas_decodes_without_a_panic_and_keeps_the_rules(
        tree in any_tree(STAGE_2),
        expected in "[a-z_.]{0,8}",
    ) {
        check_every(&tree, &expected)?;
    }

    #[test]
    fn a_changed_stage_2_tree_decodes_without_a_panic_and_keeps_the_rules(
        tree in changed_s2_tree(),
        expected in prop::sample::select(&["ecu_a", "desk3", "acme.relay8", "demo", "rig_a"][..]),
    ) {
        check_every(&tree, expected)?;
    }

    #[test]
    fn a_chain_of_changed_profiles_resolves_without_a_panic_and_keeps_the_rules(
        leaf_changes in prop::collection::vec(any_change(STAGE_2), 0..3),
        ancestor_changes in prop::collection::vec(any_change(STAGE_2), 0..3),
    ) {
        let leaf = changed(example_trees::tree_dut_ecu_b(), &leaf_changes);
        let ancestor = changed(example_trees::tree_dut_ecu_a(), &ancestor_changes);
        check_chain(&leaf, &ancestor)?;
    }
}
