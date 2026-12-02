//! The effective table: the default bindings less the `unbind` rows, the `bind` rows after
//! them, and the locked binding last, outside the user's reach (`hbs_keymap.md` 9). One pure
//! computation is the source of both the registration and everything the screen shows about
//! keys: the key editor, the menus, the palette, the tooltips, the key list and the pending-key
//! item. Its conflicts are computed from it (`hbs_keymap.md` 10).

use crate::action::ActionId;
use crate::catalog::{BindingSource, Catalog};
use crate::context::KeyContext;
use crate::file::{RowKind, UserKeymap};
use crate::keys::KeySequence;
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

    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }
}

/// What a recorded key would do if the key editor wrote it (`hbs_keymap.md` 9.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Candidate {
    /// A row with these keys would not be applied, for this reason.
    Refused(RowReason),
    /// A row with these keys would be applied, with these conflicts against the present table
    /// (the second binding of each is the candidate's, at the end of the bindings).
    Accepted(Vec<Conflict>),
}

/// Why a computation of this module did not answer. Skeleton only: package KEY-N1 removes the
/// one variant, and the functions then answer directly (`hbs_keymap.md` 11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeymapError {
    NotInThisStage,
}

/// The effective table of `catalog` with the user layer `user` (`None`: there is no file, or
/// the file is not usable and its rows are not applied; `hbs_keymap.md` 9.1). Skeleton.
pub fn effective(
    catalog: &Catalog,
    user: Option<&UserKeymap>,
) -> Result<EffectiveTable, KeymapError> {
    let _ = (catalog, user);
    Err(KeymapError::NotInThisStage)
}

/// Whether a `bind` row of `keys` for `action` in `context` (`None`: every context of the
/// action) would be applied to `table`, and with which conflicts (`hbs_keymap.md` 9.5).
/// Skeleton.
pub fn check_candidate(
    catalog: &Catalog,
    table: &EffectiveTable,
    keys: &KeySequence,
    action: &ActionId,
    context: Option<KeyContext>,
) -> Result<Candidate, KeymapError> {
    let _ = (catalog, table, keys, action, context);
    Err(KeymapError::NotInThisStage)
}

/// The bindings of `table` that `pending` keys may still complete where the contexts `active`
/// are active, in table order: what the pending-key item lists (`hbs_keymap.md` 9.4).
/// Skeleton.
pub fn continuations(
    table: &EffectiveTable,
    pending: &KeySequence,
    active: &[KeyContext],
) -> Result<Vec<Binding>, KeymapError> {
    let _ = (table, pending, active);
    Err(KeymapError::NotInThisStage)
}
