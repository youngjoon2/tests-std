// Test assertions may unwrap: a missing expected view must fail the test.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_doc::*;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";

fn fixture(name: &str) -> &'static [u8] {
    fixtures::ALL
        .iter()
        .find(|fixture| fixture.name == name)
        .unwrap()
        .bytes
}

fn parse_row(text: &str) -> Document {
    Document::from_text(&format!("{HEADER}\n{text}"))
}

fn params_document(params: &str) -> Document {
    parse_row(&format!(
        "1,1,FakeCommand,\"{}\",0,fake",
        params.replace('"', "\"\"")
    ))
}

fn pair<'a>(params: &'a Params, key: &str) -> &'a ParamPair {
    match params.lookup(key) {
        ParamLookup::Unique(pair) => pair,
        other => panic!("expected unique key {key}, got {other:?}"),
    }
}

#[test]
fn every_shared_fixture_roundtrips() {
    // I1; document 02 section 5 L82, L88 and section 6 L92.
    for fixture in fixtures::ALL {
        let doc = Document::parse(fixture.bytes).unwrap();
        assert_eq!(doc.serialize(), fixture.bytes, "{}", fixture.name);
        assert_eq!(doc.as_bytes(), fixture.bytes);
        assert_eq!(doc.encoding_assumption(), Assumption::Hc186Utf8Only);
    }
}

#[test]
fn document_02_section_1_structure_and_values() {
    let doc = Document::parse(fixture("doc02-csv.csv")).unwrap();
    // Document 02 section 1 L9-11, L23: one header, one TC, one slot, two data rows.
    assert_eq!(doc.lines().len(), 3);
    assert_eq!(doc.lines()[0].kind, LineKind::Header);
    assert_eq!(doc.header().unwrap().status, HeaderStatus::Canonical);
    assert_eq!(doc.rows().len(), 2);
    assert_eq!(doc.test_cases().len(), 1);
    let tc = &doc.test_cases()[0];
    assert_eq!(tc.number, 1);
    assert_eq!(tc.slots.len(), 1);
    assert_eq!(tc.slots[0].sequence, 1);
    assert_eq!(tc.slots[0].rows, vec![doc.rows()[0].id, doc.rows()[1].id]);
    assert_eq!(doc.rows()[0].window_time.input, Input::Value(300));
    assert_eq!(doc.rows()[1].window_time.input, Input::Value(0));
    assert!(doc.diagnostics().is_empty());
    assert!(tc.assumptions.contains(&Assumption::Hc149Identity));
}

#[test]
fn document_02_section_3_context_structure() {
    let doc = Document::parse(fixture("doc02-context.csv")).unwrap();
    // Document 02 section 3 L51-54: two rows in Sequence 1 and one in Sequence 2.
    assert_eq!(doc.rows().len(), 3);
    assert_eq!(doc.test_cases().len(), 1);
    let slots = &doc.test_cases()[0].slots;
    assert_eq!(
        slots
            .iter()
            .map(|slot| (slot.sequence, slot.rows.len()))
            .collect::<Vec<_>>(),
        vec![(1, 2), (2, 1)]
    );
    assert_eq!(
        pair(&doc.rows()[2].params, "waitTime").value,
        Input::Value(ParamValue::Text("100".into()))
    );
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn nonadjacent_slots_and_test_cases_keep_first_occurrence_order() {
    let doc = Document::parse(fixture("order-alias.csv")).unwrap();
    // HC-149, document 02 section 5 L82-84: group nonadjacent rows, never execution-sort.
    assert_eq!(
        doc.test_cases()
            .iter()
            .map(|tc| tc.number)
            .collect::<Vec<_>>(),
        vec![9, 2]
    );
    let slots = &doc.test_cases()[0].slots;
    assert_eq!(
        slots.iter().map(|slot| slot.sequence).collect::<Vec<_>>(),
        vec![4, 1]
    );
    assert_eq!(
        slots[0].rows,
        vec![doc.rows()[0].id, doc.rows()[3].id, doc.rows()[4].id]
    );
    // Document 02 section 1 L18: spelling/case remains unchanged; catalog owns lookup.
    assert_eq!(
        doc.rows()[0].cell(Column::Command).unwrap().decoded(),
        Ok("wAiTtImE")
    );
    assert_eq!(
        doc.rows()[1].cell(Column::Command).unwrap().decoded(),
        Ok("wait")
    );
    assert_eq!(
        doc.rows()[2].cell(Column::Command).unwrap().decoded(),
        Ok("FakeUnknown")
    );
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn ids_are_unique_for_identical_and_broken_rows_and_not_serialized() {
    let source = format!("{HEADER}\n1,1,Fake,,0,same\n1,1,Fake,,0,same\nbroken\nbroken");
    let doc = Document::from_text(&source);
    // I2; document 02 section 5 L83-84. This is identity within one parsed document only.
    let ids: std::collections::HashSet<_> = doc.rows().iter().map(|row| row.id).collect();
    assert_eq!(ids.len(), 4);
    for row in doc.rows() {
        assert_eq!(doc.row(row.id).unwrap().line, row.line);
    }
    assert_eq!(doc.serialize(), source.as_bytes());
}

#[test]
fn exact_bom_crlf_and_comment_positions() {
    let bytes = fixture("bom-crlf.csv");
    // TS-8; document 02 section 1 L27: verify byte properties independently of the parser.
    assert!(bytes.starts_with(&[0xef, 0xbb, 0xbf]));
    assert_eq!(bytes.iter().filter(|&&byte| byte == b'\r').count(), 4);
    assert_eq!(bytes.iter().filter(|&&byte| byte == b'\n').count(), 4);
    assert!(bytes.ends_with(b"\r\n"));
    let doc = Document::parse(bytes).unwrap();
    assert_eq!(doc.bom(), Some(Span { start: 0, end: 3 }));
    assert_eq!(doc.lines().len(), 4);
    assert!(
        doc.lines()
            .iter()
            .all(|line| line.ending == LineEnding::CrLf)
    );
    assert_eq!(doc.lines()[1].kind, LineKind::Comment);
    assert_eq!(doc.text(doc.lines()[1].content), Some("  # 가짜 주석"));
    assert_eq!(doc.lines()[2].kind, LineKind::Blank);
    assert_eq!(doc.text(doc.lines()[2].span), Some("\r\n"));
    assert_eq!(doc.rows().len(), 1);
    assert_eq!(doc.rows()[0].line, 4);
    assert_eq!(
        doc.rows()[0].cell(Column::Description).unwrap().decoded(),
        Ok("한글😀")
    );
}

#[test]
fn mixed_endings_no_bom_and_no_final_newline() {
    let bytes = fixture("mixed-no-final.csv");
    // TS-8, I1: byte counts independently fix CRLF + LF + lone CR + no final newline.
    assert!(!bytes.starts_with(&[0xef, 0xbb, 0xbf]));
    assert_eq!(bytes.iter().filter(|&&b| b == b'\r').count(), 2);
    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 2);
    assert!(bytes.ends_with("끝😀".as_bytes()));
    let doc = Document::parse(bytes).unwrap();
    assert_eq!(doc.bom(), None);
    assert_eq!(
        doc.lines()
            .iter()
            .map(|line| line.ending)
            .collect::<Vec<_>>(),
        vec![
            LineEnding::CrLf,
            LineEnding::Lf,
            LineEnding::Cr,
            LineEnding::None
        ]
    );
    assert_eq!(doc.serialize(), bytes);
    // HC-146: physical boundaries are readable, but mixed/CR-only hilbench acceptance is unverified.
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Csv(Uncertainty::MixedLineEndings))
    );
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Csv(Uncertainty::LoneCarriageReturn))
    );
    // LF-only fixture must not be silently converted by editors.
    let lf = fixture("doc02-csv.csv");
    assert_eq!(lf.iter().filter(|&&b| b == b'\n').count(), 3);
    assert!(!lf.contains(&b'\r'));
    assert!(!lf.starts_with(&[0xef, 0xbb, 0xbf]));
}

#[test]
fn unicode_params_diagnostics_point_into_original_quoted_csv() {
    // Document 02 section 2 L40-43; ER-2, WU-7: spans refer to original bytes, not decoded offsets.
    let doc = params_document("명령=\"가;😀=나\";=누락;정상=false");
    let params = &doc.rows()[0].params;
    assert_eq!(
        pair(params, "명령").value,
        Input::Value(ParamValue::Text("가;😀=나".into()))
    );
    assert_eq!(
        doc.text(pair(params, "명령").value_span.unwrap()),
        Some("\"\"가;😀=나\"\"")
    );
    let error = doc
        .diagnostics()
        .iter()
        .find(|d| d.kind == DiagnosticKind::ParamsMissingKey)
        .unwrap();
    assert_eq!(doc.text(error.span), Some("=누락"));
    assert_eq!(
        pair(params, "정상").value,
        Input::Value(ParamValue::FalseLiteral)
    );
}

#[test]
fn comments_and_empty_document_are_preserved_without_data() {
    // Document 02 section 1 L27. Leading comments do not become the header.
    let doc = Document::from_text(&format!("\n \t# comment\r\n{HEADER}\n"));
    assert_eq!(doc.lines()[0].kind, LineKind::Blank);
    assert_eq!(doc.lines()[1].kind, LineKind::Comment);
    assert_eq!(doc.header().unwrap().line, 3);
    assert!(doc.rows().is_empty());
    for source in ["", "\u{feff}", "# only\n\n"] {
        let doc = Document::from_text(source);
        assert!(doc.rows().is_empty());
        assert_eq!(doc.serialize(), source.as_bytes());
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.kind == DiagnosticKind::MissingHeader)
        );
    }
}

#[test]
fn raw_cell_decoded_csv_and_params_are_three_distinct_views() {
    let doc = Document::parse(fixture("nested-params.csv")).unwrap();
    let cell = doc.rows()[0].cell(Column::Params).unwrap();
    // Document 02 section 2 L35-37, L40-41, HC-146/150: two quoting layers.
    assert_eq!(
        doc.text(cell.span()),
        Some("\"command=\"\"echo a; echo b\"\"\"")
    );
    assert_eq!(cell.decoded(), Ok("command=\"echo a; echo b\""));
    let entry = pair(&doc.rows()[0].params, "command");
    assert_eq!(
        entry.value,
        Input::Value(ParamValue::Text("echo a; echo b".into()))
    );
    assert_eq!(doc.text(entry.key_span.unwrap()), Some("command"));
    assert_eq!(
        doc.text(entry.value_span.unwrap()),
        Some("\"\"echo a; echo b\"\"")
    );
    assert!(
        doc.rows()[0]
            .params
            .assumptions
            .contains(&Assumption::Hc150Params)
    );
}

#[test]
fn params_first_equal_and_quoted_delimiters() {
    let doc = params_document("a=b=c;command=\"x;y=z\";empty=\"\"");
    let params = &doc.rows()[0].params;
    // Document 02 section 2 L41-44, HC-150.
    assert_eq!(params.pairs.len(), 3);
    assert_eq!(
        pair(params, "a").value,
        Input::Value(ParamValue::Text("b=c".into()))
    );
    assert_eq!(
        pair(params, "command").value,
        Input::Value(ParamValue::Text("x;y=z".into()))
    );
    assert_eq!(pair(params, "empty").value, Input::Empty);
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn invalid_pairs_leave_valid_neighbors_and_source_locations() {
    let doc = params_document("good=0;=missing;noequals;tail=false");
    let params = &doc.rows()[0].params;
    // Document 02 section 2 L43: diagnose each broken pair, preserve the other pairs.
    assert_eq!(params.pairs.len(), 4);
    assert_eq!(
        pair(params, "good").value,
        Input::Value(ParamValue::ZeroLiteral)
    );
    assert_eq!(
        pair(params, "tail").value,
        Input::Value(ParamValue::FalseLiteral)
    );
    for (kind, excerpt) in [
        (DiagnosticKind::ParamsMissingKey, "=missing"),
        (DiagnosticKind::ParamsMissingEquals, "noequals"),
    ] {
        let diagnostic = doc.diagnostics().iter().find(|d| d.kind == kind).unwrap();
        assert_eq!(diagnostic.line, 2);
        assert_eq!(diagnostic.severity, Severity::Error);
        assert_eq!(doc.text(diagnostic.span), Some(excerpt));
    }
}

#[test]
fn all_six_input_states_remain_distinct() {
    let doc = Document::parse(fixture("input-states.csv")).unwrap();
    let params = &doc.rows()[0].params;
    // Document 02 section 2 L44; section 1 L19/30; HC-148.
    assert!(matches!(params.lookup("absent"), ParamLookup::Missing));
    assert_eq!(pair(params, "empty").value, Input::Empty);
    assert_eq!(
        pair(params, "zero").value,
        Input::Value(ParamValue::ZeroLiteral)
    );
    assert_eq!(
        pair(params, "bool").value,
        Input::Value(ParamValue::FalseLiteral)
    );
    assert_eq!(doc.rows()[1].params.input, Input::Empty);
    assert_eq!(doc.rows()[1].window_time.input, Input::Empty); // hbs_plan owns empty -> 0.
    assert_eq!(doc.rows()[2].params.input, Input::DashAsEmpty);
    assert_eq!(doc.rows()[2].window_time.input, Input::DashAsEmpty);
    for column in [Column::Params, Column::WindowTime, Column::Description] {
        let cell = doc.rows()[2].cell(column).unwrap();
        assert_eq!(cell.input(), Input::DashAsEmpty);
        assert_eq!(cell.decoded(), Ok("-"));
        assert_eq!(doc.text(cell.span()), Some("-"));
        assert!(cell.assumptions().contains(&Assumption::Hc148Dash));
    }
    for column in [Column::Tc, Column::Sequence, Column::Command] {
        assert_eq!(
            doc.rows()[3].cell(column).unwrap().input(),
            Input::Unresolved(Uncertainty::DashIdentity)
        );
    }
    assert!(
        !doc.test_cases()
            .iter()
            .flat_map(|tc| &tc.slots)
            .flat_map(|slot| &slot.rows)
            .any(|id| *id == doc.rows()[3].id)
    );
}

#[test]
fn broken_rows_are_retained_without_invented_slot_membership() {
    let doc = Document::parse(fixture("malformed.csv")).unwrap();
    // Document 02 section 5 L88; ER-6. The Params error has readable identity; others do not.
    assert_eq!(doc.rows().len(), 6);
    assert_eq!(doc.test_cases().len(), 1);
    assert_eq!(doc.test_cases()[0].slots.len(), 1);
    assert_eq!(doc.test_cases()[0].slots[0].sequence, 3);
    assert_eq!(doc.test_cases()[0].slots[0].rows, vec![doc.rows()[4].id]);
    assert!(doc.diagnostics().iter().any(|d| d.kind
        == DiagnosticKind::ColumnCount {
            expected: 6,
            actual: 3
        }));
    assert!(doc.diagnostics().iter().any(|d| d.kind
        == DiagnosticKind::ColumnCount {
            expected: 6,
            actual: 7
        }));
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Csv(Uncertainty::UnclosedCsvQuote))
    );
    assert_eq!(doc.text(doc.rows()[0].span), Some("1,1,FakeFew"));
}

#[test]
fn identity_notations_with_undefined_meaning_are_unresolved() {
    // HC-149 explicitly leaves zero, negative, leading zero, empty unresolved. u64 overflow is not zero.
    for (text, reason) in [
        ("0", Uncertainty::ZeroIdentity),
        ("01", Uncertainty::LeadingZeroIdentity),
        ("-1", Uncertainty::SignedIdentity),
        ("+1", Uncertainty::SignedIdentity),
        ("", Uncertainty::EmptyIdentity),
        ("x", Uncertainty::NonDecimalInteger),
        ("18446744073709551616", Uncertainty::IntegerOverflow),
    ] {
        for position in [0, 1] {
            let source = if position == 0 {
                format!("{text},1,Fake,,0,fake")
            } else {
                format!("1,{text},Fake,,0,fake")
            };
            let doc = parse_row(&source);
            let reading = if position == 0 {
                &doc.rows()[0].tc
            } else {
                &doc.rows()[0].sequence
            };
            assert_eq!(reading.input, Input::Unresolved(reason), "{source}");
            assert!(doc.test_cases().is_empty());
            assert!(
                doc.diagnostics()
                    .iter()
                    .any(|d| matches!(d.kind, DiagnosticKind::Integer { .. }))
            );
        }
    }
}

#[test]
fn window_time_is_only_a_digit_reading_not_an_execution_rule() {
    // HC-187 (registered in T005 r2); document 02 section 1 L20 itself leaves notation unspecified.
    for (text, expected) in [
        ("0", Input::Value(0)),
        ("001", Input::Value(1)),
        ("42", Input::Value(42)),
        ("", Input::Empty),
        ("-", Input::DashAsEmpty),
        ("-1", Input::Unresolved(Uncertainty::WindowTimeNotation)),
        ("+1", Input::Unresolved(Uncertainty::WindowTimeNotation)),
        ("1.5", Input::Unresolved(Uncertainty::WindowTimeNotation)),
        (" 1", Input::Unresolved(Uncertainty::WindowTimeNotation)),
        ("１", Input::Unresolved(Uncertainty::WindowTimeNotation)),
        (
            "18446744073709551616",
            Input::Unresolved(Uncertainty::IntegerOverflow),
        ),
    ] {
        let doc = parse_row(&format!("1,1,Fake,,{text},fake"));
        assert_eq!(doc.rows()[0].window_time.input, expected);
        if text != "-" {
            assert!(
                doc.rows()[0]
                    .window_time
                    .assumptions
                    .contains(&Assumption::Hc187WindowTimeDigits)
            );
        }
    }
}

#[test]
fn undefined_params_forms_remain_unresolved() {
    // HC-150: no guessing single quotes, whitespace, empty pairs or quote escaping.
    for (text, reason) in [
        ("key='a;b'", Uncertainty::SingleQuotedParams),
        (" key=value", Uncertainty::SurroundingWhitespace),
        ("key= value", Uncertainty::SurroundingWhitespace),
        ("key=value ", Uncertainty::SurroundingWhitespace),
        ("key=1;", Uncertainty::EmptyParamPair),
        (";key=1", Uncertainty::EmptyParamPair),
        ("key=1;;other=2", Uncertainty::EmptyParamPair),
        ("key=\"a\"\"b\"", Uncertainty::ParamsQuoteSyntax),
        ("key=\"open", Uncertainty::ParamsQuoteSyntax),
    ] {
        let doc = params_document(text);
        assert_eq!(
            doc.rows()[0].params.input,
            Input::Unresolved(reason),
            "{text}"
        );
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.kind == DiagnosticKind::Params(reason))
        );
        assert_eq!(
            doc.rows()[0].cell(Column::Params).unwrap().decoded(),
            Ok(text)
        );
    }
}

#[test]
fn duplicate_keys_do_not_choose_a_value() {
    // HC-150: duplicate key policy and case equivalence are not defined.
    let doc = params_document("key=one;key=two;Other=three");
    assert!(
        matches!(doc.rows()[0].params.lookup("key"), ParamLookup::Ambiguous(pairs) if pairs.len() == 2)
    );
    assert_eq!(
        doc.rows()[0].params.input,
        Input::Unresolved(Uncertainty::DuplicateParamKey)
    );
}

#[test]
fn quoted_line_break_does_not_gain_unverified_semantics() {
    // HC-146 (r2): multiline records and physical line classification are unresolved.
    let doc = Document::parse(fixture("quoted-newline.csv")).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Csv(Uncertainty::QuotedLineBreak))
    );
    assert!(doc.test_cases().is_empty()); // Physical recovery must not invent a TC from a possible continuation.
    assert_eq!(
        doc.rows().last().unwrap().tc.input,
        Input::Unresolved(Uncertainty::QuotedLineBreak)
    );
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.severity != Severity::Error)
    );
}

#[test]
fn case_variant_keys_are_unresolved_in_input_and_all_related_queries() {
    // T005 r2 F1; HC-150 leaves key case equivalence undefined, including exact queries in a collision.
    for params in [
        "Key=one;key=two",
        "key=one;Key=two",
        "key=one;key=two;KEY=three",
        "É=one;é=two",
        // T006 criterion 21 / T005 r2 F5: lowercasing alone misses these candidates (HC-150).
        "ß=1;SS=2",
        "σ=1;ς=2",
    ] {
        let doc = params_document(params);
        let input = &doc.rows()[0].params;
        assert_eq!(input.input, Input::Unresolved(Uncertainty::ParamKeyCase));
        assert_eq!(input.pairs.len(), params.split(';').count());
        assert!(
            input
                .pairs
                .iter()
                .all(|pair| pair.value == Input::Unresolved(Uncertainty::ParamKeyCase))
        );
        let queries = if params.starts_with('ß') {
            vec!["ß", "SS", "ss"]
        } else if params.starts_with('σ') {
            vec!["σ", "ς", "Σ"]
        } else if params.starts_with('É') {
            vec!["É", "é"]
        } else {
            vec!["Key", "key", "KEY"]
        };
        for query in queries {
            let ParamLookup::Unresolved {
                reason,
                candidates,
                diagnostics,
            } = input.lookup(query)
            else {
                panic!("case-dependent query {query} must not resolve to Unique/Missing/Ambiguous");
            };
            assert_eq!(reason, Uncertainty::ParamKeyCase);
            assert_eq!(candidates.len(), input.pairs.len());
            assert_eq!(diagnostics.len(), input.pairs.len());
            for diagnostic in &diagnostics {
                assert_eq!(
                    diagnostic.kind,
                    DiagnosticKind::Params(Uncertainty::ParamKeyCase)
                );
                assert_eq!(diagnostic.severity, Severity::Unresolved);
                assert_eq!(diagnostic.line, 2);
                assert!(doc.text(diagnostic.span).is_some());
            }
        }
        let diagnostics: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Params(Uncertainty::ParamKeyCase))
            .collect();
        assert_eq!(diagnostics.len(), input.pairs.len());
        assert!(
            diagnostics
                .iter()
                .all(|d| d.severity == Severity::Unresolved)
        );
        assert_eq!(
            doc.rows()[0].cell(Column::Params).unwrap().decoded(),
            Ok(params)
        );
        assert_eq!(doc.serialize(), doc.source().as_bytes());
    }
}

#[test]
fn case_only_query_mismatch_is_not_absence_and_carries_a_source_diagnostic() {
    // T005 r2 F1 / document 03 section 3 L43: a consumer must not infer absent waitTime here.
    let doc = params_document("WaitTime=100");
    let params = &doc.rows()[0].params;
    let ParamLookup::Unresolved {
        reason,
        candidates,
        diagnostics,
    } = params.lookup("waitTime")
    else {
        panic!("case-only mismatch must be unresolved");
    };
    assert_eq!(reason, Uncertainty::ParamKeyCase);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].key.as_deref(), Some("WaitTime"));
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].line, 2);
    assert_eq!(diagnostics[0].severity, Severity::Unresolved);
    assert_eq!(
        diagnostics[0].kind,
        DiagnosticKind::Params(Uncertainty::ParamKeyCase)
    );
    assert_eq!(doc.text(diagnostics[0].span), Some("WaitTime=100"));
    // Without a case conflict, the exact spelling is present and an unrelated key is still absent.
    assert_eq!(
        pair(params, "WaitTime").value,
        Input::Value(ParamValue::Text("100".into()))
    );
    assert!(matches!(params.lookup("unrelated"), ParamLookup::Missing));
}

#[test]
fn multiline_review_reproduction_does_not_assert_errors_comments_or_blanks() {
    // T005 r2 F2 exact reproduction; HC-146 does not define whether lines 2-5 are one record.
    let source = format!("{HEADER}\n1,1,F,\"a=1\n# looks like comment\n\nb=2\",0,d\n2,1,G,,0,d\n");
    let doc = Document::from_text(&source);
    assert_eq!(doc.lines().len(), 6);
    assert_eq!(doc.rows().len(), 5);
    assert!(doc.test_cases().is_empty());
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.severity == Severity::Unresolved)
    );
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| matches!(d.kind, DiagnosticKind::ColumnCount { .. }))
    );
    for line in &doc.lines()[1..] {
        let LineKind::Unresolved { row, reason } = line.kind else {
            panic!("line {} must be unresolved", line.number);
        };
        assert_eq!(reason, Uncertainty::QuotedLineBreak);
        let row = doc.row(row).unwrap();
        assert_eq!(
            row.tc.input,
            Input::Unresolved(Uncertainty::QuotedLineBreak)
        );
        assert_eq!(
            row.sequence.input,
            Input::Unresolved(Uncertainty::QuotedLineBreak)
        );
        assert!(doc.diagnostics().iter().any(|d| d.line == line.number
            && d.kind == DiagnosticKind::Csv(Uncertainty::QuotedLineBreak)));
    }
    assert_eq!(
        doc.text(doc.lines()[2].content),
        Some("# looks like comment")
    );
    assert_eq!(doc.text(doc.lines()[3].content), Some(""));
    assert_eq!(doc.serialize(), source.as_bytes());
    // Even a final quote-looking fragment cannot be diagnosed as an independently broken record.
    let eof = Document::from_text(&format!("{HEADER}\n1,1,F,\"open\n\"still open"));
    assert!(
        eof.diagnostics()
            .iter()
            .all(|d| d.severity == Severity::Unresolved)
    );
}

#[test]
fn surrounding_identity_whitespace_is_unresolved_not_a_decimal_error() {
    // T005 r2 F3; HC-149 does not authorize trimming or rejection of surrounding whitespace.
    for number in [" 1", "1 ", "\t1", "1\t", "\u{3000}1", "1\u{3000}"] {
        for column in [Column::Tc, Column::Sequence] {
            let source = if column == Column::Tc {
                format!("{number},1,F,,0,d")
            } else {
                format!("1,{number},F,,0,d")
            };
            let doc = parse_row(&source);
            let row = &doc.rows()[0];
            let reading = if column == Column::Tc {
                &row.tc
            } else {
                &row.sequence
            };
            assert_eq!(
                reading.input,
                Input::Unresolved(Uncertainty::SurroundingWhitespace)
            );
            assert_eq!(doc.text(row.cell(column).unwrap().span()), Some(number));
            assert!(doc.test_cases().is_empty());
            let diagnostic = doc
                .diagnostics()
                .iter()
                .find(|d| {
                    d.kind
                        == DiagnosticKind::Integer {
                            column,
                            reason: Uncertainty::SurroundingWhitespace,
                        }
                })
                .unwrap();
            assert_eq!(diagnostic.severity, Severity::Unresolved);
            assert_eq!(doc.text(diagnostic.span), Some(number));
            assert!(
                doc.diagnostics()
                    .iter()
                    .all(|d| d.severity != Severity::Error)
            );
        }
    }
}

#[test]
fn whitespace_only_lines_have_their_own_unresolved_classification() {
    // T005 r2 F3; no documented equation between whitespace-only and empty physical lines.
    for whitespace in ["   ", "\t", " \t\u{3000}"] {
        let source = format!("{HEADER}\n{whitespace}\n1,1,F,,0,d\n");
        let doc = Document::from_text(&source);
        let LineKind::Unresolved { row, reason } = doc.lines()[1].kind else {
            panic!("whitespace is unresolved");
        };
        assert_eq!(reason, Uncertainty::WhitespaceOnlyLine);
        assert_eq!(doc.row(row).unwrap().tc.input, Input::Unresolved(reason));
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.severity != Severity::Error)
        );
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.line == 2 && d.kind == DiagnosticKind::Csv(reason))
        );
        assert_eq!(doc.text(doc.lines()[1].content), Some(whitespace));
        assert_eq!(doc.test_cases()[0].slots[0].rows, vec![doc.rows()[1].id]);
        assert_eq!(doc.serialize(), source.as_bytes());
    }
    // The deferred comment-leading-whitespace policy is unchanged (str::trim_start).
    let doc = Document::from_text(&format!("\t\u{3000}# comment\n\n{HEADER}\n"));
    assert_eq!(doc.lines()[0].kind, LineKind::Comment);
    assert_eq!(doc.lines()[1].kind, LineKind::Blank);
    assert_eq!(doc.header().unwrap().line, 3);
}

#[test]
fn non_line_initial_hashes_and_fully_quoted_records_are_readable() {
    // Manager's amended HC-146 + HC-147: # in TC# and ordinary cell contents is not a comment.
    let source = "\"TC#\",\"Sequence\",\"Command\",\"Params\",\"WindowTime\",\"Description\"\n\"1\",\"1\",\"F\",\"key=value#tag\",\"0\",\"fake # description\"\n\"1\",\"1\",\"G\",\"key=\"\"a#b;c=d\"\"\",\"0\",\"fake\"\n";
    let doc = Document::from_text(source);
    assert_eq!(doc.header().unwrap().status, HeaderStatus::Canonical);
    assert_eq!(doc.header().unwrap().cells[0].decoded(), Ok("TC#"));
    assert!(doc.diagnostics().is_empty());
    assert_eq!(doc.test_cases().len(), 1);
    assert_eq!(doc.test_cases()[0].slots[0].rows.len(), 2);
    assert_eq!(
        pair(&doc.rows()[0].params, "key").value,
        Input::Value(ParamValue::Text("value#tag".into()))
    );
    assert_eq!(
        pair(&doc.rows()[1].params, "key").value,
        Input::Value(ParamValue::Text("a#b;c=d".into()))
    );
    assert_eq!(doc.serialize(), source.as_bytes());
    for description in ["# unquoted content", "\"# quoted content\""] {
        let doc = parse_row(&format!("1,1,F,,0,{description}"));
        assert!(doc.diagnostics().is_empty());
        assert!(matches!(doc.lines()[1].kind, LineKind::Data(_)));
        assert_eq!(doc.test_cases().len(), 1);
    }
}

#[test]
fn registered_assumptions_are_exposed_with_their_hc_ids() {
    // T005 r2 manager decision, HC-186/187 (including leading-zero decimal WindowTime).
    let doc = parse_row("1,1,F,,001,d");
    assert_eq!(doc.encoding_assumption(), Assumption::Hc186Utf8Only);
    assert_eq!(doc.encoding_assumption().contract_id(), "HC-186");
    assert_eq!(doc.rows()[0].window_time.input, Input::Value(1));
    assert!(
        doc.rows()[0]
            .window_time
            .assumptions
            .contains(&Assumption::Hc187WindowTimeDigits)
    );
    assert_eq!(Assumption::Hc187WindowTimeDigits.contract_id(), "HC-187");
    assert_eq!(Assumption::Hc146Csv.contract_id(), "HC-146");
    assert_eq!(
        Document::from_text("\u{feff}").serialize(),
        "\u{feff}".as_bytes()
    );
    assert!(matches!(
        Document::parse(&[0xff]),
        Err(ParseError::InvalidUtf8 { .. })
    ));
}

#[test]
fn timeout_is_recognized_but_its_meaning_is_not_assumed() {
    // Document 02 section 1 L28; HC-147 and assumed-contract 14.4.
    let doc =
        Document::from_text("TC#,Sequence,Command,Params,Timeout,Description\n1,1,Fake,,30,fake");
    assert_eq!(doc.header().unwrap().status, HeaderStatus::LegacyTimeout);
    assert_eq!(doc.header().unwrap().columns[4], Some(Column::Timeout));
    assert_eq!(
        doc.rows()[0].cell(Column::Timeout).unwrap().decoded(),
        Ok("30")
    );
    assert!(doc.rows()[0].cell(Column::WindowTime).is_none());
    assert_eq!(
        doc.rows()[0].window_time.input,
        Input::Unresolved(Uncertainty::LegacyTimeoutMeaning)
    );
    assert_eq!(doc.test_cases().len(), 1);
}

#[test]
fn conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column() {
    // Document 02 section 1 L28-29. Exact name identification is HC-147.
    let doc = Document::from_text(
        "TC#,Sequence,Command,Params,WindowTime,Timeout,Description\n1,1,Fake,,0,0,fake",
    );
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::ConflictingTimeColumns
                && d.severity == Severity::Error)
    );
    assert!(doc.test_cases().is_empty());
    let doc =
        Document::from_text("TC#,Sequence,Command,Params,WaitTime,Description\n1,1,Fake,,0,fake");
    assert_eq!(doc.header().unwrap().columns[4], None);
    assert!(doc.rows()[0].cell(Column::WindowTime).is_none());
    assert!(doc.diagnostics().iter().any(
        |d| d.kind == DiagnosticKind::UnknownHeaderName && doc.text(d.span) == Some("WaitTime")
    ));
}

#[test]
fn noncanonical_headers_are_diagnosed_without_positional_guessing() {
    // HC-147 unresolved cases: case, order, missing/extra columns. Recovery policy is all raw cells only.
    for (header, expected) in [
        (
            "tc#,Sequence,Command,Params,WindowTime,Description",
            DiagnosticKind::UnknownHeaderName,
        ),
        (
            "Sequence,TC#,Command,Params,WindowTime,Description",
            DiagnosticKind::HeaderOrder,
        ),
        (
            "TC#,Sequence,Command,Params,WindowTime",
            DiagnosticKind::MissingColumn(Column::Description),
        ),
        (
            "TC#,Sequence,Command,Params,WindowTime,Description,Extra",
            DiagnosticKind::UnknownHeaderName,
        ),
        (
            "TC#,Sequence,Command,Params,WindowTime,WindowTime",
            DiagnosticKind::DuplicateHeader(Column::WindowTime),
        ),
    ] {
        let source = format!("{header}\n1,1,Fake,,0,fake");
        let doc = Document::from_text(&source);
        assert_eq!(doc.header().unwrap().status, HeaderStatus::Unresolved);
        assert!(
            doc.diagnostics().iter().any(|d| d.kind == expected),
            "{header}"
        );
        assert!(doc.test_cases().is_empty());
        assert_eq!(
            doc.rows()[0].tc.input,
            Input::Unresolved(Uncertainty::HeaderUnavailable)
        );
        assert!(doc.rows()[0].cell(Column::Command).is_none());
        assert_eq!(doc.serialize(), source.as_bytes());
    }
}

#[test]
fn absent_header_does_not_consume_the_first_data_row() {
    // HC-147 has no headerless column-order contract.
    let source = "1,1,Fake,,0,fake\n2,1,Fake,,0,fake";
    let doc = Document::from_text(source);
    assert!(doc.header().is_none());
    assert_eq!(doc.rows().len(), 2);
    assert_eq!(doc.rows()[0].line, 1);
    assert!(doc.test_cases().is_empty());
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::MissingHeader)
    );
    assert_eq!(doc.serialize(), source.as_bytes());
    for command in ["Command", "Params", "WindowTime"] {
        let source = format!("1,1,{command},,0,Description");
        let doc = Document::from_text(&source);
        assert!(doc.header().is_none());
        assert_eq!(doc.rows().len(), 1);
        assert_eq!(doc.text(doc.rows()[0].span), Some(source.as_str()));
    }
}

#[test]
fn invalid_utf8_is_typed_and_no_replacement_character_is_inserted() {
    // I1, ER-6: only invalid UTF-8 rejects document construction.
    assert_eq!(
        Document::parse(&[b'a', 0xff]).unwrap_err(),
        ParseError::InvalidUtf8 {
            valid_up_to: 1,
            error_len: Some(1)
        }
    );
    assert_eq!(
        Document::parse(&[0xf0, 0x9f]).unwrap_err(),
        ParseError::InvalidUtf8 {
            valid_up_to: 0,
            error_len: None
        }
    );
    let doc = Document::from_text("한글😀");
    assert_eq!(doc.text(Span { start: 1, end: 2 }), None); // never slice inside a scalar.
    assert_eq!(doc.text(Span { start: 9, end: 2 }), None);
    assert_eq!(
        doc.text(Span {
            start: 0,
            end: usize::MAX
        }),
        None
    );
}

fn looks_private(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("users\\")
        || lower.contains("/home/")
        || lower.contains("credential=")
        || lower.contains("password=")
        || lower.contains("api_key=")
        || lower.contains("serial=")
        || lower
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| {
                word.strip_prefix("com").is_some_and(|tail| {
                    !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit())
                })
            })
        || text
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .any(|word| {
                let fields: Vec<_> = word.split('.').collect();
                fields.len() == 4
                    && fields
                        .iter()
                        .all(|part| !part.is_empty() && part.parse::<u8>().is_ok())
            })
}

#[test]
fn fixtures_reject_private_looking_values() {
    // FX-1/2/5: examples from document 02 or explicitly synthetic values only.
    for forbidden in [
        "COM999",
        "192.0.2.1",
        "C:\\Users\\FAKE\\file",
        "/home/FAKE/file",
        "credential=FAKE",
        "serial=FAKE",
    ] {
        assert!(looks_private(forbidden));
    }
    for fixture in fixtures::ALL {
        assert!(
            !looks_private(std::str::from_utf8(fixture.bytes).unwrap()),
            "{}",
            fixture.name
        );
    }
}
