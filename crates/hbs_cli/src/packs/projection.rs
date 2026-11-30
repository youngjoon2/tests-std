//! Only declared schemas become conformance test cases; generated profile roles have no
//! actual device address and are passed to the existing independent simulator.
use hbs_catalog::{DeviceType, ReadingClass, SafeDecl};
use hbs_link::{FieldDeclaration, ReadingDeclaration, conformance as c};
use hbs_schema::{Decimal, Name, Origin, Quantity, TreeKind, UnitTable, Value, ValueType};

pub(super) fn params(
    params: &[hbs_catalog::Param],
    units: &UnitTable,
) -> Result<Vec<c::Parameter>, String> {
    params
        .iter()
        .map(|param| {
            let test_value = if param.required && param.default.is_none() && param.range.is_none() {
                match &param.value_type {
                    ValueType::Int => Some(Value::Int(1)),
                    ValueType::Bytes => Some(Value::Bytes(vec![0, 255])),
                    ValueType::Quantity(dimension) => {
                        let one = Decimal::parse("1").map_err(|_| {
                            crate::presentation::label(
                                "the test stimulus 1 is not a decimal",
                                "시험 자극 1이 십진수가 아니다",
                            )
                            .to_owned()
                        })?;
                        units
                            .units()
                            .iter()
                            .find(|unit| &unit.dimension == dimension && unit.factor == one)
                            .map(|unit| {
                                Value::Quantity(Quantity {
                                    value: one,
                                    unit: unit.clone(),
                                })
                            })
                    }
                    _ => None,
                }
            } else {
                None
            };
            Ok(c::Parameter {
                name: param.name.clone(),
                value_type: param.value_type.clone(),
                required: param.required,
                default: param.default.clone(),
                range: param.range.clone(),
                test_value,
            })
        })
        .collect()
}

pub(super) fn schemas(
    params: &[hbs_bench::ParamSchema],
    units: &UnitTable,
) -> Result<Vec<c::Parameter>, String> {
    params
        .iter()
        .map(|param| {
            // The catalog's spelling of each fault (`CatalogKind::as_str`), not its `Debug` form
            // (package FU3-ENG E4).
            let value_type = hbs_catalog::read_type_word(&param.type_word.value, units)
                .map_err(|error| format!("{}: {}", param.name.as_str(), error.as_str()))?;
            let default = param
                .default
                .as_ref()
                .map(|value| {
                    hbs_catalog::read_setting_value(
                        &TreeKind::Text(value.value.clone()),
                        &value_type,
                        units,
                    )
                })
                .transpose()
                .map_err(|error| format!("{} default: {}", param.name.as_str(), error.as_str()))?;
            let range = param
                .range
                .as_ref()
                .map(|value| hbs_catalog::read_typed_range(&value.value, &value_type, units))
                .transpose()
                .map_err(|error| format!("{} range: {}", param.name.as_str(), error.as_str()))?;
            Ok(c::Parameter {
                name: param.name.clone(),
                value_type,
                required: default.is_none(),
                default,
                range,
                test_value: None,
            })
        })
        .collect()
}

pub(super) fn kind(
    kind: &DeviceType,
    provided: &[Name],
    count: usize,
    index: usize,
    units: &UnitTable,
) -> Result<c::TypeCase, String> {
    let safe = match &kind.safe {
        SafeDecl::Fixed(state) => vec![c::SafePosition {
            position: None,
            verb: Some(state.verb.clone()),
        }],
        SafeDecl::ByRole { positions, .. } => positions
            .iter()
            .map(|position| c::SafePosition {
                position: Some(position.word.clone()),
                verb: position.reach.as_ref().map(|reach| reach.verb.clone()),
            })
            .collect(),
        SafeDecl::None => Vec::new(),
    };
    let mut streams = Vec::new();
    for stream in &kind.streams {
        if stream
            .group
            .as_ref()
            .is_some_and(|group| !provided.contains(group))
        {
            continue;
        }
        streams.push(c::Stream {
            name: stream.name.clone(),
            group: stream.group.clone(),
            params: params(&stream.params, units)?,
            records: stream.records.clone().ok_or_else(|| {
                format!("{}: stream has no declared records", stream.name.as_str())
            })?,
        });
    }
    Ok(c::TypeCase {
        id: kind.id.clone(),
        per_channel: kind.per_channel,
        groups: kind
            .groups
            .iter()
            .filter(|group| provided.contains(group))
            .cloned()
            .collect(),
        verbs: kind
            .verbs
            .iter()
            .map(|verb| {
                Ok(c::Verb {
                    name: verb.name.clone(),
                    group: verb.group.clone(),
                    params: params(&verb.params, units)?,
                    confirmed_by: verb.confirmed_by.clone(),
                    output: ReadingDeclaration {
                        origin: Origin::Acknowledged,
                        fields: verb
                            .outputs
                            .iter()
                            .map(|field| FieldDeclaration {
                                name: field.name.clone(),
                                value_type: field.value_type.clone(),
                            })
                            .collect(),
                    },
                })
            })
            .collect::<Result<_, String>>()?,
        readings: kind
            .readings
            .iter()
            .filter(|reading| reading.derived.is_none())
            .map(|reading| {
                Ok(c::Reading {
                    name: reading.name.clone(),
                    group: reading.group.clone(),
                    params: params(&reading.params, units)?,
                    output: crate::link_schema::reading(reading),
                    event: reading.class == ReadingClass::Event,
                })
            })
            .collect::<Result<_, String>>()?,
        streams,
        safe,
        twin_roles: (0..count)
            .map(|channel| {
                Name::new(&format!("r{index}_{channel}"))
                    .ok_or_else(|| "generated conformance role is not a Name".into())
            })
            .collect::<Result<_, String>>()?,
    })
}

pub(super) fn profile(types: &[c::TypeCase]) -> Vec<u8> {
    let mut text = String::from("schema = 1\nname = \"conformance\"\n");
    for kind in types {
        for role in &kind.twin_roles {
            text.push_str(&format!(
                "\n[role.{}]\ntype = \"{}\"\n",
                role.as_str(),
                kind.id.name.as_str()
            ));
            if let Some(position) = kind.safe.first().and_then(|safe| safe.position.as_ref()) {
                text.push_str(&format!("safe = \"{}\"\n", position.as_str()));
            }
        }
    }
    text.into_bytes()
}

#[cfg(test)]
#[path = "../../tests/pack_projection/mod.rs"]
mod tests;
