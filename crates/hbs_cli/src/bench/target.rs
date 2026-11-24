use super::error;
use crate::CliError;
use hbs_bench::{Device, ParamSchema, Role};
use hbs_plan::{KeyState, TableCheck, TransportCheck};
use hbs_schema::{Name, TreeKind, TreeTable, UnitTable, Value};

pub(super) type Target = Vec<(Name, String)>;

fn effective(
    table: Option<&TreeTable>,
    schema: &[ParamSchema],
    units: &UnitTable,
) -> Result<(Target, Vec<Value>), CliError> {
    let checked =
        hbs_plan::check_table(table, schema, units).map_err(|e| error(format!("target: {e:?}")))?;
    let TableCheck::Checked { keys, unknown } = checked else {
        return Err(error(hbs_schema::human_text!(
            "Missing target schema",
            "target 스키마 없음"
        )));
    };
    if !unknown.is_empty() {
        return Err(error(hbs_schema::human_text!(
            "Undeclared target key: {unknown:?}",
            "선언되지 않은 target 키: {unknown:?}"
        )));
    }
    let mut values = Vec::new();
    let mut text = Vec::new();
    for (key, param) in keys.into_iter().zip(schema) {
        let (value, spelling) = match key.state {
            KeyState::Written { value, .. } => {
                let input = table
                    .and_then(|table| table.get(key.name.as_str()))
                    .ok_or_else(|| error(key.name.as_str()))?;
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
                    .ok_or_else(|| error(key.name.as_str()))?
                    .value
                    .clone(),
            ),
            reason => return Err(error(format!("target {}: {reason:?}", key.name.as_str()))),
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
                    "Device {}: {e:?}",
                    "장비 {}: {e:?}",
                    device.as_str()
                ))
            });
    };
    let check = |role: &Role| {
        effective(role.target.as_ref(), schema, units).map_err(|e| {
            error(hbs_schema::human_text!(
                "Device {}, role {}: {e:?}",
                "장비 {}의 역할 {}: {e:?}",
                device.as_str(),
                role.name.as_str()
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
    let check = hbs_plan::check_device(device, Some(schema), units)
        .map_err(|e| error(format!("{}: {e:?}", device.name.as_str())))?;
    if check.transport != TransportCheck::Offered
        || !matches!(&check.settings, TableCheck::Checked {keys,unknown} if unknown.is_empty() && keys.iter().all(|key| matches!(key.state,KeyState::Written {..}|KeyState::Filled {..})))
    {
        return Err(error(hbs_schema::human_text!(
            "Device {}: {check:?}",
            "장비 {}: {check:?}",
            device.name.as_str()
        )));
    }
    let settings = device
        .settings
        .iter()
        .flat_map(|t| &t.entries)
        .map(|e| (e.key.clone(), e.value.kind.clone()))
        .collect::<Vec<_>>();
    hbs_wire::device::settings_to_wire(&settings).map_err(|e| error(format!("settings: {e:?}")))
}

pub(super) fn wire(target: &[(Name, String)]) -> Result<hbs_wire::RawJson, CliError> {
    let fields = target
        .iter()
        .map(|(key, value)| (key.as_str().to_owned(), TreeKind::Text(value.clone())))
        .collect::<Vec<_>>();
    hbs_wire::device::settings_to_wire(&fields).map_err(|e| error(format!("target: {e:?}")))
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
