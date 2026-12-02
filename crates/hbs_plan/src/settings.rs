//! The check of a bench device's `settings` and a DUT role's `target` against the parameter
//! schema of the driver (contract 25 widening, description document 18.6; S3-C decisions 6
//! item 4, 8 item 1). The type words, ranges and values are read with the grammar of
//! `hbs_catalog` (`read_type_word`, `read_setting_value`, `read_typed_range`), not with a copy
//! of it. Nothing is corrected, clipped or dropped (HB-12, `spec/ux.md` 5).

use hbs_bench::{Device, ParamSchema, Role};
use std::cmp::Ordering;
use std::collections::HashSet;

use hbs_catalog::{CatalogKind, read_setting_value, read_type_word, read_typed_range};
use hbs_schema::{Name, TreeKind, TreeTable, TreeValue, UnitTable, Value};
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
    /// No schema was given, or the device has no address (neither bench layer writes one, ADR
    /// 0057): nothing is checked, and this is not a pass.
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
    /// The type does not take it: the kind `read_setting_value` gives.
    Type(CatalogKind),
    /// It is outside the schema's range `(low, high)`, both ends inside. Boxed: two values are
    /// some hundred bytes and the other variant a kind.
    OutOfRange { range: Box<(Value, Value)> },
    /// The value is typed but cannot be ordered against at least one range endpoint.
    Incomparable,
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
}

/// The check of `device` against `schema`, the schema of the driver its `driver` names, or
/// `None` when the caller has no schema for it (description document 18.6). `units` is the
/// table the values are read with (the registry's).
///
/// Nothing is opened; the answer preserves every written value that was refused.
pub fn check_device(
    device: &Device,
    schema: Option<&DriverSchema<'_>>,
    units: &UnitTable,
) -> Result<DeviceCheck, SettingsError> {
    let Some(schema) = schema else {
        return Ok(DeviceCheck {
            transport: TransportCheck::NotChecked,
            settings: TableCheck::SchemaNotGiven,
        });
    };
    // A device without an address (ADR 0057) has no transport to hold against the driver's.
    let transport = match &device.address {
        None => TransportCheck::NotChecked,
        Some(address) if schema.transports.contains(&address.value.transport) => {
            TransportCheck::Offered
        }
        Some(address) => TransportCheck::NotOffered {
            transport: address.value.transport.clone(),
            offered: schema.transports.to_vec(),
        },
    };
    Ok(DeviceCheck {
        transport,
        settings: check_table(device.settings.as_ref(), schema.settings, units)?,
    })
}

/// The check of the `target` of `role` against the target schema of the driver of the device
/// the role is wired to, or `None` when the caller has no schema for it (description document
/// 18.6).
///
/// It uses exactly the same schema and value rules as [`check_device`].
pub fn check_target(
    role: &Role,
    schema: Option<&DriverSchema<'_>>,
    units: &UnitTable,
) -> Result<TableCheck, SettingsError> {
    match schema {
        Some(schema) => check_table(role.target.as_ref(), schema.target, units),
        None => Ok(TableCheck::SchemaNotGiven),
    }
}

/// Check a scalar settings or target dictionary, including a target without a DUT (probe).
pub fn check_table(
    table: Option<&TreeTable>,
    schema: &[ParamSchema],
    units: &UnitTable,
) -> Result<TableCheck, SettingsError> {
    let mut names = HashSet::new();
    for param in schema {
        if !names.insert(&param.name) {
            return Err(SettingsError::NameTwice {
                name: param.name.clone(),
            });
        }
    }
    let keys = schema
        .iter()
        .map(|param| KeyCheck {
            name: param.name.clone(),
            state: check_key(
                param,
                table
                    .and_then(|table| table.get(param.name.as_str()))
                    .map(|entry| &entry.value),
                units,
            ),
        })
        .collect();
    let unknown = table
        .into_iter()
        .flat_map(|table| &table.entries)
        .filter(|entry| !schema.iter().any(|param| param.name.as_str() == entry.key))
        .map(|entry| UnknownKey {
            key: entry.key.clone(),
            key_range: entry.key_range,
        })
        .collect();
    Ok(TableCheck::Checked { keys, unknown })
}

fn check_key(param: &ParamSchema, written: Option<&TreeValue>, units: &UnitTable) -> KeyState {
    let value_type = match read_type_word(&param.type_word.value, units) {
        Ok(value_type) => value_type,
        Err(kind) => {
            return KeyState::SchemaFault {
                part: SchemaPart::Type,
                kind,
            };
        }
    };
    let range = match param
        .range
        .as_ref()
        .map(|range| read_typed_range(&range.value, &value_type, units))
        .transpose()
    {
        Ok(range) => range,
        Err(kind) => {
            return KeyState::SchemaFault {
                part: SchemaPart::Range,
                kind,
            };
        }
    };
    let default = match param
        .default
        .as_ref()
        .map(|value| read_setting_value(&TreeKind::Text(value.value.clone()), &value_type, units))
        .transpose()
    {
        Ok(value) => value,
        Err(kind) => {
            return KeyState::SchemaFault {
                part: SchemaPart::Default,
                kind,
            };
        }
    };
    // FR-FNA-23 (section 19.3: a default outside the range is refused, as the descriptor's
    // parameters refuse it): the schema's default is no value it may fill in.
    if let (Some(default), Some((low, high))) = (&default, &range)
        && crate::value::range_fault(default, low, high).is_some()
    {
        return KeyState::SchemaFault {
            part: SchemaPart::Default,
            kind: CatalogKind::ValueType,
        };
    }
    let Some(written) = written else {
        return match default {
            Some(value) => KeyState::Filled { value },
            None => KeyState::Missing,
        };
    };
    let value = match read_setting_value(&written.kind, &value_type, units) {
        Ok(value) => value,
        Err(kind) => {
            return KeyState::Refused {
                written: written.clone(),
                refusal: ValueRefusal::Type(kind),
            };
        }
    };
    if let Some((low, high)) = range {
        let refusal = match (order(&low, &value), order(&value, &high)) {
            (None, _) | (_, None) => Some(ValueRefusal::Incomparable),
            (Some(Ordering::Greater), _) | (_, Some(Ordering::Greater)) => {
                Some(ValueRefusal::OutOfRange {
                    range: Box::new((low, high)),
                })
            }
            _ => None,
        };
        if let Some(refusal) = refusal {
            return KeyState::Refused {
                written: written.clone(),
                refusal,
            };
        }
    }
    KeyState::Written {
        value,
        range: written.range,
    }
}

fn order(left: &Value, right: &Value) -> Option<Ordering> {
    match (left, right) {
        (Value::Quantity(left), Value::Quantity(right)) => left.compare(right).ok(),
        (Value::Int(left), Value::Int(right)) => Some(left.cmp(right)),
        (Value::Address(left), Value::Address(right)) => Some(left.cmp(right)),
        _ => None,
    }
}
