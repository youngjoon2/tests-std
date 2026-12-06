//! Target representation comes only from the declared opening parameters.
use crate::fault::{Fault, failure, kept_debug, unsupported};
use hbs_bench::{DriverDecl, ParamSchema, TransportAddress};
use hbs_schema::{Name, Value, human_text, language::Language};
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
pub fn open(request: &device::DeviceOpen, driver: &DriverDecl) -> Result<(Route, Target), Fault> {
    if request.driver != driver.id.as_str() || request.unit.is_some() {
        return Err(failure(
            ErrorKind::Rejected,
            human_text!(
                "invalid debugger instance or unit",
                "디버거 인스턴스나 유닛이 올바르지 않음"
            ),
        ));
    }
    let route = if let Some(tunnel) = device::TunnelAddress::parse(&request.address) {
        Route::Tunnel(tunnel)
    } else {
        let (scheme, rest) = request.address.split_once(':').ok_or_else(|| {
            failure(
                ErrorKind::Rejected,
                human_text!("address has no transport", "주소에 전송 없음"),
            )
        })?;
        if scheme != "tcp" {
            return Err(unsupported(human_text!(
                "RSP requires the declared TCP transport",
                "RSP에는 선언된 TCP 전송이 필요하다"
            )));
        }
        Route::Tcp(
            TransportAddress::read(&hbs_bench::Address {
                transport: Name::new(scheme).ok_or_else(|| {
                    failure(
                        ErrorKind::Rejected,
                        human_text!("transport name", "전송 이름"),
                    )
                })?,
                rest: rest.into(),
            })
            .map_err(|e| {
                failure(
                    ErrorKind::Rejected,
                    kept_debug(
                        format!("address: {e:?}"),
                        format!("주소: {}", e.description_in(Language::Korean)),
                    ),
                )
            })?,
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
                    _ => {
                        return Err(unsupported(human_text!(
                            "target byte order",
                            "타깃 바이트 순서"
                        )));
                    }
                })
            }
            ("symbol_file", Value::Path(p)) if config.symbols.is_none() => config.symbols = Some(p),
            ("elf_machine", Value::Int(n)) if config.machine.is_none() => {
                config.machine = Some(u16::try_from(n).map_err(|_| {
                    failure(
                        ErrorKind::OutOfRange,
                        human_text!("ELF machine", "ELF 기계 번호"),
                    )
                })?)
            }
            _ => {
                return Err(unsupported(human_text!(
                    "unsupported or duplicate debugger setting {key}",
                    "지원하지 않거나 겹친 디버거 설정: {key}"
                )));
            }
        }
    }
    if config.symbols.is_some() && (config.big.is_none() || config.machine.is_none()) {
        return Err(failure(
            ErrorKind::Rejected,
            human_text!(
                "ELF symbols require the target's declared byte order and machine",
                "ELF 심벌에는 타깃의 선언된 바이트 순서와 기계 번호가 필요하다"
            ),
        ));
    }
    Ok((route, config))
}
fn values(raw: Option<&RawJson>, schema: &[ParamSchema]) -> Result<Vec<(String, Value)>, Fault> {
    let pairs = raw
        .map(device::settings_from_wire)
        .transpose()
        .map_err(|e| {
            failure(
                ErrorKind::Rejected,
                kept_debug(
                    format!("debugger settings: {e:?}"),
                    format!(
                        "디버거 설정을 읽지 못함: {}",
                        e.message_in(Language::Korean)
                    ),
                ),
            )
        })?
        .unwrap_or_default();
    hbs_files::debugger_layout::settings_paired(&pairs, schema)
        .map_err(|e| failure(ErrorKind::Rejected, e))
}
pub use hbs_adapter::debugger::{arg, names};
