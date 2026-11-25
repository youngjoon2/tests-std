use hbs_bench::{
    descriptor::{
        DescriptorKind as K, FramingKind, IdentifyDecl, OpenEffect, SettingAtom, decode_descriptor,
    },
    fixtures::{
        DESCRIPTOR_CORPUS, TEXT_DESCRIPTOR_RELAY8, descriptor_relay8, tree_descriptor_relay8,
    },
    template::{self, TemplateContext, TemplatePart},
};
use hbs_schema::{Nanos, UnitTable};
use hbs_text::ByteRange;

mod registers;
mod templates;

#[test]
fn descriptor_and_template_parsing_match_the_hand_relay8_value() {
    // Mutation: any descriptor member, source range, or local template part differs from the hand value.
    let tree = tree_descriptor_relay8();
    let decoded = decode_descriptor(&tree, &UnitTable::product());
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    assert_eq!(decoded.value, Some(descriptor_relay8()));
    let local = ByteRange { start: 11, end: 30 };
    for context in [
        TemplateContext::Send,
        TemplateContext::Reply,
        TemplateContext::SimRequest,
        TemplateContext::SimReply,
    ] {
        let parsed =
            template::parse_template("relay on {channel}", local, context, &UnitTable::product());
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let mut expected = descriptor_relay8().verbs.remove(0).send;
        expected.range = local;
        assert_eq!(parsed.value, Some(expected));
    }
}

#[test]
fn relay8_hand_value_accounts_for_the_unchanged_file_and_both_safety_verbs() {
    // Mutation: a removed key, invented transport, selected safe verb, wrong token range,
    // missing per-channel sim state, or a template part with a file offset instead of local.
    let tree = tree_descriptor_relay8(); // checks all declared keys/tokens without a parser.
    let model = descriptor_relay8();
    assert_eq!(model.range, tree.root.range);
    assert_eq!(model.range.end, TEXT_DESCRIPTOR_RELAY8.len());
    assert_eq!(model.framing.kind, FramingKind::Ascii);
    assert_eq!(model.framing.reply_timeout.value, Nanos(200_000_000));
    assert_eq!(slice(model.framing.reply_timeout.range), "\"200 ms\"");
    assert_eq!(model.framing.terminator.as_ref().unwrap().value, "\r\n");
    assert!(model.transport.is_none());
    assert!(model.settings.is_empty() && model.target.is_empty());
    assert_eq!(model.open_effects[0].value, OpenEffect::ControlLines);
    assert!(matches!(model.identify, IdentifyDecl::None { .. }));
    let channels = model.channels.as_ref().unwrap();
    assert_eq!((channels.first.value, channels.count.value), (1, 8));
    assert_eq!(slice(channels.first.range), "1");
    assert_eq!(slice(channels.count.range), "8");
    assert_eq!(
        model
            .verbs
            .iter()
            .map(|v| v.name.value.as_str())
            .collect::<Vec<_>>(),
        ["close", "open"]
    );
    assert_eq!(model.verbs[0].send.text, "relay on {channel}");
    assert_eq!(model.verbs[1].send.text, "relay off {channel}");
    assert_eq!(
        model.safe.as_ref().unwrap().send.text,
        model.verbs[1].send.text
    );
    assert_eq!(model.readings[0].name.value.as_str(), "state");
    let exchange = &model.readings[0].exchange;
    assert_eq!(
        exchange
            .map
            .iter()
            .map(|m| (m.written.value.as_str(), m.value.value.as_str()))
            .collect::<Vec<_>>(),
        [("on", "closed"), ("off", "open")]
    );
    assert!(
        model.kick.is_none()
            && model.health.is_none()
            && model.vendor.is_empty()
            && model.streams.is_empty()
    );
    let sim = model.sim.as_ref().unwrap();
    assert!(sim.per_channel);
    assert_eq!(sim.state[0].1.value, SettingAtom::Text("open".into()));
    assert_eq!(sim.rules.len(), 3);
    for (key, value) in sim
        .state
        .iter()
        .chain(sim.rules.iter().flat_map(|rule| &rule.set))
    {
        assert_eq!(slice(key.range), key.value.as_str());
        let SettingAtom::Text(word) = &value.value else {
            panic!("expected hand state word")
        };
        assert_eq!(slice(value.range), format!("\"{word}\""));
    }
    for map in exchange
        .map
        .iter()
        .chain(sim.rules.iter().flat_map(|rule| &rule.map))
    {
        assert_eq!(slice(map.written.range), map.written.value);
        assert_eq!(slice(map.value.range), format!("\"{}\"", map.value.value));
    }
    let templates = model
        .verbs
        .iter()
        .map(|verb| &verb.send)
        .chain([
            &exchange.query,
            &exchange.reply,
            &model.safe.as_ref().unwrap().send,
        ])
        .chain(sim.rules.iter().map(|rule| &rule.request))
        .chain(sim.rules.iter().filter_map(|rule| rule.reply.as_ref()));
    for template in templates {
        assert_eq!(slice(template.range), format!("\"{}\"", template.text));
        let mut end = 0;
        for part in &template.parts {
            assert_eq!(part.range.start, end);
            let token = &template.text[part.range.start..part.range.end];
            match &part.value {
                TemplatePart::Literal(text) => assert_eq!(token, text),
                TemplatePart::Placeholder { name, format } => {
                    assert_eq!(token, format!("{{{}}}", name.as_str()));
                    assert_eq!(format, &template::ValueFormat::Natural);
                }
            }
            end = part.range.end;
        }
        assert_eq!(end, template.text.len());
    }
}

fn slice(range: ByteRange) -> &'static str {
    &TEXT_DESCRIPTOR_RELAY8[range.start..range.end]
}

#[test]
fn corpus_has_every_kind_with_hand_locations_and_bounded_versioned_pairs() {
    // Mutation: a missing diagnostic case, stale offset/line, unversioned pair, or a
    // type-dependent case accidentally scheduled without relay@1.
    let kinds = [
        K::KeyUnknown,
        K::KeyMissing,
        K::ValueType,
        K::WordUnknown,
        K::ValueOutOfRange,
        K::KeyConflict,
        K::TemplateSyntax,
        K::TemplateLimit,
        K::TemplateType,
        K::SafeVerbMissing,
        K::SafeSendMismatch,
    ];
    assert_eq!(DESCRIPTOR_CORPUS.len(), kinds.len() + 1);
    for (index, case) in DESCRIPTOR_CORPUS.iter().enumerate() {
        assert!(case.text.starts_with("# hbs-descriptor 1\n"));
        assert!(case.text.ends_with('\n') && !case.text.contains('\r'));
        let mut lines = case.diagnostics.lines();
        assert_eq!(lines.next(), Some("hbs-diag 1"));
        let fields = lines.next().unwrap().split_whitespace().collect::<Vec<_>>();
        assert!(lines.next().is_none());
        assert_eq!(fields.len(), 5);
        assert_eq!(fields[1], "error");
        assert_eq!(fields[3], case.name);
        if let Some(kind) = kinds.get(index) {
            assert_eq!(kind.as_str(), case.name);
            assert_eq!(fields[2], kind.layer().as_str());
        } else {
            assert_eq!(fields[2], "syntax");
        }
        let (start, end) = fields[4].split_once("..").unwrap();
        let (start, end) = (
            start.parse::<usize>().unwrap(),
            end.parse::<usize>().unwrap(),
        );
        assert!(start < end && end <= case.text.len());
        let prefix = &case.text[..start];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let column = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
        assert_eq!(fields[0], format!("{line}:{column}"), "{}", case.name);
        assert_eq!(
            case.check_types,
            matches!(
                case.name,
                "template-type" | "safe-verb-missing" | "safe-send-mismatch"
            )
        );
    }
    assert_eq!(
        (
            template::MAX_TEMPLATES,
            template::MAX_PLACEHOLDERS,
            template::MAX_TEMPLATE_BYTES
        ),
        (256, 64, 4096)
    );
    let limit = DESCRIPTOR_CORPUS
        .iter()
        .find(|case| case.name == "template-limit")
        .unwrap();
    assert_eq!(limit.text.matches("{p}").count(), 65);
}

/// Decision 69: validate the exclusive endpoint at decode time, before open can allocate it.
#[test]
fn declared_channel_limit_and_exclusive_u32_endpoint_are_checked() {
    use hbs_schema::TreeKind;
    for (first, count, expected) in [
        (1, 1024, Some((1, 1024))),
        (1, 1025, None),
        (u32::MAX - 1, 1, Some((u32::MAX - 1, u32::MAX - 1))),
        (u32::MAX, 1, None),
        (u32::MAX, 2, None),
    ] {
        let mut tree = tree_descriptor_relay8();
        let channels = &mut tree
            .root
            .entries
            .iter_mut()
            .find(|e| e.key == "channels")
            .unwrap()
            .value;
        let TreeKind::Table(table) = &mut channels.kind else {
            panic!("expected channels table")
        };
        for (name, value) in [("first", first), ("count", count)] {
            table
                .entries
                .iter_mut()
                .find(|e| e.key == name)
                .unwrap()
                .value
                .kind = TreeKind::Integer(i128::from(value));
        }
        let range = table.get("count").unwrap().value.range;
        let decoded = decode_descriptor(&tree, &UnitTable::product());
        if let Some((lo, hi)) = expected {
            assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
            let got = decoded.value.unwrap().channels.unwrap().numbers().unwrap();
            assert!(got.eq(lo..=hi));
        } else {
            assert!(decoded.value.is_none());
            assert!(
                decoded
                    .diagnostics
                    .iter()
                    .any(|d| d.kind.0 == K::ValueOutOfRange.as_str() && d.range == range)
            );
        }
    }
}
