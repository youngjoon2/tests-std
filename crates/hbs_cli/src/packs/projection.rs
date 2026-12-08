//! Only declared schemas become conformance test cases; generated profile roles have no
//! actual device address and are passed to the existing independent simulator.
use hbs_catalog::{DeviceType, ReadingClass, SafeDecl};
use hbs_link::{FieldDeclaration, ReadingDeclaration, conformance as c};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Decimal, Name, Origin, Quantity, TreeKind, UnitTable, Value, ValueType};

pub(super) fn params(
    params: &[hbs_catalog::Param],
    units: &UnitTable,
) -> Result<Vec<c::Parameter>, LocalizedText> {
    params
        .iter()
        .map(|param| {
            let test_value = if param.required && param.default.is_none() && param.range.is_none() {
                match &param.value_type {
                    ValueType::Int => Some(Value::Int(1)),
                    ValueType::Bytes => Some(Value::Bytes(vec![0, 255])),
                    ValueType::Quantity(dimension) => {
                        let one = Decimal::parse("1").map_err(|_| {
                            hbs_schema::human_text!(
                                "the test stimulus 1 is not a decimal",
                                "시험 자극 1이 십진수가 아니다"
                            )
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
) -> Result<Vec<c::Parameter>, LocalizedText> {
    params
        .iter()
        .map(|param| {
            // The catalog's spelling of each fault (`CatalogKind::as_str`), not its `Debug` form
            // (package FU3-ENG E4).
            let value_type =
                hbs_catalog::read_type_word(&param.type_word.value, units).map_err(|error| {
                    hbs_schema::human_text!(
                        "{}: the type does not read ({})",
                        "{}: 타입을 읽지 못함({})",
                        param.name.as_str(),
                        error.as_str()
                    )
                })?;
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
                .map_err(|error| {
                    hbs_schema::human_text!(
                        "{} default: {}",
                        "{}의 기본값을 읽지 못함: {}",
                        param.name.as_str(),
                        error.as_str()
                    )
                })?;
            let range = param
                .range
                .as_ref()
                .map(|value| hbs_catalog::read_typed_range(&value.value, &value_type, units))
                .transpose()
                .map_err(|error| {
                    hbs_schema::human_text!(
                        "{} range: {}",
                        "{}의 범위를 읽지 못함: {}",
                        param.name.as_str(),
                        error.as_str()
                    )
                })?;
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
) -> Result<c::TypeCase, LocalizedText> {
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
                hbs_schema::human_text!(
                    "{}: stream has no declared records",
                    "{}: 스트림에 선언된 기록 없음",
                    stream.name.as_str()
                )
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
                        aggregate: false,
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
            .collect::<Result<_, LocalizedText>>()?,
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
            .collect::<Result<_, LocalizedText>>()?,
        streams,
        safe,
        twin_roles: (0..count)
            .map(|channel| {
                Name::new(&format!("r{index}_{channel}")).ok_or_else(|| {
                    hbs_schema::human_text!(
                        "generated conformance role is not a Name",
                        "지은 적합성 역할이 이름이 아님"
                    )
                })
            })
            .collect::<Result<_, LocalizedText>>()?,
    })
}

/// The DUT profile of the independent twin: one generated role a channel. model names the
/// simulation model file the twin is given too (the RSP virtual target's, `rsp_model`).
pub(super) fn profile(types: &[c::TypeCase], model: Option<&str>) -> Vec<u8> {
    let mut text = String::from("schema = 1\nname = \"conformance\"\n");
    if let Some(model) = model {
        text.push_str(&format!("sim = \"{model}\"\n"));
    }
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

/// The model the independent twin of an RSP virtual target starts from (`Sim` input,
/// `conformance.md`, "independent twin"), computed from the declaration alone, apart from the
/// peer: the virtual target starts halted, which the twin's `state` is by the declared
/// correspondence (`halted` → `halted`), and for every address A of a memory block one rule
/// puts into the twin's `memory` table the integer of the at most 8 bytes from A within the
/// block, lowest byte first (the virtual target is little-endian and byte addressed), so that
/// `read8` to `read64` at A see the same bytes through their masks. The rules hold no
/// condition and no delay. The role is the one generated role of the one type case.
pub(super) fn rsp_model(
    target: &hbs_bench::descriptor::rsp::VirtualTarget,
    types: &[c::TypeCase],
) -> Result<Vec<u8>, LocalizedText> {
    let role = match types {
        [kind] => match kind.twin_roles.as_slice() {
            [role] => role.as_str(),
            _ => {
                return Err(hbs_schema::human_text!(
                    "an RSP virtual target has one twin role",
                    "RSP 가상 대상의 쌍둥이 역할은 하나다"
                ));
            }
        },
        _ => {
            return Err(hbs_schema::human_text!(
                "an RSP virtual target has one type case",
                "RSP 가상 대상의 타입 사례는 하나다"
            ));
        }
    };
    let mut text = format!("schema = 1\n\n[initial.{role}]\nstate = \"halted\"\n");
    for block in &target.memory {
        let bytes = &block.bytes.value;
        for offset in 0..bytes.len() {
            let address = u64::try_from(offset)
                .ok()
                .and_then(|offset| block.first.value.checked_add(offset))
                .ok_or_else(|| {
                    hbs_schema::human_text!(
                        "a memory address does not fit u64",
                        "메모리 주소가 u64에 들어가지 않음"
                    )
                })?;
            let end = (offset + 8).min(bytes.len());
            let mut word = [0; 8];
            word[..end - offset].copy_from_slice(&bytes[offset..end]);
            let value = u64::from_le_bytes(word);
            text.push_str(&format!(
                "\n[[rule]]\nwhen = []\nafter = \"0 s\"\nput = {{ role = \"{role}\", table = \"memory\", key = \"{address:#x}\", value = \"{value:#x}\" }}\n"
            ));
        }
    }
    Ok(text.into_bytes())
}

#[cfg(test)]
#[path = "../../tests/pack_projection/mod.rs"]
mod tests;
