//! Target representation comes only from the declared opening parameters.
use crate::backend::{failure, unsupported};
use hbs_adapter::DeviceError;
use hbs_bench::{DriverDecl, ParamSchema, TransportAddress};
use hbs_schema::{Name, TreeKind, UnitTable, Value, ValueType};
use hbs_wire::{
    RawJson,
    device::{self, ErrorKind},
};
pub struct Target {
    pub layout_file: Option<String>,
    pub big: Option<bool>,
    pub symbols: Option<String>,
    pub machine: Option<u16>,
}
pub fn open(
    request: &device::DeviceOpen,
    driver: &DriverDecl,
) -> Result<(TransportAddress, Target), DeviceError> {
    if request.driver != driver.id.as_str() || request.unit.is_some() {
        return Err(failure(
            ErrorKind::Rejected,
            "invalid debugger instance or unit",
        ));
    }
    let (scheme, rest) = request
        .address
        .split_once(':')
        .ok_or_else(|| failure(ErrorKind::Rejected, "address has no transport"))?;
    if scheme != "tcp" {
        return Err(unsupported("RSP requires the declared TCP transport"));
    }
    let address = TransportAddress::read(&hbs_bench::Address {
        transport: Name::new(scheme)
            .ok_or_else(|| failure(ErrorKind::Rejected, "transport name"))?,
        rest: rest.into(),
    })
    .map_err(|e| failure(ErrorKind::Rejected, format!("address: {e:?}")))?;
    let settings = values(Some(&request.settings), &driver.settings)?;
    let target = values(request.target.as_ref(), &driver.target)?;
    let mut config = Target {
        layout_file: None,
        big: None,
        symbols: None,
        machine: None,
    };
    for (key, value) in settings.into_iter().chain(target) {
        match (key.as_str(), value) {
            ("target_layout", Value::Path(path)) if config.layout_file.is_none() => {
                config.layout_file = Some(path)
            }
            ("byte_order", Value::Word(n)) if config.big.is_none() => {
                config.big = Some(match n.as_str() {
                    "little" => false,
                    "big" => true,
                    _ => return Err(unsupported("target byte order")),
                })
            }
            ("symbol_file", Value::Path(p)) if config.symbols.is_none() => config.symbols = Some(p),
            ("elf_machine", Value::Int(n)) if config.machine.is_none() => {
                config.machine = Some(
                    u16::try_from(n).map_err(|_| failure(ErrorKind::OutOfRange, "ELF machine"))?,
                )
            }
            _ => {
                return Err(unsupported(format!(
                    "unsupported or duplicate debugger setting {key}"
                )));
            }
        }
    }
    if config.symbols.is_some() && (config.big.is_none() || config.machine.is_none()) {
        return Err(failure(
            ErrorKind::Rejected,
            "ELF symbols require the target's declared byte order and machine",
        ));
    }
    Ok((address, config))
}
fn values(
    raw: Option<&RawJson>,
    schema: &[ParamSchema],
) -> Result<Vec<(String, Value)>, DeviceError> {
    let pairs = raw
        .map(device::settings_from_wire)
        .transpose()
        .map_err(|e| failure(ErrorKind::Rejected, format!("debugger settings: {e:?}")))?
        .unwrap_or_default();
    if pairs
        .iter()
        .any(|(key, _)| !schema.iter().any(|p| p.name.as_str() == key))
    {
        return Err(failure(ErrorKind::Rejected, "undeclared debugger setting"));
    }
    let units = UnitTable::product();
    schema
        .iter()
        .map(|p| {
            let ty = hbs_catalog::read_type_word(&p.type_word.value, &units)
                .map_err(|e| failure(ErrorKind::Rejected, format!("setting type: {e:?}")))?;
            let raw = pairs
                .iter()
                .find(|(n, _)| n == p.name.as_str())
                .map(|(_, v)| v.clone())
                .or_else(|| p.default.as_ref().map(|v| TreeKind::Text(v.value.clone())))
                .ok_or_else(|| {
                    failure(
                        ErrorKind::Rejected,
                        format!("missing setting {}", p.name.as_str()),
                    )
                })?;
            let value = hbs_catalog::read_setting_value(&raw, &ty, &units)
                .map_err(|e| failure(ErrorKind::Rejected, format!("debugger setting: {e:?}")))?;
            Ok((p.name.as_str().to_owned(), value))
        })
        .collect()
}
pub fn arg(call: &device::Invoke, name: &str, ty: ValueType) -> Result<Value, DeviceError> {
    let mut values = call.args.iter().filter(|(key, _)| key == name);
    let (_, value) = values
        .next()
        .ok_or_else(|| failure(ErrorKind::Rejected, format!("missing {name}")))?;
    if values.next().is_some() {
        return Err(failure(ErrorKind::Rejected, format!("duplicate {name}")));
    }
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
