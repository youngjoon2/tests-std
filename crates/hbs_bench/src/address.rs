//! The form of a device address per transport, and its normal form: the text a device lock is
//! keyed by (contract change S3-CB; design 7 "장비 소유와 통전 기록부", DUT-8, OD-38).
//!
//! The bench decoder keeps the rest of an address as written ([`Address`]); this is the rule
//! that reads it independently of OS enumeration. The numeric forms are
//! `tcp:<IPv4>:<port>` and `serial:COM<n>`. Stage four also resolves explicit USB identity or location for serial and HID.

use crate::bench::Address;

/// The transport word of a TCP address.
const TCP: &str = "tcp";

/// The transport word of a serial address.
const SERIAL: &str = "serial";

/// The Win32 device prefix that may stand before a COM name (`\\.\COM12`).
const DEVICE_PREFIX: &str = r"\\.\";

/// The start of a serial address that names a USB identity instead of a COM number (design 14
/// `desk3`: `serial:usb=FFFF:0001:EXAMPLE0001`).
const USB_IDENTITY: &str = "usb=";

/// The letters of a COM name, in any case.
const COM: &str = "COM";

/// The largest COM number: `COMDB_MAX_PORTS_ARBITRATED`, Windows SDK 10.0.22621.0,
/// um/msports.h:101 (confirmed in S3-C decision 9).
const COM_NUMBER_MAX: u64 = 4096;

/// The digits of one IPv4 part at most (`255`).
const OCTET_DIGITS_MAX: usize = 3;

/// A declared device address, read by [`TransportAddress::read`]. Two values
/// are equal exactly when their normal forms are equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TransportAddress {
    /// `tcp:<a>.<b>.<c>.<d>:<port>`: an IPv4 address and a port from 1 to 65535.
    Tcp { ip: [u8; 4], port: u16 },
    /// `serial:COM<n>`: a COM port by its number, from 1 to 4096.
    Serial { com: u16 },
    Usb {
        transport: UsbTransport,
        selection: UsbSelection,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UsbTransport {
    Serial,
    Hid,
}
impl UsbTransport {
    pub fn word(self) -> &'static str {
        match self {
            Self::Serial => "serial",
            Self::Hid => "hid",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum UsbSelection {
    Identity {
        vendor: u16,
        product: u16,
        serial: String,
    },
    Location(String),
}
fn usb(transport: UsbTransport, rest: &str) -> Result<TransportAddress, AddressProblem> {
    fn token(text: &str) -> Result<String, AddressProblem> {
        if text.is_empty() || text.len() > 1024 || text.chars().any(char::is_control) {
            return Err(AddressProblem::UsbIdentity);
        }
        Ok(text.to_owned())
    }
    fn id(word: Option<&str>) -> Result<u16, AddressProblem> {
        let digits = word
            .filter(|s| s.len() == 4 && s.bytes().all(|v| v.is_ascii_hexdigit()))
            .ok_or(AddressProblem::UsbIdentity)?;
        u16::from_str_radix(digits, 16).map_err(|_| AddressProblem::UsbIdentity)
    }
    let selection = if let Some(text) = rest.strip_prefix(USB_IDENTITY) {
        let mut parts = text.splitn(3, ':');
        UsbSelection::Identity {
            vendor: id(parts.next())?,
            product: id(parts.next())?,
            serial: token(parts.next().ok_or(AddressProblem::UsbIdentity)?)?,
        }
    } else {
        UsbSelection::Location(token(
            rest.strip_prefix("location=")
                .ok_or(AddressProblem::UsbIdentity)?,
        )?)
    };
    Ok(TransportAddress::Usb {
        transport,
        selection,
    })
}
/// Why an address is not of a form [`TransportAddress::read`] takes. Each refusal is final:
/// nothing reads the text as another form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressProblem {
    /// An unrecognized transport word.
    TransportUnknown,
    /// Invalid vendor/product digits, missing serial or invalid location.
    UsbIdentity,
    /// A serial address is not `COM<digits>`, with or without `\\.\` before it.
    SerialForm,
    /// The COM number is 0 or above 4096.
    ComNumberRange,
    /// A TCP address is not `<host>:<port>` with both written and no other `:` outside
    /// brackets.
    TcpForm,
    /// The host is a name (`localhost` among them): stage 3 takes IP numbers only, so that one
    /// device does not get two keys from two spellings (`hbs_bench.md` 31.2).
    HostName,
    /// The host is in brackets, the form of an IPv6 address (`[::1]`): stage 3 takes IPv4
    /// only.
    Ipv6Host,
    /// The host holds a character that neither an IPv4 address nor a host name has.
    HostForm,
    /// The host is digits and dots but not four decimal parts from 0 to 255 without a leading
    /// zero (`192.0.2`, `192.0.2.256`, `192.0.2.010`).
    Ipv4Form,
    /// The port is not decimal digits.
    PortForm,
    /// The port is 0 or above 65535.
    PortRange,
}

impl AddressProblem {
    pub fn description(self) -> &'static str {
        self.description_in(hbs_schema::language::Language::Korean)
    }
    pub fn description_in(self, lang: hbs_schema::language::Language) -> &'static str {
        use AddressProblem::*;
        match self {
            TransportUnknown => lang.label("Unsupported transport", "지원하지 않는 전송"),
            UsbIdentity => lang.label(
                "Invalid USB identity or location address",
                "USB 신원 또는 위치 주소 형식이 아님",
            ),
            SerialForm => lang.label("Invalid serial address", "직렬 주소 형식이 아님"),
            ComNumberRange => lang.label(
                "Serial port number outside range",
                "직렬 포트 번호가 범위 밖",
            ),
            TcpForm => lang.label("Invalid TCP address", "TCP 주소 형식이 아님"),
            HostName => lang.label("Host names are unavailable", "호스트 이름을 사용할 수 없음"),
            Ipv6Host => lang.label(
                "IPv6 addresses are unavailable",
                "IPv6 주소를 사용할 수 없음",
            ),
            HostForm => lang.label("Invalid host address", "호스트 주소 형식이 아님"),
            Ipv4Form => lang.label("Invalid IPv4 address", "IPv4 주소 형식이 아님"),
            PortForm => lang.label("Invalid port number", "포트 번호 형식이 아님"),
            PortRange => lang.label("Port number outside range", "포트 번호가 범위 밖"),
        }
    }
}

impl TransportAddress {
    /// Reads the address of a bench device (`hbs_bench.md` 31.2). It does not look at the
    /// driver: whether the driver takes the transport is the plan's check.
    pub fn read(address: &Address) -> Result<TransportAddress, AddressProblem> {
        match address.transport.as_str() {
            TCP => tcp(&address.rest),
            SERIAL
                if address.rest.starts_with(USB_IDENTITY)
                    || address.rest.starts_with("location=") =>
            {
                usb(UsbTransport::Serial, &address.rest)
            }
            SERIAL => serial(&address.rest),
            "hid" => usb(UsbTransport::Hid, &address.rest),
            _ => Err(AddressProblem::TransportUnknown),
        }
    }

    /// Numeric TCP and serial forms write every number in
    /// decimal without a leading zero. Two spellings of one address (letter case of `COM`, the
    /// `\\.\` prefix, leading zeros of the COM number or the port) give the same text; two
    /// addresses give two texts.
    pub fn normal_form(&self) -> String {
        match self {
            TransportAddress::Tcp {
                ip: [a, b, c, d],
                port,
            } => format!("{TCP}:{a}.{b}.{c}.{d}:{port}"),
            TransportAddress::Serial { com } => format!("{SERIAL}:{COM}{com}"),
            TransportAddress::Usb {
                transport,
                selection,
            } => match selection {
                UsbSelection::Identity {
                    vendor,
                    product,
                    serial,
                } => format!(
                    "{}:usb={vendor:04X}:{product:04X}:{serial}",
                    transport.word()
                ),
                UsbSelection::Location(path) => format!("{}:location={path}", transport.word()),
            },
        }
    }
}

/// `serial:` followed by `COM<n>`, `\\.\` allowed before it, `COM` in any letter case and `n`
/// with any leading zeros.
fn serial(rest: &str) -> Result<TransportAddress, AddressProblem> {
    let name = rest.strip_prefix(DEVICE_PREFIX).unwrap_or(rest);
    let (letters, digits) = name
        .split_at_checked(COM.len())
        .ok_or(AddressProblem::SerialForm)?;
    if !letters.eq_ignore_ascii_case(COM) {
        return Err(AddressProblem::SerialForm);
    }
    let number = decimal(digits).ok_or(AddressProblem::SerialForm)?;
    if number == 0 || number > COM_NUMBER_MAX {
        return Err(AddressProblem::ComNumberRange);
    }
    let com = u16::try_from(number).map_err(|_| AddressProblem::ComNumberRange)?;
    Ok(TransportAddress::Serial { com })
}

/// `tcp:` followed by `<host>:<port>`, split at the last `:`. The host is read before the
/// port, so a text with two faults gives the host's.
fn tcp(rest: &str) -> Result<TransportAddress, AddressProblem> {
    let (host, port) = rest.rsplit_once(':').ok_or(AddressProblem::TcpForm)?;
    if host.is_empty() || port.is_empty() {
        return Err(AddressProblem::TcpForm);
    }
    let ip = host_ip(host)?;
    let port = decimal(port).ok_or(AddressProblem::PortForm)?;
    let port = u16::try_from(port)
        .ok()
        .filter(|port| *port != 0)
        .ok_or(AddressProblem::PortRange)?;
    Ok(TransportAddress::Tcp { ip, port })
}

/// The IPv4 address a host text writes, or why the host is refused.
fn host_ip(host: &str) -> Result<[u8; 4], AddressProblem> {
    if host
        .bytes()
        .all(|byte| byte.is_ascii_digit() || byte == b'.')
    {
        return ipv4(host).ok_or(AddressProblem::Ipv4Form);
    }
    // An IPv6 address before a port is written in brackets (RFC 3986, section 3.2.2).
    if host.len() >= 2 && host.starts_with('[') && host.ends_with(']') {
        return Err(AddressProblem::Ipv6Host);
    }
    if host.contains(':') {
        return Err(AddressProblem::TcpForm);
    }
    if host
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'.')
    {
        return Err(AddressProblem::HostName);
    }
    Err(AddressProblem::HostForm)
}

/// Four parts joined by single dots, each a decimal from 0 to 255 without a leading zero.
fn ipv4(host: &str) -> Option<[u8; 4]> {
    let mut parts = host.split('.');
    let mut ip = [0u8; 4];
    for slot in &mut ip {
        *slot = octet(parts.next()?)?;
    }
    parts.next().is_none().then_some(ip)
}

/// One part of an IPv4 address. A leading zero is refused: some readers take `010` as octal,
/// so the text would name two addresses.
fn octet(part: &str) -> Option<u8> {
    if part.len() > OCTET_DIGITS_MAX {
        return None;
    }
    u8::try_from(crate::read::plain_number(part)?).ok()
}

/// The value of a non-empty run of ASCII decimal digits, leading zeros allowed. `None` for an
/// empty text or any other character. A value beyond `u64` stays at `u64::MAX`, which every
/// range here refuses.
fn decimal(text: &str) -> Option<u64> {
    if text.is_empty() {
        return None;
    }
    text.bytes().try_fold(0u64, |value, byte| {
        byte.is_ascii_digit().then(|| {
            value
                .saturating_mul(10)
                .saturating_add(u64::from(byte - b'0'))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{decimal, octet};

    /// Digits saturate instead of overflowing, so an endless number is still refused by the
    /// range checks; any other character is no number.
    #[test]
    fn decimal_reads_digits_and_saturates() {
        assert_eq!(decimal("0"), Some(0));
        assert_eq!(decimal("007"), Some(7));
        assert_eq!(decimal(&"9".repeat(40)), Some(u64::MAX));
        assert_eq!(decimal(""), None);
        assert_eq!(decimal("1a"), None);
        assert_eq!(decimal("+1"), None);
        assert_eq!(decimal("\u{663}"), None);
    }

    /// An IPv4 part is 0 to 255 in at most three digits, without a leading zero.
    #[test]
    fn an_octet_has_no_leading_zero() {
        assert_eq!(octet("0"), Some(0));
        assert_eq!(octet("255"), Some(255));
        assert_eq!(octet("256"), None);
        assert_eq!(octet("010"), None);
        assert_eq!(octet("00"), None);
        assert_eq!(octet("0255"), None);
        assert_eq!(octet(""), None);
    }
}
