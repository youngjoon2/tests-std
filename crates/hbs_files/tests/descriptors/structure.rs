use hbs_bench::descriptor::{
    Descriptor, FramingKind, IdentifyDecl, OpenEffect, SettingAtom, decode_descriptor,
};
use hbs_schema::{Decoded, Nanos, UnitTable};

const COMPLETE: &str = include_str!("../../../../fixtures/s3/descriptors/complete.driver.toml");
const BASE: &str = "# hbs-descriptor 1\nframing = { kind = \"ascii\", terminator = \"\\n\", reply_timeout = \"200 ms\" }\nidentify = \"none\"\n";

#[test]
fn rtu_address_and_declared_health_have_fixed_refusal_locations() {
    // Mutation: defaulting the bus address, accepting a second address source, or claiming
    // a useful health check without a declared healthy reply.
    for (text, expected) in [
        (
            include_str!("../../../../fixtures/s3/descriptors/health-map-missing.driver.toml"),
            include_str!("../../../../fixtures/s3/descriptors/health-map-missing.diag"),
        ),
        (
            include_str!("../../../../fixtures/s3/descriptors/health-no-healthy.driver.toml"),
            include_str!("../../../../fixtures/s3/descriptors/health-no-healthy.diag"),
        ),
        (
            include_str!("../../../../fixtures/s3/descriptors/rtu-target-unit.driver.toml"),
            include_str!("../../../../fixtures/s3/descriptors/rtu-target-unit.diag"),
        ),
    ] {
        let decoded = decode(text);
        assert!(decoded.value.is_none());
        assert_eq!(decoded.diagnostics.len(), 1, "{:?}", decoded.diagnostics);
        let diagnostic = &decoded.diagnostics[0];
        let prefix = &text[..diagnostic.range.start];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let column = prefix.rsplit('\n').next().unwrap().len() + 1;
        let actual = format!(
            "hbs-diag 1\n{line}:{column} error {} {} {}..{}\n",
            diagnostic.layer.as_str(),
            diagnostic.kind.0,
            diagnostic.range.start,
            diagnostic.range.end
        );
        assert_eq!(actual, expected);
    }
    let valid = format!(
        "{BASE}[health]\nquery=\"H?\"\nreply=\"{{status}}\"\nmap={{ READY=\"healthy\", GOOD=\"healthy\", BAD=\"unhealthy\" }}\n"
    );
    assert!(decode(&valid).diagnostics.is_empty());
    let old_word = valid.replace("BAD=\"unhealthy\"", "BAD=\"remote\"");
    assert_eq!(decode(&old_word).diagnostics[0].kind.0, "word-unknown");
}

pub(super) fn decode(text: &str) -> Decoded<Descriptor> {
    let tree = match hbs_files::parse_toml(text.as_bytes()) {
        Ok(tree) => tree,
        Err(error) => panic!("hand TOML: {error:?}"),
    };
    decode_descriptor(&tree, &UnitTable::product())
}

#[test]
fn device_wide_templates_refuse_channel_captures_at_all_three_locations() {
    // Mutation: selecting an arbitrary channel or expanding a device request per channel.
    let text = include_str!("../../../../fixtures/s3/descriptors/device-channel.driver.toml");
    let expected = include_str!("../../../../fixtures/s3/descriptors/device-channel.diag");
    let decoded = decode(text);
    assert!(decoded.value.is_none());
    assert_eq!(decoded.diagnostics.len(), 3);
    let mut actual = String::from("hbs-diag 1\n");
    for diagnostic in decoded.diagnostics {
        let prefix = &text[..diagnostic.range.start];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let column = prefix.rsplit('\n').next().unwrap().len() + 1;
        actual.push_str(&format!(
            "{line}:{column} error {} {} {}..{}\n",
            diagnostic.layer.as_str(),
            diagnostic.kind.0,
            diagnostic.range.start,
            diagnostic.range.end
        ));
    }
    assert_eq!(actual, expected);
}

#[test]
fn the_complete_hand_file_preserves_all_structural_declarations() {
    // Mutation: a decoded section is silently dropped, defaults are invented, or raw scalar kinds/maps are changed.
    assert!(COMPLETE.starts_with("# hbs-descriptor 1\n"));
    let decoded = decode(COMPLETE);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let model = decoded.value.unwrap();
    assert_eq!(model.range.end, COMPLETE.len());
    assert_eq!(model.framing.kind, FramingKind::Scpi);
    assert_eq!(model.framing.reply_timeout.value, Nanos(250_000_000));
    assert_eq!(
        model.framing.command_interval.unwrap().value,
        Nanos(10_000_000)
    );
    assert_eq!(model.framing.terminator.unwrap().value, "\n");
    assert!(model.framing.opc);
    let drain = model.framing.error_drain.unwrap();
    assert_eq!(
        (drain.query.text.as_str(), drain.reply.text.as_str()),
        ("SYST:ERR?", "0")
    );
    assert!(model.framing.checksum.is_none());
    let channels = model.channels.unwrap();
    assert_eq!((channels.first.value, channels.count.value), (0, 2));
    let transport = model.transport.unwrap();
    assert_eq!(transport.kind.value.as_str(), "serial");
    assert_eq!(
        transport
            .values
            .iter()
            .map(|(key, value)| (key.value.as_str(), value.value.clone()))
            .collect::<Vec<_>>(),
        [
            ("data_bits", SettingAtom::Integer(8)),
            ("parity", SettingAtom::Text("none".into())),
            ("stop_bits", SettingAtom::Text("one".into())),
            ("flow", SettingAtom::Text("none".into())),
            ("dtr", SettingAtom::Bool(false)),
            ("rts", SettingAtom::Bool(true))
        ]
    );
    assert_eq!(model.settings.len(), 1);
    assert_eq!(model.settings[0].name.as_str(), "baud");
    assert_eq!(model.settings[0].type_word.value, "int");
    assert_eq!(model.settings[0].default.as_ref().unwrap().value, "9600");
    assert!(model.settings[0].range.is_none());
    assert_eq!(model.target.len(), 1);
    assert_eq!(model.target[0].name.as_str(), "unit");
    assert_eq!(model.target[0].range.as_ref().unwrap().value, "1..247");
    assert_eq!(model.target[0].default.as_ref().unwrap().value, "1");
    assert_eq!(
        model
            .open_effects
            .iter()
            .map(|effect| effect.value)
            .collect::<Vec<_>>(),
        [
            OpenEffect::ControlLines,
            OpenEffect::Bytes,
            OpenEffect::Reset
        ]
    );
    let IdentifyDecl::Query(identity) = model.identify else {
        panic!("declared identity query");
    };
    assert_eq!(
        (identity.query.text.as_str(), identity.reply.text.as_str()),
        ("ID?", "id {serial}")
    );
    assert_eq!(
        model
            .verbs
            .iter()
            .map(|verb| verb.name.value.as_str())
            .collect::<Vec<_>>(),
        ["set", "open", "close"]
    );
    assert_eq!(model.verbs[0].send.text, "V {voltage:dec(3,V)}");
    assert_eq!(
        model.verbs[0].reply.as_ref().unwrap().text,
        "accepted {accepted:dec(3,V)}"
    );
    assert_eq!(model.safe.unwrap().send.text, "OFF");
    assert_eq!(model.kick.unwrap().text, "KICK {unit:hex(2)}");
    assert_eq!(model.vendor.len(), 1);
    assert_eq!(model.vendor[0].vendor.value.as_str(), "acme");
    assert_eq!(model.vendor[0].action.name.value.as_str(), "boost");
    assert_eq!(model.vendor[0].action.send.text, "BOOST {level}");
    assert_eq!(model.vendor[0].params[0].name.as_str(), "level");
    assert_eq!(
        model.vendor[0].params[0].range.as_ref().unwrap().value,
        "0..3"
    );
    assert_eq!(
        model.vendor[0].params[0].default.as_ref().unwrap().value,
        "1"
    );
    assert_eq!(model.readings.len(), 1);
    let reading = &model.readings[0];
    assert_eq!(reading.name.value.as_str(), "state");
    assert_eq!(reading.exchange.query.text, "STATE?");
    assert_eq!(reading.exchange.reply.text, "{state:word}");
    assert_eq!(
        reading
            .exchange
            .map
            .iter()
            .map(|item| (item.written.value.as_str(), item.value.value.as_str()))
            .collect::<Vec<_>>(),
        [("ON", "on"), ("OFF", "off")]
    );
    let health = model.health.unwrap();
    assert_eq!(health.exchange.query.text, "HEALTH?");
    assert_eq!(health.exchange.reply.text, "{status:word}");
    assert_eq!(
        health
            .exchange
            .map
            .iter()
            .map(|item| item.value.value.as_str())
            .collect::<Vec<_>>(),
        ["healthy", "unhealthy"]
    );
    assert_eq!(model.streams.len(), 1);
    let stream = &model.streams[0];
    assert_eq!(stream.name.value.as_str(), "sample");
    assert_eq!(
        (
            stream.commands.as_ref().unwrap().0.text.as_str(),
            stream.commands.as_ref().unwrap().1.text.as_str(),
            stream.reply.text.as_str()
        ),
        ("STREAM 1", "STREAM 0", "value {voltage:dec(3,V)}")
    );
    let sim = model.sim.unwrap();
    assert!(sim.per_channel);
    assert_eq!(
        sim.state
            .iter()
            .map(|(key, value)| (key.value.as_str(), value.value.clone()))
            .collect::<Vec<_>>(),
        [
            ("level", SettingAtom::Integer(0)),
            ("flag", SettingAtom::Bool(false)),
            ("mode", SettingAtom::Text("off".into()))
        ]
    );
    assert_eq!(sim.rules.len(), 2);
    assert_eq!(sim.rules[0].request.text, "SET {requested}");
    assert_eq!(
        sim.rules[0]
            .set
            .iter()
            .map(|(_, value)| value.value.clone())
            .collect::<Vec<_>>(),
        [
            SettingAtom::Integer(1),
            SettingAtom::Bool(true),
            SettingAtom::Text("on".into())
        ]
    );
    assert_eq!(sim.rules[0].reply.as_ref().unwrap().text, "{mode:word}");
    assert_eq!(
        sim.rules[0]
            .map
            .iter()
            .map(|item| (item.written.value.as_str(), item.value.value.as_str()))
            .collect::<Vec<_>>(),
        [("on", "ON"), ("off", "OFF")]
    );
    assert_eq!(sim.rules[1].request.text, "GET");
    assert!(sim.rules[1].set.is_empty());
    assert_eq!(sim.rules[1].reply.as_ref().unwrap().text, "level {level}");
}

#[test]
fn malformed_sections_report_their_tokens_without_default_success() {
    // Mutation: unsupported keys/combinations, missing declarations, bad scalar kinds or incompatible state pass.
    for (suffix, expected) in [
        (
            "channels = { first = 4294967295, count = 2 }",
            "value-out-of-range",
        ),
        ("channels = { first = -1, count = 1 }", "value-out-of-range"),
        ("channels = false", "value-type"),
        (
            "transport = { kind = \"tcp\", baud = 9600 }",
            "key-conflict",
        ),
        ("transport = { kind = \"other\" }", "word-unknown"),
        ("transport = { kind = \"serial\", dtr = 1 }", "value-type"),
        (
            "transport = { kind = \"serial\", baud = 9600 }\nsettings = { baud = { type = \"int\" } }",
            "key-conflict",
        ),
        (
            "settings = { baud = { default = \"9600\" } }",
            "key-missing",
        ),
        ("target = { unit = { type = 1 } }", "value-type"),
        ("open_effects = [\"reset\", \"reset\"]", "key-conflict"),
        ("open_effects = [\"unknown\"]", "word-unknown"),
        ("[verb.open]\nsend = \"OFF\"\nmystery = 1", "key-unknown"),
        (
            "[verb.open]\nsend = \"OFF\"\nmap = { x = \"y\" }",
            "key-conflict",
        ),
        (
            "[reading.state]\nquery = \"Q\"\nreply = \"{state}\"\nmap = { x = \"a\", y = \"a\" }",
            "key-conflict",
        ),
        (
            "[reading.state]\nquery = \"Q\"\nreply = \"{a}:{b}\"\nmap = { x = \"y\" }",
            "template-type",
        ),
        (
            "[sim]\nstate = { state = 1 }\n\"Q\" = { set = { absent = 2 } }",
            "key-unknown",
        ),
        (
            "[sim]\nstate = { state = 1 }\n\"Q\" = { set = { state = false } }",
            "value-type",
        ),
        (
            "[sim]\nstate = {}\n\"Q\" = { reply = \"{absent}\" }",
            "template-type",
        ),
        ("[sim]\nstate = {}\n\"Q\" = {}", "key-missing"),
        (
            "[health]\nquery = \"H?\"\nreply = \"{missing}\"\nmap = { READY = \"healthy\" }",
            "template-type",
        ),
        (
            "[health]\nquery = \"H?\"\nreply = \"{status}\"\nmap = { READY = \"healthy\", x = \"invented\" }",
            "word-unknown",
        ),
    ] {
        let text = format!("{BASE}{suffix}\n");
        let decoded = decode(&text);
        assert!(decoded.value.is_none(), "{suffix}");
        assert_eq!(
            decoded
                .diagnostics
                .iter()
                .map(|d| d.kind.0)
                .collect::<Vec<_>>(),
            [expected],
            "{suffix}: {:?}",
            decoded.diagnostics
        );
        for diagnostic in decoded.diagnostics {
            assert!(
                diagnostic.range.start < diagnostic.range.end && diagnostic.range.end <= text.len()
            );
        }
    }
}

#[test]
fn template_count_uses_source_order_and_stops_before_grammar() {
    // Mutation: the 256th is refused, the 257th passes, or field traversal order picks the wrong source token.
    let mut text = BASE.to_owned();
    for n in 0..256 {
        text.push_str(&format!("[verb.v{n}]\nsend = \"ON\"\n"));
    }
    assert!(decode(&text).value.is_some());
    text.push_str("[verb.last]\nreply = \"{bad\"\nsend = \"OFF\"\n");
    let first_excess = text.find("\"{bad\"").unwrap();
    let decoded = decode(&text);
    assert!(decoded.value.is_none());
    assert_eq!(decoded.diagnostics.len(), 1);
    assert_eq!(decoded.diagnostics[0].kind.0, "template-limit");
    assert_eq!(decoded.diagnostics[0].range.start, first_excess);
}

#[test]
fn bad_parent_tables_and_bad_reply_syntax_do_not_create_dependent_missing_fields() {
    // Mutation: invalid tables generate invented missing children, or malformed reply triggers a false missing-reply map error.
    for text in [
        format!("{BASE}reading = false\n"),
        format!("{BASE}[reading.state]\nquery = \"Q\"\nreply = \"{{\"\nmap = {{ x = \"y\" }}\n"),
    ] {
        let decoded = decode(&text);
        assert!(decoded.value.is_none());
        assert_eq!(decoded.diagnostics.len(), 1, "{:?}", decoded.diagnostics);
        assert!(matches!(
            decoded.diagnostics[0].kind.0,
            "value-type" | "template-syntax"
        ));
    }
}
