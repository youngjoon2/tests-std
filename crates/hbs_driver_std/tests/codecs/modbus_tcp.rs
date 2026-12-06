//! FX-FMT (judgment 99, GEN-R-13): the `modbus_tcp` framing against the hand frames of
//! `fixtures/s9/register/mbap.cases`, and the declarations its decoder refuses.
use crate::{format, frame};
use hbs_bench::descriptor::{Descriptor, FramingKind, decode_descriptor};
use hbs_schema::{Decoded, UnitTable};

const CASES: &str = include_str!("../../../../fixtures/s9/register/mbap.cases");
const HEAD: &str =
    "framing = { kind = \"modbus_tcp\", reply_timeout = \"1 s\" }\nidentify = \"none\"\n";
const ON: &str = "[verb.on]\nsend = \"05 00 00 ff 00\"\nreply = \"05 00 00 ff 00\"\n";

fn decoded(body: &str) -> Decoded<Descriptor> {
    let tree = hbs_files::parse_toml(body.as_bytes()).unwrap();
    decode_descriptor(&tree, &UnitTable::product())
}

fn bytes(wire: &str) -> Vec<u8> {
    format::unhex(wire).unwrap()
}

#[test]
fn mbap_frames_match_the_hand_bytes_and_every_mismatched_header_field_is_refused() {
    // Mutation: the transaction identifier is not copied into the frame or not compared in
    // the reply, the length counts the header, the unit or protocol identifier is not
    // compared, or an exception reply of another length is taken as the device's refusal.
    let framing = super::descriptor(&format!("{HEAD}{ON}")).framing;
    assert_eq!(framing.kind, FramingKind::ModbusTcp);
    assert!(frame::binary(&framing));
    assert_eq!(frame::trailer(&framing), 0);
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-modbus-tcp-frames 1"));
    let mut counts = [0; 4];
    for line in lines.filter(|line| !line.starts_with('#')) {
        match line.split('|').collect::<Vec<_>>()[..] {
            ["request", unit, transaction, pdu, wire] => {
                let wrapped =
                    frame::wrap(bytes(pdu), &framing, Some(unit.parse().unwrap())).unwrap();
                let expected = bytes(wire);
                // The IO owner numbers the request; until then the identifier is zero.
                assert_eq!(wrapped[..2], [0, 0], "{line}");
                assert_eq!(wrapped[2..], expected[2..], "{line}");
                assert_eq!(
                    frame::stamp(&wrapped, transaction.parse().unwrap()).unwrap(),
                    expected,
                    "{line}"
                );
                counts[0] += 1;
            }
            ["reply", request, reply, body] => {
                let (request, reply) = (bytes(request), bytes(reply));
                let decoded = frame::decode_reply(&reply, &framing, Some(request[6]), &request);
                let Ok(frame::Response::Body(read)) = decoded else {
                    panic!("{line}: no body")
                };
                assert_eq!(read, bytes(body), "{line}");
                counts[1] += 1;
            }
            ["exception", request, reply, code] => {
                let (request, reply) = (bytes(request), bytes(reply));
                let decoded = frame::decode_reply(&reply, &framing, Some(request[6]), &request);
                assert!(
                    matches!(decoded, Ok(frame::Response::DeviceRefused(read)) if read.to_string() == code),
                    "{line}"
                );
                counts[2] += 1;
            }
            ["refused", request, reply, cause] => {
                let (request, reply) = (bytes(request), bytes(reply));
                let Err(refused) =
                    frame::decode_reply(&reply, &framing, Some(request[6]), &request)
                else {
                    panic!("{line}: accepted")
                };
                let expected = match cause {
                    "transaction" => "transaction identifier differs",
                    "protocol" => "protocol identifier",
                    "length" => "MBAP length differs",
                    "unit" => "unit differs",
                    "function" => "function differs",
                    "exception" => "exception length",
                    "short" => "short Modbus TCP reply",
                    _ => panic!("{line}: hand cause"),
                };
                let refused = refused.english;
                assert!(refused.contains(expected), "{line}: {refused}");
                counts[3] += 1;
            }
            _ => panic!("hand case {line}"),
        }
    }
    assert_eq!(counts, [3, 1, 1, 8]);
    let request = bytes("00 01 00 00 00 06 ff 04 00 10 00 01");
    let reply = bytes("00 01 00 00 00 05 ff 04 02 04 d2");
    // Without its request no Modbus TCP reply is read, and the bench unit is compared too.
    assert!(frame::decode(&reply, &framing, Some(0xff), Some(4)).is_err());
    assert!(frame::decode_reply(&reply, &framing, Some(1), &request).is_err());
    assert!(frame::decode_reply(&reply, &framing, Some(0xff), &request[..7]).is_err());
}

#[test]
fn mbap_wrapping_needs_a_unit_and_a_pdu_of_1_to_253_bytes() {
    // Mutation: a missing unit is defaulted, or an empty or oversized PDU is framed.
    let framing = super::descriptor(&format!("{HEAD}{ON}")).framing;
    assert!(frame::wrap(vec![4, 0, 0x10, 0, 1], &framing, None).is_err());
    assert!(frame::wrap(Vec::new(), &framing, Some(1)).is_err());
    assert!(frame::wrap(vec![0x10; 254], &framing, Some(1)).is_err());
    let largest = frame::wrap(vec![0x10; 253], &framing, Some(1)).unwrap();
    assert_eq!(largest.len(), 260);
    assert_eq!(largest[4..7], [0, 254, 1]);
    assert!(frame::stamp(&largest[..7], 1).is_err());
}

#[test]
fn modbus_tcp_declarations_refuse_each_contradiction_with_its_own_key() {
    // Mutation: a checksum, terminator, serial transport, target unit, write-only kick,
    // verb without reply, stream or decimal text is accepted under modbus_tcp; a register in
    // a line frame or under a word map is accepted; or a malformed reply also reports a
    // missing reply.
    let valid = decoded(&format!("{HEAD}{ON}"));
    assert!(valid.diagnostics.is_empty(), "{:?}", valid.diagnostics);
    let cases = [
        (
            HEAD.replace("\"1 s\"", "\"1 s\", checksum = \"crc16_modbus\""),
            "key-conflict",
        ),
        (
            HEAD.replace("\"1 s\"", "\"1 s\", terminator = \"\\n\""),
            "key-conflict",
        ),
        (
            format!("{HEAD}transport = {{ kind = \"serial\" }}\n"),
            "key-conflict",
        ),
        (
            format!("{HEAD}[target.unit]\ntype = \"int\"\n"),
            "key-conflict",
        ),
        (
            format!("{HEAD}[kick]\nsend = \"06 00 01 00 01\"\n"),
            "key-conflict",
        ),
        (
            format!("{HEAD}[verb.off]\nsend = \"05 00 00 00 00\"\n"),
            "key-missing",
        ),
        (
            format!("{HEAD}[verb.example.blink]\nsend = \"05 00 01 ff 00\"\n"),
            "key-missing",
        ),
        (
            format!(
                "{HEAD}[stream.input]\nstart = \"01\"\nstop = \"00\"\nreply = \"{{value:hex(2)}}\"\n"
            ),
            "key-conflict",
        ),
        (
            format!("{HEAD}[verb.on]\nsend = \"06 00 01 {{v:dec(2,V)}}\"\nreply = \"06\"\n"),
            "template-syntax",
        ),
        (
            format!("{HEAD}[verb.on]\nsend = \"05 00 00 ff 00\"\nreply = \"{{x\"\n"),
            "template-syntax",
        ),
        (
            format!(
                "{HEAD}{ON}[reading.voltage]\nquery = \"04 00 10 00 01\"\nreply = \"04 02 {{voltage:reg(s16,msb_first,0.01 V)}}\"\nmap = {{ \"0000\" = \"off\" }}\n"
            ),
            "template-type",
        ),
        (
            "framing = { kind = \"ascii\", terminator = \"\\n\", reply_timeout = \"1 s\" }\nidentify = \"none\"\n[verb.on]\nsend = \"VOLT {v:reg(s16,msb_first,0.01 V)}\"\n"
                .to_owned(),
            "template-type",
        ),
    ];
    for (source, kind) in cases {
        let result = decoded(&format!(
            "{source}{}",
            if source.contains("[verb.") { "" } else { ON }
        ));
        assert!(result.value.is_none(), "{source}");
        assert_eq!(
            result
                .diagnostics
                .iter()
                .map(|d| d.kind.0)
                .collect::<Vec<_>>(),
            [kind],
            "{source}: {:?}",
            result.diagnostics
        );
    }
    for framing in [
        "{ kind = \"hex\", reply_timeout = \"1 s\" }",
        "{ kind = \"modbus_rtu\", reply_timeout = \"1 s\" }",
        "{ kind = \"modbus_tcp\", reply_timeout = \"1 s\" }",
    ] {
        let source = format!(
            "framing = {framing}\nidentify = \"none\"\n[reading.voltage]\nquery = \"04 00 10 00 01\"\nreply = \"04 02 {{voltage:reg(s16,msb_first,0.01 V)}}\"\n"
        );
        let result = decoded(&source);
        assert!(
            result.diagnostics.is_empty(),
            "{source}: {:?}",
            result.diagnostics
        );
    }
}
