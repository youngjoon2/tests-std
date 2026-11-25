use super::{Selection, peer_text};
use crate::ReadingDeclaration;
use hbs_bench::{
    descriptor::SettingAtom,
    template::{Template, TemplatePart, ValueFormat},
};
use hbs_rpc::{Message, MessageKind};
use hbs_schema::{ClockName, Name, TreeKind, UnitTable, Value};
use hbs_wire::{
    Known, RawJson,
    device::{self, Body, ErrorKind, ErrorObject, Invoked, Outcome},
};
use std::cmp::Ordering;

pub(super) fn result<T: Body>(message: &Message) -> Result<T, String> {
    if !matches!(
        message.kind,
        MessageKind::Response {
            is_error: false,
            ..
        }
    ) {
        return Err(format!("expected successful response: {}", message.raw()));
    }
    let raw = message.field("result").ok_or("response lacks result")?;
    let value = T::decode(raw).map_err(|error| format!("{error:?}: {}", raw.get()))?;
    if !value.unknown_fields.is_empty() {
        return Err(format!(
            "unrecognized response fields {:?}: {}",
            value.unknown_fields,
            raw.get()
        ));
    }
    Ok(value.value)
}

pub(super) fn error(message: &Message) -> Result<ErrorKind, String> {
    if !matches!(message.kind, MessageKind::Response { is_error: true, .. }) {
        return Err(format!("expected error response: {}", message.raw()));
    }
    let raw = message.field("error").ok_or("response lacks error")?;
    let value = ErrorObject::decode(raw).map_err(|error| format!("{error:?}: {}", raw.get()))?;
    if !value.unknown_fields.is_empty() {
        return Err("unrecognized error fields".into());
    }
    match value.value.data.kind {
        Known::Known(kind) => Ok(kind),
        Known::Unrecognized(kind) => Err(format!("unknown error kind: {kind}")),
    }
}

pub(super) fn values(
    message: &Message,
    declaration: &ReadingDeclaration,
    clock: ClockName,
    units: &UnitTable,
) -> Result<Vec<(Name, Value)>, String> {
    let body: Invoked = result(message)?;
    // A device's explicit refusal (a Modbus exception reply, an SLCAN BEL) is named apart.
    if body.outcome == Known::Known(Outcome::Rejected) {
        return Err(format!(
            "the device refused the call (outcome rejected): {}",
            message.raw()
        ));
    }
    if body.outcome != Known::Known(Outcome::Done) || body.values.len() != declaration.fields.len()
    {
        return Err(format!(
            "invoke outcome or fields differ: {}",
            message.raw()
        ));
    }
    let mut values = Vec::new();
    for field in &declaration.fields {
        let mut matches = body
            .values
            .iter()
            .filter(|(name, _)| name == field.name.as_str());
        let (_, raw) = matches.next().ok_or("declared output field absent")?;
        if matches.next().is_some() {
            return Err("duplicate output field".into());
        }
        let Known::Known(origin) = raw.origin else {
            return Err("unknown output origin".into());
        };
        if origin.rank() > declaration.origin.rank()
            || raw.clock != Known::Known(clock)
            || raw
                .t
                .earliest
                .is_some_and(|earliest| earliest > raw.t.latest)
        {
            return Err(format!(
                "output origin, clock or interval differs: {}",
                message.raw()
            ));
        }
        let value = device::value_from_wire(raw, &field.value_type, units)
            .map_err(|error| format!("{error:?}: {}", message.raw()))?;
        values.push((field.name.clone(), value));
    }
    Ok(values)
}

pub(super) fn equal(left: &[(Name, Value)], right: &[(Name, Value)]) -> bool {
    left.len() == right.len()
        && left.iter().all(|(name, value)| {
            right.iter().any(|(other, expected)| {
                name == other
                    && match (value, expected) {
                        (Value::Quantity(value), Value::Quantity(expected)) => {
                            value.compare(expected) == Ok(Ordering::Equal)
                        }
                        _ => value == expected,
                    }
            })
        })
}

pub(super) fn settings(values: &[Selection]) -> Result<RawJson, String> {
    let values = values
        .iter()
        .map(|selection| {
            let value = match &selection.value {
                Value::Int(value) => TreeKind::Integer(*value),
                Value::Bool(value) => TreeKind::Bool(*value),
                Value::Text(value) => TreeKind::Text(value.clone()),
                Value::Word(value) => TreeKind::Text(value.as_str().into()),
                Value::Quantity(value) => TreeKind::Text(value.to_string()),
                Value::Address(value) => TreeKind::Integer(i128::from(*value)),
                _ => return Err("declared setting is not a scalar".to_owned()),
            };
            Ok((selection.name.as_str().to_owned(), value))
        })
        .collect::<Result<Vec<_>, String>>()?;
    device::settings_to_wire(&values).map_err(|error| format!("settings: {error:?}"))
}

/// An independent expected query/body spelling used after EOF, when no driver reply is
/// possible. Every value comes from a chosen declared input or from the independent twin.
pub(super) fn template(
    template: &Template,
    values: &[(Name, Value)],
    binary: bool,
) -> Result<String, String> {
    let mut output = String::new();
    for part in &template.parts {
        let mut one = template.clone();
        one.parts = vec![part.clone()];
        let state = if let TemplatePart::Placeholder { name, format } = &part.value {
            let value = &values
                .iter()
                .find(|(key, _)| key == name)
                .ok_or_else(|| format!("expected template input {} absent", name.as_str()))?
                .1;
            let atom = match (value, format) {
                // The peer's own register spelling of the count (32.3.1), as a token.
                (
                    Value::Quantity(value),
                    ValueFormat::Decimal {
                        unit,
                        register: Some(register),
                        ..
                    },
                ) => SettingAtom::Text(super::peer_frame::hex(&super::peer_register::bytes(
                    super::peer_register::count(value, unit, register)?,
                    &register.layout,
                )?)),
                (Value::Quantity(value), ValueFormat::Decimal { unit, .. }) => SettingAtom::Text(
                    value
                        .convert(unit)
                        .map_err(|error| format!("expected quantity: {error:?}"))?
                        .value
                        .to_string(),
                ),
                (Value::Int(value), _) => SettingAtom::Integer(*value),
                (Value::Address(value), _) => SettingAtom::Integer(i128::from(*value)),
                (Value::Bool(value), _) => SettingAtom::Bool(*value),
                (Value::Word(value), _) => SettingAtom::Text(value.as_str().into()),
                (Value::Text(value), _) => SettingAtom::Text(value.clone()),
                (
                    Value::Bytes(value),
                    ValueFormat::Hex { .. } | ValueFormat::SlcanOctets | ValueFormat::SlcanData,
                ) => SettingAtom::Text(super::peer_frame::hex(value)),
                _ => return Err("expected template input has no declared spelling".into()),
            };
            vec![(name.clone(), atom)]
        } else {
            Vec::new()
        };
        output.push_str(&peer_text::render(&one, &state, &[], binary)?);
    }
    Ok(output)
}
