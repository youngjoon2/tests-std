use super::structure::decode;
use hbs_bench::descriptor::{Checksum, FramingKind};
use hbs_schema::Nanos;

#[test]
fn framing_constraints_and_exact_duration_conversion_are_enforced_before_execution() {
    // Mutation: a framing-specific key is accepted, times are rounded, or line framing invents a terminator.
    for (framing, expected) in [
        (
            "{ kind = \"ascii\", reply_timeout = \"1 ms\" }",
            "key-missing",
        ),
        (
            "{ kind = \"ascii\", terminator = \"\", reply_timeout = \"1 ms\" }",
            "value-out-of-range",
        ),
        (
            "{ kind = \"ascii\", terminator = \"가\", reply_timeout = \"1 ms\" }",
            "value-out-of-range",
        ),
        (
            "{ kind = \"ascii\", terminator = \"123456789\", reply_timeout = \"1 ms\" }",
            "value-out-of-range",
        ),
        (
            "{ kind = \"ascii\", terminator = \"\\n\", reply_timeout = \"0 ns\" }",
            "value-out-of-range",
        ),
        (
            "{ kind = \"ascii\", terminator = \"\\n\", reply_timeout = \"0.1 ns\" }",
            "value-out-of-range",
        ),
        (
            "{ kind = \"ascii\", terminator = \"\\n\", reply_timeout = \"-1 ms\" }",
            "value-out-of-range",
        ),
        (
            "{ kind = \"ascii\", terminator = \"\\n\", reply_timeout = \"1 V\" }",
            "value-type",
        ),
        (
            "{ kind = \"ascii\", terminator = \"\\n\", reply_timeout = \"1 ms\", opc = false }",
            "key-conflict",
        ),
        (
            "{ kind = \"hex\", reply_timeout = \"1 ms\", terminator = \"\\n\" }",
            "key-conflict",
        ),
        (
            "{ kind = \"hex\", reply_timeout = \"1 ms\", opc = false }",
            "key-conflict",
        ),
        (
            "{ kind = \"modbus_rtu\", reply_timeout = \"1 ms\", checksum = \"xor8\" }",
            "key-conflict",
        ),
        (
            "{ kind = \"scpi\", terminator = \"\\n\", reply_timeout = \"1 ms\", error_drain = { query = \"Q\", reply = \"{x}\" } }",
            "template-type",
        ),
    ] {
        let result = decode(&format!(
            "# hbs-descriptor 1\nframing = {framing}\nidentify = \"none\"\n"
        ));
        assert!(result.value.is_none(), "{framing}");
        assert_eq!(
            result
                .diagnostics
                .iter()
                .map(|d| d.kind.0)
                .collect::<Vec<_>>(),
            [expected],
            "{framing}: {:?}",
            result.diagnostics
        );
    }
    let result = decode(
        "# hbs-descriptor 1\nframing = { kind = \"ascii\", terminator = \"12345678\", reply_timeout = \"0.001 us\", command_interval = \"0 ns\", error_drain = { query = \"Q\", reply = \"OK\" } }\nidentify = \"none\"\n",
    );
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let framing = result.value.unwrap().framing;
    assert_eq!(framing.reply_timeout.value, Nanos(1));
    assert_eq!(framing.command_interval.unwrap().value, Nanos(0));
    assert!(!framing.opc);
}

#[test]
fn hex_and_modbus_templates_allow_only_byte_literals_and_fixed_width_fields() {
    // Mutation: invalid literal bytes/natural fields escape structural validation or checksum variants collapse.
    for (kind, checksum, expected_kind, expected_checksum) in [
        ("hex", "sum8", FramingKind::HexFrame, Checksum::Sum8),
        ("hex", "xor8", FramingKind::HexFrame, Checksum::Xor8),
        (
            "hex",
            "crc16_modbus",
            FramingKind::HexFrame,
            Checksum::Crc16Modbus,
        ),
        (
            "modbus_rtu",
            "crc16_modbus",
            FramingKind::ModbusRtu,
            Checksum::Crc16Modbus,
        ),
    ] {
        let head = format!(
            "# hbs-descriptor 1\nframing = {{ kind = \"{kind}\", reply_timeout = \"1 ms\", checksum = \"{checksum}\" }}\nidentify = \"none\"\n"
        );
        let valid = decode(&format!(
            "{head}[verb.read]\nsend = \"01 {{arg:hex(2)}} ff\"\nreply = \"02 {{answer:hex(4)}}\"\n"
        ));
        assert!(valid.diagnostics.is_empty(), "{:?}", valid.diagnostics);
        let framing = valid.value.unwrap().framing;
        assert_eq!(framing.kind, expected_kind);
        assert_eq!(framing.checksum, Some(expected_checksum));
        for bad in ["0", "gg", "{arg}", "{arg:word}", "{arg:dec(2,V)}", "가"] {
            let result = decode(&format!("{head}[verb.read]\nsend = \"{bad}\"\n"));
            assert!(result.value.is_none());
            assert_eq!(
                result
                    .diagnostics
                    .iter()
                    .map(|d| d.kind.0)
                    .collect::<Vec<_>>(),
                ["template-syntax"],
                "{bad}"
            );
        }
        let stream = decode(&format!(
            "{head}[stream.input]\nstart = \"01\"\nstop = \"00\"\nreply = \"{{value:hex(2)}}\"\n"
        ));
        assert_eq!(
            stream
                .diagnostics
                .iter()
                .map(|d| d.kind.0)
                .collect::<Vec<_>>(),
            ["key-conflict"]
        );
    }
}

#[test]
fn hid_declarations_pin_both_layouts_before_any_report_is_opened() {
    let source = "framing = { kind = \"hex\", reply_timeout = \"1 ms\" }\nidentify = \"none\"\ntransport = { kind = \"hid\", input_id = 2, input_bytes = 8, output_id = 3, output_bytes = 4 }\n";
    assert!(decode(source).diagnostics.is_empty());
    for (from, to, kind) in [
        (", input_id = 2", "", "key-missing"),
        ("output_bytes = 4", "output_bytes = 0", "value-out-of-range"),
        ("output_id = 3", "output_id = 256", "value-out-of-range"),
        (
            "kind = \"hex\"",
            "kind = \"ascii\", terminator = \"\\n\"",
            "key-conflict",
        ),
        (
            "output_bytes = 4 }\n",
            "output_bytes = 4 }\n[settings.output_id]\ntype = \"int\"\n",
            "key-conflict",
        ),
    ] {
        let changed = source.replace(from, to);
        let parsed = decode(&changed);
        assert!(parsed.value.is_none(), "{changed}");
        assert!(
            parsed.diagnostics.iter().any(|d| d.kind.0 == kind),
            "{changed}: {:?}",
            parsed.diagnostics
        );
    }
}

#[test]
fn slcan_and_transport_constraints_refuse_each_independently_invalid_declaration() {
    fn rejected(source: &str, kind: &str) {
        let value = decode(source);
        assert!(value.value.is_none(), "{source}");
        assert!(
            value.diagnostics.iter().any(|d| d.kind.0 == kind),
            "{source}: {:?}",
            value.diagnostics
        );
    }
    let can = "framing={kind='slcan', terminator=\"\\r\", reply_timeout='1 ms'}\nidentify='none'\n";
    assert!(decode(can).diagnostics.is_empty());
    rejected(&can.replace("\\r", "\\n"), "key-conflict");
    for field in [
        "opc=true",
        "checksum='xor8'",
        "error_drain={query='Q',reply='OK'}",
    ] {
        rejected(
            &can.replace("'1 ms'}", &format!("'1 ms',{field}}}")),
            "key-conflict",
        );
    }
    let passive = format!("{can}[stream.frame]\npassive=true\nreply='{{id:slcan_standard_id}}'\n");
    assert!(decode(&passive).diagnostics.is_empty());
    for k in ["start", "stop"] {
        rejected(&format!("{passive}{k}='Z'\n"), "key-unknown");
    }
    for fmt in [
        "slcan_id",
        "slcan_standard_id",
        "slcan_extended_id",
        "slcan_dlc",
        "slcan_data",
        "slcan_octets",
    ] {
        rejected(
            &passive
                .replace("'slcan'", "'ascii'")
                .replace("slcan_standard_id", fmt),
            "template-type",
        );
    }
    let serial = "transport={kind='serial', baud=115200, data_bits=8,parity='none',stop_bits='one',flow='none',dtr=false,rts=false";
    let hid = "transport={kind='hid',input_id=2,input_bytes=8,output_id=3,output_bytes=4";
    let hex = "framing={kind='hex', reply_timeout='1 ms'}\nidentify='none'\n";
    for (head, fields) in [
        (
            serial,
            &[
                "input_id=1",
                "input_bytes=8",
                "output_id=0",
                "output_bytes=3",
            ][..],
        ),
        (
            hid,
            &[
                "baud=9600",
                "data_bits=8",
                "parity='none'",
                "stop_bits='one'",
                "flow='none'",
                "dtr=false",
                "rts=true",
            ][..],
        ),
    ] {
        assert!(decode(&format!("{hex}{head}}}\n")).diagnostics.is_empty());
        for field in fields {
            rejected(&format!("{hex}{head},{field}}}\n"), "key-conflict");
        }
    }
}
