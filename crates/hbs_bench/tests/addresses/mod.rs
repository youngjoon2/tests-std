//! The form and normal form of a device address (`hbs_bench.md` 31.2, contract change S3-CB),
//! row by row: every form stage 3 takes with its normal form, every refusal with its reason,
//! the spellings of one device that give one key and the devices that give two, the five
//! addresses of `desk3` (whose decoding stays as it was), and the guarantees over arbitrary
//! texts.

use hbs_bench::fixtures::bench_desk3;
use hbs_bench::{Address, AddressProblem, TransportAddress, decode_bench};
use hbs_schema::fixtures::name;
use proptest::prelude::*;

use crate::example_trees::tree_bench_desk3;

/// The address `<transport>:<rest>` as the bench decoder splits it: at the first `:`.
fn address(text: &str) -> Address {
    let (transport, rest) = text
        .split_once(':')
        .unwrap_or_else(|| panic!("{text:?} has no transport"));
    Address {
        transport: name(transport),
        rest: rest.to_owned(),
    }
}

fn read(text: &str) -> Result<TransportAddress, AddressProblem> {
    TransportAddress::read(&address(text))
}

/// The address a text reads as, and its normal form.
fn normal(text: &str) -> (TransportAddress, String) {
    let read = read(text).unwrap_or_else(|problem| panic!("{text:?} is refused: {problem:?}"));
    let key = read.normal_form();
    (read, key)
}

fn tcp(ip: [u8; 4], port: u16) -> TransportAddress {
    TransportAddress::Tcp { ip, port }
}

fn serial(com: u16) -> TransportAddress {
    TransportAddress::Serial { com }
}

// ---- the forms stage 3 takes ----

/// `tcp:<IPv4>:<port>`: four decimal parts and a port from 1 to 65535; the normal form writes
/// them in decimal without leading zeros.
#[test]
fn a_tcp_address_is_an_ipv4_address_and_a_port() {
    let rows: [(&str, TransportAddress, &str); 6] = [
        (
            "tcp:192.0.2.10:5555",
            tcp([192, 0, 2, 10], 5555),
            "tcp:192.0.2.10:5555",
        ),
        (
            "tcp:127.0.0.1:20000",
            tcp([127, 0, 0, 1], 20000),
            "tcp:127.0.0.1:20000",
        ),
        ("tcp:192.0.2.0:1", tcp([192, 0, 2, 0], 1), "tcp:192.0.2.0:1"),
        (
            "tcp:192.0.2.255:65535",
            tcp([192, 0, 2, 255], 65535),
            "tcp:192.0.2.255:65535",
        ),
        (
            "tcp:192.0.2.10:05555",
            tcp([192, 0, 2, 10], 5555),
            "tcp:192.0.2.10:5555",
        ),
        (
            "tcp:127.0.0.1:000020000",
            tcp([127, 0, 0, 1], 20000),
            "tcp:127.0.0.1:20000",
        ),
    ];
    for (text, value, form) in rows {
        assert_eq!(normal(text), (value, form.to_owned()), "{text}");
    }
}

/// `serial:COM<n>`: `COM` in any letter case, `\\.\` before it or not, the number from 1 to
/// 4096 with any leading zeros; the normal form is `serial:COM<n>`.
#[test]
fn a_serial_address_is_a_com_port_by_number() {
    let rows: [(&str, TransportAddress, &str); 9] = [
        ("serial:COM3", serial(3), "serial:COM3"),
        ("serial:com3", serial(3), "serial:COM3"),
        ("serial:Com3", serial(3), "serial:COM3"),
        (r"serial:\\.\COM3", serial(3), "serial:COM3"),
        (r"serial:\\.\cOm3", serial(3), "serial:COM3"),
        ("serial:COM03", serial(3), "serial:COM3"),
        (r"serial:\\.\com0003", serial(3), "serial:COM3"),
        ("serial:COM1", serial(1), "serial:COM1"),
        ("serial:COM4096", serial(4096), "serial:COM4096"),
    ];
    for (text, value, form) in rows {
        assert_eq!(normal(text), (value, form.to_owned()), "{text}");
    }
}

// ---- the refusals ----

/// Every text outside the two forms is refused with its reason, and none is read as another
/// form.
#[test]
fn every_other_text_is_refused_with_its_reason() {
    use AddressProblem::*;
    let rows: &[(&str, AddressProblem)] = &[
        // The transport.
        ("udp:192.0.2.10:5555", TransportUnknown),
        ("TCP:192.0.2.10:5555", TransportUnknown),
        ("Serial:COM3", TransportUnknown),
        ("usb:FFFF:0001:EXAMPLE0001", TransportUnknown),
        // A USB identity is stage 4 (OD-38).
        ("serial:usb=FF:0001:EXAMPLE0001", UsbIdentity),
        ("serial:usb=", UsbIdentity),
        // The serial form.
        ("serial:COM", SerialForm),
        ("serial:CO", SerialForm),
        ("serial:COMx", SerialForm),
        ("serial:COM3:", SerialForm),
        ("serial:COM 3", SerialForm),
        ("serial: COM3", SerialForm),
        ("serial:COM3 ", SerialForm),
        ("serial:COM+3", SerialForm),
        ("serial:COM-3", SerialForm),
        ("serial:COM\u{FF13}", SerialForm),
        ("serial:LPT1", SerialForm),
        (r"serial:\\?\COM3", SerialForm),
        ("serial://./COM3", SerialForm),
        (r"serial:\\.\\COM3", SerialForm),
        ("serial:USB=FFFF:0001:EXAMPLE0001", SerialForm),
        // The COM number.
        ("serial:COM0", ComNumberRange),
        ("serial:COM000", ComNumberRange),
        ("serial:COM4097", ComNumberRange),
        ("serial:COM99999999999999999999999", ComNumberRange),
        // The TCP form.
        ("tcp:192.0.2.10", TcpForm),
        ("tcp:192.0.2.10:", TcpForm),
        ("tcp::5555", TcpForm),
        ("tcp:192.0.2.10:5555:1", TcpForm),
        ("tcp:::1:5555", TcpForm),
        ("tcp:[::1:5555", TcpForm),
        // A host name, `localhost` among them (lead decision: IP numbers only).
        ("tcp:localhost:20000", HostName),
        ("tcp:LOCALHOST:20000", HostName),
        ("tcp:localhost.:20000", HostName),
        ("tcp:192.0.2.1a:5555", HostName),
        // IPv6.
        ("tcp:[::1]:5555", Ipv6Host),
        ("tcp:[::ffff:192.0.2.10]:5555", Ipv6Host),
        // A character no host has.
        ("tcp:192.0.2.10 :5555", HostForm),
        ("tcp: 192.0.2.10:5555", HostForm),
        ("tcp:192_0_2_10:5555", HostForm),
        ("tcp:192.0.2.10/24:5555", HostForm),
        ("tcp://192.0.2.10:5555", HostForm),
        ("tcp:[192.0.2.10:5555", HostForm),
        // IPv4.
        ("tcp:192.0.2:5555", Ipv4Form),
        ("tcp:192.0.2.10.1:5555", Ipv4Form),
        ("tcp:192.0.2.256:5555", Ipv4Form),
        ("tcp:192.0.2.010:5555", Ipv4Form),
        ("tcp:192.0.2.00:5555", Ipv4Form),
        ("tcp:192.0..10:5555", Ipv4Form),
        ("tcp:.192.0.2.10:5555", Ipv4Form),
        ("tcp:192.0.2.10.:5555", Ipv4Form),
        ("tcp:3221225994:5555", Ipv4Form),
        // The port.
        ("tcp:192.0.2.10:+5555", PortForm),
        ("tcp:192.0.2.10:-1", PortForm),
        ("tcp:192.0.2.10:0x15b3", PortForm),
        ("tcp:192.0.2.10:55 55", PortForm),
        ("tcp:192.0.2.10: 5555", PortForm),
        ("tcp:192.0.2.10:http", PortForm),
        ("tcp:192.0.2.10:0", PortRange),
        ("tcp:192.0.2.10:00000", PortRange),
        ("tcp:192.0.2.10:65536", PortRange),
        ("tcp:192.0.2.10:99999999999999999999999", PortRange),
    ];
    for (text, problem) in rows {
        assert_eq!(read(text), Err(*problem), "{text}");
    }
}

/// A text with two faults gives the first in the order transport, form, host, port.
#[test]
fn the_first_fault_in_the_order_of_the_form_is_the_reason() {
    assert_eq!(
        read("tcp:localhost:0"),
        Err(AddressProblem::HostName),
        "host before port"
    );
    assert_eq!(read("tcp:192.0.2.256:x"), Err(AddressProblem::Ipv4Form));
    assert_eq!(read("tcp:localhost"), Err(AddressProblem::TcpForm));
    assert_eq!(
        read("serial:usb=COM3"),
        Err(AddressProblem::UsbIdentity),
        "a USB identity is never read as a COM name"
    );
}

// ---- one device, one key ----

/// The spellings of one device give one normal form: letter case of `COM`, `\\.\`, leading
/// zeros of the COM number and of the port (OD-38, annex 1 S3-CS acceptance 6).
#[test]
fn the_spellings_of_one_device_give_one_normal_form() {
    let groups: [&[&str]; 3] = [
        &[
            "serial:COM3",
            "serial:com3",
            "serial:cOM3",
            r"serial:\\.\COM3",
            r"serial:\\.\com3",
            "serial:COM03",
            "serial:COM0003",
            r"serial:\\.\Com003",
        ],
        &["serial:COM12", r"serial:\\.\COM12", "serial:com012"],
        &[
            "tcp:192.0.2.10:5555",
            "tcp:192.0.2.10:05555",
            "tcp:192.0.2.10:0005555",
        ],
    ];
    for group in groups {
        let forms: Vec<String> = group.iter().map(|text| normal(text).1).collect();
        assert!(
            forms.iter().all(|form| *form == forms[0]),
            "{group:?}: {forms:?}"
        );
        let values: Vec<TransportAddress> = group.iter().map(|text| normal(text).0).collect();
        assert!(values.iter().all(|value| *value == values[0]), "{group:?}");
    }
}

/// Another COM number, another host text or another port is another normal form. A name and
/// the number it may stand for are not made one key: the name is refused.
#[test]
fn other_devices_give_other_normal_forms() {
    let texts = [
        "serial:COM3",
        "serial:COM4",
        "serial:COM30",
        "serial:COM300",
        "tcp:192.0.2.10:5555",
        "tcp:192.0.2.11:5555",
        "tcp:192.0.2.10:5556",
        "tcp:192.0.2.1:5555",
        "tcp:127.0.0.1:5555",
        "tcp:127.0.0.2:5555",
    ];
    let forms: Vec<String> = texts.iter().map(|text| normal(text).1).collect();
    for (i, left) in forms.iter().enumerate() {
        for right in &forms[i + 1..] {
            assert_ne!(left, right);
        }
    }
    assert_eq!(read("tcp:localhost:5555"), Err(AddressProblem::HostName));
}

/// A TCP key and a serial key never meet: the normal form starts with the transport.
#[test]
fn the_normal_form_starts_with_its_transport() {
    assert!(normal("tcp:192.0.2.3:3").1.starts_with("tcp:"));
    assert!(normal("serial:COM3").1.starts_with("serial:"));
    assert_ne!(normal("tcp:192.0.2.3:3").0, normal("serial:COM3").0);
}

// ---- desk3 ----

/// `desk3` decodes as before, without a finding (the rule is not in the decoder); its five
/// addresses read as the table says: the TCP number address is read, USB identities retain their stable keys, and the host name is refused.
#[test]
fn desk3_decodes_as_before_and_its_addresses_read_as_the_table_says() {
    let decoded = decode_bench(&tree_bench_desk3(), Some("desk3"));
    assert!(decoded.diagnostics.is_empty(), "{:#?}", decoded.diagnostics);
    let bench = decoded.value.unwrap_or_else(|| panic!("no bench"));
    assert_eq!(bench, bench_desk3());
    let read: Vec<(&str, Result<String, AddressProblem>)> = bench
        .devices
        .iter()
        .map(|device| {
            (
                device.name.as_str(),
                TransportAddress::read(&address_of(device).value).map(|value| value.normal_form()),
            )
        })
        .collect();
    assert_eq!(
        read,
        vec![
            ("psu1", Ok("tcp:192.0.2.10:5555".to_owned())),
            ("relay1", Ok("serial:usb=FFFF:0001:EXAMPLE0001".into())),
            ("t32", Err(AddressProblem::HostName)),
            ("con1", Ok("serial:usb=FFFF:0002:EXAMPLE0002".into())),
            ("can1", Ok("serial:usb=FFFF:0003:EXAMPLE0003".into())),
        ]
    );
}

// ---- guarantees ----

/// The texts arbitrary addresses are made of: the characters of the forms and some others.
fn any_rest() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            Just("COM"),
            Just("com"),
            Just(r"\\.\"),
            Just("usb="),
            Just("location="),
            Just("192.0.2.10"),
            Just("127.0.0.1"),
            Just("localhost"),
            Just(":"),
            Just("."),
            Just("0"),
            Just("3"),
            Just("255"),
            Just("256"),
            Just("65535"),
            Just("4096"),
            Just("["),
            Just("]"),
            Just(" "),
            Just("-"),
            Just("\u{FF13}"),
            Just("x"),
        ],
        0..8,
    )
    .prop_map(|parts| parts.concat())
}

fn any_transport() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("tcp"),
        Just("serial"),
        Just("hid"),
        Just("udp"),
        Just("Serial")
    ]
}

fn any_address() -> impl Strategy<Value = TransportAddress> {
    prop_oneof![
        (any::<[u8; 4]>(), 1u16..=u16::MAX).prop_map(|(ip, port)| tcp(ip, port)),
        (1u16..=4096).prop_map(serial),
        (
            any::<bool>(),
            any::<u16>(),
            any::<u16>(),
            "[a-zA-Z0-9_:]{1,24}"
        )
            .prop_map(|(hid, vendor, product, serial)| TransportAddress::Usb {
                transport: if hid {
                    hbs_bench::UsbTransport::Hid
                } else {
                    hbs_bench::UsbTransport::Serial
                },
                selection: hbs_bench::UsbSelection::Identity {
                    vendor,
                    product,
                    serial
                },
            }),
        "[A-Za-z0-9#_:]{1,32}".prop_map(|location| TransportAddress::Usb {
            transport: hbs_bench::UsbTransport::Hid,
            selection: hbs_bench::UsbSelection::Location(location)
        }),
    ]
}

/// A spelling of `serial:COM<com>`: letter cases of `COM`, the prefix or not, leading zeros.
fn com_spelling(com: u16, cases: [bool; 3], prefix: bool, zeros: usize) -> String {
    let letters: String = "COM"
        .chars()
        .zip(cases)
        .map(|(letter, lower)| {
            if lower {
                letter.to_ascii_lowercase()
            } else {
                letter
            }
        })
        .collect();
    let prefix = if prefix { r"\\.\" } else { "" };
    format!("serial:{prefix}{letters}{}{com}", "0".repeat(zeros))
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 1024, ..ProptestConfig::default() })]

    /// Any text gives an answer without a panic, the same answer twice; an address read is
    /// read again from its normal form as itself (`hbs_bench.md` 31.6).
    #[test]
    fn any_text_reads_without_a_panic_and_its_normal_form_reads_back(
        transport in any_transport(),
        rest in any_rest(),
    ) {
        let given = Address { transport: name(transport), rest };
        let first = TransportAddress::read(&given);
        prop_assert_eq!(&first, &TransportAddress::read(&given));
        if let Ok(value) = first {
            prop_assert_eq!(read(&value.normal_form()), Ok(value));
        }
    }

    /// Every address is read back from its normal form, and two addresses are equal exactly
    /// when their normal forms are.
    #[test]
    fn the_normal_form_is_one_text_per_address(left in any_address(), right in any_address()) {
        let reread=read(&left.normal_form());
        prop_assert_eq!(reread.as_ref(), Ok(&left));
        prop_assert_eq!(left == right, left.normal_form() == right.normal_form());
    }

    /// Every spelling of a COM port gives its one normal form.
    #[test]
    fn every_spelling_of_a_com_port_gives_its_normal_form(
        com in 1u16..=4096,
        cases in any::<[bool; 3]>(),
        prefix in any::<bool>(),
        zeros in 0usize..4,
    ) {
        let text = com_spelling(com, cases, prefix, zeros);
        prop_assert_eq!(normal(&text), (serial(com), format!("serial:COM{com}")));
    }

    /// Leading zeros of a port give the port's one normal form.
    #[test]
    fn leading_zeros_of_a_port_give_its_normal_form(
        ip in any::<[u8; 4]>(),
        port in 1u16..=u16::MAX,
        zeros in 0usize..4,
    ) {
        let [a, b, c, d] = ip;
        let text = format!("tcp:{a}.{b}.{c}.{d}:{}{port}", "0".repeat(zeros));
        prop_assert_eq!(normal(&text), (tcp(ip, port), format!("tcp:{a}.{b}.{c}.{d}:{port}")));
    }
}

#[test]
fn usb_identities_keep_their_transport_and_serial_and_locations_stay_exact() {
    assert_eq!(
        normal("hid:usb=1abc:00fF:EXAMPLE0001").1,
        "hid:usb=1ABC:00FF:EXAMPLE0001"
    );
    assert_ne!(
        normal("serial:location=EXAMPLE-PORT").0,
        normal("hid:location=EXAMPLE-PORT").0
    );
    assert_ne!(
        normal("hid:location=EXAMPLE-PORT").0,
        normal("hid:location=EXAMPLE-Port").0
    );
    for text in [
        "hid:usb=FFFF:0001:",
        "hid:usb=0000:000G:EXAMPLE0001",
        "hid:location=",
        "hid:EXAMPLE",
        "serial:location=EXAMPLE\nOTHER",
    ] {
        assert_eq!(read(text), Err(AddressProblem::UsbIdentity), "{text:?}");
    }
}

/// The address of a device of a schema-1 file, where every device writes one.
fn address_of(device: &hbs_bench::Device) -> &hbs_schema::Spanned<Address> {
    device
        .address
        .as_ref()
        .unwrap_or_else(|| panic!("{} has an address", device.name.as_str()))
}
