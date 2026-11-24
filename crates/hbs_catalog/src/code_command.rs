//! Resolve the values in an external command declaration against the selected packs' units.
use crate::{
    CatalogKind, CommandDef, CommandId, CommandKind, CommandOrigin, Effects, Output, Param,
    ReadingClass, read_type_word, read_typed_range, read_typed_value,
};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, EffectClass, Layer, Name, Origin, Severity,
    Spanned, TreeKind, TypeId, TypeName, UnitTable, ValueType,
};
use hbs_text::ByteRange;
use std::{collections::BTreeSet, sync::Arc};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeParameter {
    pub name: Name,
    pub declared: Spanned<String>,
    pub range: Option<Spanned<String>>,
    pub default: Option<Spanned<String>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeOutput {
    pub name: Name,
    pub unit: Option<String>,
    pub origin: Origin,
    pub class: Spanned<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeDeclaration {
    pub id: Spanned<String>,
    pub roles: Vec<(Name, TypeName)>,
    pub params: Vec<CodeParameter>,
    pub outputs: Vec<CodeOutput>,
    pub effects: Vec<EffectClass>,
    pub host_only: bool,
    pub source: Arc<str>,
}
fn finding(range: ByteRange, kind: &'static str, text: &str) -> Box<Diagnostic> {
    Box::new(Diagnostic {
        translation: None,
        severity: Severity::Error,
        layer: Layer::Binding,
        kind: DiagnosticKind(kind),
        range,
        message: text.into(),
        data: DiagnosticData::None,
    })
}
fn parameter(name: &Name, value_type: ValueType) -> Param {
    Param {
        name: name.clone(),
        value_type,
        required: true,
        default: None,
        range: None,
        primary: false,
        limit: None,
        filter: None,
        help: None,
    }
}
impl CodeDeclaration {
    pub(crate) fn bind(
        &self,
        owner: &TypeName,
        units: &UnitTable,
    ) -> Result<CommandDef, Box<Diagnostic>> {
        let Some(ty) = TypeId::parse(&self.id.value) else {
            return Err(finding(self.id.range, "command-id", &self.id.value));
        };
        let mut names = BTreeSet::new();
        let mut params = Vec::new();
        for (role, kind) in &self.roles {
            if !names.insert(role) {
                return Err(finding(self.id.range, "arg-duplicate", role.as_str()));
            }
            params.push(parameter(role, ValueType::Role(kind.clone())));
        }
        for p in &self.params {
            if !names.insert(&p.name) {
                return Err(finding(p.declared.range, "arg-duplicate", p.name.as_str()));
            }
            let fail = |value: &Spanned<String>, k: CatalogKind| {
                finding(value.range, k.as_str(), &value.value)
            };
            let ty = read_type_word(&p.declared.value, units).map_err(|k| fail(&p.declared, k))?;
            let mut param = parameter(&p.name, ty);
            param.range = p
                .range
                .as_ref()
                .map(|r| {
                    read_typed_range(&r.value, &param.value_type, units).map_err(|k| fail(r, k))
                })
                .transpose()?;
            param.default = p
                .default
                .as_ref()
                .map(|v| {
                    read_typed_value(&TreeKind::Text(v.value.clone()), &param.value_type, units)
                        .map_err(|k| fail(v, k))
                })
                .transpose()?;
            param.required = param.default.is_none();
            params.push(param);
        }
        let mut outputs = Vec::new();
        for output in &self.outputs {
            let symbol = output
                .unit
                .as_deref()
                .ok_or_else(|| finding(self.id.range, "unit-missing", output.name.as_str()))?;
            let unit = units
                .lookup(symbol)
                .ok_or_else(|| finding(self.id.range, "unit-unknown", symbol))?;
            let class = match output.class.value.as_str() {
                "level" => ReadingClass::Level,
                "event" => ReadingClass::Event,
                other => return Err(finding(output.class.range, "reading-class", other)),
            };
            outputs.push(Output {
                name: output.name.clone(),
                value_type: ValueType::Quantity(unit.dimension.clone()),
                unit: Some(unit.clone()),
                origin: Some(output.origin),
                class: Some(class),
            });
        }
        Ok(CommandDef {
            id: CommandId {
                name: ty.name,
                major: Some(ty.major),
            },
            kind: CommandKind::Code {
                roles: self.roles.clone(),
                host_only: self.host_only,
            },
            origin: CommandOrigin::Pack(owner.clone()),
            title: None,
            help: None,
            params,
            needs_groups: Vec::new(),
            timing: None,
            typical: None,
            poll_period: None,
            effects: Effects::Declared(self.effects.clone()),
            pair: None,
            outputs,
        })
    }
}
