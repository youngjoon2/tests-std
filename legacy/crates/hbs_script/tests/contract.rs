// Test assertions unwrap only results whose success is the contract under test.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_script::*;
use std::path::Path;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn cells(bytes: &[u8]) -> Vec<Vec<String>> {
    let csv = hbs_doc::Document::parse(bytes).unwrap();
    csv.rows()
        .iter()
        .map(|row| {
            COLUMNS
                .iter()
                .map(|column| row.cell(*column).unwrap().decoded().unwrap().to_owned())
                .collect()
        })
        .collect()
}

#[test]
fn example_bytes_cells_and_both_map_directions() {
    // T072 decisions 4, 6, 7; document 02 section 1 L9; document 03 L20/L45.
    // The first three windows are all 300, including Expect; Wait inherits 100.
    let expected = concat!(
        "TC#,Sequence,Command,Params,WindowTime,Description\n",
        "# 문서 03 §1 L20, §3 L45\n",
        "1,1,SendCanMsgOnce,network=A;id=0x123;data=01 02,300,송신 1\n",
        "1,1,SendCanMsgOnce,network=A;id=0x123;data=03 04,300,송신 2\n",
        "1,1,ExpectCanRx,network=B;id=0x123;data=01 02,300,수신\n",
        "1,2,Wait,waitTime=50,100,직접 대기\n",
    );
    let doc = Document::from_text(fixtures::SLOT_WINDOW);
    let output = doc.generate().unwrap();
    assert_eq!(output.bytes, expected.as_bytes());
    assert_eq!(cells(&output.bytes), cells(expected.as_bytes()));
    assert_eq!(
        output.map.source_to_csv,
        [
            Some(2),
            None,
            None,
            Some(3),
            Some(4),
            Some(5),
            None,
            Some(6)
        ]
    );
    assert_eq!(
        output
            .map
            .csv_to_source
            .iter()
            .map(|line| line.source_line)
            .collect::<Vec<_>>(),
        [None, Some(1), Some(4), Some(5), Some(6), Some(8)]
    );
    assert_eq!(output.map.csv_to_source[0].kind, CsvLineKind::Header);
    assert_eq!(output.map.csv_to_source[1].kind, CsvLineKind::Comment);
    for row in &output.rows[..3] {
        assert_eq!(row.window, WindowOrigin::Slot { line: 3 });
        assert_eq!((row.tc_line, row.slot_line), (2, 3));
    }
    assert_eq!(output.rows[3].window, WindowOrigin::Slot { line: 7 });
    assert_eq!(output.integration_assumptions, ["HC-146"]);
    assert_eq!(INTEGRATION_STATUS, "연동 미검증");
}

#[test]
fn per_row_windows_match_reference_csv() {
    // T072 criterion 8, document 03 section 1 L20 / section 3 L45.
    let reference = concat!(
        "TC#,Sequence,Command,Params,WindowTime,Description\n",
        "1,1,SendCanMsgOnce,network=A;id=0x123;data=01 02,100,송신 1\n",
        "1,1,SendCanMsgOnce,network=A;id=0x123;data=03 04,300,송신 2\n",
        "1,1,ExpectCanRx,network=B;id=0x123;data=01 02,1000,수신\n",
        "1,2,Wait,waitTime=50,100,직접 대기\n",
    );
    let output = Document::from_text(fixtures::ROW_WINDOWS)
        .generate()
        .unwrap();
    assert_eq!(output.bytes, reference.as_bytes());
    assert_eq!(cells(&output.bytes), cells(reference.as_bytes()));
    for (index, row) in output.rows[..3].iter().enumerate() {
        assert_eq!(row.window, WindowOrigin::Row { line: index + 3 });
    }
    assert_eq!(output.rows[3].window, WindowOrigin::Slot { line: 6 });
}

#[test]
fn literal_cells_and_absent_vs_explicit_empty_window() {
    // Decisions 4/6; document 02 section 1 L30 / section 2 L35-L46.
    let input = concat!(
        "tc 01\n  slot -\n",
        "    Fake command=\"echo a; echo b\" | \" 한글😀|,\\\"설명\\\" \"\n",
        "  slot 01 window 009\n",
        "    Wait @\"\" \"\" | -\n",
        "    Unknown \"@literal|params\" | @글자\n",
        "  slot 3 window \"\"\n    Other\n",
    );
    let output = Document::from_text(input).generate().unwrap();
    assert_eq!(
        cells(&output.bytes),
        vec![
            vec![
                "01",
                "-",
                "Fake",
                "command=\"echo a; echo b\"",
                "",
                " 한글😀|,\"설명\" "
            ],
            vec!["01", "01", "Wait", "", "", "-"],
            vec!["01", "01", "Unknown", "@literal|params", "009", "@글자"],
            vec!["01", "3", "Other", "", "", ""],
        ]
    );
    assert_eq!(
        output.rows.iter().map(|row| row.window).collect::<Vec<_>>(),
        [
            WindowOrigin::Empty,
            WindowOrigin::Row { line: 5 },
            WindowOrigin::Slot { line: 4 },
            WindowOrigin::Slot { line: 7 },
        ]
    );
}

#[test]
fn quote_syntax_preserves_all_special_characters() {
    // Decision 4: whole-field quoting is independent of Params grammar.
    let input = r#"tc " #01 "
  slot "|@-"
    " #|@,\" " @" 0 " "p=\"a;b\";x=\\\t" | " |@,\"\\\t😀 "
"#;
    let output = Document::from_text(input).generate().unwrap();
    assert_eq!(
        cells(&output.bytes)[0],
        [
            " #01 ",
            "|@-",
            " #|@,\" ",
            "p=\"a;b\";x=\\\t",
            " 0 ",
            " |@,\"\\\t😀 ",
        ]
    );
    // Handwritten encoding expectation; not obtained from the implementation.
    assert_eq!(quote_value("\"\\\t\r\n😀"), "\"\\\"\\\\\\t\\r\\n😀\"");
}

#[test]
fn lossless_fixture_has_explicit_byte_properties() {
    // Decision 5 / TS-8: this fails if an editor normalizes the byte fixture.
    let source = fixtures::LOSSLESS.as_bytes();
    assert_eq!(&source[..3], &[0xef, 0xbb, 0xbf]);
    assert_eq!(source.iter().filter(|&&byte| byte == b'\r').count(), 3);
    assert_eq!(source.iter().filter(|&&byte| byte == b'\n').count(), 3);
    assert_eq!(source.iter().filter(|&&byte| byte == b'\t').count(), 2);
    assert!(!source.ends_with(b"\n"));
    let doc = Document::parse(source).unwrap();
    assert!(doc.has_bom());
    assert_eq!(doc.serialize(), source);
    assert_eq!(
        doc.lines()
            .iter()
            .map(|line| line.ending)
            .collect::<Vec<_>>(),
        [
            LineEnding::CrLf,
            LineEnding::Lf,
            LineEnding::Cr,
            LineEnding::CrLf,
            LineEnding::None
        ]
    );
    assert_eq!(
        doc.diagnostics()[0].kind,
        DiagnosticKind::InvalidIndentation
    );
    assert_eq!(doc.diagnostics()[0].line, 5);
}

#[test]
fn invalid_utf8_exposes_exact_valid_prefix() {
    // Decision 5 / criterion 5: no replacement character document.
    assert!(matches!(
        Document::parse(b"tc 1\n\xff"),
        Err(ParseError::InvalidUtf8 {
            valid_up_to: 5,
            error_len: Some(1)
        })
    ));
    assert!(matches!(
        Document::parse(b"tc 1\n\xe3\x81"),
        Err(ParseError::InvalidUtf8 {
            valid_up_to: 5,
            error_len: None
        })
    ));
}

#[test]
fn all_invalid_lines_remain_and_block_generation_together() {
    // Decision 5/6; criterion 6 lists these six independent error lines.
    let doc = Document::from_text(fixtures::ERRORS);
    assert_eq!(doc.lines().len(), 8);
    assert_eq!(doc.serialize(), fixtures::ERRORS.as_bytes());
    let expected = [
        (1, 4, DiagnosticKind::InvalidIndentation),
        (2, 5, DiagnosticKind::RowOutsideSlot),
        (3, 3, DiagnosticKind::SlotOutsideTc),
        (4, 1, DiagnosticKind::UnknownHeading),
        (6, 16, DiagnosticKind::MissingWindowValue),
        (8, 5, DiagnosticKind::EmptyCommand),
    ];
    assert_eq!(
        doc.diagnostics()
            .iter()
            .map(|d| (d.line, d.column, d.kind))
            .collect::<Vec<_>>(),
        expected
    );
    for diagnostic in doc.diagnostics() {
        let line = &doc.lines()[diagnostic.line - 1];
        assert_eq!(diagnostic.original, doc.source()[line.content.clone()]);
        assert_eq!(line.kind, LineKind::Invalid);
    }
    assert_eq!(doc.generate().unwrap_err().diagnostics, doc.diagnostics());
}

#[test]
fn lexical_errors_have_character_columns_not_byte_or_utf16_columns() {
    // WU-5/WU-7; one Hangul scalar and one non-BMP scalar precede the failure.
    let input = "tc 1\n  slot 1\n    Fake | \"가😀\\q\"";
    let doc = Document::from_text(input);
    let error = &doc.diagnostics()[0];
    assert_eq!(
        (error.line, error.column, error.kind),
        (3, 15, DiagnosticKind::InvalidEscape)
    );
    assert_eq!(
        &doc.source()[error.byte_offset..error.byte_offset + 2],
        "\\q"
    );
    assert_eq!(error.original, "    Fake | \"가😀\\q\"");
}

#[test]
fn malformed_lexemes_and_parent_recovery_are_explicit() {
    // Decision 5; a failed header never reuses a previous parent's values.
    for (line, kind) in [
        ("tc", DiagnosticKind::MissingTcNumber),
        ("tc 1 extra", DiagnosticKind::UnexpectedText),
        ("tc \"x\"y", DiagnosticKind::ExpectedSeparator),
        ("tc \"x", DiagnosticKind::UnterminatedQuote),
        ("tc \"x\\n\"", DiagnosticKind::CellLineBreak),
        ("raw nope", DiagnosticKind::ExpectedRawQuote),
        ("raw \"\"", DiagnosticKind::EmptyRaw),
        ("raw \"a\\nb\"", DiagnosticKind::MultipleRawLines),
    ] {
        let doc = Document::from_text(line);
        assert_eq!(doc.diagnostics()[0].kind, kind, "{line}");
        assert!(doc.generate().is_err());
    }
    let doc = Document::from_text(
        "tc 1\n  slot 1\n    Fine\ntc\n  slot 2\n    Lost\ntc 2\n  slot 2\n    FineAgain",
    );
    assert_eq!(
        doc.diagnostics().iter().map(|d| d.kind).collect::<Vec<_>>(),
        [
            DiagnosticKind::MissingTcNumber,
            DiagnosticKind::SlotOutsideTc,
            DiagnosticKind::RowOutsideSlot,
        ]
    );
    assert!(matches!(
        doc.lines()[8].kind,
        LineKind::Row {
            tc_line: 7,
            slot_line: 8,
            ..
        }
    ));
}

#[test]
fn raw_preserves_bad_csv_bytes_and_has_a_distinct_map_entry() {
    // Decision 6; document 02 section 5 L88: never repair a broken row.
    let output = Document::from_text(fixtures::RAW).generate().unwrap();
    let expected =
        format!("{HEADER}1,1,FakeBefore,,,\nbroken,too,few\r\n1,1,FakeAfter,,,\nbroken,last");
    assert_eq!(output.bytes, expected.as_bytes());
    let csv = hbs_doc::Document::parse(&output.bytes).unwrap();
    assert!(csv.rows()[1].cell(hbs_doc::Column::Command).is_none());
    assert!(!csv.diagnostics().is_empty());
    assert_eq!(output.map.csv_to_source[2].kind, CsvLineKind::Raw);
    assert_eq!(output.map.csv_to_source[2].source_line, Some(4));
    assert_eq!(output.rows.len(), 2); // raw has no invented WindowTime origin
    assert_eq!(
        &output.bytes[output.map.csv_to_source[2].bytes.clone()],
        b"broken,too,few\r\n"
    );
}

#[test]
fn raw_boundaries_never_silently_join_physical_lines() {
    // Interface raw policy: raw owns its EOL; adding one would change bytes.
    for (input, kind) in [
        (
            "raw \"last\"\n# later",
            DiagnosticKind::RawWithoutTerminator,
        ),
        ("raw \"last\\r\"\n\n", DiagnosticKind::RawSplitCrLf),
        ("raw \"last\\r\"\nraw \"\\n\"", DiagnosticKind::RawSplitCrLf),
    ] {
        let doc = Document::from_text(input);
        assert_eq!(doc.diagnostics()[0].kind, kind);
        assert_eq!(doc.generate().unwrap_err().diagnostics, doc.diagnostics());
    }
    let doc = Document::from_text("raw \"last\"\ntc 2\n  slot 3");
    assert_eq!(
        doc.generate().unwrap().bytes,
        format!("{HEADER}last").as_bytes()
    );
}

#[test]
fn unsupported_multiline_and_empty_command_rows_travel_as_raw() {
    // hbs_doc HC-146 does not decode multiline cells; claim byte preservation only.
    let input = "raw \"1,1,Fake,\\\"a\\n\"\nraw \"b\\\",,\\n\"";
    let output = Document::from_text(input).generate().unwrap();
    assert_eq!(
        output.bytes,
        format!("{HEADER}1,1,Fake,\"a\nb\",,\n").as_bytes()
    );
    let parsed = hbs_doc::Document::parse(&output.bytes).unwrap();
    assert!(!parsed.diagnostics().is_empty());
    assert_eq!(output.map.source_to_csv, [Some(2), Some(3)]);
    let empty = Document::from_text("raw \"1,1,,,,\\n\"")
        .generate()
        .unwrap();
    assert_eq!(cells(&empty.bytes)[0], ["1", "1", "", "", "", ""]);
}

#[test]
fn repeated_and_descending_blocks_keep_file_order_and_command_independence() {
    // Decision 4/6/10, document 03 section 3 L51: no name-based inference.
    let input = "tc 2\n  slot 9 window 07\n    Wait\n  slot 1\n    waitTIME\ntc 1\n  slot 1\n    Alien\ntc 2\n  slot 9 window 07\n    Fake";
    let output = Document::from_text(input).generate().unwrap();
    assert_eq!(
        cells(&output.bytes),
        [
            ["2", "9", "Wait", "", "07", ""],
            ["2", "1", "waitTIME", "", "", ""],
            ["1", "1", "Alien", "", "", ""],
            ["2", "9", "Fake", "", "07", ""],
        ]
    );
}

#[test]
fn blanks_comments_and_bom_only_source_have_defined_output() {
    // Decision 6: header first, no BOM, generated comments/blank lines use LF.
    let input = "\u{feff} # first\r\n \t\r\ntc 1\n  # inside\n  slot 1\n    Fake\n";
    let output = Document::from_text(input).generate().unwrap();
    assert_eq!(
        output.bytes,
        format!("{HEADER}# first\n\n# inside\n1,1,Fake,,,\n").as_bytes()
    );
    assert_eq!(
        output.map.source_to_csv,
        [Some(2), Some(3), None, Some(4), None, Some(5)]
    );
    assert_eq!(output.map.csv_to_source[2].kind, CsvLineKind::Blank);
    for source in ["", "\u{feff}"] {
        let doc = Document::from_text(source);
        assert_eq!(doc.lines().len(), 0);
        assert_eq!(doc.serialize(), source.as_bytes());
        assert_eq!(doc.generate().unwrap().bytes, HEADER.as_bytes());
    }
}

#[test]
fn output_name_is_a_lexical_sibling_path() {
    // Decision 3 / WU-4; fictional relative path, never opened.
    assert_eq!(
        generated_csv_path(Path::new("가짜 폴더/routing.hbtc")).unwrap(),
        Path::new("가짜 폴더/routing.csv")
    );
    assert_eq!(
        generated_csv_path(Path::new("routing.HBTC")).unwrap(),
        Path::new("routing.csv")
    );
    assert_eq!(
        generated_csv_path(Path::new("routing.csv")),
        Err(PathError::NotAuthoringPath)
    );
    assert_eq!(
        generated_csv_path(Path::new("routing")),
        Err(PathError::NotAuthoringPath)
    );
}
