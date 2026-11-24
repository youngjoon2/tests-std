use super::device::Timing;
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Kind {
    Group,
    Code {
        roles: Vec<(String, String)>,
        host_only: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Source {
    Type(String),
    Pack(String),
    ProjectFile,
    DutProcedure,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Effects {
    Declared(Vec<String>),
    Derived(Vec<String>),
    Unresolved(Vec<u32>),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Output {
    name: String,
    ty: FieldType,
    unit: Option<String>,
    origin: Option<String>,
    class: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Callable {
    name: String,
    major: Option<u32>,
    kind: Kind,
    source: Source,
    params: Vec<Argument>,
    groups: Vec<String>,
    timing: Option<Timing>,
    typical: Option<u64>,
    poll_period: Option<u64>,
    effects: Effects,
    pair: Option<String>,
    outputs: Vec<Output>,
}
impl Callable {
    pub(super) fn capture(c: &cat::CommandDef, u: &UnitTable) -> Result<Self> {
        let kind = match &c.kind {
            cat::CommandKind::Group => Kind::Group,
            cat::CommandKind::Code { roles, host_only } => Kind::Code {
                roles: roles
                    .iter()
                    .map(|(n, t)| (n.as_str().into(), t.as_str().into()))
                    .collect(),
                host_only: *host_only,
            },
            _ => return Err("Unsupported callable kind".into()),
        };
        let source = match &c.origin {
            cat::CommandOrigin::Type(t) => Source::Type(t.to_string()),
            cat::CommandOrigin::Pack(p) => Source::Pack(p.as_str().into()),
            cat::CommandOrigin::ProjectFile => Source::ProjectFile,
            cat::CommandOrigin::DutProcedure => Source::DutProcedure,
        };
        let words = |v: &[EffectClass]| v.iter().map(|e| e.as_str().to_owned()).collect();
        let effects = match &c.effects {
            cat::Effects::Declared(v) => Effects::Declared(words(v)),
            cat::Effects::Derived(v) => Effects::Derived(words(v)),
            cat::Effects::NotDerivable { lines } => Effects::Unresolved(lines.clone()),
        };
        Ok(Self {
            name: c.id.name.as_str().into(),
            major: c.id.major,
            kind,
            source,
            params: arguments(&c.params, u)?,
            groups: raw_names(&c.needs_groups),
            timing: c.timing.as_ref().map(Timing::capture),
            typical: c.typical.map(|n| n.0),
            poll_period: c.poll_period.map(|n| n.0),
            effects,
            pair: raw_name(&c.pair),
            outputs: c
                .outputs
                .iter()
                .map(|o| {
                    Ok(Output {
                        name: o.name.as_str().into(),
                        ty: FieldType::capture(&o.value_type, u)?,
                        unit: o.unit.as_ref().map(|u| u.symbol.clone()),
                        origin: o.origin.map(|v| v.as_str().into()),
                        class: o.class.map(class_word),
                    })
                })
                .collect::<Result<_>>()?,
        })
    }
    pub(super) fn restore(&self, u: &UnitTable) -> Result<cat::CommandDef> {
        let kind = match &self.kind {
            Kind::Group => cat::CommandKind::Group,
            Kind::Code { roles, host_only } => cat::CommandKind::Code {
                roles: roles
                    .iter()
                    .map(|(n, t)| Ok((name(n)?, tyname(t)?)))
                    .collect::<Result<_>>()?,
                host_only: *host_only,
            },
        };
        let source = match &self.source {
            Source::Type(t) => cat::CommandOrigin::Type(type_id(t)?),
            Source::Pack(p) => cat::CommandOrigin::Pack(tyname(p)?),
            Source::ProjectFile => cat::CommandOrigin::ProjectFile,
            Source::DutProcedure => cat::CommandOrigin::DutProcedure,
        };
        let classes = |v: &[String]| v.iter().map(|s| effect(s)).collect::<Result<Vec<_>>>();
        let effects = match &self.effects {
            Effects::Declared(v) => cat::Effects::Declared(classes(v)?),
            Effects::Derived(v) => cat::Effects::Derived(classes(v)?),
            Effects::Unresolved(lines) => cat::Effects::NotDerivable {
                lines: lines.clone(),
            },
        };
        Ok(cat::CommandDef {
            id: cat::CommandId {
                name: tyname(&self.name)?,
                major: self.major,
            },
            kind,
            origin: source,
            title: None,
            help: None,
            params: params(&self.params, u)?,
            needs_groups: names(&self.groups)?,
            timing: self.timing.as_ref().map(Timing::restore).transpose()?,
            typical: self.typical.map(Nanos),
            poll_period: self.poll_period.map(Nanos),
            effects,
            pair: opt_name(&self.pair)?,
            outputs: self
                .outputs
                .iter()
                .map(|o| {
                    Ok(cat::Output {
                        name: name(&o.name)?,
                        value_type: o.ty.restore(u)?,
                        unit: o.unit.as_deref().map(|s| unit(s, u)).transpose()?,
                        origin: o.origin.as_deref().map(origin).transpose()?,
                        class: o.class.as_deref().map(class).transpose()?,
                    })
                })
                .collect::<Result<_>>()?,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Vendor {
    pack: String,
    driver: String,
    device_type: String,
    vendor: String,
    action: String,
    params: Vec<Argument>,
}
impl Vendor {
    pub(super) fn capture(v: &cat::VendorDeclaration, u: &UnitTable) -> Result<Self> {
        Ok(Self {
            pack: v.pack.as_str().into(),
            driver: v.driver.as_str().into(),
            device_type: v.device_type.to_string(),
            vendor: v.vendor.as_str().into(),
            action: v.action.as_str().into(),
            params: arguments(&v.params, u)?,
        })
    }
    pub(super) fn restore(&self, u: &UnitTable) -> Result<cat::VendorDeclaration> {
        Ok(cat::VendorDeclaration {
            pack: tyname(&self.pack)?,
            driver: tyname(&self.driver)?,
            device_type: type_id(&self.device_type)?,
            vendor: name(&self.vendor)?,
            action: name(&self.action)?,
            params: params(&self.params, u)?,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Conflict {
    device_type: String,
    vendor: String,
    action: String,
    packs: Vec<String>,
}
impl Conflict {
    pub(super) fn capture(c: &cat::VendorConflict) -> Self {
        Self {
            device_type: c.device_type.to_string(),
            vendor: c.vendor.as_str().into(),
            action: c.action.as_str().into(),
            packs: c.packs.iter().map(|p| p.as_str().into()).collect(),
        }
    }
    pub(super) fn restore(&self) -> Result<cat::VendorConflict> {
        Ok(cat::VendorConflict {
            device_type: type_id(&self.device_type)?,
            vendor: name(&self.vendor)?,
            action: name(&self.action)?,
            packs: self
                .packs
                .iter()
                .map(|p| tyname(p))
                .collect::<Result<_>>()?,
        })
    }
}
