//! Properties of `decode_type` on trees near the std file: random edits of its tree (proptest,
//! `failure_persistence: None`), and every single change of one kind, one at a time.
//!
//! On every tree (section 9): no panic; a type exactly when there is no finding; every
//! finding an error without data, of a kind of section 5.2 with its layer, on a range of the
//! tree; the findings in the order of section 5.4; the same result twice; and a type that
//! keeps the invariants of section 3.

use hbs_catalog::fixtures::tree_supply_v1;
use hbs_catalog::{DeviceType, TwinExpr, decode_type};
use hbs_schema::{
    Decoded, DiagnosticData, Severity, Tree, TreeEntry, TreeKind, TreeTable, TreeValue, UnitTable,
    ValueType,
};
use hbs_script::Operand;
use hbs_text::ByteRange;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::kind::NAMES;
use crate::support::{fixed_safe, twin_of};

/// One step from a table to an entry, or from an array to an item.
#[derive(Clone, Copy, Debug)]
enum Step {
    Entry(usize),
    Item(usize),
}

/// Every place of a tree: each entry and each array item, parents first.
fn places(tree: &Tree) -> Vec<Vec<Step>> {
    fn walk_value(value: &TreeValue, path: &mut Vec<Step>, into: &mut Vec<Vec<Step>>) {
        match &value.kind {
            TreeKind::Table(table) => walk_table(table, path, into),
            TreeKind::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    path.push(Step::Item(index));
                    into.push(path.clone());
                    walk_value(item, path, into);
                    path.pop();
                }
            }
            _ => {}
        }
    }
    fn walk_table(table: &TreeTable, path: &mut Vec<Step>, into: &mut Vec<Vec<Step>>) {
        for (index, entry) in table.entries.iter().enumerate() {
            path.push(Step::Entry(index));
            into.push(path.clone());
            walk_value(&entry.value, path, into);
            path.pop();
        }
    }
    let mut into = Vec::new();
    walk_table(&tree.root, &mut Vec::new(), &mut into);
    into
}

/// The value at a place and, for an entry, its key.
type Place<'t> = (&'t mut TreeValue, Option<&'t mut String>);

fn value_at<'t>(tree: &'t mut Tree, path: &[Step]) -> Place<'t> {
    in_table(&mut tree.root, path)
}

fn in_table<'t>(table: &'t mut TreeTable, path: &[Step]) -> Place<'t> {
    match path {
        [Step::Entry(index)] => {
            let entry = &mut table.entries[*index];
            (&mut entry.value, Some(&mut entry.key))
        }
        [Step::Entry(index), rest @ ..] => in_value(&mut table.entries[*index].value, rest),
        other => panic!("{other:?} is not a place in a table"),
    }
}

fn in_value<'t>(value: &'t mut TreeValue, path: &[Step]) -> Place<'t> {
    match (&mut value.kind, path) {
        (TreeKind::Table(table), _) => in_table(table, path),
        (TreeKind::Array(items), [Step::Item(index)]) => (&mut items[*index], None),
        (TreeKind::Array(items), [Step::Item(index), rest @ ..]) => {
            in_value(&mut items[*index], rest)
        }
        (_, other) => panic!("{other:?} is not a place in this value"),
    }
}

/// The tree without the entry or the item at `path`.
fn remove_at(tree: &mut Tree, path: &[Step]) {
    let Some((last, parents)) = path.split_last() else {
        panic!("an empty path is no place");
    };
    if parents.is_empty() {
        let Step::Entry(index) = last else {
            panic!("the root holds entries only");
        };
        tree.root.entries.remove(*index);
        return;
    }
    let (parent, _) = value_at(tree, parents);
    match (&mut parent.kind, last) {
        (TreeKind::Table(table), Step::Entry(index)) => {
            table.entries.remove(*index);
        }
        (TreeKind::Array(items), Step::Item(index)) => {
            items.remove(*index);
        }
        other => panic!("{other:?} is not a place"),
    }
}

/// Every range a tree holds: the root, each key, each value (a table value's range is the
/// table's).
fn ranges(tree: &Tree) -> Vec<ByteRange> {
    fn walk_value(value: &TreeValue, into: &mut Vec<ByteRange>) {
        into.push(value.range);
        match &value.kind {
            TreeKind::Table(table) => walk_table(table, into),
            TreeKind::Array(items) => {
                for item in items {
                    walk_value(item, into);
                }
            }
            _ => {}
        }
    }
    fn walk_table(table: &TreeTable, into: &mut Vec<ByteRange>) {
        into.push(table.range);
        for entry in &table.entries {
            into.push(entry.key_range);
            walk_value(&entry.value, into);
        }
    }
    let mut into = Vec::new();
    walk_table(&tree.root, &mut into);
    into
}

/// The properties every decode keeps.
fn check(tree: &Tree) -> Decoded<DeviceType> {
    let decoded = decode_type(tree, &UnitTable::product());
    assert_eq!(decode_type(tree, &UnitTable::product()), decoded);
    assert_eq!(decoded.value.is_some(), decoded.diagnostics.is_empty());
    let held = ranges(tree);
    let mut last: Option<(usize, usize, usize)> = None;
    for diagnostic in &decoded.diagnostics {
        assert_eq!(diagnostic.severity, Severity::Error);
        assert_eq!(diagnostic.data, DiagnosticData::None);
        let place = NAMES
            .iter()
            .position(|(_, name, _)| *name == diagnostic.kind.0)
            .unwrap_or_else(|| panic!("`{}` is no kind of section 5.2", diagnostic.kind.0));
        assert_eq!(diagnostic.layer, NAMES[place].2, "{}", diagnostic.kind.0);
        assert!(
            held.contains(&diagnostic.range),
            "{:?} of {} is no range of the tree",
            diagnostic.range,
            diagnostic.kind.0
        );
        let key = (diagnostic.range.start, diagnostic.range.end, place);
        if let Some(last) = last {
            assert!(last <= key, "{last:?} before {key:?}");
        }
        last = Some(key);
    }
    if let Some(value) = &decoded.value {
        invariants(value);
    }
    decoded
}

/// Section 3: the invariants of a decoded type.
fn invariants(value: &DeviceType) {
    let verbs: Vec<&str> = value.verbs.iter().map(|verb| verb.name.as_str()).collect();
    let readings: Vec<&str> = value.readings.iter().map(|r| r.name.as_str()).collect();
    let mut members = verbs.clone();
    members.extend(&readings);
    for (index, member) in members.iter().enumerate() {
        assert!(!members[index + 1..].contains(member), "{member} twice");
    }
    assert!(value.verb(&fixed_safe(value).verb).is_some());
    match &fixed_safe(value).confirm.left {
        Operand::Bare(left) => {
            let reading = value.reading(&left.value);
            assert!(reading.is_some_and(|r| r.fields.len() == 1 && r.fields[0].name == r.name));
        }
        other => panic!("confirm reads {other:?}"),
    }
    for verb in &value.verbs {
        for param in &verb.params {
            assert!(param.required);
            if let Some(limit) = &param.limit {
                assert!(value.limit_kinds.contains(limit));
            }
        }
        for fresh in &verb.requires_fresh {
            assert!(value.reading(fresh).is_some());
        }
    }
    for reading in &value.readings {
        assert!(reading.poll_period.is_some_and(|period| period.0 > 0));
        assert!(!reading.fields.is_empty());
        for field in &reading.fields {
            match (&field.unit, &field.value_type) {
                (Some(unit), ValueType::Quantity(dimension)) => {
                    assert_eq!(unit.dimension, *dimension)
                }
                (None, ValueType::Enum(words)) => assert!(!words.is_empty()),
                other => panic!("a field of {other:?}"),
            }
            if let Some(limit) = &field.limit {
                assert!(value.limit_kinds.contains(limit));
            }
        }
    }
    let twin = twin_of(value);
    let mut vars: Vec<&str> = twin.state.iter().map(|var| var.name.as_str()).collect();
    vars.extend(twin.inputs.iter().map(|var| var.name.as_str()));
    let state: Vec<&str> = twin.state.iter().map(|var| var.name.as_str()).collect();
    for (index, var) in vars.iter().enumerate() {
        assert!(!vars[index + 1..].contains(var), "{var} twice");
    }
    let expr_ok = |expr: &TwinExpr, params: &[&str]| match expr {
        TwinExpr::Param(param) => params.contains(&param.as_str()),
        TwinExpr::Var(var) => vars.contains(&var.as_str()),
        _ => true,
    };
    for twin_verb in &twin.verbs {
        let Some(verb) = value.verb(&twin_verb.verb) else {
            panic!("the twin verb {} is no verb", twin_verb.verb.as_str());
        };
        let params: Vec<&str> = verb.params.iter().map(|p| p.name.as_str()).collect();
        for (target, expr) in &twin_verb.set {
            assert!(state.contains(&target.as_str()));
            assert!(expr_ok(expr, &params));
        }
    }
    for twin_reading in &twin.readings {
        let Some(reading) = value.reading(&twin_reading.reading) else {
            panic!(
                "the twin reading {} is no reading",
                twin_reading.reading.as_str()
            );
        };
        assert_eq!(
            twin_reading.when.is_empty(),
            twin_reading.otherwise.is_none()
        );
        for condition in &twin_reading.when {
            assert!(
                matches!(&condition.left, Operand::Bare(left) if vars.contains(&left.value.as_str()))
            );
        }
        for (field, expr) in &twin_reading.values {
            assert!(reading.fields.iter().any(|f| f.name == *field));
            assert!(expr_ok(expr, &[]));
        }
    }
}

/// Texts of the type file's words and forms, right and wrong.
const TEXTS: [&str; 44] = [
    "supply@1",
    "x@2",
    "level",
    "event",
    "measured",
    "setpoint_readback",
    "unknown",
    "energize",
    "observe",
    "de_energize",
    "setpoint",
    "100 ms",
    "1 s",
    "0 ms",
    "0.5 ns",
    "100 V",
    "100",
    "0 V",
    "0 A",
    "1.5 V",
    "V",
    "A",
    "mA",
    "voltage",
    "current",
    "power",
    "int",
    "temperature",
    "(a|b)",
    "{voltage}",
    "{limit}",
    "{}",
    "output == on",
    "output == off",
    "output",
    "main.output == on",
    "voltage > 1 V",
    "on",
    "off",
    "a-b",
    "",
    "limit",
    "set",
    "fields",
];

/// Keys of every table of the type file, and some that no table takes.
const KEYS: [&str; 34] = [
    "schema",
    "type",
    "per_channel",
    "safe",
    "limit_kinds",
    "verb",
    "reading",
    "twin",
    "group",
    "effect",
    "requires_fresh",
    "param",
    "limit",
    "class",
    "origin",
    "poll_period",
    "unit",
    "values",
    "field",
    "state",
    "input",
    "set",
    "when",
    "value",
    "fields",
    "otherwise",
    "confirm",
    "voltage",
    "current",
    "output",
    "on",
    "off",
    "2nd",
    "a-b",
];

/// A value of any TOML kind, mostly strings of the file's words.
fn leaf() -> impl Strategy<Value = TreeKind> {
    let text = proptest::sample::select(TEXTS.to_vec()).prop_map(|t| TreeKind::Text(t.to_owned()));
    prop_oneof![
        6 => text.clone(),
        1 => (0_i128..3).prop_map(TreeKind::Integer),
        1 => any::<bool>().prop_map(TreeKind::Bool),
        1 => Just(TreeKind::Other { raw: "1.5".to_owned() }),
        1 => proptest::collection::vec(text, 0..3).prop_map(|items| {
            TreeKind::Array(items.into_iter().map(|kind| TreeValue { range: fresh(), kind }).collect())
        }),
        1 => Just(TreeKind::Table(TreeTable { range: fresh(), entries: Vec::new() })),
    ]
}

/// A range no place of the std tree has: past the end of any text of the file. A property
/// only asks that a finding stands on a range of the tree, so new places share it.
fn fresh() -> ByteRange {
    ByteRange {
        start: 100_000,
        end: 100_001,
    }
}

#[derive(Clone, Debug)]
enum Edit {
    Remove(Index),
    Replace(Index, TreeKind),
    Rename(Index, &'static str),
    Insert(Index, &'static str, TreeKind),
}

fn edit() -> impl Strategy<Value = Edit> {
    let key = proptest::sample::select(KEYS.to_vec());
    prop_oneof![
        any::<Index>().prop_map(Edit::Remove),
        (any::<Index>(), leaf()).prop_map(|(at, kind)| Edit::Replace(at, kind)),
        (any::<Index>(), key.clone()).prop_map(|(at, key)| Edit::Rename(at, key)),
        (any::<Index>(), key, leaf()).prop_map(|(at, key, kind)| Edit::Insert(at, key, kind)),
    ]
}

fn apply(tree: &mut Tree, edit: &Edit) {
    let all = places(tree);
    if all.is_empty() {
        return;
    }
    match edit {
        Edit::Remove(at) => remove_at(tree, &all[at.index(all.len())]),
        Edit::Replace(at, kind) => {
            let (value, _) = value_at(tree, &all[at.index(all.len())]);
            value.kind = kind.clone();
            if let TreeKind::Table(table) = &mut value.kind {
                table.range = value.range;
            }
        }
        Edit::Rename(at, key) => {
            let path = &all[at.index(all.len())];
            let (_, written) = value_at(tree, path);
            // A table holds a key once: after a rename to a key the table has, the later of
            // the two is dropped.
            if let Some(written) = written {
                *written = (*key).to_owned();
            }
            dedupe(tree);
        }
        Edit::Insert(at, key, kind) => {
            let path = &all[at.index(all.len())];
            let (value, _) = value_at(tree, path);
            if let TreeKind::Table(table) = &mut value.kind
                && table.get(key).is_none()
            {
                table.entries.push(TreeEntry {
                    key: (*key).to_owned(),
                    key_range: fresh(),
                    value: TreeValue {
                        range: fresh(),
                        kind: kind.clone(),
                    },
                });
            }
        }
    }
}

/// Drops the later of two entries of one table with one key, which no tree holds.
fn dedupe(tree: &mut Tree) {
    fn walk_table(table: &mut TreeTable) {
        let mut seen: Vec<String> = Vec::new();
        table.entries.retain(|entry| {
            let first = !seen.contains(&entry.key);
            seen.push(entry.key.clone());
            first
        });
        for entry in &mut table.entries {
            walk_value(&mut entry.value);
        }
    }
    fn walk_value(value: &mut TreeValue) {
        match &mut value.kind {
            TreeKind::Table(table) => walk_table(table),
            TreeKind::Array(items) => {
                for item in items {
                    walk_value(item);
                }
            }
            _ => {}
        }
    }
    walk_table(&mut tree.root);
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn every_edit_of_the_std_tree_keeps_the_properties(edits in proptest::collection::vec(edit(), 1..5)) {
        let mut tree = tree_supply_v1();
        for edit in &edits {
            apply(&mut tree, edit);
        }
        check(&tree);
    }
}

#[test]
fn the_std_tree_keeps_the_properties() {
    let decoded = check(&tree_supply_v1());
    assert!(decoded.value.is_some());
}

/// Each place of the std tree removed alone.
#[test]
fn removing_any_one_place_keeps_the_properties() {
    let base = tree_supply_v1();
    for path in places(&base) {
        let mut tree = base.clone();
        remove_at(&mut tree, &path);
        check(&tree);
    }
}

/// Each scalar of the std file takes one TOML kind, so an integer in its place is one
/// finding on that value and nothing else: `value-type`, or `not-supported-yet` for
/// `per_channel` (section 4.2). No finding trails from it.
#[test]
fn an_integer_in_place_of_any_scalar_is_one_finding_on_it() {
    let base = tree_supply_v1();
    let mut scalars = 0;
    for path in places(&base) {
        let mut tree = base.clone();
        let (value, key) = value_at(&mut tree, &path);
        if matches!(value.kind, TreeKind::Table(_) | TreeKind::Array(_)) {
            continue;
        }
        let per_channel = key.is_some_and(|key| key == "per_channel");
        let range = value.range;
        value.kind = TreeKind::Integer(7);
        scalars += 1;
        let decoded = check(&tree);
        let kinds: Vec<(&str, ByteRange)> = decoded
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.kind.0, diagnostic.range))
            .collect();
        let expected = if per_channel {
            "not-supported-yet"
        } else {
            "value-type"
        };
        assert_eq!(kinds, [(expected, range)], "{path:?}");
    }
    // Counted in the file: 52 strings and one boolean.
    assert_eq!(scalars, 53);
}

/// Each table of the std file replaced by a string is one finding on it.
#[test]
fn a_string_in_place_of_any_table_is_value_type_on_it() {
    let base = tree_supply_v1();
    for path in places(&base) {
        let mut tree = base.clone();
        let (value, _) = value_at(&mut tree, &path);
        if !matches!(value.kind, TreeKind::Table(_)) {
            continue;
        }
        let range = value.range;
        value.kind = TreeKind::Text("x".to_owned());
        let decoded = check(&tree);
        assert!(
            decoded
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.kind.0 == "value-type" && diagnostic.range == range),
            "{path:?}: {:?}",
            decoded.diagnostics
        );
    }
}

/// Every word and form of `TEXTS` in place of every string of the std file, one at a time.
/// Many of these are types again (`1 s` for `100 ms`, `observe` for `energize`), so the
/// invariants of a decoded type are looked at on many types, not only on the std one.
#[test]
fn any_word_in_place_of_any_string_keeps_the_properties() {
    let base = tree_supply_v1();
    let mut types = 0;
    let mut refused = 0;
    for path in places(&base) {
        for written in TEXTS {
            let mut tree = base.clone();
            let (value, _) = value_at(&mut tree, &path);
            if !matches!(value.kind, TreeKind::Text(_)) {
                continue;
            }
            value.kind = TreeKind::Text(written.to_owned());
            match check(&tree).value {
                Some(_) => types += 1,
                None => refused += 1,
            }
        }
    }
    assert!(types >= 100, "{types} types");
    assert!(refused >= 100, "{refused} refused");
}
