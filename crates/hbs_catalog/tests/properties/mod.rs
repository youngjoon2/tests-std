//! Properties of `decode_type` on trees near the std files: random edits of the tree of the
//! stage-1 file, of the six stage-2 std files, of the shipped supply and of the hand type file of
//! the stage-3 declarations (`rig.bus@1`, package P3-N1; proptest, `failure_persistence: None`),
//! and every single change of one kind, one at a time.
//!
//! On every tree (section 9): no panic; a type exactly when there is no finding; every
//! finding an error without data, of a kind of sections 5.2 and 16.11 with its layer, on a
//! range of the tree; the findings in the order of section 5.4; the same result twice; and a
//! type that keeps the invariants of sections 3 and 16.1.

use hbs_catalog::fixtures::{TEXT_PRODUCT_SUPPLY, TEXT_RIG_BUS, tree_supply_v1};
use hbs_catalog::{
    DeviceType, EffectDecl, Param, Protects, ReadingClass, SafeDecl, SafeState, TwinExpr,
    decode_type,
};
use hbs_schema::{
    Decoded, DiagnosticData, Name, Severity, Tree, TreeEntry, TreeKind, TreeTable, TreeValue,
    UnitTable, ValueType,
};
use hbs_script::Operand;
use hbs_text::ByteRange;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::kind::NAMES;
use crate::std_decode::std_files;
use crate::support::tree_of;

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

/// Contract change P3-C1 (`hbs_catalog.md`, "P3-C1"): the invariants of a type's stage-3
/// declarations. A session's effect is no `de_energize`, its `max_live` 1 to 16, its `update` its
/// parameters, its poll period there exactly with fields, its stopping verb there exactly for a
/// device-resident session and a `de_energize` verb of its group without parameters; an aggregate's
/// `of` an event reading that is not derived, its `over` a duration parameter and its filters of
/// the types of the event's fields; a primitive `min` or `max` of an integer or a quantity; the
/// ticks of a twin session in an integer field; a table of a
/// session's parameter of the type `path`; an artifact's size 1 to 1 GiB; a stream's rate above
/// zero.
fn resource_invariants(value: &DeviceType) {
    use hbs_catalog::session::{
        MAX_ARTIFACT_BYTES, MAX_LIVE_SESSIONS, Resides, TwinAggregate, TwinSessionValue,
    };
    let declared = &value.resources;
    for session in &declared.sessions {
        assert_ne!(session.effect, hbs_schema::EffectClass::DeEnergize);
        assert!((1..=MAX_LIVE_SESSIONS).contains(&session.max_live));
        for update in &session.update {
            assert!(session.params.iter().any(|param| param.name == *update));
        }
        assert_eq!(session.poll_period.is_some(), !session.fields.is_empty());
        assert_eq!(
            session.stopped_by.is_some(),
            session.resides == Resides::Device
        );
        if let Some(stop) = &session.stopped_by {
            let verb = value
                .verb(stop)
                .unwrap_or_else(|| panic!("{} stops with no verb", session.name.as_str()));
            assert_eq!(verb.group, session.group);
            assert!(verb.params.is_empty());
            let de_energize = hbs_schema::EffectClass::DeEnergize;
            assert!(match verb.effect {
                EffectDecl::Always(class) => class == de_energize,
                EffectDecl::BySafeSide {
                    toward_safe,
                    otherwise,
                } => toward_safe == de_energize && otherwise == de_energize,
            });
        }
        for table in &session.tables {
            let param = session
                .params
                .iter()
                .find(|param| param.name == table.param)
                .unwrap_or_else(|| panic!("a table of no parameter"));
            assert_eq!(param.value_type, ValueType::Path);
            assert!(!table.columns.is_empty() && table.columns.len() <= 16);
        }
        for artifact in &session.artifacts {
            assert!((1..=MAX_ARTIFACT_BYTES).contains(&artifact.max_bytes));
        }
    }
    for (reading, aggregate) in &declared.aggregates {
        let level = value
            .reading(reading)
            .unwrap_or_else(|| panic!("an aggregate of no reading"));
        assert_eq!(level.class, ReadingClass::Level);
        let of = value
            .reading(&aggregate.of)
            .unwrap_or_else(|| panic!("an aggregate of no event"));
        assert!(of.class == ReadingClass::Event && of.derived.is_none());
        let over = level
            .params
            .iter()
            .find(|param| param.name == aggregate.over)
            .unwrap_or_else(|| panic!("an aggregate over no parameter"));
        assert_eq!(
            over.value_type,
            ValueType::Quantity(hbs_schema::Dimension::Duration)
        );
        for param in &level.params {
            if let Some(field) = &param.filter {
                let field = of
                    .fields
                    .iter()
                    .find(|known| known.name == *field)
                    .unwrap_or_else(|| panic!("a filter of no field"));
                assert!(
                    param.value_type == field.value_type
                        || matches!(
                            (&param.value_type, &field.value_type),
                            (ValueType::Enum(_), ValueType::Enum(_))
                        )
                );
            }
        }
    }
    for (reading, primitives) in &declared.twin_aggregates {
        for (field, primitive) in primitives {
            if let TwinAggregate::Min { .. } | TwinAggregate::Max { .. } = primitive {
                let given = value
                    .reading(reading)
                    .and_then(|level| level.fields.iter().find(|known| known.name == *field))
                    .unwrap_or_else(|| panic!("a primitive of no field"));
                assert!(matches!(
                    given.value_type,
                    ValueType::Int | ValueType::Quantity(_)
                ));
            }
        }
    }
    for twin in &declared.twin_sessions {
        for (field, given) in &twin.fields {
            if *given == TwinSessionValue::Ticks {
                let field = value
                    .session(&twin.session)
                    .and_then(|of| of.fields.iter().find(|known| known.field.name == *field))
                    .unwrap_or_else(|| panic!("ticks of no field"));
                assert_eq!(field.field.value_type, ValueType::Int);
            }
        }
    }
    for (_, rate) in &declared.max_rates {
        assert!(rate.value.mantissa() > 0);
    }
    for (_, artifacts) in &declared.verb_artifacts {
        for artifact in artifacts {
            assert!((1..=MAX_ARTIFACT_BYTES).contains(&artifact.max_bytes));
        }
    }
}

/// Sections 3 and 16.1: the invariants of a decoded type.
fn invariants(value: &DeviceType) {
    let mut members: Vec<&str> = value.verbs.iter().map(|verb| verb.name.as_str()).collect();
    members.extend(value.readings.iter().map(|reading| reading.name.as_str()));
    members.extend(value.streams.iter().map(|stream| stream.name.as_str()));
    // Contract change P3-C1: sessions share the name space.
    members.extend(
        value
            .resources
            .sessions
            .iter()
            .map(|session| session.name.as_str()),
    );
    for (index, member) in members.iter().enumerate() {
        assert!(!members[index + 1..].contains(member), "{member} twice");
    }
    let in_groups = |group: &Option<Name>| {
        group
            .as_ref()
            .is_none_or(|group| value.groups.contains(group))
    };
    let level = |name: &Name| {
        value
            .reading(name)
            .is_some_and(|reading| reading.class == ReadingClass::Level)
    };
    let event = |name: &Name| {
        value
            .reading(name)
            .is_some_and(|reading| reading.class == ReadingClass::Event)
    };
    let single_level = |state: &SafeState| match &state.confirm.left {
        Operand::Bare(left) => value.reading(&left.value).is_some_and(|reading| {
            reading.class == ReadingClass::Level
                && reading.fields.len() == 1
                && reading.fields[0].name == reading.name
        }),
        _ => false,
    };
    match &value.safe {
        SafeDecl::Fixed(state) => {
            assert!(value.verb(&state.verb).is_some());
            assert!(single_level(state));
        }
        SafeDecl::ByRole { positions, default } => {
            let words: Vec<&str> = positions.iter().map(|p| p.word.as_str()).collect();
            for (index, word) in words.iter().enumerate() {
                assert!(!words[index + 1..].contains(word), "{word} twice");
            }
            if let Some(default) = default {
                assert!(words.contains(&default.as_str()));
            }
            for state in positions.iter().filter_map(|p| p.reach.as_ref()) {
                assert!(value.verb(&state.verb).is_some());
                assert!(single_level(state));
            }
        }
        SafeDecl::None => {}
    }
    let check_params = |params: &[Param]| {
        assert!(params.iter().filter(|param| param.primary).count() <= 1);
        for param in params {
            assert_eq!(
                param.required,
                param.default.is_none() && param.filter.is_none()
            );
            if let Some(limit) = &param.limit {
                assert!(value.limit_kinds.contains(limit));
            }
        }
    };
    for verb in &value.verbs {
        assert!(in_groups(&verb.group));
        if matches!(verb.effect, EffectDecl::BySafeSide { .. }) {
            assert!(!matches!(value.safe, SafeDecl::None));
        }
        check_params(&verb.params);
        for fresh in &verb.requires_fresh {
            assert!(level(fresh), "{} is no level", fresh.as_str());
        }
        if let Some(confirmed_by) = &verb.confirmed_by {
            assert!(level(confirmed_by));
        }
    }
    for reading in &value.readings {
        assert!(in_groups(&reading.group));
        check_params(&reading.params);
        match reading.class {
            ReadingClass::Level => {
                assert!(reading.poll_period.is_some_and(|period| period.0 > 0));
                assert!(reading.derived.is_none());
                assert!(reading.default_field.is_none());
            }
            ReadingClass::Event => assert_eq!(reading.poll_period, None),
        }
        match &reading.derived {
            Some(derived) => {
                assert!(reading.fields.is_empty());
                assert!(event(&derived.from));
            }
            None => assert!(!reading.fields.is_empty()),
        }
        match &reading.default_field {
            Some(field) => {
                assert!(reading.fields.len() > 1);
                assert!(reading.fields.iter().any(|f| f.name == *field));
            }
            None => {
                assert!(reading.class == ReadingClass::Level || reading.fields.len() <= 1)
            }
        }
        for field in &reading.fields {
            match (&field.unit, &field.value_type) {
                (Some(unit), ValueType::Quantity(dimension)) => {
                    assert_eq!(unit.dimension, *dimension)
                }
                (Some(_), other) => panic!("a unit on {other:?}"),
                (None, ValueType::Enum(words)) => {
                    assert!(!words.is_empty());
                    assert!(field.not_known.iter().all(|word| words.contains(word)));
                }
                (None, ValueType::Quantity(_)) => panic!("a quantity without its unit"),
                (None, _) => assert!(field.not_known.is_empty()),
            }
            if let Some(limit) = &field.limit {
                assert!(value.limit_kinds.contains(limit));
            }
        }
    }
    for stream in &value.streams {
        assert!(in_groups(&stream.group));
        if let Some(records) = &stream.records {
            assert!(event(records));
        }
    }
    // Judgment D-26: a declaration is of a group of the type, once; an `armed` names a level,
    // its field, and a word of the field's enumeration that does not mean "not known".
    for (index, protection) in value.protections.iter().enumerate() {
        assert!(value.groups.contains(&protection.group));
        assert!(
            value.protections[index + 1..]
                .iter()
                .all(|later| later.group != protection.group)
        );
        if let Protects::Watchdog { armed: Some(armed) } = &protection.protects {
            assert!(
                level(&armed.reading),
                "{} is no level",
                armed.reading.as_str()
            );
            let field = value
                .reading(&armed.reading)
                .and_then(|reading| reading.fields.iter().find(|f| f.name == armed.field));
            let Some(field) = field else {
                panic!(
                    "{} is no field of {}",
                    armed.field.as_str(),
                    armed.reading.as_str()
                );
            };
            let ValueType::Enum(words) = &field.value_type else {
                panic!("{} declares no words", armed.field.as_str());
            };
            assert!(words.contains(&armed.word));
            assert!(!field.not_known.contains(&armed.word));
        }
    }
    let Some(twin) = &value.twin else {
        return;
    };
    let mut vars: Vec<&str> = twin.state.iter().map(|var| var.name.as_str()).collect();
    vars.extend(twin.inputs.iter().map(|var| var.name.as_str()));
    let state: Vec<&str> = twin.state.iter().map(|var| var.name.as_str()).collect();
    for (index, var) in vars.iter().enumerate() {
        assert!(!vars[index + 1..].contains(var), "{var} twice");
    }
    assert!(twin.groups.iter().all(|group| value.groups.contains(group)));
    assert!(
        twin.streams
            .iter()
            .all(|stream| value.stream(stream).is_some())
    );
    assert!(
        twin.rating
            .iter()
            .all(|rating| value.limit_kinds.contains(&rating.kind))
    );
    let tables: Vec<&str> = twin
        .tables
        .iter()
        .map(|table| table.name.as_str())
        .collect();
    let ok = |expr: &TwinExpr, params: &[&str]| expr_ok(expr, params, &vars, &tables);
    for twin_verb in &twin.verbs {
        let Some(verb) = value.verb(&twin_verb.verb) else {
            panic!("the twin verb {} is no verb", twin_verb.verb.as_str());
        };
        let params: Vec<&str> = verb.params.iter().map(|p| p.name.as_str()).collect();
        for (target, expr) in &twin_verb.set {
            assert!(state.contains(&target.as_str()));
            assert!(ok(expr, &params));
        }
        for put in &twin_verb.put {
            assert!(tables.contains(&put.table.as_str()));
        }
        for emit in &twin_verb.emit {
            assert!(event(&emit.reading));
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
        let params: Vec<&str> = reading.params.iter().map(|p| p.name.as_str()).collect();
        for (field, expr) in &twin_reading.values {
            assert!(reading.fields.iter().any(|f| f.name == *field));
            assert!(ok(expr, &params));
        }
        // Further cases (package FX-TWIN, 16.6.1): only beside a `when`, each with a condition
        // or more on the twin's variables and a value of the parameters' expressions or none.
        assert!(twin_reading.cases.is_empty() || !twin_reading.when.is_empty());
        for case in &twin_reading.cases {
            assert!(!case.when.is_empty());
            for condition in &case.when {
                assert!(
                    matches!(&condition.left, Operand::Bare(left) if vars.contains(&left.value.as_str()))
                );
            }
            if let Some(expr) = &case.value {
                assert!(ok(expr, &params));
            }
        }
    }
    for rule in &twin.rules {
        assert!(!rule.when.is_empty());
        for (target, expr) in &rule.set {
            assert!(state.contains(&target.as_str()));
            assert!(ok(expr, &[]));
        }
    }
    resource_invariants(value);
}

/// Whether a twin expression names only what its place declares.
fn expr_ok(expr: &TwinExpr, params: &[&str], vars: &[&str], tables: &[&str]) -> bool {
    match expr {
        TwinExpr::Param(param) => params.contains(&param.as_str()),
        TwinExpr::Var(var) => vars.contains(&var.as_str()),
        TwinExpr::Lookup { table, key } => {
            tables.contains(&table.as_str()) && expr_ok(key, params, vars, tables)
        }
        TwinExpr::Masked { value, mask } => {
            expr_ok(value, params, vars, tables) && expr_ok(mask, params, vars, tables)
        }
        _ => true,
    }
}

/// Texts of the type file's words and forms, right and wrong.
const TEXTS: [&str; 62] = [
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
    "none",
    "0x10",
    "true",
    "(low|high)",
    "memory[{addr}] & {mask}",
    "state & 0x0F",
    "current > $ocp",
    "number",
    "blocks",
    "device_timed",
    "1 ms .. 2 s",
    "2 s .. 1 ms",
    "address",
    "bytes",
    "unit",
    "ocp",
    "reason",
    "line",
];

/// Keys of every table of the type file, and some that no table takes.
const KEYS: [&str; 63] = [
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
    "case",
    "confirm",
    "voltage",
    "current",
    "output",
    "on",
    "off",
    "2nd",
    "a-b",
    "title",
    "help",
    "stream",
    "pair",
    "timing",
    "timed_by",
    "typical",
    "default",
    "primary",
    "range",
    "filter",
    "not_known",
    "default_field",
    "from",
    "extract",
    "position",
    "records",
    "output",
    "table",
    "groups",
    "streams",
    "rating",
    "rule",
    "put",
    "emit",
    "later",
    "after",
    "max",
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

/// The trees of the stage-1 file, of the six stage-2 std files (`hbs_catalog.md` 20: the
/// properties hold on the trees of the std files too), and of the supply type file this build
/// ships, whose two groups declare what they protect (judgment D-26).
fn trees() -> Vec<Tree> {
    let mut trees = vec![tree_supply_v1()];
    trees.extend(
        std_files()
            .iter()
            .map(|(label, text, _)| tree_of(label, text)),
    );
    trees.push(tree_of("shipped supply", TEXT_PRODUCT_SUPPLY));
    // Contract change P3-C1 (package P3-N1): the hand type file of the stage-3 declarations.
    trees.push(tree_of("rig.bus", TEXT_RIG_BUS));
    trees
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

    #[test]
    fn every_edit_of_a_stage_2_std_tree_keeps_the_properties(
        which in 1usize..9,
        edits in proptest::collection::vec(edit(), 1..5),
    ) {
        let mut tree = trees().swap_remove(which);
        for edit in &edits {
            apply(&mut tree, edit);
        }
        check(&tree);
    }
}

/// Every stage-2 std tree, as it is, keeps the properties and is a type.
#[test]
fn the_stage_2_std_trees_keep_the_properties() {
    for tree in trees() {
        assert!(check(&tree).value.is_some());
    }
}

/// Each place of each stage-2 std tree removed alone, and each scalar of it replaced by an
/// integer, keeps the properties: no panic, a type exactly without a finding, the findings in
/// order on ranges of the tree, the same answer twice, the invariants of 16.1 on a type.
#[test]
fn removing_or_retyping_any_one_place_of_a_stage_2_std_tree_keeps_the_properties() {
    for base in trees().into_iter().skip(1) {
        for path in places(&base) {
            let mut tree = base.clone();
            remove_at(&mut tree, &path);
            check(&tree);
            let mut tree = base.clone();
            let (value, _) = value_at(&mut tree, &path);
            if !matches!(value.kind, TreeKind::Table(_) | TreeKind::Array(_)) {
                value.kind = TreeKind::Integer(7);
                check(&tree);
            }
        }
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

/// The keys from the root to the entry at `path`, while the path goes through entries.
fn keys_at(tree: &Tree, path: &[Step]) -> Vec<String> {
    let mut table = &tree.root;
    let mut keys = Vec::new();
    for step in path {
        let Step::Entry(index) = step else {
            break;
        };
        let entry = &table.entries[*index];
        keys.push(entry.key.clone());
        if let TreeKind::Table(inner) = &entry.value.kind {
            table = inner;
        }
    }
    keys
}

/// An integer in place of any scalar of the std file. A literal or an expression of the twin
/// takes a TOML integer as `Value::Int` (section 16.6, rule 1): a start value of `state` and
/// `input`, a `set`, `value`, `fields` and `otherwise`. Every other scalar takes one TOML kind,
/// and the integer is one finding on that value, `value-type`, `per_channel` included
/// (section 16.5, plan row 21 of 22). No finding trails from it.
#[test]
fn an_integer_in_place_of_any_scalar_is_one_finding_on_it_or_a_twin_literal() {
    let base = tree_supply_v1();
    let mut scalars = 0;
    let mut literals = 0;
    for path in places(&base) {
        let keys = keys_at(&base, &path);
        let mut tree = base.clone();
        let (value, _) = value_at(&mut tree, &path);
        if matches!(value.kind, TreeKind::Table(_) | TreeKind::Array(_)) {
            continue;
        }
        let range = value.range;
        value.kind = TreeKind::Integer(7);
        scalars += 1;
        let decoded = check(&tree);
        let kinds: Vec<(&str, ByteRange)> = decoded
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.kind.0, diagnostic.range))
            .collect();
        let in_twin = keys.first().is_some_and(|first| first == "twin");
        let key = keys.last().map(String::as_str);
        let parent = keys.len().checked_sub(2).map(|at| keys[at].as_str());
        let literal = in_twin
            && (matches!(key, Some("value" | "otherwise"))
                || matches!(parent, Some("state" | "input" | "set" | "fields")));
        if literal {
            literals += 1;
            assert_eq!(kinds, [], "{path:?}");
        } else {
            assert_eq!(kinds, [("value-type", range)], "{path:?}");
        }
    }
    // Counted in the file: 52 strings and one boolean; 15 of them are twin literals and
    // expressions (state 3, input 1, set 4, value 3, otherwise 2, fields 2).
    assert_eq!((scalars, literals), (53, 15));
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
