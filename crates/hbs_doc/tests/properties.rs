// Test assertions deliberately unwrap parsed UTF-8 and expected model views.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_doc::*;
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";

fn csv_like() -> impl Strategy<Value = String> {
    let atom = prop_oneof![
        Just(",".to_owned()),
        Just("\"".to_owned()),
        Just("\"\"".to_owned()),
        Just("\"matched\"".to_owned()),
        Just("\"open".to_owned()),
        Just("\r".to_owned()),
        Just("\n".to_owned()),
        Just("\r\n".to_owned()),
        Just("#".to_owned()),
        Just(";".to_owned()),
        Just("=".to_owned()),
        Just("-".to_owned()),
        Just("한글😀".to_owned()),
        Just("key=\"a;b=c\"".to_owned()),
        Just("1,1,Fake,empty=;zero=0;bool=false,0,fake".to_owned()),
        any::<char>().prop_map(|c| c.to_string()),
    ];
    (
        any::<bool>(),
        any::<bool>(),
        proptest::collection::vec(atom, 0..160),
        any::<bool>(),
    )
        .prop_map(|(bom, header, pieces, ending)| {
            format!(
                "{}{}{}{}",
                if bom { "\u{feff}" } else { "" },
                if header {
                    concat!("TC#,Sequence,Command,Params,WindowTime,Description", "\n")
                } else {
                    ""
                },
                pieces.concat(),
                if ending { "\r\n" } else { "" }
            )
        })
}

fn assert_view_integrity(doc: &Document) {
    // I1, ER-2, WU-7: byte spans partition the input and always land on UTF-8 boundaries.
    let mut offset = doc.bom().map_or(0, |span| span.end);
    let mut ids = std::collections::BTreeSet::new();
    for line in doc.lines() {
        assert_eq!(line.span.start, offset);
        assert!(doc.text(line.span).is_some());
        assert!(doc.text(line.content).is_some());
        assert!(line.span.start <= line.content.start && line.content.end <= line.span.end);
        offset = line.span.end;
    }
    assert_eq!(offset, doc.as_bytes().len());
    for row in doc.rows() {
        assert!(ids.insert(row.id));
        assert!(doc.text(row.span).is_some());
        for cell in &row.cells {
            assert!(doc.text(cell.span()).is_some());
            assert!(cell.span().start >= row.span.start && cell.span().end <= row.span.end);
        }
        for pair in &row.params.pairs {
            assert!(doc.text(pair.span).is_some());
            for span in [pair.key_span, pair.value_span].into_iter().flatten() {
                assert!(doc.text(span).is_some());
                assert!(span.start >= pair.span.start && span.end <= pair.span.end);
            }
        }
    }
    for diagnostic in doc.diagnostics() {
        assert!(doc.text(diagnostic.span).is_some());
        assert!(diagnostic.line >= 1 && diagnostic.line <= doc.lines().len().max(1));
    }
    let mut grouped = std::collections::BTreeSet::new();
    for tc in doc.test_cases() {
        for slot in &tc.slots {
            let mut previous_line = 0;
            for &id in &slot.rows {
                assert!(grouped.insert(id));
                let row = doc.row(id).unwrap();
                assert_eq!(row.tc.input, Input::Value(tc.number));
                assert_eq!(row.sequence.input, Input::Value(slot.sequence));
                assert!(row.line > previous_line);
                previous_line = row.line;
            }
        }
    }
}

proptest! {
    // Fixed seed, no subprocess/timeouts, no source-tree failure persistence or timing assertions.
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(0x543030355f7231),
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_utf8_is_lossless(chars in proptest::collection::vec(any::<char>(), 0..2048)) {
        // T005 criteria 1/2; I1, TS-2. Any scalar, including NUL/BMP/non-BMP, is valid input.
        let source: String = chars.into_iter().collect();
        let doc = Document::parse(source.as_bytes()).unwrap();
        prop_assert_eq!(doc.serialize(), source.as_bytes());
        assert_view_integrity(&doc);
    }

    #[test]
    fn csv_shaped_utf8_is_lossless(source in csv_like()) {
        // TS-2: deliberately emphasize malformed CSV syntax and mixed byte-level line endings.
        let doc = Document::parse(source.as_bytes()).unwrap();
        prop_assert_eq!(doc.serialize(), source.as_bytes());
        assert_view_integrity(&doc);
    }

    #[test]
    fn arbitrary_bytes_never_panic_and_reject_exactly_non_utf8(bytes in proptest::collection::vec(any::<u8>(), 0..4096)) {
        // ER-5/6: std UTF-8 validation is an independent oracle for the only construction error.
        match (std::str::from_utf8(&bytes), Document::parse(&bytes)) {
            (Ok(_), Ok(doc)) => { prop_assert_eq!(doc.serialize(), bytes.as_slice()); assert_view_integrity(&doc); }
            (Err(expected), Err(ParseError::InvalidUtf8 { valid_up_to, error_len })) => {
                prop_assert_eq!(valid_up_to, expected.valid_up_to());
                prop_assert_eq!(error_len, expected.error_len());
            }
            result => prop_assert!(false, "UTF-8 result mismatch: {:?}", result),
        }
    }

    #[test]
    fn quoted_csv_values_decode_without_normalization(
        chars in proptest::collection::vec(any::<char>().prop_filter("HC-146 unresolved multiline/# excluded", |c| !matches!(c, '\r' | '\n' | '#')), 0..160)
    ) {
        // HC-146: quote escaping only, independent expected decoded payload.
        let value: String = chars.into_iter().collect();
        let source = format!("{HEADER}\n1,1,Fake,,0,\"{}\"", value.replace('"', "\"\""));
        let doc = Document::from_text(&source);
        let cell = doc.rows()[0].cell(Column::Description).unwrap();
        prop_assert_eq!(cell.decoded(), Ok(value.as_str()));
        prop_assert_eq!(doc.serialize(), source.as_bytes());
        assert_view_integrity(&doc);
    }

    #[test]
    fn generated_records_have_expected_cells_params_and_grouping(
        records in proptest::collection::vec((1u32..200, 1u16..30, "[a-z]{1,10}"), 0..100)
    ) {
        // HC-149/150 and document 02 L23, L41-44; expected identities come from the generator.
        let mut source = format!("{HEADER}\n");
        for (tc, seq, value) in &records {
            source.push_str(&format!("{tc},{seq},Fake,key={value};zero=0,0,fake\n"));
        }
        let doc = Document::from_text(&source);
        prop_assert_eq!(doc.rows().len(), records.len());
        prop_assert!(doc.diagnostics().is_empty());
        for (row, (tc, seq, value)) in doc.rows().iter().zip(&records) {
            prop_assert_eq!(&row.tc.input, &Input::Value(u64::from(*tc)));
            prop_assert_eq!(&row.sequence.input, &Input::Value(u64::from(*seq)));
            let ParamLookup::Unique(pair) = row.params.lookup("key") else { prop_assert!(false); unreachable!() };
            // "false" is a distinct lexical token even if generated by the alphabet strategy.
            let expected = if value == "false" { ParamValue::FalseLiteral } else { ParamValue::Text(value.clone()) };
            prop_assert_eq!(&pair.value, &Input::Value(expected));
        }
        let expected_cases: std::collections::BTreeSet<_> = records.iter().map(|r| r.0).collect();
        prop_assert_eq!(doc.test_cases().len(), expected_cases.len());
        let expected_slots: std::collections::BTreeSet<_> = records.iter().map(|r| (r.0, r.1)).collect();
        prop_assert_eq!(doc.test_cases().iter().map(|tc| tc.slots.len()).sum::<usize>(), expected_slots.len());
        assert_view_integrity(&doc);
    }
}
