//! FX-CONF (FX-FMT request 1; contract 35, 32.3.1 and 32.5.1; `hbs_link.md`, "적합성 상대의
//! Modbus TCP와 레지스터"): the byte peer's MBAP framing and transaction matching against the
//! hand frames of `fixtures/s9/conformance/peer.cases`, and its own register spelling and the
//! runner's expected bytes against FX-FMT's hand bytes (`fixtures/s9/register/`).
use super::super::{
    observations as observe, peer::Peer, peer_frame as frame, peer_register as register, peer_text,
};
use hbs_bench::{
    descriptor::{Descriptor, FramingKind, SettingAtom, SimRule, SimTable},
    fixtures::descriptor_relay8,
    template::{Template, TemplateContext, TemplatePart, ValueFormat, parse_template},
};
use hbs_schema::{Name, Quantity, Spanned, UnitTable, Value};

const PEER: &str = include_str!("../../../../fixtures/s9/conformance/peer.cases");
const VALUES: &str = include_str!("../../../../fixtures/s9/register/values.cases");
const INTEGERS: &str = include_str!("../../../../fixtures/s9/register/integers.cases");
const MBAP: &str = include_str!("../../../../fixtures/s9/register/mbap.cases");

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

fn template(text: &str, context: TemplateContext) -> Template {
    let decoded = parse_template(
        text,
        descriptor_relay8().range,
        context,
        &UnitTable::product(),
    );
    assert!(
        decoded.diagnostics.is_empty(),
        "{text}: {:?}",
        decoded.diagnostics
    );
    decoded.value.unwrap()
}

/// The one placeholder's format of `{v:<format>}`.
fn format(text: &str) -> ValueFormat {
    let template = template(&format!("{{v:{text}}}"), TemplateContext::Reply);
    match &template.parts[..] {
        [part] => match &part.value {
            TemplatePart::Placeholder { format, .. } => format.clone(),
            TemplatePart::Literal(_) => panic!("{text}"),
        },
        _ => panic!("{text}"),
    }
}

fn bytes(wire: &str) -> Vec<u8> {
    frame::unhex(wire).unwrap()
}

fn rows<'a>(text: &'a str, header: &str) -> impl Iterator<Item = Vec<&'a str>> {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(header));
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('|').collect())
}

/// The [sim] of `peer.cases`' head over Modbus TCP, one state for the device.
fn descriptor() -> Descriptor {
    let mut descriptor = descriptor_relay8();
    descriptor.framing.kind = FramingKind::ModbusTcp;
    descriptor.framing.terminator = None;
    descriptor.channels = None;
    let range = descriptor.range;
    let spanned = |value| Spanned { value, range };
    let rule = |request: &str, captures: &[(&str, &str)], reply: &str| SimRule {
        request: template(request, TemplateContext::SimRequest),
        set: Vec::new(),
        captures: captures
            .iter()
            .map(|(state, capture)| (spanned(name(state)), spanned(name(capture))))
            .collect(),
        reply: Some(template(reply, TemplateContext::SimReply)),
        reply_cases: None,
        map: Vec::new(),
    };
    descriptor.sim = Some(SimTable {
        samples: Vec::new(),
        per_channel: false,
        state: vec![
            (
                spanned(name("v")),
                Spanned {
                    value: SettingAtom::Text("0000".into()),
                    range,
                },
            ),
            (
                spanned(name("n")),
                Spanned {
                    value: SettingAtom::Integer(0),
                    range,
                },
            ),
        ],
        rules: vec![
            rule("04 00 10 00 01", &[], "04 02 {v:reg(s16,msb_first,0.01 V)}"),
            rule(
                "06 00 20 {r:reg(s16,msb_first,0.01 V)}",
                &[("v", "r")],
                "06 00 20 {v:reg(s16,msb_first,0.01 V)}",
            ),
            rule(
                "06 00 30 {c:reg(s16,lsb_first)}",
                &[("n", "c")],
                "06 00 30 {n:reg(s16,msb_first)}",
            ),
        ],
    });
    descriptor
}

/// A peer that has answered the four exchanges of `peer.cases`.
fn session() -> Peer {
    let mut peer = Peer::new(&descriptor(), Default::default()).unwrap();
    peer.opened();
    for row in rows(PEER, "hbs-conformance-modbus-peer 1").filter(|row| row[0] == "exchange") {
        assert_eq!(
            peer.receive(&bytes(row[1])).unwrap(),
            Some(bytes(row[2])),
            "{row:?}"
        );
    }
    peer
}

#[test]
fn the_peer_answers_each_numbered_request_in_its_mbap_header_and_keeps_register_tokens() {
    // Mutation: the reply takes another transaction, protocol, length or unit; the peer keeps
    // its numbers over a new open or forgets the device state; a register token is converted
    // instead of copied; an integer register state loses its sign or keeps the request's
    // byte order in the reply.
    let mut peer = session();
    assert_eq!(peer.transaction(), 4);
    peer.opened();
    assert_eq!(peer.transaction(), 0);
    let mut reopened = 0;
    for row in rows(PEER, "hbs-conformance-modbus-peer 1").filter(|row| row[0] == "reopen") {
        assert_eq!(
            peer.receive(&bytes(row[1])).unwrap(),
            Some(bytes(row[2])),
            "{row:?}"
        );
        reopened += 1;
    }
    assert_eq!(reopened, 1);
}

#[test]
fn every_wrong_request_header_or_number_is_refused_with_its_cause() {
    // Mutation: the peer accepts a skipped, repeated or zero transaction number, another
    // protocol identifier, a length that is not the frame's, another unit, a short header, an
    // empty PDU or a register of another width, or refuses one without naming the cause.
    let mut seen = 0;
    for row in rows(PEER, "hbs-conformance-modbus-peer 1").filter(|row| row[0] == "refused") {
        let mut peer = session();
        let refused = peer.receive(&bytes(row[1])).unwrap_err();
        let cause = match row[2] {
            "transaction" => "is not 5, the next number",
            "protocol" => "protocol identifier",
            "length" => "MBAP length",
            "unit" => "explicit vector unit 1",
            "short" => "short MBAP header",
            "PDU" => "PDU outside 1..253",
            "rule" => "matches no whole rule",
            other => panic!("hand cause {other}"),
        };
        assert!(refused.contains(cause), "{row:?}: {refused}");
        seen += 1;
    }
    assert_eq!(seen, 12);
}

#[test]
fn mbap_frames_agree_with_the_hand_frames_of_fx_fmt_for_the_vector_unit() {
    // Mutation: the peer's header is not FX-FMT's hand header (order, length, protocol), or it
    // answers a unit other than the vector's; a line framing takes a transaction number, or a
    // Modbus TCP frame is written without one.
    let tcp = descriptor().framing;
    let mut checked = 0;
    for row in rows(MBAP, "hbs-modbus-tcp-frames 1").filter(|row| row[0] == "request") {
        let [_, unit, number, pdu, wire] = row[..] else {
            panic!("{row:?}")
        };
        if unit == "1" {
            assert_eq!(
                frame::pack(pdu, &tcp, Some(number.parse().unwrap())).unwrap(),
                bytes(wire),
                "{row:?}"
            );
            assert_eq!(
                frame::unpack(&bytes(wire), &tcp).unwrap(),
                frame::hex(&bytes(pdu))
            );
            assert_eq!(
                frame::transaction(&bytes(wire), &tcp).unwrap(),
                Some(number.parse().unwrap())
            );
        } else {
            assert!(
                frame::unpack(&bytes(wire), &tcp)
                    .unwrap_err()
                    .contains("explicit vector unit 1"),
                "{row:?}"
            );
        }
        checked += 1;
    }
    assert_eq!(checked, 3);
    assert!(frame::pack("04 00 10 00 01", &tcp, None).is_err());
    let line = descriptor_relay8().framing;
    assert!(frame::pack("relay read 1", &line, Some(1)).is_err());
    assert_eq!(frame::numbered(&line, 7), None);
    assert_eq!(frame::numbered(&tcp, 7), Some(7));
    assert!(frame::pack("", &tcp, Some(1)).is_err());
    assert!(frame::pack(&"00 ".repeat(254), &tcp, Some(1)).is_err());
    assert_eq!(
        frame::pack(&"00 ".repeat(253), &tcp, Some(1))
            .unwrap()
            .len(),
        260
    );
}

#[test]
fn the_peers_register_spelling_and_expected_bytes_are_fx_fmts_hand_bytes() {
    // Mutation: the peer or the runner's expected bytes swap a byte or word order, drop two's
    // complement, round a quantity into a count, wrap a count outside its width, read a reply
    // of another width, or differ from the hand bytes the driver is held to.
    let units = UnitTable::product();
    let mut counts = [0; 4];
    for row in rows(VALUES, "hbs-register-values 1") {
        let ValueFormat::Decimal {
            unit,
            register: Some(reg),
            ..
        } = format(row[1])
        else {
            panic!("{row:?}: quantity register")
        };
        let placeholder = template(&format!("{{v:{}}}", row[1]), TemplateContext::Reply);
        match row[..] {
            [kind @ ("both" | "send"), _, value, wire] => {
                let value = Quantity::parse(value, &units).unwrap();
                let count = register::count(&value, &unit, &reg).unwrap();
                assert_eq!(register::bytes(count, &reg.layout).unwrap(), bytes(wire));
                assert_eq!(register::integer(&bytes(wire), &reg.layout).unwrap(), count);
                assert_eq!(
                    observe::template(&placeholder, &[(name("v"), Value::Quantity(value))], true)
                        .unwrap(),
                    frame::hex(&bytes(wire)),
                    "{row:?}"
                );
                counts[usize::from(kind == "send")] += 1;
            }
            ["refuse", _, value, cause] => {
                let value = Quantity::parse(value, &units).unwrap();
                let refused = register::count(&value, &unit, &reg)
                    .and_then(|count| register::bytes(count, &reg.layout))
                    .unwrap_err();
                let expected = match cause {
                    "range" => "outside the register range",
                    "step" => "no whole number of register steps",
                    "unit" => "register quantity",
                    _ => panic!("{row:?}"),
                };
                assert!(refused.contains(expected), "{row:?}: {refused}");
                assert!(
                    observe::template(&placeholder, &[(name("v"), Value::Quantity(value))], true)
                        .is_err()
                );
                counts[2] += 1;
            }
            ["width", _, wire] => {
                assert!(
                    register::integer(&bytes(wire), &reg.layout)
                        .unwrap_err()
                        .contains("another width")
                );
                assert!(
                    peer_text::capture(&placeholder, &frame::hex(&bytes(wire)), true)
                        .unwrap()
                        .is_none()
                );
                counts[3] += 1;
            }
            _ => panic!("{row:?}"),
        }
    }
    assert_eq!(counts, [27, 3, 10, 3]);
}

#[test]
fn the_peers_integer_registers_are_the_hand_integers() {
    // Mutation (integer register): a sign, order or width rule of the peer differs from the
    // hand integers, an integer state is written as its token, or a captured integer register
    // is read as decimal or unsigned hexadecimal digits.
    let mut counts = [0; 3];
    for row in rows(INTEGERS, "hbs-register-integers 1") {
        let ValueFormat::Integer { layout } = format(row[1]) else {
            panic!("{row:?}: integer register")
        };
        let placeholder = template(&format!("{{v:{}}}", row[1]), TemplateContext::Reply);
        match row[..] {
            ["both", _, value, wire] => {
                let value: i128 = value.parse().unwrap();
                assert_eq!(
                    register::bytes(value, &layout).unwrap(),
                    bytes(wire),
                    "{row:?}"
                );
                assert_eq!(register::integer(&bytes(wire), &layout).unwrap(), value);
                let digits = frame::hex(&bytes(wire));
                assert_eq!(
                    observe::template(&placeholder, &[(name("v"), Value::Int(value))], true)
                        .unwrap(),
                    digits
                );
                assert_eq!(
                    peer_text::render(
                        &placeholder,
                        &vec![(name("v"), SettingAtom::Integer(value))],
                        &[],
                        true
                    )
                    .unwrap(),
                    digits
                );
                assert_eq!(
                    peer_text::integer(&placeholder, &name("v"), &digits).unwrap(),
                    value
                );
                counts[0] += 1;
            }
            ["refuse", _, value] => {
                assert!(
                    register::bytes(value.parse().unwrap(), &layout)
                        .unwrap_err()
                        .contains("outside the register range")
                );
                counts[1] += 1;
            }
            ["width", _, wire] => {
                assert!(register::integer(&bytes(wire), &layout).is_err());
                counts[2] += 1;
            }
            _ => panic!("{row:?}"),
        }
    }
    assert_eq!(counts, [22, 10, 4]);
    // A register with a step is a quantity: its token is written back, never a count.
    let quantity = template("{v:reg(s16,msb_first,0.01 V)}", TemplateContext::SimReply);
    let state = |atom| vec![(name("v"), atom)];
    assert_eq!(
        peer_text::render(
            &quantity,
            &state(SettingAtom::Text("04D2".into())),
            &[],
            true
        )
        .unwrap(),
        "04d2"
    );
    for wrong in [
        SettingAtom::Integer(1234),
        SettingAtom::Text("04d".into()),
        SettingAtom::Text("12.34".into()),
        SettingAtom::Bool(true),
    ] {
        assert!(peer_text::render(&quantity, &state(wrong), &[], true).is_err());
    }
    assert!(peer_text::integer(&quantity, &name("v"), "04d2").is_err());
}
