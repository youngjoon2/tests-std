//! Why one row of the key file is not applied, or has no effect (`hbs_keymap.md` 8). The other
//! rows are applied all the same. The screen words of each reason are in `ux.md` 3.

use crate::keys::KeyError;

/// The reason of one row, in the order the checks of `hbs_keymap.md` 8.1 run: the first that
/// holds is the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowReason {
    /// The row has a field the version does not know (`field` as written).
    UnknownField { field: String },
    /// `key` is missing.
    KeyMissing,
    /// `action` is missing.
    ActionMissing,
    /// `key`, `action` or `context` is not a TOML string.
    ValueType { field: &'static str },
    /// `key` is no key sequence.
    Key(KeyError),
    /// `action` names no action of the catalog.
    UnknownAction,
    /// `context` is not one of the context names.
    UnknownContext,
    /// `context` names a context the action does not act in.
    ContextNotDeclared,
    /// The row touches the locked binding: removes it, gives its keys to an action, or uses
    /// them at any place of a sequence.
    LockedKey,
    /// A `bind` row for an action whose policy is `NoKey`.
    NoKeyPolicy,
    /// An `unbind` row for a fixed default binding, or a `bind` row with the keys of a fixed
    /// binding in its context (the row would beat it).
    FixedKey,
    /// A `bind` row with a keystroke Windows keeps for itself at some place of its sequence.
    SystemKey,
    /// A `bind` row with a component's keystroke at some place of its sequence.
    ComponentKey,
    /// A `bind` row whose first keystroke has neither `ctrl` nor `alt` and is no function key.
    FirstKey,
    /// An `unbind` row that matches no default binding: it has no effect.
    NoDefaultToRemove,
}

impl RowReason {
    /// The fixed spelling (`hbs_keymap.md` 8.2). A key error is `key:` and the error's spelling.
    pub fn spelling(&self) -> String {
        match self {
            RowReason::Key(error) => format!("key:{}", error.as_str()),
            other => other.word().to_owned(),
        }
    }

    fn word(&self) -> &'static str {
        match self {
            RowReason::UnknownField { .. } => "unknown-field",
            RowReason::KeyMissing => "key-missing",
            RowReason::ActionMissing => "action-missing",
            RowReason::ValueType { .. } => "value-type",
            RowReason::Key(_) => "key",
            RowReason::UnknownAction => "unknown-action",
            RowReason::UnknownContext => "unknown-context",
            RowReason::ContextNotDeclared => "context-not-declared",
            RowReason::LockedKey => "locked-key",
            RowReason::NoKeyPolicy => "no-key",
            RowReason::FixedKey => "fixed-key",
            RowReason::SystemKey => "system-key",
            RowReason::ComponentKey => "component-key",
            RowReason::FirstKey => "first-key",
            RowReason::NoDefaultToRemove => "no-default",
        }
    }
}
