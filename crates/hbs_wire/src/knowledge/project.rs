//! Copy only public declarations into the conversation snapshot.
use super::{DeclaredValue, Entry, Output, Parameter, Snapshot, VERSION};
use hbs_bench::{DutProfile, VarValue};
use hbs_catalog::{CommandDef, CommandKind, Effects, ReadingClass, RegistrySnapshot};
use hbs_schema::{Name, UnitTable, Value};
use std::collections::BTreeMap;

/// The caller supplies the result of resolving each role, never the bench or
/// device object. An absent result is unknown, a negative one is unbound.
pub fn project(
    registry: &RegistrySnapshot,
    dut: Option<&DutProfile>,
    bindings: &BTreeMap<Name, bool>,
) -> Snapshot {
    let mut entries = Vec::new();
    for ty in registry.registry.types() {
        entries.push(Entry::DeviceType {
            id: ty.id.to_string(),
            title: ty.title.clone(),
            help: ty.help.clone(),
            groups: names(&ty.groups),
        });
    }
    for cmd in registry.registry.commands() {
        entries.push(command(cmd, registry.registry.units()));
    }
    if let Some(dut) = dut {
        for role in &dut.roles {
            entries.push(Entry::Role {
                name: role.name.as_str().into(),
                device_type: role.type_name.as_str().into(),
                needs: names(&role.needs),
                bound: bindings.get(&role.name).copied(),
            });
        }
        for limit in &dut.limits {
            entries.push(Entry::Limit {
                name: limit.name.as_str().into(),
                minimum: limit.min.as_ref().map(ToString::to_string),
                maximum: limit.max.to_string(),
            });
        }
        for rail in &dut.rails {
            entries.push(Entry::Rail {
                name: rail.name.as_str().into(),
                nominal: rail.nominal.to_string(),
                minimum: rail.min.to_string(),
                maximum: rail.max.to_string(),
                max_current: rail.max_current.to_string(),
            });
        }
        for feature in &dut.features {
            entries.push(Entry::Feature {
                name: feature.as_str().into(),
            });
        }
        for var in &dut.vars {
            let v = match &var.value {
                VarValue::Quantity(q) => DeclaredValue::Quantity(q.to_string()),
                VarValue::Text(t) => DeclaredValue::Text(t.clone()),
                VarValue::Bool(b) => DeclaredValue::Boolean(*b),
                VarValue::Int(i) => DeclaredValue::Integer(i.to_string()),
            };
            entries.push(Entry::Variable {
                name: var.name.as_str().into(),
                value: v,
            });
        }
    }
    Snapshot {
        snapshot_version: VERSION,
        registry_generation: registry.generation.0,
        registry_digest: registry.content.as_str().into(),
        selected_profile: dut.map(|p| p.name.as_str().into()),
        entries,
        static_input: Some(super::StaticInput::capture(&registry.registry, dut)),
    }
}
fn names(values: &[Name]) -> Vec<String> {
    values.iter().map(|n| n.as_str().into()).collect()
}
pub(super) fn declared(value: &Value) -> DeclaredValue {
    match value {
        Value::Quantity(q) => DeclaredValue::Quantity(q.to_string()),
        Value::Int(i) => DeclaredValue::Integer(i.to_string()),
        Value::Bool(b) => DeclaredValue::Boolean(*b),
        Value::Text(s) => DeclaredValue::Text(s.clone()),
        Value::Word(n) => DeclaredValue::Word(n.as_str().into()),
        Value::Unit(u) => DeclaredValue::Unit(u.symbol.clone()),
        Value::Role(n) => DeclaredValue::Role(n.as_str().into()),
        Value::Bytes(b) => DeclaredValue::Bytes(b.clone()),
        Value::Address(_) | Value::Path(_) => DeclaredValue::Withheld,
        _ => DeclaredValue::Withheld,
    }
}
fn command(cmd: &CommandDef, units: &UnitTable) -> Entry {
    let category = match &cmd.kind {
        CommandKind::Member { reading: true, .. } => "reading",
        CommandKind::Member { reading: false, .. } => "verb",
        CommandKind::Code { .. } => "code",
        CommandKind::Group => "group",
        CommandKind::Keyword(_) => "keyword",
        _ => "unknown",
    };
    let (effects, unresolved_effect_lines) = match &cmd.effects {
        Effects::Declared(e) | Effects::Derived(e) => (
            e.iter().map(|class| class.as_str().into()).collect(),
            vec![],
        ),
        Effects::NotDerivable { lines } => (vec![], lines.clone()),
    };
    let parameters = cmd
        .params
        .iter()
        .map(|p| Parameter {
            name: p.name.as_str().into(),
            value_type: p.value_type.declaration(units),
            required: p.required,
            primary: p.primary,
            limit: p.limit.as_ref().map(|n| n.as_str().into()),
            help: p.help.clone(),
            default: p.default.as_ref().map(declared),
            range: p.range.as_ref().map(|(a, b)| [declared(a), declared(b)]),
        })
        .collect();
    let outputs = cmd
        .outputs
        .iter()
        .map(|o| Output {
            name: o.name.as_str().into(),
            value_type: o.value_type.declaration(units),
            unit: o.unit.as_ref().map(|u| u.symbol.clone()),
            origin: o.origin.map(|o| o.as_str().into()),
            class: o.class.map(|v| {
                match v {
                    ReadingClass::Level => "level",
                    ReadingClass::Event => "event",
                }
                .into()
            }),
        })
        .collect();
    Entry::Command {
        id: cmd.id.as_text(),
        category: category.into(),
        title: cmd.title.clone(),
        help: cmd.help.clone(),
        parameters,
        outputs,
        needs_groups: names(&cmd.needs_groups),
        effects,
        unresolved_effect_lines,
    }
}
