//! Shared contract-40 argument checks and typed debugger responses.
use crate::{DeviceError, ReturnedValue};
use hbs_schema::{Name, Origin, UnitTable, Value, ValueType};
use hbs_wire::device::{self, ErrorKind};
pub fn failure(kind: ErrorKind, detail: impl Into<String>) -> DeviceError {
    DeviceError {
        kind,
        detail: Some(detail.into()),
        received: None,
    }
}
pub fn unsupported(detail: impl Into<String>) -> DeviceError {
    failure(ErrorKind::Unsupported, detail)
}
pub fn endpoint(endpoint: &str, channel: Option<&str>) -> Result<(), DeviceError> {
    if endpoint != "ep1" || channel.is_some_and(|c| c != "ep1") {
        return Err(failure(
            ErrorKind::Rejected,
            "unknown debugger endpoint or channel",
        ));
    }
    Ok(())
}
pub fn validate_item(item: &device::SafePlanEntry) -> Result<(), DeviceError> {
    endpoint(&item.endpoint, Some(&item.channel))?;
    if !matches!(item.target.as_str(), "halt" | "disconnect") {
        return Err(failure(
            ErrorKind::Rejected,
            "verb outside debugger@1 safety positions",
        ));
    }
    Ok(())
}
pub fn word(word: &str) -> Result<Value, DeviceError> {
    Name::new(word)
        .map(Value::Word)
        .ok_or_else(|| failure(ErrorKind::Io, "invalid debugger enumeration"))
}
pub fn returned(name: &str, value: Value, origin: Origin) -> Result<ReturnedValue, DeviceError> {
    Ok(ReturnedValue {
        name: name.into(),
        value: device::value_to_wire(&value)
            .map_err(|e| failure(ErrorKind::Io, format!("debugger output: {e:?}")))?,
        origin,
    })
}
pub fn arg(call: &device::Invoke, name: &str, ty: ValueType) -> Result<Value, DeviceError> {
    let mut values = call.args.iter().filter(|(key, _)| key == name);
    let (_, value) = values
        .next()
        .ok_or_else(|| failure(ErrorKind::Rejected, format!("missing {name}")))?;
    if values.next().is_some() {
        return Err(failure(ErrorKind::Rejected, format!("duplicate {name}")));
    }
    let value = value.value().ok_or_else(|| {
        failure(
            ErrorKind::Rejected,
            format!("{name}: a secret's marker, not a value"),
        )
    })?;
    device::arg_from_wire(value, &ty, &UnitTable::product())
        .map_err(|e| failure(ErrorKind::Rejected, format!("{name}: {e:?}")))
}
pub fn names(call: &device::Invoke, allowed: &[&str]) -> Result<(), DeviceError> {
    if call.args.iter().enumerate().any(|(i, (key, _))| {
        !allowed.contains(&key.as_str()) || call.args[..i].iter().any(|(k, _)| k == key)
    }) {
        return Err(failure(
            ErrorKind::Rejected,
            "unexpected or duplicate debugger argument",
        ));
    }
    Ok(())
}
