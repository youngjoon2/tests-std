use crate::fault::{Fault, failure, kept_debug, unsupported};
use hbs_bench::{Address, DriverDecl, ParamSchema, TransportAddress};
use hbs_files::{
    debugger_layout::Layout,
    executable_pack::{Files, VendorLibrary},
};
use hbs_schema::{Digest, Name, Value, human_text, language::Language};
use hbs_wire::{
    RawJson,
    device::{self, ErrorKind},
};
use std::path::Path;

pub struct Target {
    pub node: String,
    pub port: u16,
    pub dll: VendorLibrary,
    pub layout: Layout,
    pub byte_order: Option<bool>,
    pub byte_addressed: bool,
    pub symbols: Option<(String, u16)>,
}
fn settings(raw: Option<&RawJson>, schema: &[ParamSchema]) -> Result<Vec<(String, Value)>, Fault> {
    let pairs = raw
        .map(device::settings_from_wire)
        .transpose()
        .map_err(|e| {
            failure(
                ErrorKind::Rejected,
                kept_debug(
                    format!("TRACE32 settings: {e:?}"),
                    format!(
                        "TRACE32 설정을 읽지 못함: {}",
                        e.message_in(Language::Korean)
                    ),
                ),
            )
        })?
        .unwrap_or_default();
    hbs_files::debugger_layout::settings_paired(&pairs, schema)
        .map_err(|e| failure(ErrorKind::Rejected, e))
}
pub fn open(req: &device::DeviceOpen, driver: &DriverDecl, files: &Files) -> Result<Target, Fault> {
    if req.driver != driver.id.as_str() || req.unit.is_some() {
        return Err(failure(
            ErrorKind::Rejected,
            human_text!(
                "wrong debugger driver or unit",
                "디버거 드라이버나 유닛이 맞지 않음"
            ),
        ));
    }
    let rest = req.address.strip_prefix("tcp:").ok_or_else(|| {
        unsupported(human_text!(
            "TRACE32 requires an explicit TCP address",
            "TRACE32 드라이버에는 명시한 TCP 주소가 필요하다"
        ))
    })?;
    let address = Address {
        transport: Name::new("tcp").ok_or_else(|| {
            failure(
                ErrorKind::Io,
                human_text!("invalid transport name", "전송 이름이 올바르지 않음"),
            )
        })?,
        rest: rest.into(),
    };
    let TransportAddress::Tcp { ip, port } = TransportAddress::read(&address).map_err(|e| {
        failure(
            ErrorKind::Rejected,
            kept_debug(
                format!("TCP address: {e:?}"),
                format!("TCP 주소: {}", e.description_in(Language::Korean)),
            ),
        )
    })?
    else {
        return Err(unsupported(human_text!("expected TCP", "TCP 주소가 아님")));
    };
    let expected = driver
        .settings
        .iter()
        .find(|p| p.name.as_str() == "api_sha256")
        .and_then(|p| p.default.as_ref())
        .and_then(|d| Digest::new(&d.value))
        .ok_or_else(|| {
            failure(
                ErrorKind::Rejected,
                human_text!(
                    "admitted pack does not declare the vendor DLL digest",
                    "허용된 팩이 벤더 DLL의 다이제스트를 선언하지 않음"
                ),
            )
        })?;
    let mut path = None;
    let mut order = None;
    let mut bytes = None;
    let mut layout = None;
    let mut symbols = None;
    let mut machine = None;
    for (name, value) in settings(Some(&req.settings), &driver.settings)?
        .into_iter()
        .chain(settings(req.target.as_ref(), &driver.target)?)
    {
        match (name.as_str(), value) {
            ("api_library", Value::Text(v)) if path.is_none() => path = Some(v),
            ("api_sha256", Value::Text(v)) if v == expected.as_str() => {}
            ("byte_order", Value::Word(v)) if order.is_none() => {
                order = Some(match v.as_str() {
                    "big" => true,
                    "little" => false,
                    _ => {
                        return Err(unsupported(human_text!(
                            "unknown target byte order",
                            "모르는 타깃 바이트 순서"
                        )));
                    }
                })
            }
            ("address_unit_bytes", Value::Int(1)) if bytes.is_none() => bytes = Some(true),
            ("target_layout", Value::Path(v)) if layout.is_none() => {
                let input = files
                    .member_paired(&v)
                    .map_err(|e| failure(ErrorKind::Rejected, e))?;
                let declared = Layout::read_paired(&input.bytes)
                    .map_err(|e| failure(ErrorKind::Rejected, e))?;
                if declared.reset.is_some() || declared.breakpoint.is_some() {
                    return Err(unsupported(human_text!(
                        "RSP server reset and breakpoint settings are not TRACE32 target declarations",
                        "RSP 서버의 리셋과 중단점 설정은 TRACE32 타깃 선언이 아니다"
                    )));
                }
                layout = Some(declared);
            }
            ("symbol_file", Value::Path(v)) if symbols.is_none() => {
                files
                    .member_paired(&v)
                    .map_err(|e| failure(ErrorKind::Rejected, e))?;
                symbols = Some(v);
            }
            ("elf_machine", Value::Int(v)) if machine.is_none() => {
                machine = Some(u16::try_from(v).map_err(|_| {
                    failure(
                        ErrorKind::OutOfRange,
                        human_text!("ELF machine", "ELF 기계 번호"),
                    )
                })?)
            }
            _ => {
                return Err(failure(
                    ErrorKind::Rejected,
                    human_text!(
                        "unsupported TRACE32 setting or value: {name}",
                        "지원하지 않는 TRACE32 설정이나 값: {name}"
                    ),
                ));
            }
        }
    }
    let symbols = match (
        driver.groups.iter().any(|g| g.as_str() == "symbols"),
        symbols,
        machine,
        order,
    ) {
        (false, None, None, _) => None,
        (true, Some(path), Some(machine), Some(_)) if bytes == Some(true) => Some((path, machine)),
        _ => {
            return Err(failure(
                ErrorKind::Rejected,
                human_text!(
                    "symbols require a declared ELF file, machine, byte order and byte-addressed target",
                    "심벌에는 선언된 ELF 파일, 기계 번호, 바이트 순서와 바이트 단위 주소의 타깃이 필요하다"
                ),
            ));
        }
    };
    let path = path.ok_or_else(|| {
        failure(
            ErrorKind::Rejected,
            human_text!(
                "vendor DLL absolute path is required",
                "벤더 DLL의 절대 경로가 필요하다"
            ),
        )
    })?;
    let dll = VendorLibrary::pin_paired(Path::new(&path), &expected)
        .map_err(|e| failure(ErrorKind::Rejected, e))?;
    let [a, b, c, d] = ip;
    Ok(Target {
        node: format!("{a}.{b}.{c}.{d}"),
        port,
        dll,
        layout: layout.unwrap_or_default(),
        byte_order: order,
        byte_addressed: bytes == Some(true),
        symbols,
    })
}
