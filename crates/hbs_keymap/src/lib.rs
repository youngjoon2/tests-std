//! The keyboard keys of the app as data (contract change KEY-C, ADR 0064 and ADR 0065). The
//! description document is `docs/interfaces/hbs_keymap.md`.
//!
//! What is here: the grammar of a key sequence and its one canonical spelling ([`keys`]), the
//! closed list of key contexts ([`context`]), the actions with their contexts and key policies
//! ([`action`]), the catalog of actions and default bindings with the locked binding
//! ([`catalog`]), the rows of the user key file `keymap.toml` decoded from a TOML tree ([`file`]),
//! why a row is not applied ([`reason`]), and the effective table with its conflicts
//! ([`table`]).
//!
//! What is not here: reading or writing the file (`hbs_files`, `hbs_workspace`), gpui and the
//! registration of the table (`hbs_shell`, `hbs_ui`, `hbstudio`). The crate is pure: no IO, no
//! clock, no thread.
//!
//! Contract change KEY-C wrote the types, the constants and the spellings; package KEY-N1 wrote
//! the rules (`KeySequence::parse`, `Catalog::new`, `decode_keymap`, `effective`,
//! `check_candidate`, `continuations`) and the two reads of the table that the places showing
//! keys use (`EffectiveTable::shown_key`, `EffectiveTable::composition_bindings`).

pub mod action;
pub mod catalog;
pub mod context;
pub mod file;
pub mod keys;
pub mod reason;
pub mod table;

pub use action::{ActionDecl, ActionId, KeyPolicy};
pub use catalog::{
    BindingSource, Catalog, CatalogError, DefaultDecl, LOCKED_ACTION, LOCKED_CONTEXTS, LOCKED_KEYS,
};
pub use context::KeyContext;
pub use file::{
    KEYMAP_FILE, KEYMAP_MAX_BYTES, KEYMAP_ROWS_MAX, KEYMAP_VERSION, KeymapFileError, RawField, Row,
    RowKind, UnknownEntry, UserKeymap, decode_keymap,
};
pub use keys::{
    COMPONENT_KEYS, KEY_NAMES, KEY_SEQUENCE_MAX, KeyError, KeySequence, Keystroke, Modifiers,
    SYSTEM_KEYS,
};
pub use reason::RowReason;
pub use table::{
    Binding, Candidate, Conflict, ConflictKind, EffectiveTable, RowOutcome, RowRef,
    check_candidate, continuations, effective,
};
