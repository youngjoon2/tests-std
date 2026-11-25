use hbs_bench::template::{
    Template, TemplateContext as C, TemplatePart as P, ValueFormat as F, parse_template,
};
use hbs_schema::{Layer, Severity, UnitTable};
use hbs_text::ByteRange;
use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed};

fn range() -> ByteRange {
    ByteRange {
        start: 100,
        end: 200,
    }
}

/// An independent serializer from the documented grammar, not Template.text or source slices.
fn write_parts(template: &Template) -> String {
    template
        .parts
        .iter()
        .map(|part| match &part.value {
            P::Literal(text) => text.replace('{', "{{").replace('}', "}}"),
            P::Placeholder { name, format } => match format {
                F::Natural => format!("{{{}}}", name.as_str()),
                F::SlcanAutoId => format!("{{{}:slcan_id}}", name.as_str()),
                F::SlcanId { extended: false } => {
                    format!("{{{}:slcan_standard_id}}", name.as_str())
                }
                F::SlcanId { extended: true } => format!("{{{}:slcan_extended_id}}", name.as_str()),
                F::SlcanData => format!("{{{}:slcan_data}}", name.as_str()),
                F::SlcanDlc => format!("{{{}:slcan_dlc}}", name.as_str()),
                F::SlcanOctets => format!("{{{}:slcan_octets}}", name.as_str()),
                F::Word => format!("{{{}:word}}", name.as_str()),
                F::Hex { width } => format!("{{{}:hex({width})}}", name.as_str()),
                F::Decimal {
                    precision,
                    unit,
                    register: None,
                } => {
                    format!("{{{}:dec({precision},{})}}", name.as_str(), unit.symbol)
                }
                F::Decimal {
                    unit,
                    register: Some(register),
                    ..
                } => format!(
                    "{{{}:reg({},{} {})}}",
                    name.as_str(),
                    write_layout(&register.layout),
                    register.step,
                    unit.symbol
                ),
                F::Integer { layout } => {
                    format!("{{{}:reg({})}}", name.as_str(), write_layout(layout))
                }
            },
        })
        .collect()
}

/// The documented argument order: type, byte order, word order (then a quantity's step).
fn write_layout(layout: &hbs_bench::template::RegisterLayout) -> String {
    use hbs_bench::template::{Order, RegisterWidth};
    let bits = match layout.width {
        RegisterWidth::Bits8 => 8,
        RegisterWidth::Bits16 => 16,
        RegisterWidth::Bits32 => 32,
        RegisterWidth::Bits64 => 64,
    };
    let mut parts = vec![format!("{}{bits}", if layout.signed { 's' } else { 'u' })];
    match layout.byte_order {
        Some(Order::MostSignificantFirst) => parts.push("msb_first".into()),
        Some(Order::LeastSignificantFirst) => parts.push("lsb_first".into()),
        None => {}
    }
    match layout.word_order {
        Some(Order::MostSignificantFirst) => parts.push("msw_first".into()),
        Some(Order::LeastSignificantFirst) => parts.push("lsw_first".into()),
        None => {}
    }
    parts.join(",")
}

fn source() -> impl Strategy<Value = String> {
    let literal = prop::collection::vec(
        prop::sample::select(vec!['a', ' ', '가', '글', 'é', '\0', '{', '}']),
        0..24,
    )
    .prop_map(|chars| {
        chars
            .into_iter()
            .collect::<String>()
            .replace('{', "{{")
            .replace('}', "}}")
    });
    let placeholder = prop::sample::select(vec![
        "{x}",
        "{state:word}",
        "{v:dec(0,V)}",
        "{i:dec(9,mA)}",
        "{n:hex(2)}",
        "{n:hex(16)}",
        "{v:slcan_id}",
        "{v:slcan_standard_id}",
        "{v:slcan_extended_id}",
        "{v:slcan_data}",
        "{v:slcan_dlc}",
        "{v:slcan_octets}",
        "{v:reg(s16,msb_first,0.01 V)}",
        "{i:reg(s32,lsb_first,lsw_first,0.1 A)}",
        "{t:reg(u8,0.5 degC)}",
        "{e:reg(u64,msb_first,msw_first,10 mV)}",
        "{n:reg(s16,lsb_first)}",
        "{n:reg(u32,msb_first,lsw_first)}",
        "{n:reg(s8)}",
    ])
    .prop_map(str::to_owned);
    prop::collection::vec(prop_oneof![literal, placeholder], 0..32).prop_map(|parts| parts.concat())
}

proptest! {
    #![proptest_config(Config { cases: 128, failure_persistence: None, rng_seed: RngSeed::Fixed(0x53334e3564), ..Config::default() })]
    #[test]
    fn template_parts_serialize_losslessly_and_preserve_local_utf8_coverage(text in source()) {
        // Mutation: escapes are lost, a part range uses file coordinates, or a format changes on serialization.
        let decoded = parse_template(&text, range(), C::Send, &UnitTable::product());
        prop_assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
        let parsed = decoded.value.unwrap();
        prop_assert_eq!(write_parts(&parsed), text.clone());
        prop_assert_eq!(parsed.range, range());
        let mut end = 0;
        for part in &parsed.parts {
            prop_assert_eq!(part.range.start, end);
            prop_assert!(part.range.end > part.range.start);
            prop_assert!(text.is_char_boundary(part.range.start) && text.is_char_boundary(part.range.end));
            end = part.range.end;
        }
        prop_assert_eq!(end, text.len());
        prop_assert_eq!(parse_template(&write_parts(&parsed), range(), C::Send, &UnitTable::product()).value, Some(parsed));
    }

    #[test]
    fn arbitrary_templates_are_deterministic_and_keep_failure_on_the_whole_source_token(text in prop::collection::vec(any::<char>(), 0..1600).prop_map(|chars| chars.into_iter().collect::<String>())) {
        // Mutation: Unicode scanning panics, success hides diagnostics, or local offsets are mislabeled as source positions.
        for context in [C::Send, C::Reply, C::SimRequest, C::SimReply] {
            let parsed = parse_template(&text, range(), context, &UnitTable::product());
            prop_assert_eq!(&parsed, &parse_template(&text, range(), context, &UnitTable::product()));
            prop_assert_eq!(parsed.value.is_some(), parsed.diagnostics.is_empty());
            for diagnostic in &parsed.diagnostics {
                prop_assert_eq!(diagnostic.range, range());
                prop_assert_eq!(diagnostic.severity, Severity::Error);
            }
        }
    }
}

#[test]
fn format_grammar_bounds_and_unknown_units_have_named_diagnostics() {
    // Mutation: signed/zero-padded format numbers, unsupported precision/width or invented units are accepted.
    for (text, expected) in [
        ("{", "template-syntax"),
        ("}", "template-syntax"),
        ("{}", "template-syntax"),
        ("{a.b}", "template-syntax"),
        ("{a:hex(02)}", "template-syntax"),
        ("{a:dec(+1,V)}", "template-syntax"),
        ("{a:dec(1)}", "template-syntax"),
        ("{a:dec(10,V)}", "value-out-of-range"),
        ("{a:hex(3)}", "value-out-of-range"),
        ("{a:hex(0)}", "value-out-of-range"),
        ("{a:hex(18)}", "value-out-of-range"),
        ("{a:hex(999999999999999999999999999)}", "value-out-of-range"),
        ("{a:dec(3,EXAMPLE_UNIT)}", "word-unknown"),
        ("{a:float}", "word-unknown"),
    ] {
        let parsed = parse_template(text, range(), C::Send, &UnitTable::product());
        assert!(parsed.value.is_none(), "{text}");
        assert_eq!(parsed.diagnostics.len(), 1, "{text}");
        assert_eq!(parsed.diagnostics[0].kind.0, expected, "{text}");
        assert_eq!(parsed.diagnostics[0].range, range());
    }
    for precision in 0..=9 {
        let text = format!("{{value:dec({precision},V)}}");
        assert!(
            parse_template(&text, range(), C::Reply, &UnitTable::product())
                .value
                .is_some()
        );
    }
    for width in (2..=16).step_by(2) {
        let text = format!("{{value:hex({width})}}");
        assert!(
            parse_template(&text, range(), C::Reply, &UnitTable::product())
                .value
                .is_some()
        );
    }
}

#[test]
fn template_limits_precede_syntax_and_count_utf8_bytes_and_real_placeholders() {
    // Mutation: character count replaces bytes, escaped braces count as placeholders, or the limit is off by one.
    let mut text = "가".repeat(1365);
    text.push('x');
    assert_eq!(text.len(), 4096);
    assert!(
        parse_template(&text, range(), C::Send, &UnitTable::product())
            .value
            .is_some()
    );
    text.push('{');
    let too_large = parse_template(&text, range(), C::Send, &UnitTable::product());
    assert_eq!(too_large.diagnostics[0].kind.0, "template-limit");
    let allowed = format!("{}{}", "{{literal}}".repeat(80), "{x}".repeat(64));
    assert!(
        parse_template(&allowed, range(), C::Send, &UnitTable::product())
            .value
            .is_some()
    );
    let too_many = parse_template(
        &format!("}}{}", "{x}".repeat(65)),
        range(),
        C::Send,
        &UnitTable::product(),
    );
    assert_eq!(too_many.diagnostics[0].kind.0, "template-limit");
    assert_eq!(too_many.diagnostics[0].layer, Layer::Structure);
}

#[test]
fn match_contexts_reject_adjacent_variable_captures_but_keep_fixed_width_and_literal_boundaries() {
    // Mutation: ambiguous replies are accepted, or fixed-width and literal-separated captures are rejected.
    for context in [C::Reply, C::SimRequest] {
        for text in ["{x}{y}", "{x:word}{y:dec(2,V)}"] {
            assert_eq!(
                parse_template(text, range(), context, &UnitTable::product()).diagnostics[0]
                    .kind
                    .0,
                "template-syntax"
            );
        }
        for text in [
            "{x},{y}",
            "{x}{{{y}",
            "{x:hex(2)}{y}",
            "{x}{y:hex(4)}",
            "{x:hex(2)}{y:hex(2)}",
        ] {
            assert!(
                parse_template(text, range(), context, &UnitTable::product())
                    .value
                    .is_some(),
                "{text}"
            );
        }
    }
    for context in [C::Send, C::SimReply] {
        assert!(
            parse_template("{x}{y}", range(), context, &UnitTable::product())
                .value
                .is_some()
        );
    }
}
