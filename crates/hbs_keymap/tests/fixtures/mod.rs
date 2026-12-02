//! The hand-written data of `fixtures/s12/keymap/` (`hbs_keymap.md` 13): the files are read,
//! the small catalog keeps the catalog's rules, and every expectation of `keymap.cases` is well
//! formed against the files and the catalog. The module `cases` runs the expectations
//! themselves against the code; these tests keep the hand-written data from drifting on its own.

use std::collections::{BTreeMap, BTreeSet};

use hbs_keymap::{
    ActionId, BindingSource, ConflictKind, KeyContext, KeyError, KeyPolicy, LOCKED_ACTION,
    LOCKED_CONTEXTS, LOCKED_KEYS, RowKind, RowReason,
};

pub(crate) const CATALOG: &str = include_str!("../../../../fixtures/s12/keymap/catalog.lines");
pub(crate) const CASES: &str = include_str!("../../../../fixtures/s12/keymap/keymap.cases");

/// Every key file of the folder with its text.
pub(crate) const FILES: [(&str, &str); 16] = [
    (
        "empty.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/empty.keymap.toml"),
    ),
    (
        "version-only.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/version-only.keymap.toml"),
    ),
    (
        "chord.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/chord.keymap.toml"),
    ),
    (
        "unbind.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/unbind.keymap.toml"),
    ),
    (
        "user-overlap.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/user-overlap.keymap.toml"),
    ),
    (
        "prefix.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/prefix.keymap.toml"),
    ),
    (
        "unknown-action.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/unknown-action.keymap.toml"),
    ),
    (
        "fields.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/fields.keymap.toml"),
    ),
    (
        "bad-key.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/bad-key.keymap.toml"),
    ),
    (
        "locked.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/locked.keymap.toml"),
    ),
    (
        "policy.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/policy.keymap.toml"),
    ),
    (
        "syntax.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/syntax.keymap.toml"),
    ),
    (
        "version2.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/version2.keymap.toml"),
    ),
    (
        "version-text.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/version-text.keymap.toml"),
    ),
    (
        "shape.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/shape.keymap.toml"),
    ),
    (
        "mixed.keymap.toml",
        include_str!("../../../../fixtures/s12/keymap/mixed.keymap.toml"),
    ),
];

/// The records of one hand file: the line number of each and its fields.
pub(crate) type Records<'a> = Vec<(usize, Vec<&'a str>)>;

/// The expectations of `keymap.cases`: each case's file and its expectation records.
type Cases<'a> = Vec<(&'a str, Records<'a>)>;

/// The records of a lines file: each line that is not the header, empty or a `#` comment,
/// split at `|`, with its line number.
pub(crate) fn records<'a>(text: &'a str, header: &str) -> Records<'a> {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(header), "the first line is the header");
    lines
        .enumerate()
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(index, line)| (index + 2, line.split('|').collect()))
        .collect()
}

fn action_id(text: &str, at: usize) -> ActionId {
    match ActionId::new(text) {
        Some(id) => id,
        None => panic!("line {at}: {text} is no action id"),
    }
}

fn context(text: &str, at: usize) -> KeyContext {
    match KeyContext::from_name(text) {
        Some(context) => context,
        None => panic!("line {at}: {text} is no context name"),
    }
}

/// A binding as the hand-written files name it: canonical keys, action, context.
type Named = (String, ActionId, KeyContext);

struct HandCatalog {
    actions: BTreeMap<ActionId, (Vec<KeyContext>, KeyPolicy, bool, Option<ActionId>)>,
    defaults: Vec<(Named, BindingSource)>,
    locked: Vec<Named>,
}

fn hand_catalog() -> HandCatalog {
    let mut catalog = HandCatalog {
        actions: BTreeMap::new(),
        defaults: Vec::new(),
        locked: Vec::new(),
    };
    for (at, fields) in records(CATALOG, "hbs-keymap-catalog 1") {
        match fields.as_slice() {
            ["action", id, contexts, policy, passes, shows] => {
                let contexts = contexts.split(',').map(|c| context(c, at)).collect();
                let Some(policy) = KeyPolicy::from_spelling(policy) else {
                    panic!("line {at}: {policy} is no policy");
                };
                let passes = match *passes {
                    "passes" => true,
                    "-" => false,
                    other => panic!("line {at}: {other}"),
                };
                let shows = (*shows != "-").then(|| action_id(shows, at));
                let previous = catalog
                    .actions
                    .insert(action_id(id, at), (contexts, policy, passes, shows));
                assert!(previous.is_none(), "line {at}: {id} twice");
            }
            ["default", keys, action, place, kind] => {
                let source = match *kind {
                    "editable" => BindingSource::Default,
                    "fixed" => BindingSource::Fixed,
                    other => panic!("line {at}: {other}"),
                };
                catalog.defaults.push((
                    (
                        (*keys).to_owned(),
                        action_id(action, at),
                        context(place, at),
                    ),
                    source,
                ));
            }
            ["locked", keys, action, place] => catalog.locked.push((
                (*keys).to_owned(),
                action_id(action, at),
                context(place, at),
            )),
            other => panic!("line {at}: not a catalog record: {other:?}"),
        }
    }
    catalog
}

/// The small catalog keeps the rules of `hbs_keymap.md` 5.3 and 6: every default names a
/// declared action in a declared context, a `no-key` action has no default but a fixed `escape`
/// and the make-safe action none, each action lists a context once, no default uses the locked
/// keys at any place, the locked lines are the locked binding, and the make-safe action is
/// declared as the contract says. Catches a hand catalog that a real `Catalog::new` would
/// refuse, which would make every expectation of `keymap.cases` meaningless.
#[test]
fn the_hand_catalog_keeps_the_catalog_rules() {
    let catalog = hand_catalog();
    let mut seen = BTreeSet::new();
    for ((keys, action, place), source) in &catalog.defaults {
        let Some((contexts, policy, _, _)) = catalog.actions.get(action) else {
            panic!("default {keys}: {} is not declared", action.as_str());
        };
        assert!(
            contexts.contains(place),
            "default {keys}: context {place:?}"
        );
        if *policy == KeyPolicy::NoKey {
            assert_eq!(*source, BindingSource::Fixed, "default {keys}");
            assert_eq!(keys, "escape", "default {keys}");
            assert_ne!(action.as_str(), LOCKED_ACTION, "default {keys}");
        }
        assert!(
            !keys.split(' ').any(|stroke| stroke == LOCKED_KEYS),
            "default {keys} uses the locked keys"
        );
        assert!(
            seen.insert((keys.clone(), *place)),
            "default {keys} twice in {place:?}"
        );
    }
    for (id, (contexts, _, _, shows)) in &catalog.actions {
        if let Some(shows) = shows {
            assert!(catalog.actions.contains_key(shows), "{}", shows.as_str());
        }
        let once: BTreeSet<&KeyContext> = contexts.iter().collect();
        assert_eq!(
            once.len(),
            contexts.len(),
            "{}: a context twice",
            id.as_str()
        );
    }
    let locked = action_id(LOCKED_ACTION, 0);
    assert_eq!(
        catalog.locked,
        LOCKED_CONTEXTS
            .iter()
            .map(|place| (LOCKED_KEYS.to_owned(), locked.clone(), *place))
            .collect::<Vec<_>>()
    );
    let Some((contexts, policy, passes, _)) = catalog.actions.get(&locked) else {
        panic!("the make-safe action is declared");
    };
    assert_eq!(contexts.as_slice(), LOCKED_CONTEXTS.as_slice());
    assert_eq!(*policy, KeyPolicy::NoKey);
    assert!(*passes);
}

/// The key files are as the rules of `fixtures/README.md` say: LF, no byte order mark, a final
/// line ending (the empty file has no line at all). Catches a file saved with CRLF, which would
/// make the `crlf` case of `keymap.cases` test nothing.
#[test]
fn the_key_files_are_lf_without_a_byte_order_mark() {
    for (name, text) in FILES {
        assert!(!text.contains('\r'), "{name}");
        assert!(!text.starts_with('\u{feff}'), "{name}");
        assert!(text.is_empty() || text.ends_with('\n'), "{name}");
    }
    assert_eq!(FILES[0].1, "", "the empty file is empty");
}

/// The places of the `[[bind]]` and `[[unbind]]` headers of a file, by kind, in file order.
fn headers(text: &str) -> BTreeMap<RowKind, Vec<usize>> {
    let mut found: BTreeMap<RowKind, Vec<usize>> = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        let kind = match line {
            "[[bind]]" => RowKind::Bind,
            "[[unbind]]" => RowKind::Unbind,
            _ => continue,
        };
        found.entry(kind).or_default().push(index + 1);
    }
    found
}

/// Every row reason spelling the cases may name.
fn reason_spellings() -> BTreeSet<String> {
    let key_errors = [
        KeyError::Empty,
        KeyError::EmptyStroke { index: 0 },
        KeyError::TooLong { count: 0 },
        KeyError::UnknownModifier {
            word: String::new(),
        },
        KeyError::RepeatedModifier {
            word: String::new(),
        },
        KeyError::UnknownKey {
            word: String::new(),
        },
        KeyError::UppercaseKey {
            word: String::new(),
        },
        KeyError::ModifierOnly { index: 0 },
    ];
    let mut spellings: BTreeSet<String> = [
        RowReason::UnknownField {
            field: String::new(),
        },
        RowReason::KeyMissing,
        RowReason::ActionMissing,
        RowReason::ValueType { field: "key" },
        RowReason::UnknownAction,
        RowReason::UnknownContext,
        RowReason::ContextNotDeclared,
        RowReason::LockedKey,
        RowReason::NoKeyPolicy,
        RowReason::FixedKey,
        RowReason::SystemKey,
        RowReason::ComponentKey,
        RowReason::FirstKey,
        RowReason::NoDefaultToRemove,
    ]
    .iter()
    .map(RowReason::spelling)
    .collect();
    spellings.extend(key_errors.into_iter().map(|e| RowReason::Key(e).spelling()));
    spellings
}

/// Every expectation of `keymap.cases` is well formed (`hbs_keymap.md` 13.2): one case per key
/// file and each once; a row line's header line is that kind's header of the file at that index,
/// and a case names every row of its file; outcome and reason agree; removed bindings are
/// defaults of the catalog; added bindings name declared actions and contexts; conflicts name
/// bindings of the case's table; a file error has no row lines. Catches a hand expectation that
/// points at the wrong row, a row left out, and a binding that cannot exist.
#[test]
fn every_case_is_well_formed_against_its_file_and_the_catalog() {
    let catalog = hand_catalog();
    let files: BTreeMap<&str, &str> = FILES.into_iter().collect();
    let reasons = reason_spellings();
    let base: BTreeSet<Named> = catalog
        .defaults
        .iter()
        .map(|(named, _)| named.clone())
        .chain(catalog.locked.iter().cloned())
        .collect();
    let mut cases: Cases = Vec::new();
    let mut catalog_named = false;
    for (at, fields) in records(CASES, "hbs-keymap-cases 1") {
        match fields.as_slice() {
            ["catalog", "catalog.lines"] => catalog_named = true,
            ["case", name] => cases.push((name, Vec::new())),
            [kind, ..] if ["crlf", "literal"].contains(kind) => {
                check_extra(&fields, at, &cases);
            }
            _ => match cases.last_mut() {
                Some((_, lines)) => lines.push((at, fields)),
                None => panic!("line {at}: an expectation before the first case"),
            },
        }
    }
    assert!(catalog_named, "the cases name their catalog");
    let named: BTreeSet<&str> = cases.iter().map(|(name, _)| *name).collect();
    assert_eq!(named.len(), cases.len(), "a case named twice");
    assert_eq!(
        named,
        files.keys().copied().collect(),
        "one case per key file"
    );

    for (name, lines) in &cases {
        let Some(text) = files.get(name) else {
            panic!("{name}");
        };
        let headers = headers(text);
        let mut rows: BTreeMap<RowKind, Vec<usize>> = BTreeMap::new();
        let mut file_error = false;
        let mut table = base.clone();
        let mut conflicts = Vec::new();
        for (at, fields) in lines {
            let at = *at;
            match fields.as_slice() {
                ["file", error, _raw] => {
                    assert!(
                        [
                            "version-missing",
                            "version-unknown",
                            "not-rows",
                            "too-many-rows",
                            "syntax"
                        ]
                        .contains(error),
                        "line {at}: {error}"
                    );
                    file_error = true;
                }
                ["row", kind, index, line, outcome, reason] => {
                    let Some(kind) = RowKind::from_spelling(kind) else {
                        panic!("line {at}: {kind}");
                    };
                    let index: usize = index.parse().unwrap_or(usize::MAX);
                    let line: usize = line.parse().unwrap_or(0);
                    let mine = rows.entry(kind).or_default();
                    assert_eq!(index, mine.len(), "line {at}: rows of a kind in order");
                    mine.push(line);
                    match (*outcome, *reason) {
                        ("applied", "-") => {}
                        ("no-effect", "no-default") => {}
                        ("not-applied", reason) if reasons.contains(reason) => {
                            assert_ne!(reason, "no-default", "line {at}");
                        }
                        other => panic!("line {at}: outcome and reason {other:?}"),
                    }
                }
                ["unknown", "root", _key, _raw] => {}
                ["unknown", kind, index, _key, _raw] => {
                    assert!(RowKind::from_spelling(kind).is_some(), "line {at}");
                    assert!(index.parse::<usize>().is_ok(), "line {at}");
                }
                ["removed", keys, action, place] => {
                    let removed = (
                        (*keys).to_owned(),
                        action_id(action, at),
                        context(place, at),
                    );
                    assert!(
                        catalog
                            .defaults
                            .iter()
                            .any(|(named, source)| *named == removed
                                && *source == BindingSource::Default),
                        "line {at}: removes no editable default"
                    );
                    table.remove(&removed);
                }
                ["added", keys, action, place, "user"] => {
                    let added = (
                        (*keys).to_owned(),
                        action_id(action, at),
                        context(place, at),
                    );
                    let Some((contexts, policy, _, _)) = catalog.actions.get(&added.1) else {
                        panic!("line {at}: {action} is not declared");
                    };
                    assert!(contexts.contains(&added.2), "line {at}: context");
                    assert_ne!(*policy, KeyPolicy::NoKey, "line {at}: a no-key action");
                    assert!(
                        !keys.split(' ').any(|stroke| stroke == LOCKED_KEYS),
                        "line {at}: an added binding uses the locked keys"
                    );
                    table.insert(added);
                }
                ["conflict", kind, k1, a1, c1, k2, a2, c2] => {
                    assert!(
                        [
                            ConflictKind::Overridden,
                            ConflictKind::SameKey,
                            ConflictKind::Prefix,
                            ConflictKind::Shadowed
                        ]
                        .iter()
                        .any(|known| known.as_str() == *kind),
                        "line {at}: {kind}"
                    );
                    conflicts.push((
                        at,
                        ((*k1).to_owned(), action_id(a1, at), context(c1, at)),
                        ((*k2).to_owned(), action_id(a2, at), context(c2, at)),
                    ));
                }
                other => panic!("line {at}: not an expectation: {other:?}"),
            }
        }
        for (at, first, second) in conflicts {
            assert!(table.contains(&first), "line {at}: first binding");
            assert!(table.contains(&second), "line {at}: second binding");
        }
        if file_error {
            assert!(rows.is_empty(), "{name}: a file error has no rows");
            assert_eq!(table, base, "{name}: a file error keeps the base");
        } else {
            assert_eq!(
                rows, headers,
                "{name}: every row of the file, at its header"
            );
        }
    }
}

/// The `key` value of each row of a key file, by kind and index, as written between the quotes.
fn row_keys(text: &str) -> BTreeMap<(RowKind, usize), String> {
    let mut keys = BTreeMap::new();
    let mut counts: BTreeMap<RowKind, usize> = BTreeMap::new();
    let mut row: Option<(RowKind, usize)> = None;
    for line in text.lines() {
        let kind = match line {
            "[[bind]]" => Some(RowKind::Bind),
            "[[unbind]]" => Some(RowKind::Unbind),
            _ => None,
        };
        if let Some(kind) = kind {
            let count = counts.entry(kind).or_default();
            row = Some((kind, *count));
            *count += 1;
        } else if let (Some(at), Some(value)) = (row, line.strip_prefix("key = \"")) {
            keys.insert(at, value.trim_end_matches('"').to_owned());
        }
    }
    keys
}

/// The locked file (`hbs_keymap.md` 6) applies nothing: each of its rows is refused, every row
/// whose key holds the locked keys at any place is refused with `locked-key` (whatever its kind,
/// action and context), and the case removes and adds no binding. Catches a hand expectation
/// that lets a row touching the locked binding through, or gives such a row a weaker reason.
#[test]
fn the_locked_file_applies_no_row() {
    let Some((_, text)) = FILES.iter().find(|(name, _)| *name == "locked.keymap.toml") else {
        panic!("the locked file is a fixture");
    };
    let keys = row_keys(text);
    let mut inside = false;
    let mut seen = BTreeSet::new();
    for (at, fields) in records(CASES, "hbs-keymap-cases 1") {
        match fields.as_slice() {
            ["case", name] => inside = *name == "locked.keymap.toml",
            _ if !inside => {}
            ["row", kind, index, _, "not-applied", reason] => {
                let Some(kind) = RowKind::from_spelling(kind) else {
                    panic!("line {at}: {kind}");
                };
                let index: usize = index.parse().unwrap_or(usize::MAX);
                let Some(key) = keys.get(&(kind, index)) else {
                    panic!("line {at}: no such row in the locked file");
                };
                assert!(
                    ["locked-key", "no-key"].contains(reason),
                    "line {at}: {reason}"
                );
                if key.split(' ').any(|stroke| stroke == LOCKED_KEYS) {
                    assert_eq!(*reason, "locked-key", "line {at}: the key {key}");
                }
                seen.insert((kind, index));
            }
            other => panic!("line {at}: the locked case expects only refused rows: {other:?}"),
        }
    }
    assert_eq!(
        seen,
        keys.keys().copied().collect(),
        "every row of the locked file"
    );
    let unbinds = keys
        .keys()
        .filter(|(kind, _)| *kind == RowKind::Unbind)
        .count();
    assert!(
        unbinds >= 3,
        "the unbind forms: the binding, with a context, of another action"
    );
    assert!(
        keys.iter()
            .any(|((kind, _), key)| *kind == RowKind::Bind && key == LOCKED_KEYS),
        "a bind of the locked keys"
    );
}

/// A `crlf` line names a key file and a case; a `literal` line's text has its `\n` escapes and
/// an expected error.
fn check_extra(fields: &[&str], at: usize, cases: &[(&str, Records)]) {
    match fields {
        ["crlf", file, case] => {
            assert!(FILES.iter().any(|(name, _)| name == file), "line {at}");
            assert!(cases.iter().any(|(name, _)| name == case), "line {at}");
        }
        ["literal", name, text, error] => {
            assert!(name.ends_with(".keymap.toml"), "line {at}");
            assert!(
                text.contains("\\n"),
                "line {at}: a literal has line endings"
            );
            assert_eq!(*error, "syntax", "line {at}");
        }
        other => panic!("line {at}: {other:?}"),
    }
}
