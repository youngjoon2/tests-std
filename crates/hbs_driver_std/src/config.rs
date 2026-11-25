//! Address and setting selection is explicit; no guessed transport or implicit serial values.
use crate::load::Loaded;
use hbs_bench::{
    ParamSchema, TransportAddress,
    descriptor::{FramingKind, SettingAtom},
};
use hbs_schema::{Name, TreeKind, UnitTable, Value};
use hbs_transport::{ChannelSettings, FlowControl, Parity, SerialSettings, StopBits};
use hbs_wire::device::{DeviceOpen, TunnelAddress};

pub enum Address {
    Physical(TransportAddress, ChannelSettings),
    Tunnel(
        TunnelAddress,
        Option<(
            hbs_transport::hid::ReportLayout,
            hbs_transport::hid::ReportLayout,
        )>,
    ),
}
impl Address {
    pub fn output_report(&self) -> Option<hbs_transport::hid::ReportLayout> {
        match self {
            Self::Physical(_, ChannelSettings::Hid { output, .. })
            | Self::Tunnel(_, Some((_, output))) => Some(*output),
            _ => None,
        }
    }
}
pub struct OpenConfig {
    pub address: Address,
    pub target: Vec<(Name, Value)>,
    pub unit: Option<u8>,
}

fn values(
    raw: Vec<(String, TreeKind)>,
    schema: &[ParamSchema],
    units: &UnitTable,
) -> Result<Vec<(Name, Value)>, String> {
    for (name, _) in &raw {
        if !schema.iter().any(|entry| entry.name.as_str() == name) {
            return Err(format!("undeclared setting {name}"));
        }
    }
    schema
        .iter()
        .map(|entry| {
            let kind = hbs_catalog::read_type_word(&entry.type_word.value, units)
                .map_err(|e| format!("setting type: {e:?}"))?;
            let written = raw
                .iter()
                .find(|(name, _)| name == entry.name.as_str())
                .map(|(_, value)| value.clone())
                .or_else(|| {
                    entry
                        .default
                        .as_ref()
                        .map(|value| TreeKind::Text(value.value.clone()))
                })
                .ok_or_else(|| format!("missing declared setting {}", entry.name.as_str()))?;
            let value = hbs_catalog::read_setting_value(&written, &kind, units)
                .map_err(|e| format!("setting {}: {e:?}", entry.name.as_str()))?;
            Ok((entry.name.clone(), value))
        })
        .collect()
}

pub fn open(request: &DeviceOpen, loaded: &Loaded) -> Result<OpenConfig, String> {
    if request.driver != loaded.driver.id.as_str() {
        return Err("open names another driver".into());
    }
    let settings = hbs_wire::device::settings_from_wire(&request.settings)
        .map_err(|e| format!("settings dictionary: {e:?}"))?;
    let settings = values(settings, &loaded.descriptor.settings, &loaded.units)?;
    let target = match &request.target {
        Some(raw) => hbs_wire::device::settings_from_wire(raw)
            .map_err(|e| format!("target dictionary: {e:?}"))?,
        None => Vec::new(),
    };
    let framing = loaded.descriptor.framing.kind;
    let unit = unit(
        framing,
        request.unit.as_deref(),
        target.iter().any(|(name, _)| name == "unit")
            || loaded
                .descriptor
                .target
                .iter()
                .any(|entry| entry.name.as_str() == "unit"),
    )?;
    let target = values(target, &loaded.descriptor.target, &loaded.units)?;
    if let Some(tunnel) = TunnelAddress::parse(&request.address) {
        let reports = match loaded.descriptor.transport.as_ref() {
            Some(declared) => {
                let config = channel_settings(declared.kind.value.as_str(), loaded, settings)?;
                match config {
                    ChannelSettings::Hid { input, output } => Some((input, output)),
                    _ => None,
                }
            }
            None => None,
        };
        return Ok(OpenConfig {
            address: Address::Tunnel(tunnel, reports),
            target,
            unit,
        });
    }
    let (transport, rest) = request
        .address
        .split_once(':')
        .ok_or("address needs an explicit transport")?;
    let address = TransportAddress::read(&hbs_bench::Address {
        transport: Name::new(transport).ok_or("invalid transport name")?,
        rest: rest.into(),
    })
    .map_err(|e| format!("address: {e:?}"))?;
    let transport = carrier(framing, &address)?;
    if !loaded
        .driver
        .transports
        .iter()
        .any(|name| name.as_str() == transport)
    {
        return Err("address transport is not declared by the driver".into());
    }
    let settings = channel_settings(transport, loaded, settings)?;
    hbs_transport::validate_open(address.clone(), settings)
        .map_err(|e| format!("transport settings: {e:?}"))?;
    Ok(OpenConfig {
        address: Address::Physical(address, settings),
        target,
        unit,
    })
}

/// The bench device's `unit`: one source only, never defaulted (judgment 34). RTU takes a
/// serial address 1..247. The MBAP unit identifier is any byte: 0xFF for a server addressed
/// by its IP address, a serial unit behind a gateway (Modbus TCP guide V1.0b, 3.1.3).
fn unit(framing: FramingKind, written: Option<&str>, target: bool) -> Result<Option<u8>, String> {
    let name = match framing {
        FramingKind::ModbusRtu => "RTU",
        FramingKind::ModbusTcp => "Modbus TCP",
        _ => {
            if written.is_some() {
                return Err("unit is only supported by modbus_rtu and modbus_tcp framing".into());
            }
            return Ok(None);
        }
    };
    if target {
        return Err(format!(
            "{name} forbids target.unit; declare unit on this device in the bench file"
        ));
    }
    let value = written
        .filter(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|text| text.parse::<u8>().ok());
    match (framing, value) {
        (FramingKind::ModbusRtu, Some(value @ 1..=247)) | (FramingKind::ModbusTcp, Some(value)) => {
            Ok(Some(value))
        }
        (FramingKind::ModbusRtu, _) => {
            Err("RTU requires unit in 1..247 on this device in the bench file".into())
        }
        _ => Err("Modbus TCP requires unit in 0..255 on this device in the bench file".into()),
    }
}

/// The transport word of a physical address; Modbus TCP framing runs over tcp only.
fn carrier(framing: FramingKind, address: &TransportAddress) -> Result<&'static str, String> {
    let transport = match address {
        TransportAddress::Tcp { .. } => "tcp",
        TransportAddress::Serial { .. } => "serial",
        TransportAddress::Usb { transport, .. } => transport.word(),
    };
    if framing == FramingKind::ModbusTcp && transport != "tcp" {
        return Err("Modbus TCP framing needs a tcp address".into());
    }
    Ok(transport)
}

fn channel_settings(
    transport: &str,
    loaded: &Loaded,
    settings: Vec<(Name, Value)>,
) -> Result<ChannelSettings, String> {
    // A declared TCP alternative needs no serial line settings. HID requires the
    // packet layout on both sides; its bytes cannot use a byte-stream alternative.
    if loaded
        .descriptor
        .transport
        .as_ref()
        .is_some_and(|declared| {
            declared.kind.value.as_str() != transport
                && (transport != "tcp" || declared.kind.value.as_str() == "hid")
        })
    {
        return Err("descriptor constants select another transport".into());
    }
    Ok(if transport == "tcp" {
        ChannelSettings::Tcp
    } else {
        let mut constants = Vec::new();
        if let Some(declared) = &loaded.descriptor.transport {
            for (name, value) in &declared.values {
                constants.push((
                    name.value.clone(),
                    match &value.value {
                        SettingAtom::Text(text) => Value::Text(text.clone()),
                        SettingAtom::Integer(value) => Value::Int(*value),
                        SettingAtom::Bool(value) => Value::Bool(*value),
                    },
                ));
            }
        }
        for (name, value) in settings {
            if constants.iter().any(|(held, _)| held == &name) {
                return Err(format!("{transport} setting has two sources"));
            }
            constants.push((name, value));
        }
        if transport == "hid" {
            hid(&constants)?
        } else {
            ChannelSettings::Serial(serial(&constants)?)
        }
    })
}

fn serial(values: &[(Name, Value)]) -> Result<SerialSettings, String> {
    const KEYS: [&str; 7] = [
        "baud",
        "data_bits",
        "parity",
        "stop_bits",
        "flow",
        "dtr",
        "rts",
    ];
    if values
        .iter()
        .any(|(name, _)| !KEYS.contains(&name.as_str()))
    {
        return Err("unknown serial setting".into());
    }
    let get = |name: &str| {
        values
            .iter()
            .find(|(key, _)| key.as_str() == name)
            .map(|(_, value)| value)
            .ok_or_else(|| format!("serial needs explicit {name}"))
    };
    let integer = |name| match get(name)? {
        Value::Int(value) => Ok(*value),
        _ => Err(format!("serial {name} is not an integer")),
    };
    let boolean = |name| match get(name)? {
        Value::Bool(value) => Ok(*value),
        _ => Err(format!("serial {name} is not boolean")),
    };
    let word = |name| match get(name)? {
        Value::Word(value) => Ok(value.as_str()),
        Value::Text(value) => Ok(value.as_str()),
        _ => Err(format!("serial {name} is not text")),
    };
    Ok(SerialSettings {
        baud: u32::try_from(integer("baud")?).map_err(|_| "baud is outside u32")?,
        data_bits: u8::try_from(integer("data_bits")?).map_err(|_| "data_bits is outside u8")?,
        parity: match word("parity")? {
            "none" => Parity::None,
            "odd" => Parity::Odd,
            "even" => Parity::Even,
            "mark" => Parity::Mark,
            "space" => Parity::Space,
            _ => return Err("unknown serial parity".into()),
        },
        stop_bits: match word("stop_bits")? {
            "one" => StopBits::One,
            "one_and_half" => StopBits::OneAndHalf,
            "two" => StopBits::Two,
            _ => return Err("unknown serial stop bits".into()),
        },
        flow: match word("flow")? {
            "none" => FlowControl::None,
            "cts" => FlowControl::Cts,
            "xon_xoff" => FlowControl::XonXoff,
            _ => return Err("unknown serial flow control".into()),
        },
        dtr: boolean("dtr")?,
        rts: boolean("rts")?,
    })
}

fn hid(values: &[(Name, Value)]) -> Result<ChannelSettings, String> {
    use hbs_transport::hid::ReportLayout;
    if values.iter().any(|(key, _)| {
        !matches!(
            key.as_str(),
            "input_id" | "output_id" | "input_bytes" | "output_bytes"
        )
    }) {
        return Err("unknown HID transport setting".into());
    }
    let field = |key: &str| match values
        .iter()
        .find(|(n, _)| n.as_str() == key)
        .map(|(_, v)| v)
    {
        Some(Value::Int(n)) => Ok(*n),
        _ => Err(format!("HID needs explicit integer {key}")),
    };
    let layout = |id: &str, size: &str| -> Result<ReportLayout, String> {
        let number = u8::try_from(field(id)?).map_err(|_| format!("{id} outside 0..255"))?;
        let length = u16::try_from(field(size)?)
            .ok()
            .and_then(std::num::NonZeroU16::new)
            .ok_or_else(|| format!("{size} outside 1..65535"))?;
        Ok(ReportLayout { id: number, length })
    };
    Ok(ChannelSettings::Hid {
        input: layout("input_id", "input_bytes")?,
        output: layout("output_id", "output_bytes")?,
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn modbus_units_come_once_from_the_bench_device_and_rtu_and_tcp_ranges_differ() {
        // Mutation: TCP takes the RTU range, a missing unit gets a default, target.unit is a
        // second source, or a line framing accepts a unit.
        use FramingKind::{Ascii, ModbusRtu, ModbusTcp};
        assert_eq!(unit(ModbusTcp, Some("255"), false), Ok(Some(255)));
        assert_eq!(unit(ModbusTcp, Some("0"), false), Ok(Some(0)));
        assert_eq!(unit(ModbusRtu, Some("247"), false), Ok(Some(247)));
        for (framing, written) in [
            (ModbusTcp, None),
            (ModbusTcp, Some("256")),
            (ModbusTcp, Some("")),
            (ModbusTcp, Some("+1")),
            (ModbusRtu, Some("0")),
            (ModbusRtu, Some("248")),
            (ModbusRtu, Some("255")),
        ] {
            let refused = unit(framing, written, false).unwrap_err();
            assert!(refused.contains("bench file"), "{written:?}: {refused}");
        }
        for framing in [ModbusRtu, ModbusTcp] {
            assert!(
                unit(framing, Some("1"), true)
                    .unwrap_err()
                    .contains("target.unit")
            );
        }
        assert!(unit(Ascii, Some("1"), false).is_err());
        assert_eq!(unit(Ascii, None, false), Ok(None));
    }

    #[test]
    fn modbus_tcp_framing_refuses_every_address_but_tcp_before_settings_are_read() {
        // Mutation: the framing check is dropped and a serial or USB address reaches the
        // driver's transport list.
        let serial = TransportAddress::Serial { com: 3 };
        let usb = TransportAddress::Usb {
            transport: hbs_bench::UsbTransport::Serial,
            selection: hbs_bench::UsbSelection::Location("EXAMPLE0001".into()),
        };
        for address in [&serial, &usb] {
            assert!(carrier(FramingKind::ModbusTcp, address).is_err());
        }
        assert_eq!(carrier(FramingKind::ModbusRtu, &serial), Ok("serial"));
        let tcp = TransportAddress::Tcp {
            ip: [127, 0, 0, 1],
            port: 1,
        };
        assert_eq!(carrier(FramingKind::ModbusTcp, &tcp), Ok("tcp"));
    }
}
