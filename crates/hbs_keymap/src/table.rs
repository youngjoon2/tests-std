//! The effective table: the default bindings less the `unbind` rows, the `bind` rows after
//! them, and the locked binding last, outside the user's reach (`hbs_keymap.md` 9). One pure
//! computation is the source of both the registration and everything the screen shows about
//! keys: the key editor, the menus, the palette, the tooltips, the key list and the pending-key
//! item. Its conflicts are computed from it (`hbs_keymap.md` 10).
//!
//! How a row is judged (`hbs_keymap.md` 8.1; the first check that holds is the reason):
//!
//! 1. a field the version does not know (the first in file order names the reason);
//! 2. `key` missing, then `action` missing;
//! 3. `key`, then `action`, then `context` not a TOML string;
//! 4. the key text no key sequence ([`KeySequence::parse`]);
//! 5. the action not in the catalog;
//! 6. the context no context name, then a context the action does not declare;
//! 7. the locked keystroke `ctrl-shift-f12` at any place of the keys, whatever the kind, the
//!    action and the context;
//! 8. a `bind` row for an action of the policy `no-key`;
//! 9. an `unbind` row that matches a fixed default binding, or a `bind` row that would add a
//!    binding with the keys and the context of a fixed binding (it would beat it): `fixed-key`;
//! 10. a `bind` row with a system keystroke at any place, then with a component keystroke at
//!     any place, then whose first keystroke has neither `ctrl` nor `alt` and is no function
//!     key;
//! 11. an `unbind` row that matches no default binding: no effect.
//!
//! An `unbind` row matches the default bindings of the catalog with its keys and its action,
//! in its context or, without one, in every context. It is judged against the catalog's
//! defaults, not against what other rows left, so two rows that remove the same default are
//! both applied.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::action::{ActionDecl, ActionId, KeyPolicy};
use crate::catalog::{BindingSource, Catalog};
use crate::context::KeyContext;
use crate::file::{Row, RowKind, UserKeymap};
use crate::keys::{COMPONENT_KEYS, KeySequence, Keystroke, LOCKED_STROKE, SYSTEM_KEYS};
use crate::reason::RowReason;

/// One binding of the effective table: these keys run this action where this context is active.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub keys: KeySequence,
    pub action: ActionId,
    pub context: KeyContext,
    pub source: BindingSource,
}

/// Which row of the file an outcome is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RowRef {
    pub kind: RowKind,
    pub index: usize,
}

/// What became of one row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowOutcome {
    /// The row is applied: a `bind` row added its bindings, an `unbind` row removed one or more
    /// default bindings.
    Applied(RowRef),
    /// An `unbind` row that matched no default binding.
    NoEffect { row: RowRef, reason: RowReason },
    /// The row is not applied; it stays in the file as written.
    NotApplied { row: RowRef, reason: RowReason },
}

/// The kinds of conflict (`hbs_keymap.md` 10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConflictKind {
    /// A user binding has the keys and the context of a default binding: the user one runs.
    Overridden,
    /// Two user bindings have the same keys and context: the later row runs.
    SameKey,
    /// One binding's keys are the start of another's in contexts active together: the shorter
    /// runs after the wait of the pending keys (1 s, gpui's constant) or when the next key does
    /// not continue the longer one.
    Prefix,
    /// A binding of a context and a binding of a context below it have the same keys: below,
    /// the deeper one runs.
    Shadowed,
}

impl ConflictKind {
    /// The fixed spelling (`overridden`, `same-key`, `prefix`, `shadowed`).
    pub fn as_str(self) -> &'static str {
        match self {
            ConflictKind::Overridden => "overridden",
            ConflictKind::SameKey => "same-key",
            ConflictKind::Prefix => "prefix",
            ConflictKind::Shadowed => "shadowed",
        }
    }
}

/// One conflict between two bindings of the table, by their places in
/// [`EffectiveTable::bindings`]. For `Overridden`, `SameKey` and `Shadowed`, `first` is the
/// binding that runs; for `Prefix`, `first` is the shorter one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Conflict {
    pub kind: ConflictKind,
    pub first: usize,
    pub second: usize,
}

/// The effective table, the outcome of every row, and the conflicts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveTable {
    bindings: Vec<Binding>,
    rows: Vec<RowOutcome>,
    conflicts: Vec<Conflict>,
    /// For each binding, whether a later binding of the same keys and context beats it (it is
    /// the second of an `overridden` or `same-key` conflict): it never runs.
    beaten: Vec<bool>,
}

impl EffectiveTable {
    /// The bindings in registration order: the kept default bindings in catalog order, the
    /// bindings of the applied `bind` rows in file order, the locked bindings last.
    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    /// One outcome per row of the file, in the order of [`UserKeymap::rows`].
    pub fn rows(&self) -> &[RowOutcome] {
        &self.rows
    }

    /// The conflicts, ordered by the lower place of their two bindings, then by the higher.
    ///
    /// Bindings with the same keys and context form a group, and the last of the group in
    /// registration order runs (gpui: the later binding wins at the same depth). Each other
    /// binding of the group is beaten: it is the `second` of one conflict whose `first` is the
    /// one that runs, `same-key` when the beaten one is a user binding and `overridden` when it
    /// is a default (or fixed) binding. `shadowed` and `prefix` are found between the bindings
    /// that run, one per pair: a beaten binding runs nowhere, so it shadows and waits on
    /// nothing. The number of conflicts thus grows with the number of bindings, not with its
    /// square.
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    /// The key that the menu, the palette and the tooltips show for `action` in `context`
    /// (`hbs_keymap.md` 9.3), or `None` when there is none, so the place stays empty.
    ///
    /// Only bindings that run count: a beaten binding is never shown. Of those of `action` in
    /// `context`, the first user binding in file order, or else the first in table order (a
    /// default, a fixed or the locked binding). When there is none and the action declares
    /// `shows_key_of`, the key of that action by the same rule: in `context` first, then in
    /// each context that action declares, in its order (the palette's editor commands show the
    /// key of the editor action in `Editor`). One step only: the other action's own
    /// `shows_key_of` is not followed.
    pub fn shown_key(
        &self,
        catalog: &Catalog,
        action: &ActionId,
        context: KeyContext,
    ) -> Option<&KeySequence> {
        if let Some(keys) = self.running_key(action, context) {
            return Some(keys);
        }
        let shows = catalog.action(action.as_str())?.shows_key_of.as_ref()?;
        let declared = catalog
            .action(shows.as_str())
            .map(|decl| decl.contexts.as_slice())
            .unwrap_or_default();
        std::iter::once(context)
            .chain(declared.iter().copied())
            .find_map(|place| self.running_key(shows, place))
    }

    /// The bindings that run while a text field composes (`hbs_keymap.md` 9.6), in table
    /// order: the one-keystroke bindings that run, of the actions that declare
    /// `passes_composition`. A beaten binding is not among them: its keys run another action.
    pub fn composition_bindings(&self, catalog: &Catalog) -> Vec<&Binding> {
        self.bindings
            .iter()
            .enumerate()
            .filter(|(at, binding)| {
                !self.is_beaten(*at)
                    && binding.keys.strokes().len() == 1
                    && catalog
                        .action(binding.action.as_str())
                        .is_some_and(|decl| decl.passes_composition)
            })
            .map(|(_, binding)| binding)
            .collect()
    }

    fn is_beaten(&self, at: usize) -> bool {
        self.beaten.get(at) == Some(&true)
    }

    /// The first user binding of `action` in `context` that runs, or else the first one.
    fn running_key(&self, action: &ActionId, context: KeyContext) -> Option<&KeySequence> {
        let mut first = None;
        for (at, binding) in self.bindings.iter().enumerate() {
            if self.is_beaten(at) || binding.action != *action || binding.context != context {
                continue;
            }
            if binding.source == BindingSource::User {
                return Some(&binding.keys);
            }
            first.get_or_insert(&binding.keys);
        }
        first
    }
}

/// What a recorded key would do if the key editor wrote it (`hbs_keymap.md` 9.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Candidate {
    /// A row with these keys would not be applied, for this reason.
    Refused(RowReason),
    /// A row with these keys would be applied, with these conflicts against the present table
    /// (the second binding of each is the candidate's, at the end of the bindings). `first` is
    /// a place in the present table's bindings; `second` is `table.bindings().len()` plus the
    /// place of the candidate's binding among its contexts (the given one, or each the action
    /// declares, in its order). The candidate would be the last row of the file, so it runs in
    /// an `overridden` or `same-key` conflict; for `shadowed` the deeper context runs and for
    /// `prefix` the shorter keys wait. Conflicts between the candidate's own bindings are not
    /// listed.
    Accepted(Vec<Conflict>),
}

/// The effective table of `catalog` with the user layer `user` (`None`: there is no file, or
/// the file is not usable and its rows are not applied; `hbs_keymap.md` 9.1). Every row of
/// `user` gets one outcome, judged as the module documentation says.
pub fn effective(catalog: &Catalog, user: Option<&UserKeymap>) -> EffectiveTable {
    let defaults = catalog.defaults();
    let mut kept = vec![true; defaults.len()];
    let mut added = Vec::new();
    let rows = user
        .map(|user| user.rows.as_slice())
        .unwrap_or_default()
        .iter()
        .map(|row| {
            let at = RowRef {
                kind: row.kind,
                index: row.index,
            };
            match judge_row(catalog, row) {
                Err(reason) => RowOutcome::NotApplied { row: at, reason },
                Ok(Judged::Bind(bindings)) => {
                    added.extend(bindings);
                    RowOutcome::Applied(at)
                }
                Ok(Judged::Unbind(matched)) if matched.is_empty() => RowOutcome::NoEffect {
                    row: at,
                    reason: RowReason::NoDefaultToRemove,
                },
                Ok(Judged::Unbind(matched)) => {
                    for place in matched {
                        if let Some(keep) = kept.get_mut(place) {
                            *keep = false;
                        }
                    }
                    RowOutcome::Applied(at)
                }
            }
        })
        .collect();
    let bindings: Vec<Binding> = defaults
        .iter()
        .zip(&kept)
        .filter(|(_, keep)| **keep)
        .map(|(binding, _)| binding.clone())
        .chain(added)
        .chain(catalog.locked().iter().cloned())
        .collect();
    let (conflicts, beaten) = conflicts_of(&bindings);
    EffectiveTable {
        bindings,
        rows,
        conflicts,
        beaten,
    }
}

/// Whether a `bind` row of `keys` for `action` in `context` (`None`: every context of the
/// action) would be applied to `table`, and with which conflicts (`hbs_keymap.md` 9.5). The
/// checks are those of a `bind` row from step 5 on (the keys are already a sequence, the
/// context already a name).
pub fn check_candidate(
    catalog: &Catalog,
    table: &EffectiveTable,
    keys: &KeySequence,
    action: &ActionId,
    context: Option<KeyContext>,
) -> Candidate {
    let Some(decl) = catalog.action(action.as_str()) else {
        return Candidate::Refused(RowReason::UnknownAction);
    };
    if let Some(place) = context
        && !decl.contexts.contains(&place)
    {
        return Candidate::Refused(RowReason::ContextNotDeclared);
    }
    let added = match bind_bindings(catalog, decl, keys, context) {
        Ok(added) => added,
        Err(reason) => return Candidate::Refused(reason),
    };
    let base = table.bindings.len();
    let extended: Vec<Binding> = table.bindings.iter().cloned().chain(added).collect();
    let (conflicts, _) = conflicts_of(&extended);
    Candidate::Accepted(
        conflicts
            .into_iter()
            .filter_map(|conflict| {
                let (first, second) = match (conflict.first < base, conflict.second < base) {
                    (true, false) => (conflict.first, conflict.second),
                    (false, true) => (conflict.second, conflict.first),
                    // Both in the present table, or both the candidate's.
                    _ => return None,
                };
                Some(Conflict {
                    kind: conflict.kind,
                    first,
                    second,
                })
            })
            .collect(),
    )
}

/// The bindings of `table` that `pending` keys may still complete where the contexts `active`
/// are active, in table order: what the pending-key item lists (`hbs_keymap.md` 9.4).
///
/// A binding is listed when its context is one of `active`, its keys are `pending` and at least
/// one keystroke more, and it is the one those keys would run: not beaten, and of the bindings
/// with the same keys in `active` the one of the deepest context (the most contexts above it),
/// the later in table order at the same depth.
pub fn continuations(
    table: &EffectiveTable,
    pending: &KeySequence,
    active: &[KeyContext],
) -> Vec<Binding> {
    let mut best: BTreeMap<&KeySequence, (usize, usize)> = BTreeMap::new();
    for (at, binding) in table.bindings.iter().enumerate() {
        if table.is_beaten(at)
            || !active.contains(&binding.context)
            || !binding.keys.extends(pending)
        {
            continue;
        }
        let depth = binding.context.ancestors().len();
        match best.entry(&binding.keys) {
            Entry::Vacant(slot) => {
                slot.insert((depth, at));
            }
            Entry::Occupied(mut slot) => {
                if depth >= slot.get().0 {
                    slot.insert((depth, at));
                }
            }
        }
    }
    let mut chosen: Vec<usize> = best.into_values().map(|(_, at)| at).collect();
    chosen.sort_unstable();
    chosen
        .into_iter()
        .filter_map(|at| table.bindings.get(at).cloned())
        .collect()
}

/// What an applicable row does.
enum Judged {
    /// The bindings a `bind` row adds.
    Bind(Vec<Binding>),
    /// The places in the catalog's defaults that an `unbind` row removes (none: no effect).
    Unbind(Vec<usize>),
}

/// Judges one row against the catalog (steps 1 to 11 of the module documentation).
fn judge_row(catalog: &Catalog, row: &Row) -> Result<Judged, RowReason> {
    if let Some(entry) = row.unknown.first() {
        return Err(RowReason::UnknownField {
            field: entry.key.clone(),
        });
    }
    let key = row.key.as_ref().ok_or(RowReason::KeyMissing)?;
    let action = row.action.as_ref().ok_or(RowReason::ActionMissing)?;
    let key_text = key
        .text
        .as_deref()
        .ok_or(RowReason::ValueType { field: "key" })?;
    let action_text = action
        .text
        .as_deref()
        .ok_or(RowReason::ValueType { field: "action" })?;
    let context_text = match &row.context {
        None => None,
        Some(field) => Some(
            field
                .text
                .as_deref()
                .ok_or(RowReason::ValueType { field: "context" })?,
        ),
    };
    let keys = KeySequence::parse(key_text).map_err(RowReason::Key)?;
    let decl = catalog
        .action(action_text)
        .ok_or(RowReason::UnknownAction)?;
    let context = match context_text {
        None => None,
        Some(name) => {
            let context = KeyContext::from_name(name).ok_or(RowReason::UnknownContext)?;
            if !decl.contexts.contains(&context) {
                return Err(RowReason::ContextNotDeclared);
            }
            Some(context)
        }
    };
    match row.kind {
        RowKind::Bind => bind_bindings(catalog, decl, &keys, context).map(Judged::Bind),
        RowKind::Unbind => unbind_matches(catalog, decl, &keys, context).map(Judged::Unbind),
    }
}

/// Steps 7 to 10 for a `bind` row whose action and context are known, and its bindings: one in
/// `context`, or one per context the action declares, in its order.
fn bind_bindings(
    catalog: &Catalog,
    decl: &ActionDecl,
    keys: &KeySequence,
    context: Option<KeyContext>,
) -> Result<Vec<Binding>, RowReason> {
    if keys.uses(&LOCKED_STROKE) {
        return Err(RowReason::LockedKey);
    }
    if decl.policy == KeyPolicy::NoKey {
        return Err(RowReason::NoKeyPolicy);
    }
    let contexts = match context {
        Some(place) => vec![place],
        None => decl.contexts.clone(),
    };
    // A fixed binding is beaten by no row: a later binding of its keys in its context would.
    if catalog.defaults().iter().any(|binding| {
        binding.source == BindingSource::Fixed
            && binding.keys == *keys
            && contexts.contains(&binding.context)
    }) {
        return Err(RowReason::FixedKey);
    }
    if keys
        .strokes()
        .iter()
        .any(|stroke| listed(&SYSTEM_KEYS, stroke))
    {
        return Err(RowReason::SystemKey);
    }
    if keys
        .strokes()
        .iter()
        .any(|stroke| listed(&COMPONENT_KEYS, stroke))
    {
        return Err(RowReason::ComponentKey);
    }
    let first_held = keys.strokes().first().is_some_and(|first| {
        let modifiers = first.modifiers();
        modifiers.ctrl || modifiers.alt || first.is_function_key()
    });
    if !first_held {
        return Err(RowReason::FirstKey);
    }
    Ok(contexts
        .into_iter()
        .map(|place| Binding {
            keys: keys.clone(),
            action: decl.id.clone(),
            context: place,
            source: BindingSource::User,
        })
        .collect())
}

/// Steps 7, 9 and 11 for an `unbind` row whose action and context are known: the places of
/// the default bindings it removes.
fn unbind_matches(
    catalog: &Catalog,
    decl: &ActionDecl,
    keys: &KeySequence,
    context: Option<KeyContext>,
) -> Result<Vec<usize>, RowReason> {
    if keys.uses(&LOCKED_STROKE) {
        return Err(RowReason::LockedKey);
    }
    let matched: Vec<(usize, &Binding)> = catalog
        .defaults()
        .iter()
        .enumerate()
        .filter(|(_, binding)| {
            binding.keys == *keys
                && binding.action == decl.id
                && context.is_none_or(|place| binding.context == place)
        })
        .collect();
    if matched
        .iter()
        .any(|(_, binding)| binding.source == BindingSource::Fixed)
    {
        return Err(RowReason::FixedKey);
    }
    Ok(matched.into_iter().map(|(place, _)| place).collect())
}

/// Whether the canonical spelling of `stroke` is one of `list`.
fn listed(list: &[&str], stroke: &Keystroke) -> bool {
    let spelled = stroke.to_string();
    list.contains(&spelled.as_str())
}

/// The conflicts of `bindings` and, for each binding, whether it is beaten (see
/// [`EffectiveTable::conflicts`]).
fn conflicts_of(bindings: &[Binding]) -> (Vec<Conflict>, Vec<bool>) {
    let mut groups: BTreeMap<(&[Keystroke], KeyContext), Vec<usize>> = BTreeMap::new();
    for (at, binding) in bindings.iter().enumerate() {
        groups
            .entry((binding.keys.strokes(), binding.context))
            .or_default()
            .push(at);
    }
    let mut conflicts = Vec::new();
    let mut beaten = vec![false; bindings.len()];
    let mut runs: BTreeMap<(&[Keystroke], KeyContext), usize> = BTreeMap::new();
    for (&group, members) in &groups {
        let Some((&winner, losers)) = members.split_last() else {
            continue;
        };
        runs.insert(group, winner);
        for &loser in losers {
            if let Some(flag) = beaten.get_mut(loser) {
                *flag = true;
            }
            let kind = match bindings.get(loser).map(|binding| binding.source) {
                Some(BindingSource::User) => ConflictKind::SameKey,
                _ => ConflictKind::Overridden,
            };
            conflicts.push(Conflict {
                kind,
                first: winner,
                second: loser,
            });
        }
    }
    for (&(strokes, context), &runner) in &runs {
        for &above in context.ancestors() {
            if let Some(&upper) = runs.get(&(strokes, above)) {
                conflicts.push(Conflict {
                    kind: ConflictKind::Shadowed,
                    first: runner,
                    second: upper,
                });
            }
        }
        for length in 1..strokes.len() {
            let Some(prefix) = strokes.get(..length) else {
                continue;
            };
            for other in together(context) {
                if let Some(&short) = runs.get(&(prefix, other)) {
                    conflicts.push(Conflict {
                        kind: ConflictKind::Prefix,
                        first: short,
                        second: runner,
                    });
                }
            }
        }
    }
    conflicts.sort_by_key(|conflict| {
        (
            conflict.first.min(conflict.second),
            conflict.first.max(conflict.second),
        )
    });
    (conflicts, beaten)
}

/// The contexts active together with `context` (`hbs_keymap.md` 4): itself, the ones above it
/// and the ones below it.
fn together(context: KeyContext) -> impl Iterator<Item = KeyContext> {
    KeyContext::ALL.into_iter().filter(move |other| {
        *other == context
            || context.ancestors().contains(other)
            || other.ancestors().contains(&context)
    })
}
