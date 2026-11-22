//! Host projections of already checked declarations. These are schemas, not actual device
//! settings or addresses. The runner chooses and records its own in-memory test inputs.
use crate::ReadingDeclaration;
use hbs_schema::{Digest, Name, TypeId, UnitTable, Value, ValueType};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: Name,
    pub value_type: ValueType,
    pub required: bool,
    pub default: Option<Value>,
    pub range: Option<(Value, Value)>,
    /// A host-selected, type-checked test stimulus, never an equipment reading/default.
    pub test_value: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verb {
    pub name: Name,
    pub group: Option<Name>,
    pub params: Vec<Parameter>,
    pub output: ReadingDeclaration,
    pub confirmed_by: Option<Name>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub name: Name,
    pub group: Option<Name>,
    pub params: Vec<Parameter>,
    pub output: ReadingDeclaration,
    pub event: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub name: Name,
    pub group: Option<Name>,
    pub params: Vec<Parameter>,
    pub records: Name,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafePosition {
    /// None is a fixed safe declaration; Some is the written role-side name.
    pub position: Option<Name>,
    /// None is an explicitly declared position that sends nothing.
    pub verb: Option<Name>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeCase {
    pub id: TypeId,
    pub per_channel: bool,
    /// The selected driver's explicit groups for this type, not all possible groups.
    pub groups: Vec<Name>,
    pub verbs: Vec<Verb>,
    pub readings: Vec<Reading>,
    pub streams: Vec<Stream>,
    pub safe: Vec<SafePosition>,
    /// One profile role for each declared channel, in channel order (one for no channels).
    pub twin_roles: Vec<Name>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwinInputKind {
    Type,
    Units,
    Dut,
    Sim,
}

impl TwinInputKind {
    pub(super) const fn text(self) -> &'static str {
        match self {
            Self::Type => "type",
            Self::Units => "units",
            Self::Dut => "dut",
            Self::Sim => "sim",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinInput {
    pub kind: TwinInputKind,
    pub digest: Digest,
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinSource {
    pub executable: PathBuf,
    pub inputs: Vec<TwinInput>,
    pub registry_digest: Digest,
}

#[derive(Clone, Debug)]
pub struct Declarations {
    pub types: Vec<TypeCase>,
    pub settings: Vec<Parameter>,
    pub target: Vec<Parameter>,
    pub units: UnitTable,
    pub twin: TwinSource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub name: Name,
    pub value: Value,
    pub source: &'static str,
}

/// A test input is selected from declarations; missing device readings never use this path.
pub fn select_parameters(
    params: &[Parameter],
    units: &UnitTable,
) -> Result<Vec<Selection>, String> {
    let mut chosen = Vec::new();
    for (index, param) in params.iter().enumerate() {
        if params[..index]
            .iter()
            .any(|earlier| earlier.name == param.name)
        {
            return Err(format!("duplicate parameter {}", param.name.as_str()));
        }
        let (value, source) = if let Some(value) = &param.default {
            (value.clone(), "declared default")
        } else if let Some((lower, _)) = &param.range {
            (lower.clone(), "declared inclusive range lower end")
        } else if let ValueType::Enum(words) = &param.value_type {
            (
                Value::Word(words.first().ok_or("empty declared enumeration")?.clone()),
                "first declared enum word",
            )
        } else if param.value_type == ValueType::Bool {
            (
                Value::Bool(false),
                "first value of the declared boolean domain",
            )
        } else if !param.required {
            continue;
        } else if let Some(value) = &param.test_value {
            (value.clone(), "explicit host conformance stimulus")
        } else {
            return Err(format!(
                "no declared test value for {}",
                param.name.as_str()
            ));
        };
        // This also rejects a host projection whose selected value contradicts its type.
        let wire = hbs_wire::device::value_to_wire(&value)
            .map_err(|error| format!("selected {}: {error:?}", param.name.as_str()))?;
        hbs_wire::device::arg_from_wire(&wire, &param.value_type, units)
            .map_err(|error| format!("selected {}: {error:?}", param.name.as_str()))?;
        chosen.push(Selection {
            name: param.name.clone(),
            value,
            source,
        });
    }
    Ok(chosen)
}
