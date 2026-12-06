//! Resolve the values in an external command declaration against the selected packs' units.
//!
//! Contract change P2-C (ADR 0059, package CALC-N1) widens the declaration: a parameter may
//! follow the call (`quantity`, `like:<parameter>`), an output may be typed or follow a parameter
//! (`type`, `like`, `like_unit`), and an output may be computed (`origin = "computed"`), which
//! takes no device (`hbs_catalog.md`, "넓힌 코드 명령").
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

/// The type word of a parameter that takes a quantity of any dimension (ADR 0059).
const ANY_QUANTITY: &str = "quantity";
/// The prefix of the type word of a parameter that follows another's dimension (ADR 0059).
const LIKE: &str = "like:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeParameter {
    pub name: Name,
    pub declared: Spanned<String>,
    pub range: Option<Spanned<String>>,
    pub default: Option<Spanned<String>>,
}

/// What an output of a code command is, as the manifest wrote it (`hbs_bench.md` 35): exactly
/// one of `unit`, `type`, `like` and `like_unit`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodeOutputKind {
    /// `unit = "<symbol>"`.
    Unit(String),
    /// `type = "<word>"`: `int`, `bool`, `text` or an enumeration.
    Type(Spanned<String>),
    /// `like = "<parameter>"`.
    Like(Spanned<Name>),
    /// `like_unit = "<parameter>"`.
    LikeUnit(Spanned<Name>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeOutput {
    pub name: Name,
    /// `None` when the manifest wrote none of the four keys (`unit-missing`).
    pub kind: Option<CodeOutputKind>,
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
/// A finding whose words are the word the manifest wrote (a name, a symbol, a type word, an id):
/// the pack's own text, as written, in both languages (`ux.md` 13.1).
fn finding(range: ByteRange, kind: &'static str, text: &str) -> Box<Diagnostic> {
    Box::new(Diagnostic::paired(
        Severity::Error,
        Layer::Binding,
        DiagnosticKind(kind),
        range,
        hbs_schema::language::LocalizedText::raw(text.to_owned()),
        DiagnosticData::None,
    ))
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

/// Whether a parameter of this type takes a quantity, which a `like` may follow.
fn quantity(value_type: &ValueType) -> bool {
    matches!(
        value_type,
        ValueType::Quantity(_) | ValueType::AnyQuantity | ValueType::Like(_)
    )
}

/// The type of a code command's parameter: `quantity`, `like:<parameter>` (held against the
/// other parameters once all are read), or a type word of section 27.
fn parameter_type(
    declared: &Spanned<String>,
    units: &UnitTable,
) -> Result<ValueType, Box<Diagnostic>> {
    let word = declared.value.as_str();
    if word == ANY_QUANTITY {
        return Ok(ValueType::AnyQuantity);
    }
    if let Some(followed) = word.strip_prefix(LIKE) {
        return Name::new(followed)
            .map(ValueType::Like)
            .ok_or_else(|| finding(declared.range, CatalogKind::LikeUnknown.as_str(), word));
    }
    read_type_word(word, units).map_err(|kind| finding(declared.range, kind.as_str(), word))
}

/// `like-unknown` for a `like:<a>` parameter whose `a` is not a quantity parameter of the
/// command, is itself, or leads back to it by following `like:` (`hbs_catalog.md`, "넓힌 코드
/// 명령").
fn follows_a_quantity(params: &[Param], start: &Name) -> bool {
    let mut seen: Vec<&Name> = vec![start];
    let mut at = start;
    loop {
        let Some(param) = params.iter().find(|p| &p.name == at) else {
            return false;
        };
        match &param.value_type {
            ValueType::Like(next) => {
                if seen.contains(&next) {
                    return false;
                }
                let Some(target) = params.iter().find(|p| &p.name == next) else {
                    return false;
                };
                if !quantity(&target.value_type) {
                    return false;
                }
                seen.push(next);
                at = next;
            }
            _ => return quantity(&param.value_type),
        }
    }
}

/// The type of an output's value, its unit when the declaration fixes one, held against the
/// command's parameters.
fn output_type(
    id: &Spanned<String>,
    output: &CodeOutput,
    params: &[Param],
    units: &UnitTable,
) -> Result<(ValueType, Option<hbs_schema::Unit>), Box<Diagnostic>> {
    let param = |name: &Name| params.iter().find(|p| &p.name == name);
    match &output.kind {
        None => Err(finding(
            id.range,
            CatalogKind::UnitMissing.as_str(),
            output.name.as_str(),
        )),
        Some(CodeOutputKind::Unit(symbol)) => {
            let unit = units
                .lookup(symbol)
                .ok_or_else(|| finding(id.range, CatalogKind::UnitUnknown.as_str(), symbol))?;
            Ok((
                ValueType::Quantity(unit.dimension.clone()),
                Some(unit.clone()),
            ))
        }
        Some(CodeOutputKind::Type(word)) => {
            let typed = match word.value.as_str() {
                "int" => Some(ValueType::Int),
                "bool" => Some(ValueType::Bool),
                "text" => Some(ValueType::Text),
                other => match read_type_word(other, units) {
                    Ok(ValueType::Enum(words)) => Some(ValueType::Enum(words)),
                    _ => None,
                },
            };
            typed
                .map(|t| (t, None))
                .ok_or_else(|| finding(word.range, CatalogKind::ValueType.as_str(), &word.value))
        }
        Some(CodeOutputKind::Like(name)) => match param(&name.value) {
            Some(p) if quantity(&p.value_type) => Ok((ValueType::Like(name.value.clone()), None)),
            _ => Err(finding(
                name.range,
                CatalogKind::LikeUnknown.as_str(),
                name.value.as_str(),
            )),
        },
        Some(CodeOutputKind::LikeUnit(name)) => match param(&name.value) {
            Some(p) if p.value_type == ValueType::Unit => {
                Ok((ValueType::LikeUnit(name.value.clone()), None))
            }
            _ => Err(finding(
                name.range,
                CatalogKind::LikeUnknown.as_str(),
                name.value.as_str(),
            )),
        },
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
            let ty = parameter_type(&p.declared, units)?;
            // A following parameter has no dimension before the call: it takes no range and no
            // default (`hbs_catalog.md`, "넓힌 코드 명령").
            if matches!(ty, ValueType::AnyQuantity | ValueType::Like(_))
                && let Some(written) = p.range.as_ref().or(p.default.as_ref())
            {
                return Err(fail(written, CatalogKind::ValueType));
            }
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
        for (declared, param) in self.params.iter().zip(params.iter().skip(self.roles.len())) {
            if matches!(param.value_type, ValueType::Like(_))
                && !follows_a_quantity(&params, &param.name)
            {
                return Err(finding(
                    declared.declared.range,
                    CatalogKind::LikeUnknown.as_str(),
                    &declared.declared.value,
                ));
            }
        }
        let mut outputs = Vec::new();
        for output in &self.outputs {
            let (value_type, unit) = output_type(&self.id, output, &params, units)?;
            let class = match output.class.value.as_str() {
                "level" => ReadingClass::Level,
                "event" => ReadingClass::Event,
                other => return Err(finding(output.class.range, "reading-class", other)),
            };
            outputs.push(Output {
                name: output.name.clone(),
                value_type,
                unit,
                origin: Some(output.origin),
                class: Some(class),
            });
        }
        // ADR 0059: the outputs of one command are all computed or none is; a computed command
        // reaches no device, so it declares no role and no effect.
        let computed = self
            .outputs
            .iter()
            .filter(|output| output.origin == Origin::Computed)
            .count();
        if computed != 0 && computed != self.outputs.len() {
            return Err(finding(
                self.id.range,
                CatalogKind::ComputedMixed.as_str(),
                &self.id.value,
            ));
        }
        if computed != 0 && (!self.roles.is_empty() || !self.effects.is_empty()) {
            return Err(finding(
                self.id.range,
                CatalogKind::ComputedReachesDevice.as_str(),
                &self.id.value,
            ));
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

/// Whether every output of the command is computed (ADR 0059): a computed command, which takes
/// no role and no effect, and whose callbacks the host refuses. A command without outputs is
/// not one.
pub fn is_computed(def: &CommandDef) -> bool {
    !def.outputs.is_empty()
        && def
            .outputs
            .iter()
            .all(|output| output.origin == Some(Origin::Computed))
}
