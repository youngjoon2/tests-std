//! Static binding uses a projection of declarations. Device links, process entries,
//! identity predicates, memory regions and image paths have no fields in this format.
use super::{DeclaredValue, Entry, Snapshot};
use hbs_catalog as cat;
use hbs_schema::{
    Decimal, Dimension, EffectClass, Name, Nanos, Origin, Quantity, TypeId, TypeName, Unit,
    UnitDecl, UnitTable, Value, ValueType,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod device;
mod profile;
use device::Device;
use profile::ProfileBindings;

type Result<T> = std::result::Result<T, String>;
fn name(s: &str) -> Result<Name> {
    Name::new(s).ok_or_else(|| format!("invalid_name: {s}"))
}
fn tyname(s: &str) -> Result<TypeName> {
    TypeName::new(s).ok_or_else(|| format!("invalid_type_name: {s}"))
}
fn type_id(s: &str) -> Result<TypeId> {
    TypeId::parse(s).ok_or_else(|| format!("invalid_type_id: {s}"))
}
fn names(values: &[String]) -> Result<Vec<Name>> {
    values.iter().map(|s| name(s)).collect()
}
fn raw_names(values: &[Name]) -> Vec<String> {
    values.iter().map(|s| s.as_str().into()).collect()
}
fn opt_name(value: &Option<String>) -> Result<Option<Name>> {
    value.as_deref().map(name).transpose()
}
fn raw_name(value: &Option<Name>) -> Option<String> {
    value.as_ref().map(|n| n.as_str().into())
}
fn unit(s: &str, units: &UnitTable) -> Result<Unit> {
    units
        .lookup(s)
        .cloned()
        .ok_or_else(|| format!("unknown_unit: {s}"))
}
fn quantity(s: &str, units: &UnitTable) -> Result<Quantity> {
    Quantity::parse(s, units).map_err(|_| format!("invalid_quantity:{s}"))
}
fn origin(s: &str) -> Result<Origin> {
    Origin::parse(s).ok_or_else(|| format!("unknown_origin: {s}"))
}
fn effect(s: &str) -> Result<EffectClass> {
    EffectClass::parse(s).ok_or_else(|| format!("unknown_effect: {s}"))
}
fn class(s: &str) -> Result<cat::ReadingClass> {
    match s {
        "event" => Ok(cat::ReadingClass::Event),
        "level" => Ok(cat::ReadingClass::Level),
        _ => Err(format!("unknown_reading_class: {s}")),
    }
}
fn class_word(c: cat::ReadingClass) -> String {
    match c {
        cat::ReadingClass::Event => "event",
        cat::ReadingClass::Level => "level",
    }
    .into()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StaticInput {
    units: Vec<UnitSet>,
    pins: Vec<(String, u32)>,
    devices: Vec<Device>,
    commands: Vec<Callable>,
    vendors: Vec<Vendor>,
    conflicts: Vec<Conflict>,
    profile: Option<ProfileBindings>,
    pub unavailable: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct UnitSet {
    pack: String,
    units: Vec<(String, String, String)>,
}

pub struct Bindings {
    pub registry: cat::Registry,
    pub profile: Option<hbs_bench::DutProfile>,
    pub unavailable: Vec<String>,
}
impl Snapshot {
    pub fn bindings(&self) -> Result<Bindings> {
        let data = self.static_input.as_ref().ok_or("static_input_missing")?;
        let mut declared = Vec::new();
        for set in &data.units {
            let units = set
                .units
                .iter()
                .map(|(s, d, f)| {
                    Ok(UnitDecl {
                        symbol: s.clone(),
                        dimension: d.clone(),
                        factor: Decimal::parse(f).map_err(|_| format!("invalid_factor:{f}"))?,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            declared.push((tyname(&set.pack)?, units));
        }
        let refs = declared
            .iter()
            .map(|(p, u)| (p, u.as_slice()))
            .collect::<Vec<_>>();
        let (units, problems) = UnitTable::product().with_units(&refs);
        if !problems.is_empty() {
            return Err("invalid_unit_declarations".into());
        }
        let profile = data
            .profile
            .as_ref()
            .map(|p| p.restore(self, &units))
            .transpose()?;
        if self.selected_profile.is_some() != profile.is_some() {
            return Err("selected_profile_mismatch".into());
        }
        let types = data
            .devices
            .iter()
            .map(|d| d.restore(&units))
            .collect::<Result<Vec<_>>>()?;
        let cmd = data
            .commands
            .iter()
            .map(|c| c.restore(&units))
            .collect::<Result<Vec<_>>>()?;
        let pins = data
            .pins
            .iter()
            .map(|(n, m)| Ok((tyname(n)?, *m)))
            .collect::<Result<Vec<_>>>()?;
        let vendors = cat::VendorSet {
            actions: data
                .vendors
                .iter()
                .map(|v| v.restore(&units))
                .collect::<Result<Vec<_>>>()?,
            conflicts: data
                .conflicts
                .iter()
                .map(Conflict::restore)
                .collect::<Result<Vec<_>>>()?,
        };
        let reg = cat::Registry::from_static_declarations(types, units, pins, cmd, vendors)
            .map_err(|_| "invalid_static_registry")?;
        Ok(Bindings {
            registry: reg,
            profile,
            unavailable: data.unavailable.clone(),
        })
    }
}
impl StaticInput {
    pub(super) fn capture(reg: &cat::Registry, profile: Option<&hbs_bench::DutProfile>) -> Self {
        let mut sets = BTreeMap::<String, Vec<_>>::new();
        for (pack, d) in reg.pack_units() {
            // Only units actually admitted to this registry can influence queries.
            if reg.units().lookup(&d.symbol).is_some_and(|u| {
                u.factor == d.factor
                    && reg.units().dimension_name(&u.dimension) == Some(d.dimension.as_str())
            }) {
                sets.entry(pack.as_str().into()).or_default().push((
                    d.symbol.clone(),
                    d.dimension.clone(),
                    d.factor.to_string(),
                ));
            }
        }
        let units = sets
            .into_iter()
            .map(|(pack, units)| UnitSet { pack, units })
            .collect();
        let mut unavailable = Vec::new();
        let devices = reg
            .types()
            .iter()
            .filter_map(|t| match Device::capture(t, reg.units()) {
                Ok(d) => Some(d),
                Err(why) => {
                    unavailable.push(format!("{}: {why}", t.id));
                    None
                }
            })
            .collect();
        let commands = reg
            .commands()
            .iter()
            .filter(|c| {
                matches!(
                    c.kind,
                    cat::CommandKind::Code { .. } | cat::CommandKind::Group
                )
            })
            .filter_map(|c| match Callable::capture(c, reg.units()) {
                Ok(c) => Some(c),
                Err(e) => {
                    unavailable.push(format!("{}: {e}", c.id.as_text()));
                    None
                }
            })
            .collect();
        let vendors = reg
            .vendors()
            .actions
            .iter()
            .filter_map(|v| match Vendor::capture(v, reg.units()) {
                Ok(v) => Some(v),
                Err(e) => {
                    unavailable.push(format!("{}.{}: {e}", v.vendor.as_str(), v.action.as_str()));
                    None
                }
            })
            .collect();
        Self {
            units,
            pins: reg
                .pins()
                .iter()
                .map(|(n, v)| (n.as_str().into(), *v))
                .collect(),
            devices,
            commands,
            vendors,
            conflicts: reg
                .vendors()
                .conflicts
                .iter()
                .map(Conflict::capture)
                .collect(),
            profile: profile.map(ProfileBindings::capture),
            unavailable,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum FieldType {
    Data,
    DataRate,
    Scalar(String),
    Quantity(String),
    Role(String),
    Enum(Vec<String>),
    /// A code command's parameter of any dimension (ADR 0059).
    AnyQuantity,
    /// A code command's parameter or output that follows the dimension of the named parameter.
    Like(String),
    /// A code command's output in the unit of the named `unit` parameter.
    LikeUnit(String),
}
impl FieldType {
    fn capture(t: &ValueType, units: &UnitTable) -> Result<Self> {
        Ok(match t {
            ValueType::Quantity(Dimension::Data) => Self::Data,
            ValueType::Quantity(Dimension::DataRate) => Self::DataRate,
            ValueType::Quantity(d) => {
                Self::Quantity(units.dimension_name(d).ok_or("unknown_dimension")?.into())
            }
            ValueType::Enum(v) => Self::Enum(raw_names(v)),
            ValueType::Role(n) => Self::Role(n.as_str().into()),
            ValueType::Unit => Self::Scalar("unit".into()),
            ValueType::AnyQuantity => Self::AnyQuantity,
            ValueType::Like(n) => Self::Like(n.as_str().into()),
            ValueType::LikeUnit(n) => Self::LikeUnit(n.as_str().into()),
            ValueType::Bool
            | ValueType::Int
            | ValueType::Text
            | ValueType::Bytes
            | ValueType::Address
            | ValueType::Path
            | ValueType::Image => Self::Scalar(t.declaration(units)),
            _ => return Err("unknown_declared_type".into()),
        })
    }
    fn restore(&self, units: &UnitTable) -> Result<ValueType> {
        match self {
            Self::Data => Ok(ValueType::Quantity(Dimension::Data)),
            Self::DataRate => Ok(ValueType::Quantity(Dimension::DataRate)),
            Self::Quantity(d) => units
                .dimension_named(d)
                .map(ValueType::Quantity)
                .ok_or_else(|| format!("unknown_dimension: {d}")),
            Self::Enum(v) => Ok(ValueType::Enum(names(v)?)),
            Self::Role(n) => Ok(ValueType::Role(tyname(n)?)),
            Self::AnyQuantity => Ok(ValueType::AnyQuantity),
            Self::Like(n) => Ok(ValueType::Like(name(n)?)),
            Self::LikeUnit(n) => Ok(ValueType::LikeUnit(name(n)?)),
            Self::Scalar(s) if s == "unit" => Ok(ValueType::Unit),
            Self::Scalar(s) => {
                cat::read_type_word(s, units).map_err(|_| format!("invalid_type:{s}"))
            }
        }
    }
}
impl DeclaredValue {
    fn static_value(v: &Value) -> Result<Self> {
        match super::project::declared(v) {
            Self::Withheld => Err("default_or_range_withheld".into()),
            v => Ok(v),
        }
    }
    fn restore(&self, units: &UnitTable) -> Result<Value> {
        Ok(match self {
            Self::Text(s) => Value::Text(s.clone()),
            Self::Integer(n) => Value::Int(n.parse().map_err(|_| "invalid_integer")?),
            Self::Boolean(b) => Value::Bool(*b),
            Self::Quantity(s) => Value::Quantity(quantity(s, units)?),
            Self::Word(s) => Value::Word(name(s)?),
            Self::Unit(s) => Value::Unit(unit(s, units)?),
            Self::Role(s) => Value::Role(name(s)?),
            Self::Bytes(b) => Value::Bytes(b.clone()),
            Self::Withheld => return Err("declaration_withheld".into()),
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Argument {
    name: String,
    ty: FieldType,
    limit: Option<String>,
    required: bool,
    primary: bool,
    default: Option<DeclaredValue>,
    range: Option<[DeclaredValue; 2]>,
    filter: Option<String>,
}
impl Argument {
    fn capture(p: &cat::Param, u: &UnitTable) -> Result<Self> {
        Ok(Self {
            name: p.name.as_str().into(),
            ty: FieldType::capture(&p.value_type, u)?,
            limit: raw_name(&p.limit),
            required: p.required,
            primary: p.primary,
            default: p
                .default
                .as_ref()
                .map(DeclaredValue::static_value)
                .transpose()?,
            range: p
                .range
                .as_ref()
                .map(|(a, b)| {
                    Ok::<_, String>([
                        DeclaredValue::static_value(a)?,
                        DeclaredValue::static_value(b)?,
                    ])
                })
                .transpose()?,
            filter: raw_name(&p.filter),
        })
    }
    fn restore(&self, u: &UnitTable) -> Result<cat::Param> {
        Ok(cat::Param {
            name: name(&self.name)?,
            value_type: self.ty.restore(u)?,
            limit: opt_name(&self.limit)?,
            required: self.required,
            primary: self.primary,
            default: self.default.as_ref().map(|v| v.restore(u)).transpose()?,
            range: self
                .range
                .as_ref()
                .map(|[a, b]| Ok::<_, String>((a.restore(u)?, b.restore(u)?)))
                .transpose()?,
            filter: opt_name(&self.filter)?,
            help: None,
        })
    }
}
fn arguments(v: &[cat::Param], u: &UnitTable) -> Result<Vec<Argument>> {
    v.iter().map(|p| Argument::capture(p, u)).collect()
}
fn params(v: &[Argument], u: &UnitTable) -> Result<Vec<cat::Param>> {
    v.iter().map(|p| p.restore(u)).collect()
}

mod callable;
use callable::{Callable, Conflict, Vendor};
