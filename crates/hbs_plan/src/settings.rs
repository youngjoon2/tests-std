//! The check of a bench device's `settings` and a DUT role's `target` against the parameter
//! schema of the driver (contract 25 widening, description document 18.6; S3-C decisions 6
//! item 4, 8 item 1). The type words, ranges and values are read with the grammar of
//! `hbs_catalog` (`read_type_word`, `read_typed_value`, `read_typed_range`), not with a copy
//! of it. Nothing is corrected, clipped or dropped (HB-12, `spec/ux.md` 5).

use hbs_bench::{Device, ParamSchema, Role};
use hbs_catalog::CatalogKind;
use hbs_schema::{Name, TreeValue, UnitTable, Value};
use hbs_text::ByteRange;

/// What a driver declares for its devices: the transports it opens and the schemas of the
/// settings of a device and of the target of a role, wherever the schema was written (the
/// manifest for a code driver, the descriptor for a descriptor driver; ADR 0032 U, N OD-75
/// (b)). The check takes the same value from either.
#[derive(Clone, Copy, Debug)]
pub struct DriverSchema<'a> {
    pub transports: &'a [Name],
    pub settings: &'a [ParamSchema],
    pub target: &'a [ParamSchema],
}

/// The check of one device: its address's transport and its settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceCheck {
    pub transport: TransportCheck,
    pub settings: TableCheck,
}

/// Whether the driver opens the transport of the device's address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportCheck {
    /// The transport is one of the driver's `transports`.
    Offered,
    /// It is not: refused. `offered` is the driver's list as declared (it may be empty).
    NotOffered { transport: Name, offered: Vec<Name> },
    /// No schema was given: nothing is checked, and this is not a pass.
    NotChecked,
}

/// The check of one written table (`settings`, `target`) against one schema list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableCheck {
    /// No schema was given: nothing is checked, and this is not a pass (AGENTS 2 item 6).
    SchemaNotGiven,
    /// Every key of the schema, in schema order, and every key of the table the schema does
    /// not have, in table order.
    Checked {
        keys: Vec<KeyCheck>,
        unknown: Vec<UnknownKey>,
    },
}

/// One key of the schema and what the table gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyCheck {
    pub name: Name,
    pub state: KeyState,
}

/// What one key of the schema has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyState {
    /// Written, and the schema takes it: the value read with the schema's type, and the range
    /// of the written value.
    Written { value: Value, range: ByteRange },
    /// Not written; the schema's `default` filled it. A filled value is not a written one.
    Filled { value: Value },
    /// Written, and the schema does not take it: the written value kept as written, and why.
    Refused {
        written: TreeValue,
        refusal: ValueRefusal,
    },
    /// Not written, and the schema has no `default`: the key must be there.
    Missing,
    /// The schema's own type word, range or default does not read with the grammar: the key
    /// is not checked.
    SchemaFault { part: SchemaPart, kind: CatalogKind },
}

/// Why the schema does not take a written value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueRefusal {
    /// The type does not take it: the kind `read_typed_value` gives.
    Type(CatalogKind),
    /// It is outside the schema's range `(low, high)`, both ends inside. Boxed: two values are
    /// some hundred bytes and the other variant a kind.
    OutOfRange { range: Box<(Value, Value)> },
}

/// The part of a schema entry that does not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaPart {
    Type,
    Range,
    Default,
}

/// A key of the table the schema does not have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownKey {
    pub key: String,
    pub key_range: ByteRange,
}

/// Why a check gives no answer. It has no `Display`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsError {
    /// Two entries of one schema list have this name: which one holds is not chosen (FB-8).
    NameTwice { name: Name },
    /// The body is not in this stage yet (18.7).
    NotInThisStage,
}

/// The check of `device` against `schema`, the schema of the driver its `driver` names, or
/// `None` when the caller has no schema for it (description document 18.6). `units` is the
/// table the values are read with (the registry's).
///
/// Skeleton: every call answers [`SettingsError::NotInThisStage`] until the implementation
/// package writes the body (18.7).
pub fn check_device(
    device: &Device,
    schema: Option<&DriverSchema<'_>>,
    units: &UnitTable,
) -> Result<DeviceCheck, SettingsError> {
    let _ = (device, schema, units);
    Err(SettingsError::NotInThisStage)
}

/// The check of the `target` of `role` against the target schema of the driver of the device
/// the role is wired to, or `None` when the caller has no schema for it (description document
/// 18.6).
///
/// Skeleton: every call answers [`SettingsError::NotInThisStage`] until the implementation
/// package writes the body (18.7).
pub fn check_target(
    role: &Role,
    schema: Option<&DriverSchema<'_>>,
    units: &UnitTable,
) -> Result<TableCheck, SettingsError> {
    let _ = (role, schema, units);
    Err(SettingsError::NotInThisStage)
}
