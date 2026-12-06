#![cfg(test)]
mod modbus_tcp;
mod registers;
use crate::{format, frame, template};
use hbs_bench::descriptor::{Checksum, Descriptor, decode_descriptor};
use hbs_schema::{Decimal, Name, Quantity, UnitTable, Value, ValueType};
fn descriptor(body: &str) -> Descriptor {
    let tree = hbs_files::parse_toml(body.as_bytes()).unwrap();
    let decoded = decode_descriptor(&tree, &UnitTable::product());
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    decoded.value.unwrap()
}
fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}
#[test]
fn fixed_frames_match_independent_bytes_and_detect_each_corruption() {
    let mut desc = descriptor(
        "framing={kind=\"hex\",reply_timeout=\"1 s\",checksum=\"sum8\"}\nidentify=\"none\"\n",
    );
    for (kind, expected) in [
        (Checksum::Sum8, vec![0xaa, 1, 2, 0xad]),
        (Checksum::Xor8, vec![0xaa, 1, 2, 0xa9]),
        (Checksum::Crc16Modbus, vec![1, 5, 0, 0, 0xff, 0, 0x8c, 0x3a]),
    ] {
        desc.framing.checksum = Some(kind);
        let body = if kind == Checksum::Crc16Modbus {
            vec![1, 5, 0, 0, 0xff, 0]
        } else {
            vec![0xaa, 1, 2]
        };
        assert_eq!(
            frame::wrap(body.clone(), &desc.framing, None).unwrap(),
            expected
        );
        let frame::Response::Body(read) =
            frame::decode(&expected, &desc.framing, None, None).unwrap()
        else {
            panic!("body")
        };
        assert_eq!(read, body);
        for index in 0..expected.len() {
            let mut bad = expected.clone();
            bad[index] ^= 1;
            assert!(frame::decode(&bad, &desc.framing, None, None).is_err());
        }
    }
    desc.framing.kind = hbs_bench::descriptor::FramingKind::ModbusRtu;
    assert_eq!(
        frame::wrap(vec![5, 0, 0, 0xff, 0], &desc.framing, Some(1)).unwrap(),
        [1, 5, 0, 0, 0xff, 0, 0x8c, 0x3a]
    );
    assert!(
        frame::decode(
            &[1, 5, 0, 0, 0xff, 0, 0x8c, 0x3a],
            &desc.framing,
            Some(2),
            Some(5)
        )
        .is_err()
    );
    assert!(
        frame::decode(
            &[1, 5, 0, 0, 0xff, 0, 0x8c, 0x3a],
            &desc.framing,
            Some(1),
            Some(1)
        )
        .is_err()
    );
    assert!(matches!(
        frame::decode(&[1, 0x85, 2, 0xc3, 0x51], &desc.framing, Some(1), Some(5)),
        Ok(frame::Response::DeviceRefused(2))
    ));
}
#[test]
fn exact_decimal_width_and_full_reply_do_not_round_truncate_or_accept_prefixes() {
    let units = UnitTable::product();
    let unit = units.lookup("V").unwrap().clone();
    let decimal = hbs_bench::template::ValueFormat::Decimal {
        precision: 3,
        unit: unit.clone(),
        register: None,
    };
    let quantity = |text| {
        Value::Quantity(Quantity {
            value: Decimal::parse(text).unwrap(),
            unit: unit.clone(),
        })
    };
    assert_eq!(
        format::spell(&quantity("-12.5"), &decimal).unwrap(),
        "-12.500"
    );
    assert!(format::spell(&quantity("12.0001"), &decimal).is_err());
    let hex = hbs_bench::template::ValueFormat::Hex { width: 2 };
    assert_eq!(format::spell(&Value::Int(255), &hex).unwrap(), "ff");
    for value in [-1, 256, i128::MAX] {
        assert!(format::spell(&Value::Int(value), &hex).is_err());
    }
    assert!(
        format::spell(
            &Value::Text("x\nON".into()),
            &hbs_bench::template::ValueFormat::Natural
        )
        .is_err()
    );
    let desc = descriptor(
        "framing={kind=\"ascii\",terminator=\"\\n\",reply_timeout=\"1 s\"}\nidentify=\"none\"\n[reading.state]\nquery=\"Q\"\nreply=\"state {state:word}\"\nmap={ ON=\"closed\", OFF=\"open\" }\n",
    );
    let exchange = &desc.readings[0].exchange;
    let fields = vec![(
        name("state"),
        ValueType::Enum(vec![name("closed"), name("open")]),
    )];
    assert_eq!(
        template::reply(
            &exchange.reply,
            b"state ON",
            &fields,
            &exchange.map,
            &units,
            false
        )
        .unwrap(),
        [(name("state"), Value::Word(name("closed")))]
    );
    for raw in [
        b"state ON extra".as_slice(),
        b"state closed",
        b"state ON\n",
        b"junk state ON",
    ] {
        assert!(
            template::reply(&exchange.reply, raw, &fields, &exchange.map, &units, false).is_err()
        );
    }
    assert_eq!(template::send(&exchange.query, &[], false).unwrap(), b"Q");
    let custom = descriptor(
        "framing={kind=\"ascii\",terminator=\"|END|\",reply_timeout=\"1 s\"}\nidentify=\"none\"\n",
    );
    assert!(frame::wrap(b"Q|END|ON".to_vec(), &custom.framing, None).is_err());
    assert_eq!(
        frame::wrap(b"Q".to_vec(), &custom.framing, None).unwrap(),
        b"Q|END|"
    );
}

#[test]
fn slcan_wire_cases_bind_actual_ids_lengths_and_octets_and_refuse_each_bad_frame() {
    let desc = descriptor(include_str!(
        "../../../../templates/slcan_can/can.driver.toml"
    ));
    let sample = include_str!("../../../../fixtures/s4/transport/slcan.cases");
    let mut lines = sample.lines();
    assert_eq!(lines.next(), Some("hbs-slcan-cases 2"));
    let capture = |member: &str| {
        &desc
            .streams
            .iter()
            .find(|s| s.name.value == name(member))
            .unwrap()
            .reply
    };
    let fields = [
        (name("id"), ValueType::Int),
        (name("dlc"), ValueType::Int),
        (name("data"), ValueType::Bytes),
    ];
    let send = |member: &str| {
        &desc
            .verbs
            .iter()
            .find(|s| s.name.value == name(member))
            .unwrap()
            .send
    };
    for line in lines {
        let cells = line.split_ascii_whitespace().collect::<Vec<_>>();
        match cells.as_slice() {
            [class @ ("standard" | "extended"), digits, octets, wire] => {
                let id = i128::from_str_radix(digits, 16).unwrap();
                let bytes = if *octets == "-" {
                    Vec::new()
                } else {
                    format::unhex(octets).unwrap()
                };
                let args = [
                    (name("id"), Value::Int(id)),
                    (name("data"), Value::Bytes(bytes.clone())),
                ];
                let raw = [wire.as_bytes(), b"\r"].concat();
                let frame::Response::Body(body) =
                    frame::decode(&raw, &desc.framing, None, None).unwrap()
                else {
                    panic!("expected data")
                };
                let extended = *class == "extended";
                let positive = capture(if extended { "extended_log" } else { "log" });
                let wrong = capture(if extended { "log" } else { "extended_log" });
                assert_eq!(
                    template::reply(wrong, body, &fields, &[], &UnitTable::product(), false)
                        .is_ok(),
                    extended
                );
                let result =
                    template::reply(positive, body, &fields, &[], &UnitTable::product(), false)
                        .unwrap();
                assert_eq!(
                    result,
                    [
                        (name("id"), Value::Int(id)),
                        (name("dlc"), Value::Int(bytes.len() as i128)),
                        (name("data"), Value::Bytes(bytes))
                    ]
                );
                let method = if extended { "send_extended" } else { "send" };
                assert_eq!(
                    frame::wrap(
                        template::send(send(method), &args, false).unwrap(),
                        &desc.framing,
                        None
                    )
                    .unwrap(),
                    raw
                );
                for member in ["frame", "log"] {
                    assert_eq!(
                        template::reply(
                            capture(member),
                            body,
                            &fields,
                            &[],
                            &UnitTable::product(),
                            false
                        )
                        .unwrap(),
                        result
                    );
                }
                if id > 0x7ff {
                    assert_eq!(template::send(send("send"), &args, false).unwrap(), body);
                }
            }
            [why, bad] => {
                let raw = [bad.as_bytes(), b"\r"].concat();
                let error = match frame::decode(&raw, &desc.framing, None, None) {
                    Err(error) => error.english,
                    _ => panic!("accepted {bad}"),
                };
                let expected = match *why {
                    "bad-id" => "identifier outside",
                    "bad-dlc" => "DLC",
                    "length" => "length",
                    "bad-hex" => {
                        if bad.contains('K') {
                            "identifier digits"
                        } else {
                            "data digits"
                        }
                    }
                    _ => panic!("unknown case"),
                };
                assert!(error.contains(expected), "{line}: {error}");
                assert!(frame::wrap(bad.as_bytes().into(), &desc.framing, None).is_err());
            }
            _ => panic!("invalid hand case: {line}"),
        }
    }
}

#[test]
fn slcan_close_ack_readback_and_passive_stream_have_distinct_wire_meanings() {
    let desc = descriptor(include_str!(
        "../../../../templates/slcan_can/can.driver.toml"
    ));
    let lines = include_str!("../../../../fixtures/s4/transport/slcan-session.cases");
    let mut rows = lines.lines();
    assert_eq!(rows.next(), Some("hbs-slcan-session 2"));
    let state = &desc
        .readings
        .iter()
        .find(|r| r.name.value == name("state"))
        .unwrap()
        .exchange;
    let fields = [(
        name("state"),
        ValueType::Enum(vec![name("on"), name("off")]),
    )];
    let safe = desc
        .verbs
        .iter()
        .find(|v| v.name.value == name("bus_off"))
        .unwrap();
    for row in rows {
        let cells = row.split('|').collect::<Vec<_>>();
        match cells.as_slice() {
            [method @ ("send" | "send_extended"), id, data, expected] => {
                let send = &desc
                    .verbs
                    .iter()
                    .find(|v| v.name.value == name(method))
                    .unwrap()
                    .send;
                let inputs = [
                    (
                        name("id"),
                        Value::Int(i128::from_str_radix(id, 16).unwrap()),
                    ),
                    (name("data"), Value::Bytes(format::unhex(data).unwrap())),
                ];
                assert_eq!(
                    frame::wrap(
                        template::send(send, &inputs, false).unwrap(),
                        &desc.framing,
                        None
                    )
                    .unwrap(),
                    format::unhex(expected).unwrap()
                );
            }
            ["passive", op, "", raw] => {
                assert!(desc.streams.iter().all(|s| s.commands.is_none()));
                if *op == "subscribe" {
                    let sample = &desc
                        .sim
                        .as_ref()
                        .unwrap()
                        .samples
                        .iter()
                        .find(|(n, _)| n.value == name("frame"))
                        .unwrap()
                        .1
                        .value;
                    assert_eq!(
                        [sample.as_bytes(), b"\r"].concat(),
                        format::unhex(raw).unwrap()
                    );
                } else {
                    assert_eq!((*op, *raw), ("close", ""));
                }
            }
            ["safe", op, request, response] => {
                let is_query = *op == "status-query";
                let command = if is_query {
                    &state.query
                } else {
                    assert_eq!(*op, "close-request");
                    &safe.send
                };
                assert_eq!(
                    frame::wrap(
                        template::send(command, &[], false).unwrap(),
                        &desc.framing,
                        None
                    )
                    .unwrap(),
                    format::unhex(request).unwrap()
                );
                let response = format::unhex(response).unwrap();
                let frame::Response::Body(body) =
                    frame::decode(&response, &desc.framing, None, None).unwrap()
                else {
                    panic!("reply")
                };
                let actual = template::reply(
                    &state.reply,
                    body,
                    &fields,
                    &state.map,
                    &UnitTable::product(),
                    false,
                );
                if is_query {
                    assert_eq!(actual.unwrap(), [(name("state"), Value::Word(name("off")))]);
                } else {
                    assert!(actual.is_err());
                    assert!(
                        template::reply(
                            safe.reply.as_ref().unwrap(),
                            body,
                            &[],
                            &[],
                            &UnitTable::product(),
                            false
                        )
                        .unwrap()
                        .is_empty()
                    );
                }
            }
            ["reject", "standalone", raw] => assert!(matches!(
                frame::decode(&format::unhex(raw).unwrap(), &desc.framing, None, None),
                Ok(frame::Response::SlcanRefused)
            )),
            ["reject", "partial", raw] => assert!(
                frame::decode(&format::unhex(raw).unwrap(), &desc.framing, None, None).is_err()
            ),
            _ => panic!("unexpected row {row}"),
        }
    }
    for raw in [b"fE6--0".as_slice(), b"fC6--1", b"fC6-"] {
        assert!(
            template::reply(
                &state.reply,
                raw,
                &fields,
                &state.map,
                &UnitTable::product(),
                false
            )
            .is_err()
        );
    }
}
