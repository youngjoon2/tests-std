//! Helpers of the test modules: a seeded generator for the property tests, builders of
//! declarations, rows and key sequences, and the small hand catalog of `catalog.lines` built
//! through `Catalog::new`.

use hbs_keymap::{
    ActionDecl, ActionId, Binding, BindingSource, Catalog, DefaultDecl, KeyContext, KeyPolicy,
    KeySequence, RawField, Row, RowKind, UnknownEntry, UserKeymap,
};
use hbs_text::ByteRange;

use crate::fixtures::{CATALOG, records};

/// A seeded generator (xorshift64*): the property tests draw their inputs from it, so every run
/// draws the same inputs and a failure names the seed and the round that found it.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }

    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// A number from 0 to `n - 1`; `n` is not 0.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    /// True `percent` times in a hundred.
    pub fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

pub fn id(text: &str) -> ActionId {
    match ActionId::new(text) {
        Some(id) => id,
        None => panic!("{text} is an action id"),
    }
}

pub fn keys(text: &str) -> KeySequence {
    match KeySequence::parse(text) {
        Ok(keys) => keys,
        Err(error) => panic!("{text} is a key sequence: {error:?}"),
    }
}

pub fn action(
    text: &str,
    contexts: &[KeyContext],
    policy: KeyPolicy,
    passes: bool,
    shows: Option<&str>,
) -> ActionDecl {
    ActionDecl {
        id: id(text),
        contexts: contexts.to_vec(),
        policy,
        passes_composition: passes,
        shows_key_of: shows.map(id),
    }
}

pub fn default(keys: &str, action: &str, context: KeyContext, fixed: bool) -> DefaultDecl {
    DefaultDecl {
        keys: keys.to_owned(),
        action: id(action),
        context,
        fixed,
    }
}

/// The make-safe action as the contract declares it (`hbs_keymap.md` 5.3, `LockedAction`).
pub fn make_safe() -> ActionDecl {
    action(
        "shell.safety.make_safe",
        &[KeyContext::Shell, KeyContext::Settings],
        KeyPolicy::NoKey,
        true,
        None,
    )
}

/// The declarations of `catalog.lines` in file order and its locked lines, built from the hand
/// records without any rule of the crate.
pub struct HandLines {
    pub actions: Vec<ActionDecl>,
    pub defaults: Vec<DefaultDecl>,
    pub locked: Vec<(String, String, KeyContext)>,
}

pub fn hand_lines() -> HandLines {
    let mut lines = HandLines {
        actions: Vec::new(),
        defaults: Vec::new(),
        locked: Vec::new(),
    };
    let context = |name: &str, at: usize| match KeyContext::from_name(name) {
        Some(context) => context,
        None => panic!("line {at}: {name}"),
    };
    for (at, fields) in records(CATALOG, "hbs-keymap-catalog 1") {
        match fields.as_slice() {
            ["action", name, contexts, policy, passes, shows] => {
                let Some(policy) = KeyPolicy::from_spelling(policy) else {
                    panic!("line {at}: {policy}");
                };
                lines.actions.push(ActionDecl {
                    id: id(name),
                    contexts: contexts.split(',').map(|c| context(c, at)).collect(),
                    policy,
                    passes_composition: *passes == "passes",
                    shows_key_of: (*shows != "-").then(|| id(shows)),
                });
            }
            ["default", keys, name, place, kind] => lines.defaults.push(DefaultDecl {
                keys: (*keys).to_owned(),
                action: id(name),
                context: context(place, at),
                fixed: *kind == "fixed",
            }),
            ["locked", keys, name, place] => {
                lines
                    .locked
                    .push(((*keys).to_owned(), (*name).to_owned(), context(place, at)))
            }
            other => panic!("line {at}: {other:?}"),
        }
    }
    lines
}

/// The hand catalog of `catalog.lines`, built by `Catalog::new`.
pub fn hand_catalog() -> Catalog {
    let lines = hand_lines();
    match Catalog::new(lines.actions, lines.defaults) {
        Ok(catalog) => catalog,
        Err(error) => panic!("the hand catalog is a catalog: {error:?}"),
    }
}

/// A binding as the hand files name it: canonical keys, action, context, source.
pub type Named = (String, String, KeyContext, BindingSource);

pub fn named(binding: &Binding) -> Named {
    (
        binding.keys.canonical(),
        binding.action.as_str().to_owned(),
        binding.context,
        binding.source,
    )
}

/// One field written as the TOML string `text` at a made-up range.
pub fn text_field(text: &str) -> RawField {
    RawField {
        raw: format!("\"{text}\""),
        text: Some(text.to_owned()),
        range: ByteRange { start: 0, end: 0 },
    }
}

/// One field written as a value that is no string (`raw` as written).
pub fn other_field(raw: &str) -> RawField {
    RawField {
        raw: raw.to_owned(),
        text: None,
        range: ByteRange { start: 0, end: 0 },
    }
}

/// A row of `kind` at `index` with the given fields as strings.
pub fn row(
    kind: RowKind,
    index: usize,
    key: Option<&str>,
    action: Option<&str>,
    context: Option<&str>,
) -> Row {
    Row {
        kind,
        index,
        range: ByteRange { start: 0, end: 0 },
        key: key.map(text_field),
        action: action.map(text_field),
        context: context.map(text_field),
        unknown: Vec::new(),
    }
}

pub fn bind(key: &str, action: &str, context: Option<&str>) -> Row {
    row(RowKind::Bind, 0, Some(key), Some(action), context)
}

pub fn unbind(key: &str, action: &str, context: Option<&str>) -> Row {
    row(RowKind::Unbind, 0, Some(key), Some(action), context)
}

/// The user layer of `rows`, each numbered in its kind in the order given.
pub fn layer(rows: Vec<Row>) -> UserKeymap {
    let mut binds = 0;
    let mut unbinds = 0;
    let rows = rows
        .into_iter()
        .map(|mut row| {
            let count = match row.kind {
                RowKind::Bind => &mut binds,
                RowKind::Unbind => &mut unbinds,
            };
            row.index = *count;
            *count += 1;
            row
        })
        .collect();
    UserKeymap {
        rows,
        unknown: Vec::new(),
    }
}

pub fn unknown(key: &str, raw: &str) -> UnknownEntry {
    UnknownEntry {
        key: key.to_owned(),
        raw: raw.to_owned(),
        range: ByteRange { start: 0, end: 0 },
    }
}
