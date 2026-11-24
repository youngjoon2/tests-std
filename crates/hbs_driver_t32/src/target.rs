use hbs_adapter::{
    DeviceError,
    debugger::{failure, unsupported},
};
use hbs_bench::{Address, DriverDecl, ParamSchema, TransportAddress};
use hbs_files::{
    debugger_layout::Layout,
    executable_pack::{Files, VendorLibrary},
};
use hbs_schema::{Digest, Name, Value};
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
fn settings(
    raw: Option<&RawJson>,
    schema: &[ParamSchema],
) -> Result<Vec<(String, Value)>, DeviceError> {
    let pairs = raw
        .map(device::settings_from_wire)
        .transpose()
        .map_err(|e| failure(ErrorKind::Rejected, format!("TRACE32 settings: {e:?}")))?
        .unwrap_or_default();
    hbs_files::debugger_layout::settings(&pairs, schema)
        .map_err(|e| failure(ErrorKind::Rejected, e))
}
pub fn open(
    req: &device::DeviceOpen,
    driver: &DriverDecl,
    files: &Files,
) -> Result<Target, DeviceError> {
    if req.driver != driver.id.as_str() || req.unit.is_some() {
        return Err(failure(
            ErrorKind::Rejected,
            "wrong debugger driver or unit",
        ));
    }
    let rest = req
        .address
        .strip_prefix("tcp:")
        .ok_or_else(|| unsupported("TRACE32 requires an explicit TCP address"))?;
    let address = Address {
        transport: Name::new("tcp")
            .ok_or_else(|| failure(ErrorKind::Io, "invalid transport name"))?,
        rest: rest.into(),
    };
    let TransportAddress::Tcp { ip, port } = TransportAddress::read(&address)
        .map_err(|e| failure(ErrorKind::Rejected, format!("TCP address: {e:?}")))?
    else {
        return Err(unsupported("expected TCP"));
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
                "admitted pack does not declare the vendor DLL digest",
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
                    _ => return Err(unsupported("unknown target byte order")),
                })
            }
            ("address_unit_bytes", Value::Int(1)) if bytes.is_none() => bytes = Some(true),
            ("target_layout", Value::Path(v)) if layout.is_none() => {
                let input = files
                    .member(&v)
                    .map_err(|e| failure(ErrorKind::Rejected, e))?;
                let declared =
                    Layout::read(&input.bytes).map_err(|e| failure(ErrorKind::Rejected, e))?;
                if declared.reset.is_some() || declared.breakpoint.is_some() {
                    return Err(unsupported(
                        "RSP server reset and breakpoint settings are not TRACE32 target declarations",
                    ));
                }
                layout = Some(declared);
            }
            ("symbol_file", Value::Path(v)) if symbols.is_none() => {
                files
                    .member(&v)
                    .map_err(|e| failure(ErrorKind::Rejected, e))?;
                symbols = Some(v);
            }
            ("elf_machine", Value::Int(v)) if machine.is_none() => {
                machine = Some(
                    u16::try_from(v).map_err(|_| failure(ErrorKind::OutOfRange, "ELF machine"))?,
                )
            }
            _ => {
                return Err(failure(
                    ErrorKind::Rejected,
                    format!("unsupported TRACE32 setting or value: {name}"),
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
                "symbols require a declared ELF file, machine, byte order and byte-addressed target",
            ));
        }
    };
    let path =
        path.ok_or_else(|| failure(ErrorKind::Rejected, "vendor DLL absolute path is required"))?;
    let dll = VendorLibrary::pin(Path::new(&path), &expected)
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
