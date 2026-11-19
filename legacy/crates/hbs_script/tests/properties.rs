// Successful decoding is precisely what these properties assert.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_script::*;
use proptest::{prelude::*, test_runner::RngSeed};

fn text() -> impl Strategy<Value = String> {
    proptest::collection::vec(prop_oneof![
        4 => any::<char>(),
        3 => prop::sample::select(vec![' ', '"', '\\', '|', '@', '#', ',', '\t', '\r', '\n', '한', '😀']),
    ], 0..48).prop_map(|chars| chars.into_iter().collect())
}

fn source() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            text(),
            prop::sample::select(vec![
                "tc 1\n".into(),
                "  slot 1 window 300\n".into(),
                "    Fake @100 p=\"a;b\" | 설명\n".into(),
                "raw \"broken\\r\\n\"\n".into(),
                "\u{feff}".into(),
                "# comment\r\n".into()
            ]),
        ],
        0..30,
    )
    .prop_map(|parts| parts.concat())
}

fn literal_csv(values: &[String; 6]) -> String {
    // Independent test fixture convention: quote every cell, not minimal quoting.
    values
        .iter()
        .map(|value| format!("\"{}\"", value.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(",")
        + "\n"
}

fn raw_source(csv: &str) -> String {
    // hbs_doc supplies physical lines even for multiline/invalid CSV. Preserve
    // the UTF-8 payload; omit its BOM classification by prefixing a fixed header.
    let with_header = format!("TC#,Sequence,Command,Params,WindowTime,Description\n{csv}");
    let doc = hbs_doc::Document::from_text(&with_header);
    doc.lines()
        .iter()
        .skip(1)
        .map(|line| format!("raw {}\n", quote_value(doc.text(line.span).unwrap())))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: RngSeed::Fixed(0x72_01),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_utf8_is_lossless_and_safe(input in source()) {
        // T072 decision 5 / TS-2: arbitrary UTF-8 including broken grammar.
        let doc = Document::parse(input.as_bytes()).unwrap();
        prop_assert_eq!(doc.serialize(), input.as_bytes());
        let mut offset = if doc.has_bom() { 3 } else { 0 };
        for line in doc.lines() {
            prop_assert_eq!(line.full.start, offset);
            prop_assert!(input.get(line.content.clone()).is_some());
            prop_assert!(input.get(line.full.clone()).is_some());
            offset = line.full.end;
        }
        prop_assert_eq!(offset, input.len());
        for error in doc.diagnostics() {
            let line = &doc.lines()[error.line - 1];
            prop_assert_eq!(&error.original, &input[line.content.clone()]);
            prop_assert_eq!(error.column, input[line.content.start..error.byte_offset].chars().count() + 1);
        }
        // Decision 6: deterministic success OR the same full set of errors.
        prop_assert_eq!(doc.generate(), doc.generate());
    }

    #[test]
    fn arbitrary_cells_roundtrip_or_travel_verbatim_as_raw(values in prop::array::uniform6(text())) {
        // Decision 4 completeness: CR/LF and empty Command are explicitly raw-only.
        if values.iter().any(|value| value.contains(['\r', '\n'])) || values[2].is_empty() {
            let csv = literal_csv(&values);
            let output = Document::from_text(&raw_source(&csv)).generate().unwrap();
            let expected = format!("TC#,Sequence,Command,Params,WindowTime,Description\n{csv}");
            prop_assert_eq!(output.bytes, expected.as_bytes());
        } else {
            let quoted = values.each_ref().map(|value| quote_value(value));
            let input = format!("tc {}\n  slot {}\n    {} @{} {} | {}\n",
                quoted[0], quoted[1], quoted[2], quoted[4], quoted[3], quoted[5]);
            let source = Document::from_text(&input);
            let output = source.generate().unwrap();
            let csv = hbs_doc::Document::parse(&output.bytes).unwrap();
            prop_assert_eq!(csv.rows().len(), 1);
            for (index, column) in COLUMNS.iter().enumerate() {
                prop_assert_eq!(csv.rows()[0].cell(*column).unwrap().decoded().unwrap(), &values[index]);
            }
            prop_assert_eq!(output, source.generate().unwrap());
        }
    }

    #[test]
    fn single_line_cells_always_decode_without_loss(
        values in prop::array::uniform6(text().prop_map(|value| value.replace(['\r', '\n'], "")))
    ) {
        // Exercise the structured path on every case, including an empty command
        // as a raw row; arbitrary multiline samples must not crowd out this path.
        let output = if values[2].is_empty() {
            Document::from_text(&raw_source(&literal_csv(&values))).generate().unwrap()
        } else {
            let q = values.each_ref().map(|value| quote_value(value));
            Document::from_text(&format!("tc {}\n  slot {} window {}\n    {} {} | {}",
                q[0], q[1], q[4], q[2], q[3], q[5])).generate().unwrap()
        };
        let csv = hbs_doc::Document::parse(&output.bytes).unwrap();
        prop_assert_eq!(csv.rows().len(), 1);
        for (index, column) in COLUMNS.iter().enumerate() {
            prop_assert_eq!(csv.rows()[0].cell(*column).unwrap().decoded().unwrap(), &values[index]);
        }
    }

    #[test]
    fn raw_arbitrary_utf8_and_maps_preserve_each_physical_line(input in text()) {
        // Raw is opaque, even when CSV is damaged or contains CR/LF/BOM.
        let source = raw_source(&input);
        let doc = Document::from_text(&source);
        let output = doc.generate().unwrap();
        let expected = format!("TC#,Sequence,Command,Params,WindowTime,Description\n{input}");
        prop_assert_eq!(&output.bytes, expected.as_bytes());
        let parsed = hbs_doc::Document::parse(&output.bytes).unwrap();
        prop_assert_eq!(output.map.csv_to_source.len(), parsed.lines().len());
        for line in &output.map.csv_to_source {
            if let Some(source_line) = line.source_line {
                prop_assert_eq!(output.map.source_to_csv[source_line - 1], Some(line.number));
                let LineKind::Raw { csv } = &doc.lines()[source_line - 1].kind else { unreachable!() };
                prop_assert_eq!(&output.bytes[line.bytes.clone()], csv.as_bytes());
            }
        }
    }
}
