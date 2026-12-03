//! Target representation comes only from the declared opening parameters.
use crate::backend::{failure, unsupported};
use hbs_adapter::DeviceError;
use hbs_bench::{DriverDecl, ParamSchema, TransportAddress};
use hbs_schema::{Name, Value};
use hbs_wire::{
    RawJson,
    device::{self, ErrorKind},
};
/// Where the RSP session runs: the bench's declared TCP channel, or the conformance tunnel a
/// conformance runner gives (`hbs_driver_gdb.md`, contract change REV-DBG-C). No bench file or
/// engine can make a tunnel address (`hbs_link.md` 1).
pub enum Route {
    Tcp(TransportAddress),
    Tunnel(device::TunnelAddress),
}
pub struct Target {
    pub layout_file: Option<String>,
    pub big: Option<bool>,
    pub symbols: Option<String>,
    pub machine: Option<u16>,
}
pub fn open(
    request: &device::DeviceOpen,
    driver: &DriverDecl,
) -> Result<(Route, Target), DeviceError> {
    if request.driver != driver.id.as_str() || request.unit.is_some() {
        return Err(failure(
            ErrorKind::Rejected,
            "invalid debugger instance or unit",
        ));
    }
    let route = if let Some(tunnel) = device::TunnelAddress::parse(&request.address) {
        Route::Tunnel(tunnel)
    } else {
        let (scheme, rest) = request
            .address
            .split_once(':')
            .ok_or_else(|| failure(ErrorKind::Rejected, "address has no transport"))?;
        if scheme != "tcp" {
            return Err(unsupported("RSP requires the declared TCP transport"));
        }
        Route::Tcp(
            TransportAddress::read(&hbs_bench::Address {
                transport: Name::new(scheme)
                    .ok_or_else(|| failure(ErrorKind::Rejected, "transport name"))?,
                rest: rest.into(),
            })
            .map_err(|e| failure(ErrorKind::Rejected, format!("address: {e:?}")))?,
        )
    };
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
    Ok((route, config))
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
    hbs_files::debugger_layout::settings(&pairs, schema)
        .map_err(|e| failure(ErrorKind::Rejected, e))
}
pub use hbs_adapter::debugger::{arg, names};
