use super::error;
use crate::CliError;
use hbs_bench::{Device, ParamSchema, Role};
use hbs_plan::{KeyState, SchemaPart, SettingsError, TableCheck, TransportCheck, ValueRefusal};
use hbs_schema::language::{Language, LocalizedText};
use hbs_schema::{Name, TreeKind, TreeTable, UnitTable, Value};

pub(super) type Target = Vec<(Name, String)>;

/// Why a schema list gives no check, in `lang`: `table` is the spelling of the list
/// (`target`, `settings`).
fn settings_error_in(lang: Language, table: &str, error: &SettingsError) -> String {
    match error {
        SettingsError::NameTwice { name } => hbs_schema::human_format!(
            lang,
            "{table}: the schema names the key {} twice",
            "{table}: 스키마에 같은 키 이름이 둘: {}",
            name.as_str()
        ),
    }
}

/// Why a key of a schema list holds no usable value, in `lang`. A state that holds one says so.
fn key_state_in(lang: Language, state: &KeyState) -> String {
    match state {
        KeyState::Written { .. } | KeyState::Filled { .. } => {
            lang.label("value read", "값을 읽음").to_owned()
        }
        KeyState::Refused {
            refusal: ValueRefusal::Type(kind),
            ..
        } => hbs_schema::human_format!(
            lang,
            "the type does not take the written value ({})",
            "타입이 쓴 값을 받지 않음({})",
            kind.as_str()
        ),
        KeyState::Refused {
            refusal: ValueRefusal::OutOfRange { .. },
            ..
        } => lang
            .label(
                "the written value is outside the schema's range",
                "쓴 값이 스키마의 범위 밖",
            )
            .to_owned(),
        KeyState::Refused {
            refusal: ValueRefusal::Incomparable,
            ..
        } => lang
            .label(
                "the written value cannot be compared with the schema's range",
                "쓴 값을 스키마의 범위와 견줄 수 없음",
            )
            .to_owned(),
        KeyState::Missing => lang
            .label(
                "not written, and the schema has no default",
                "쓰지 않았고 스키마에 기본값 없음",
            )
            .to_owned(),
        KeyState::SchemaFault { part, kind } => {
            let part = match part {
                SchemaPart::Type => "type",
                SchemaPart::Range => "range",
                SchemaPart::Default => "default",
            };
            hbs_schema::human_format!(
                lang,
                "the schema's `{part}` does not read ({})",
                "스키마의 `{part}` 값을 읽지 못함({})",
                kind.as_str()
            )
        }
    }
}

/// What a device's check found that keeps the device from opening, in `lang`.
fn device_check_in(lang: Language, check: &hbs_plan::DeviceCheck) -> String {
    let mut found = Vec::new();
    match &check.transport {
        TransportCheck::Offered => {}
        TransportCheck::NotOffered { transport, offered } => found.push(hbs_schema::human_format!(
            lang,
            "the driver does not offer the transport {} (offered: {})",
            "드라이버가 주지 않는 전송 {}(주는 전송: {})",
            transport.as_str(),
            offered
                .iter()
                .map(Name::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        )),
        TransportCheck::NotChecked => found.push(
            lang.label("transport not checked", "전송을 확인하지 않음")
                .to_owned(),
        ),
    }
    match &check.settings {
        TableCheck::SchemaNotGiven => found.push(
            lang.label("settings not checked", "settings를 확인하지 않음")
                .to_owned(),
        ),
        TableCheck::Checked { keys, unknown } => {
            for key in unknown {
                found.push(hbs_schema::human_format!(
                    lang,
                    "undeclared settings key {}",
                    "선언되지 않은 settings 키 {}",
                    key.key
                ));
            }
            for key in keys {
                if !matches!(
                    key.state,
                    KeyState::Written { .. } | KeyState::Filled { .. }
                ) {
                    found.push(format!(
                        "settings.{}: {}",
                        key.name.as_str(),
                        key_state_in(lang, &key.state)
                    ));
                }
            }
        }
    }
    found.join("; ")
}

fn effective(
    table: Option<&TreeTable>,
    schema: &[ParamSchema],
    units: &UnitTable,
) -> Result<(Target, Vec<Value>), CliError> {
    let checked = hbs_plan::check_table(table, schema, units).map_err(|e| {
        error(LocalizedText::render(|lang| {
            settings_error_in(lang, "target", &e)
        }))
    })?;
    let TableCheck::Checked { keys, unknown } = checked else {
        return Err(error(hbs_schema::human_text!(
            "Missing target schema",
            "target 스키마 없음"
        )));
    };
    if !unknown.is_empty() {
        let keys = unknown
            .iter()
            .map(|key| key.key.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(error(hbs_schema::human_text!(
            "Undeclared target key: {keys}",
            "선언되지 않은 target 키: {keys}"
        )));
    }
    let mut values = Vec::new();
    let mut text = Vec::new();
    for (key, param) in keys.into_iter().zip(schema) {
        let (value, spelling) = match key.state {
            KeyState::Written { value, .. } => {
                let input = table
                    .and_then(|table| table.get(key.name.as_str()))
                    .ok_or_else(|| {
                        error(hbs_schema::human_text!(
                            "target {}: no written value",
                            "target {}: 쓴 값 없음",
                            key.name.as_str()
                        ))
                    })?;
                let spelling = match &input.value.kind {
                    TreeKind::Bool(b) => b.to_string(),
                    TreeKind::Integer(i) => i.to_string(),
                    TreeKind::Text(s) => s.clone(),
                    _ => {
                        return Err(error(hbs_schema::human_text!(
                            "The value of target {} must be a scalar",
                            "target {}의 값은 스칼라여야 함",
                            key.name.as_str()
                        )));
                    }
                };
                (value, spelling)
            }
            KeyState::Filled { value } => (
                value,
                param
                    .default
                    .as_ref()
                    .ok_or_else(|| {
                        error(hbs_schema::human_text!(
                            "target {}: no default",
                            "target {}: 기본값 없음",
                            key.name.as_str()
                        ))
                    })?
                    .value
                    .clone(),
            ),
            reason => {
                return Err(error(hbs_schema::human_text!(
                    |lang| "target {}: {}",
                    "target {}: {}",
                    key.name.as_str(),
                    key_state_in(lang, &reason)
                )));
            }
        };
        text.push((key.name, spelling));
        values.push(value);
    }
    Ok((text, values))
}

pub(super) fn opening_target(
    device: &Name,
    roles: &[&Role],
    schema: &[ParamSchema],
    units: &UnitTable,
) -> Result<Target, CliError> {
    let Some((first, others)) = roles.split_first() else {
        return effective(None, schema, units)
            .map(|(text, _)| text)
            .map_err(|e| {
                error(hbs_schema::human_text!(
                    |lang| "Device {}: {}",
                    "장비 {}: {}",
                    device.as_str(),
                    crate::text::bench_error_in(lang, &e)
                ))
            });
    };
    let check = |role: &Role| {
        effective(role.target.as_ref(), schema, units).map_err(|e| {
            error(hbs_schema::human_text!(
                |lang| "Device {}, role {}: {}",
                "장비 {}의 역할 {}: {}",
                device.as_str(),
                role.name.as_str(),
                crate::text::bench_error_in(lang, &e)
            ))
        })
    };
    let (target, expected) = check(first)?;
    let mut differs = vec![false; schema.len()];
    for role in others {
        let (_, actual) = check(role)?;
        for ((different, left), right) in differs.iter_mut().zip(&expected).zip(actual) {
            let same = match (left, &right) {
                (Value::Quantity(a), Value::Quantity(b)) => a.compare(b).is_ok_and(|o| o.is_eq()),
                _ => *left == right,
            };
            *different |= !same;
        }
    }
    let keys = schema
        .iter()
        .zip(differs)
        .filter_map(|(key, different)| different.then_some(key.name.as_str()))
        .collect::<Vec<_>>();
    if !keys.is_empty() {
        let names = roles.iter().map(|r| r.name.as_str()).collect::<Vec<_>>();
        return Err(error(hbs_schema::human_text!(
            "Device {}: target differs across roles [{}]: {}",
            "장비 {}의 역할 [{}]에서 target이 다름: {}",
            device.as_str(),
            names.join(", "),
            keys.join(", ")
        )));
    }
    Ok(target)
}

pub(super) fn device_settings(
    device: &Device,
    schema: &hbs_plan::DriverSchema<'_>,
    units: &UnitTable,
) -> Result<hbs_wire::RawJson, CliError> {
    let check = hbs_plan::check_device(device, Some(schema), units).map_err(|e| {
        error(hbs_schema::human_text!(
            |lang| "Device {}: {}",
            "장비 {}: {}",
            device.name.as_str(),
            settings_error_in(lang, "settings", &e)
        ))
    })?;
    if check.transport != TransportCheck::Offered
        || !matches!(&check.settings, TableCheck::Checked {keys,unknown} if unknown.is_empty() && keys.iter().all(|key| matches!(key.state,KeyState::Written {..}|KeyState::Filled {..})))
    {
        return Err(error(hbs_schema::human_text!(
            |lang| "Device {}: {}",
            "장비 {}: {}",
            device.name.as_str(),
            device_check_in(lang, &check)
        )));
    }
    let settings = device
        .settings
        .iter()
        .flat_map(|t| &t.entries)
        .map(|e| (e.key.clone(), e.value.kind.clone()))
        .collect::<Vec<_>>();
    hbs_wire::device::settings_to_wire(&settings).map_err(|e| {
        error(hbs_schema::human_text!(
            |lang| "settings: {}",
            "settings: {}",
            crate::text::line_fault_in(lang, &e)
        ))
    })
}

pub(super) fn wire(target: &[(Name, String)]) -> Result<hbs_wire::RawJson, CliError> {
    let fields = target
        .iter()
        .map(|(key, value)| (key.as_str().to_owned(), TreeKind::Text(value.clone())))
        .collect::<Vec<_>>();
    hbs_wire::device::settings_to_wire(&fields).map_err(|e| {
        error(hbs_schema::human_text!(
            |lang| "target: {}",
            "target: {}",
            crate::text::line_fault_in(lang, &e)
        ))
    })
}

pub(super) fn saved(
    target: &Target,
    schema: &[ParamSchema],
    units: &UnitTable,
) -> Result<(), CliError> {
    if target.len() != schema.len()
        || schema
            .iter()
            .any(|key| !target.iter().any(|(name, _)| *name == key.name))
    {
        return Err(error(hbs_schema::human_text!(
            "Stored open target keys differ from the current driver",
            "기록된 열기 target 키와 현재 드라이버가 다름"
        )));
    }
    // These values come from machine storage. They have no source-file span.
    let range = hbs_text::ByteRange { start: 0, end: 0 };
    let table = TreeTable {
        range,
        entries: target
            .iter()
            .map(|(key, value)| hbs_schema::TreeEntry {
                key: key.as_str().into(),
                key_range: range,
                value: hbs_schema::TreeValue {
                    range,
                    kind: TreeKind::Text(value.clone()),
                },
            })
            .collect(),
    };
    effective(Some(&table), schema, units).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::Spanned;
    #[test]
    fn inherited_and_explicit_equivalent_targets_share_the_opening_value() {
        let name = |text: &str| Name::new(text).unwrap_or_else(|| panic!("invalid test name"));
        let value = |text: &str| Spanned {
            value: text.to_owned(),
            range: hbs_text::ByteRange { start: 0, end: 0 },
        };
        let schema = [ParamSchema {
            name: name("limit"),
            type_word: value("voltage"),
            range: None,
            default: Some(value("1V")),
        }];
        let tree = hbs_files::parse_toml(b"schema=1\nname='example'\n[role.first]\ntype='supply'\n[role.other]\ntype='supply'\n[role.other.target]\nlimit='1000mV'\n").unwrap_or_else(|error|panic!("{error:?}"));
        let units = UnitTable::product();
        let profile = hbs_bench::decode_dut_profile(&tree, &units, Some("example"))
            .value
            .unwrap_or_else(|| panic!("test profile did not decode"));
        let roles = profile.roles.iter().collect::<Vec<_>>();
        let result = opening_target(&name("example"), &roles, &schema, &units);
        assert_eq!(result, Ok(vec![(name("limit"), "1V".into())]));
    }
}
