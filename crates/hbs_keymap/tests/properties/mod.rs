//! Properties over drawn inputs (`hbs_keymap.md` 14, KEY-N1 items 3 and 5; ACC-7.18): for any
//! list of rows, of any kind, key, action and context, the locked bindings stand last and alone
//! on their key, every row that touches the locked key is refused, and what the table holds
//! keeps the rules of 8; for any tree and any text, decoding and the table do not panic.
//!
//! The inputs come from a seeded generator (`support::Rng`): each run draws the same inputs,
//! and a failure names its seed and round. (`proptest` is no dependency of this crate.)

use hbs_keymap::{
    ActionId, Binding, BindingSource, COMPONENT_KEYS, Candidate, Catalog, ConflictKind,
    EffectiveTable, KEY_NAMES, KeyContext, KeyPolicy, KeySequence, LOCKED_ACTION, LOCKED_CONTEXTS,
    LOCKED_KEYS, RawField, Row, RowKind, RowOutcome, RowReason, SYSTEM_KEYS, UnknownEntry,
    UserKeymap, check_candidate, decode_keymap, effective,
};
use hbs_schema::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

use crate::support::{Rng, default, hand_catalog, hand_lines, keys, other_field, text_field};

/// Key texts a row may hold: the locked key in its forms and places, keys each rule refuses,
/// keys the rules take, and broken texts.
const KEY_TEXTS: [&str; 30] = [
    "ctrl-shift-f12",
    "Shift-CTRL-F12",
    "shift-ctrl-f12",
    "ctrl-shift-f12 ctrl-a",
    "ctrl-k ctrl-shift-f12",
    "ctrl-shift-f12 ctrl-shift-f12",
    "ctrl-shift-alt-f12",
    "ctrl-f12",
    "ctrl-k",
    "ctrl-k ctrl-s",
    "ctrl-k ctrl-c",
    "ctrl-k s",
    "f1",
    "f3",
    "ctrl-=",
    "ctrl-/",
    "ctrl-s",
    "ctrl-shift-m",
    "escape",
    "enter",
    "a",
    "shift-a",
    "alt-f4",
    "ctrl-alt-p",
    "f8",
    "shift-f7",
    "win-a",
    "",
    "ctrl-k ctrl-r ctrl-s",
    "ctrl-A",
];

const CONTEXT_TEXTS: [&str; 7] = [
    "Shell",
    "Settings",
    "Editor",
    "FindBar",
    "FindQuery",
    "Review",
    "Nowhere",
];

/// A drawn key text: one of the list, or a drawn keystroke or two in canonical spelling.
fn key_text(rng: &mut Rng) -> String {
    if rng.chance(60) {
        return (*rng.pick(&KEY_TEXTS)).to_owned();
    }
    let count = 1 + rng.below(2);
    let strokes: Vec<String> = (0..count)
        .map(|_| {
            let mut words = Vec::new();
            for modifier in ["ctrl", "shift", "alt"] {
                if rng.chance(40) {
                    words.push(modifier.to_owned());
                }
            }
            words.push((*rng.pick(&KEY_NAMES)).to_owned());
            words.join("-")
        })
        .collect();
    strokes.join(" ")
}

/// A drawn field: absent, a string, or a value of another kind.
fn field(rng: &mut Rng, text: String) -> Option<RawField> {
    match rng.below(20) {
        0 => None,
        1 => Some(other_field("5")),
        _ => Some(text_field(&text)),
    }
}

/// A drawn row over the actions of `catalog`.
fn drawn_row(rng: &mut Rng, catalog: &Catalog) -> Row {
    let kind = if rng.chance(70) {
        RowKind::Bind
    } else {
        RowKind::Unbind
    };
    let mut actions: Vec<String> = catalog
        .actions()
        .iter()
        .map(|a| a.id.as_str().to_owned())
        .collect();
    actions.push("shell.no_such".to_owned());
    actions.push(LOCKED_ACTION.to_owned());
    let key = key_text(rng);
    let action = rng.pick(&actions).clone();
    let context = rng
        .chance(50)
        .then(|| (*rng.pick(&CONTEXT_TEXTS)).to_owned());
    let key = field(rng, key);
    let action = field(rng, action);
    let context = context.and_then(|context| field(rng, context));
    let unknown = if rng.chance(5) {
        vec![UnknownEntry {
            key: "when".into(),
            raw: "\"editor\"".into(),
            range: ByteRange { start: 0, end: 0 },
        }]
    } else {
        Vec::new()
    };
    Row {
        kind,
        index: 0,
        range: ByteRange { start: 0, end: 0 },
        key,
        action,
        context,
        unknown,
    }
}

fn drawn_layer(rng: &mut Rng, catalog: &Catalog) -> UserKeymap {
    let count = rng.below(40);
    let mut binds = 0;
    let mut unbinds = 0;
    let rows = (0..count)
        .map(|_| {
            let mut row = drawn_row(rng, catalog);
            let counter = match row.kind {
                RowKind::Bind => &mut binds,
                RowKind::Unbind => &mut unbinds,
            };
            row.index = *counter;
            *counter += 1;
            row
        })
        .collect();
    UserKeymap {
        rows,
        unknown: Vec::new(),
    }
}

/// The locked bindings stand last, alone on their key, and every row whose key uses it is
/// refused, with `locked-key` when its action and context are known.
fn check_locked(table: &EffectiveTable, user: &UserKeymap, catalog: &Catalog, round: usize) {
    let locked = keys(LOCKED_KEYS);
    let stroke = locked.strokes()[0];
    let bindings = table.bindings();
    let tail = &bindings[bindings.len() - LOCKED_CONTEXTS.len()..];
    for (binding, context) in tail.iter().zip(LOCKED_CONTEXTS) {
        assert_eq!(binding.keys, locked, "round {round}");
        assert_eq!(binding.action.as_str(), LOCKED_ACTION, "round {round}");
        assert_eq!(binding.context, context, "round {round}");
        assert_eq!(binding.source, BindingSource::Locked, "round {round}");
    }
    for binding in &bindings[..bindings.len() - LOCKED_CONTEXTS.len()] {
        assert!(
            !binding.keys.strokes().contains(&stroke),
            "round {round}: {binding:?}"
        );
        assert_ne!(binding.source, BindingSource::Locked, "round {round}");
    }
    for (row, outcome) in user.rows.iter().zip(table.rows()) {
        let Some(text) = row.key.as_ref().and_then(|key| key.text.as_deref()) else {
            continue;
        };
        let Ok(read) = KeySequence::parse(text) else {
            continue;
        };
        if !read.strokes().contains(&stroke) {
            continue;
        }
        let RowOutcome::NotApplied { reason, .. } = outcome else {
            panic!("round {round}: {row:?} touches the locked key and is {outcome:?}");
        };
        let known = row.unknown.is_empty()
            && row
                .action
                .as_ref()
                .and_then(|a| a.text.as_deref())
                .and_then(|a| catalog.action(a))
                .is_some_and(|decl| match &row.context {
                    None => true,
                    Some(field) => field
                        .text
                        .as_deref()
                        .and_then(KeyContext::from_name)
                        .is_some_and(|context| decl.contexts.contains(&context)),
                });
        if known {
            assert_eq!(*reason, RowReason::LockedKey, "round {round}: {row:?}");
        }
    }
}

/// What the table holds keeps the rules of 8 and 10: user bindings only for actions that may
/// have keys, with a first key that holds ctrl or alt or is a function key and no system or
/// component key at any place; every conflict's two bindings are of its kind.
fn check_rules(table: &EffectiveTable, catalog: &Catalog, round: usize) {
    let bindings = table.bindings();
    for binding in bindings.iter().filter(|b| b.source == BindingSource::User) {
        let Some(decl) = catalog.action(binding.action.as_str()) else {
            panic!("round {round}: a user binding of an unknown action");
        };
        assert_ne!(decl.policy, KeyPolicy::NoKey, "round {round}");
        assert!(decl.contexts.contains(&binding.context), "round {round}");
        let first = binding.keys.strokes()[0];
        assert!(
            first.modifiers().ctrl || first.modifiers().alt || first.is_function_key(),
            "round {round}: {binding:?}"
        );
        for stroke in binding.keys.strokes() {
            let spelled = stroke.to_string();
            assert!(!SYSTEM_KEYS.contains(&spelled.as_str()), "round {round}");
            assert!(!COMPONENT_KEYS.contains(&spelled.as_str()), "round {round}");
        }
        assert!(
            !bindings
                .iter()
                .any(|fixed| fixed.source == BindingSource::Fixed
                    && fixed.keys == binding.keys
                    && fixed.context == binding.context),
            "round {round}: a user binding beats a fixed one: {binding:?}"
        );
    }
    for conflict in table.conflicts() {
        let first = &bindings[conflict.first];
        let second = &bindings[conflict.second];
        match conflict.kind {
            ConflictKind::Overridden | ConflictKind::SameKey => {
                assert_eq!((&first.keys, first.context), (&second.keys, second.context));
                assert!(
                    conflict.first > conflict.second,
                    "round {round}: the later runs"
                );
                assert_eq!(first.source, BindingSource::User, "round {round}");
                let user = second.source == BindingSource::User;
                assert_eq!(
                    user,
                    conflict.kind == ConflictKind::SameKey,
                    "round {round}"
                );
            }
            ConflictKind::Shadowed => {
                assert_eq!(first.keys, second.keys, "round {round}");
                assert!(
                    first.context.ancestors().contains(&second.context),
                    "round {round}"
                );
            }
            ConflictKind::Prefix => {
                assert!(second.keys.extends(&first.keys), "round {round}");
                assert!(
                    first.context == second.context
                        || first.context.ancestors().contains(&second.context)
                        || second.context.ancestors().contains(&first.context),
                    "round {round}"
                );
            }
        }
    }
}

/// Property (KEY-N1 item 3, ACC-7.18): over 1500 drawn lists of up to 40 rows (seed 3) on the
/// hand catalog, the locked bindings stand last and alone on their keystroke, every row that
/// uses it anywhere is refused (`locked-key` when the row's action and context are known), the
/// table keeps the rules of 8 and 10, every row has one outcome, and the same input gives the
/// same table. Catches a row that removes, moves, shares or extends the locked binding through
/// any context or kind, a rule that lets a refused key in, and a table that depends on more
/// than its input.
#[test]
fn the_locked_binding_survives_any_rows() {
    let catalog = hand_catalog();
    let mut rng = Rng::new(3);
    for round in 0..1500 {
        let user = drawn_layer(&mut rng, &catalog);
        let table = effective(&catalog, Some(&user));
        assert_eq!(table.rows().len(), user.rows.len(), "round {round}");
        check_locked(&table, &user, &catalog, round);
        check_rules(&table, &catalog, round);
        assert_eq!(effective(&catalog, Some(&user)), table, "round {round}");
    }
}

/// A drawn text with ASCII, multibyte characters and line endings.
fn drawn_source(rng: &mut Rng) -> String {
    let parts = [
        "version = 1\n",
        "[[bind]]\n",
        "key = \"ctrl-k\"\n",
        "é",
        "한",
        "\r\n",
        "x",
        "",
    ];
    (0..rng.below(12)).map(|_| *rng.pick(&parts)).collect()
}

/// A drawn range: inside the source, past its end, reversed, or at any byte.
fn drawn_range(rng: &mut Rng, length: usize) -> ByteRange {
    let limit = length + 4;
    let start = rng.below(limit);
    let end = if rng.chance(80) {
        start + rng.below(limit)
    } else {
        rng.below(limit)
    };
    ByteRange { start, end }
}

const TREE_KEYS: [&str; 10] = [
    "version", "bind", "unbind", "key", "action", "context", "theme", "Bind", "when", "",
];

fn drawn_value(rng: &mut Rng, length: usize, depth: usize) -> TreeValue {
    let range = drawn_range(rng, length);
    let kind = match rng.below(if depth > 2 { 4 } else { 7 }) {
        0 => TreeKind::Integer(if rng.chance(60) {
            1
        } else {
            rng.next() as i128 - 7
        }),
        1 => TreeKind::Text(key_text(rng)),
        2 => TreeKind::Bool(rng.chance(50)),
        3 => TreeKind::Other { raw: "1.0".into() },
        4 | 5 => {
            // An array, often of tables whose first range is the array's (rule 6).
            let count = rng.below(4);
            let items: Vec<TreeValue> = (0..count)
                .map(|_| drawn_table_value(rng, length, depth + 1))
                .collect();
            let range = match items.first() {
                Some(first) if rng.chance(70) => first.range,
                _ => range,
            };
            return TreeValue {
                range,
                kind: TreeKind::Array(items),
            };
        }
        _ => return drawn_table_value(rng, length, depth + 1),
    };
    TreeValue { range, kind }
}

fn drawn_table_value(rng: &mut Rng, length: usize, depth: usize) -> TreeValue {
    let range = drawn_range(rng, length);
    if rng.chance(10) && depth < 4 {
        return drawn_value(rng, length, depth + 1);
    }
    TreeValue {
        range,
        kind: TreeKind::Table(drawn_table(rng, length, depth, range)),
    }
}

fn drawn_table(rng: &mut Rng, length: usize, depth: usize, range: ByteRange) -> TreeTable {
    let count = rng.below(5);
    TreeTable {
        range,
        entries: (0..count)
            .map(|_| TreeEntry {
                key: (*rng.pick(&TREE_KEYS)).to_owned(),
                key_range: drawn_range(rng, length),
                value: drawn_value(rng, length, depth + 1),
            })
            .collect(),
    }
}

/// A drawn entry `bind` or `unbind` that holds rows: an array of tables with the range of the
/// first (rule 6), each table with fields drawn from the row's keys and one unknown key, of any
/// kind, a key sometimes twice.
fn drawn_rows(rng: &mut Rng, catalog: &Catalog, length: usize, kind: &str) -> TreeEntry {
    let fields = ["key", "action", "context", "when", "key"];
    let items: Vec<TreeValue> = (0..1 + rng.below(6))
        .map(|_| {
            let range = drawn_range(rng, length);
            let entries = (0..rng.below(5))
                .map(|_| {
                    let field = *rng.pick(&fields);
                    let kind = match (field, rng.below(6)) {
                        (_, 0) => TreeKind::Integer(7),
                        ("key", _) => TreeKind::Text(key_text(rng)),
                        ("action", _) => {
                            TreeKind::Text(rng.pick(catalog.actions()).id.as_str().to_owned())
                        }
                        _ => TreeKind::Text((*rng.pick(&CONTEXT_TEXTS)).to_owned()),
                    };
                    TreeEntry {
                        key: field.to_owned(),
                        key_range: drawn_range(rng, length),
                        value: TreeValue {
                            range: drawn_range(rng, length),
                            kind,
                        },
                    }
                })
                .collect();
            TreeValue {
                range,
                kind: TreeKind::Table(TreeTable { range, entries }),
            }
        })
        .collect();
    TreeEntry {
        key: kind.to_owned(),
        key_range: drawn_range(rng, length),
        value: TreeValue {
            range: items[0].range,
            kind: TreeKind::Array(items),
        },
    }
}

/// Property (KEY-N1 item 5): over 6000 drawn trees (seed 4) of any shape (keys twice, values of
/// any kind, arrays with and without headers, ranges outside the text, reversed or inside a
/// character) and drawn texts, `decode_keymap` does not panic, and when it gives rows the
/// table over them does not panic, has one outcome per row, and each raw value is the text at
/// its range or, for a range the text does not hold, empty. Catches a slice of the text at a
/// range the text does not hold, an index into an empty array, and a decoder that assumes the
/// shape of a valid file. (The same from bytes through `parse_toml` belongs to `hbs_files`.)
#[test]
fn any_tree_decodes_without_panic() {
    let catalog = hand_catalog();
    let mut rng = Rng::new(4);
    let mut decoded = 0;
    let mut with_rows = 0;
    for round in 0..6000 {
        let source = drawn_source(&mut rng);
        let length = source.len();
        let range = drawn_range(&mut rng, length);
        let mut root = drawn_table(&mut rng, length, 0, range);
        if rng.chance(60) {
            root.entries.insert(
                0,
                TreeEntry {
                    key: "version".into(),
                    key_range: drawn_range(&mut rng, length),
                    value: TreeValue {
                        range: drawn_range(&mut rng, length),
                        kind: TreeKind::Integer(1),
                    },
                },
            );
        }
        for (kind, percent) in [("bind", 50), ("unbind", 30)] {
            if rng.chance(percent) {
                let rows = drawn_rows(&mut rng, &catalog, length, kind);
                let at = rng.below(root.entries.len() + 1);
                root.entries.insert(at, rows);
            }
        }
        let tree = Tree { root };
        if let Ok(user) = decode_keymap(&tree, &source) {
            decoded += 1;
            if !user.rows.is_empty() {
                with_rows += 1;
            }
            let table = effective(&catalog, Some(&user));
            assert_eq!(table.rows().len(), user.rows.len(), "round {round}");
            for row in &user.rows {
                for raw in [&row.key, &row.action, &row.context].into_iter().flatten() {
                    let at = raw.range;
                    assert_eq!(
                        source.get(at.start..at.end).unwrap_or(""),
                        raw.raw,
                        "round {round}"
                    );
                }
            }
        }
    }
    assert!(decoded > 500, "the drawn trees decode: {decoded}");
    assert!(
        with_rows > 300,
        "the drawn trees reach the rows: {with_rows}"
    );
}

/// The hand catalog with a fixed default whose keys are no component key (`ctrl-alt-q` for
/// `shell.problems.show` in `Shell`) and one in `FindBar` (`ctrl-alt-f` for `editor.find.next`):
/// review KEY-N1 F2 (judgment J144).
fn wider_catalog() -> Catalog {
    let mut lines = hand_lines();
    lines.defaults.push(default(
        "ctrl-alt-q",
        "shell.problems.show",
        KeyContext::Shell,
        true,
    ));
    lines.defaults.push(default(
        "ctrl-alt-f",
        "editor.find.next",
        KeyContext::FindBar,
        true,
    ));
    match Catalog::new(lines.actions, lines.defaults) {
        Ok(catalog) => catalog,
        Err(error) => panic!("the wider catalog is a catalog: {error:?}"),
    }
}

/// Property (review KEY-N1 F2, judgment J144): over 1500 drawn lists (seed 5) on a catalog with
/// fixed defaults that are no component keys, one of them in `FindBar`, and rows whose context
/// may be `FindBar`, the locked binding stands alone and last and the table keeps the rules: no
/// user binding beats a fixed one in any context. Catches a fixed binding judged by its keys'
/// shape alone (only `escape` was fixed before) and a `FindBar` row that slips past the rules.
#[test]
fn the_rules_hold_with_fixed_keys_that_are_no_component_keys() {
    let catalog = wider_catalog();
    let mut rng = Rng::new(5);
    for round in 0..1500 {
        let user = drawn_layer(&mut rng, &catalog);
        let table = effective(&catalog, Some(&user));
        check_locked(&table, &user, &catalog, round);
        check_rules(&table, &catalog, round);
    }
}

/// A binding as `(keys, action, context, source)`.
fn named(binding: &Binding) -> (String, String, &'static str, &'static str) {
    (
        binding.keys.canonical(),
        binding.action.as_str().to_owned(),
        binding.context.name(),
        binding.source.as_str(),
    )
}

/// Property (review KEY-N1 F1, judgment J144): over 3000 drawn candidates (seed 6) on drawn
/// tables of the wider catalog, `check_candidate` answers what a `bind` row of the same keys,
/// action and context added last to the file gives: refused with the row's reason, or accepted
/// with the same conflicts between the row's bindings and the others (each as its two bindings
/// and its kind). Catches a recording check that differs from the file's judgment (a key the
/// editor would accept that the file then refuses, or the other way) and conflicts listed for
/// another table.
#[test]
fn a_candidate_is_judged_as_a_bind_row() {
    let catalog = wider_catalog();
    let mut rng = Rng::new(6);
    let mut accepted = 0;
    let mut refused = 0;
    for round in 0..3000 {
        let base = drawn_layer(&mut rng, &catalog);
        let table = effective(&catalog, Some(&base));
        let text = key_text(&mut rng);
        let Ok(keys) = KeySequence::parse(&text) else {
            continue;
        };
        let mut actions: Vec<String> = catalog
            .actions()
            .iter()
            .map(|a| a.id.as_str().to_owned())
            .collect();
        actions.push("shell.no_such".to_owned());
        let action = rng.pick(&actions).clone();
        let context = rng.chance(50).then(|| *rng.pick(&KeyContext::ALL));
        let Some(id) = ActionId::new(&action) else {
            continue;
        };
        let candidate = check_candidate(&catalog, &table, &keys, &id, context);
        let mut user = base.clone();
        let index = user.rows.iter().filter(|r| r.kind == RowKind::Bind).count();
        user.rows.push(Row {
            kind: RowKind::Bind,
            index,
            range: ByteRange { start: 0, end: 0 },
            key: Some(text_field(&text)),
            action: Some(text_field(&action)),
            context: context.map(|c| text_field(c.name())),
            unknown: Vec::new(),
        });
        let with_row = effective(&catalog, Some(&user));
        let Some(outcome) = with_row.rows().last() else {
            panic!("round {round}: no outcome of the row");
        };
        match (&candidate, outcome) {
            (Candidate::Refused(reason), RowOutcome::NotApplied { reason: row, .. }) => {
                assert_eq!(reason, row, "round {round}: {text} {action} {context:?}");
                refused += 1;
            }
            (Candidate::Accepted(conflicts), RowOutcome::Applied(_)) => {
                accepted += 1;
                let base_len = table.bindings().len() - LOCKED_CONTEXTS.len();
                let added = with_row.bindings().len() - table.bindings().len();
                let is_new = |at: usize| at >= base_len && at < base_len + added;
                let mut from_row: Vec<_> = with_row
                    .conflicts()
                    .iter()
                    .filter(|c| is_new(c.first) != is_new(c.second))
                    .map(|c| {
                        let mut pair = [
                            named(&with_row.bindings()[c.first]),
                            named(&with_row.bindings()[c.second]),
                        ];
                        pair.sort();
                        (c.kind.as_str(), pair)
                    })
                    .collect();
                let extended: Vec<Binding> = table
                    .bindings()
                    .iter()
                    .cloned()
                    .chain(
                        with_row.bindings()[base_len..base_len + added]
                            .iter()
                            .cloned(),
                    )
                    .collect();
                let mut from_candidate: Vec<_> = conflicts
                    .iter()
                    .map(|c| {
                        let mut pair = [named(&extended[c.first]), named(&extended[c.second])];
                        pair.sort();
                        (c.kind.as_str(), pair)
                    })
                    .collect();
                from_row.sort();
                from_candidate.sort();
                assert_eq!(
                    from_candidate, from_row,
                    "round {round}: {text} {action} {context:?}"
                );
            }
            (candidate, outcome) => {
                panic!("round {round}: {text} {action} {context:?}: {candidate:?} but {outcome:?}")
            }
        }
    }
    assert!(
        accepted > 200,
        "the drawn candidates are accepted too: {accepted}"
    );
    assert!(
        refused > 200,
        "the drawn candidates are refused too: {refused}"
    );
}
