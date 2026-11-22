#![cfg(test)]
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
