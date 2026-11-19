#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support;
use hbs_script::*;
use proptest::{prelude::*, test_runner::RngSeed};
use support::*;

fn text() -> impl Strategy<Value = String> {
    proptest::collection::vec(prop_oneof![
        3 => any::<char>(),
        5 => prop::sample::select(vec![' ', '"', '\\', '|', '@', '#', ',', '\t', '\r', '\n', '한', '😀', '\u{feff}']),
    ], 0..36).prop_map(|chars| chars.into_iter().collect())
}
fn field() -> impl Strategy<Value = String> {
    text().prop_map(|value| value.replace(['\r', '\n'], ""))
}
fn csv_line(values: &[String; 6], ending: &str) -> String {
    // Independent fixture convention: every cell quoted, including numbers.
    values
        .iter()
        .map(|value| format!("\"{}\"", value.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(",")
        + ending
}
fn part() -> impl Strategy<Value = String> {
    (
        prop_oneof![
            (1u8..5, 1u8..5, field(), field(), field(), field()).prop_map(
                |(tc, seq, command, params, window, description)| {
                    let command = if command.is_empty() {
                        "Fake".into()
                    } else {
                        command
                    };
                    csv_line(
                        &[
                            tc.to_string(),
                            seq.to_string(),
                            command,
                            params,
                            window,
                            description,
                        ],
                        "",
                    )
                }
            ),
            field().prop_map(|text| format!(" \t# {text}")),
            prop::sample::select(vec![
                String::new(),
                "broken".into(),
                " \t".into(),
                "x,1,Fake,,,".into(),
                "1,1,,,,".into()
            ]),
        ],
        prop::sample::select(vec!["\n", "\r\n", "\r"]),
    )
        .prop_map(|(line, ending)| line + ending)
}

fn verify_boundary(input: &[u8], error: ImportError) {
    let ImportError::Boundary {
        previous_csv_line,
        next_csv_line,
        reason,
    } = error
    else {
        panic!("unexpected refusal: {error:?}")
    };
    let original = hbs_doc::Document::parse(input).unwrap();
    let previous = &original.lines()[previous_csv_line - 1];
    let next = &original.lines()[next_csv_line - 1];
    assert_ne!(previous_csv_line, next_csv_line);
    match reason {
        BoundaryJoin::CarriageReturnLineFeed => {
            assert_eq!(previous.ending, hbs_doc::LineEnding::Cr);
            assert!(
                next.kind == hbs_doc::LineKind::Blank
                    || original.text(next.span).unwrap().starts_with('\n')
            );
        }
        BoundaryJoin::MissingTerminator => assert_eq!(previous.ending, hbs_doc::LineEnding::None),
    }
    assert!(!matches!(
        previous.kind,
        hbs_doc::LineKind::Header | hbs_doc::LineKind::Comment | hbs_doc::LineKind::Blank
    ));
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, rng_seed: RngSeed::Fixed(0x81_02), failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn mixed_csv_preserves_cells_raw_order_and_physical_line_count(
        parts in proptest::collection::vec(part(), 0..20),
        bom in any::<bool>(),
        preamble in prop::sample::select(vec!["", "# before\r\n\n", " \r", "\t\r\n"]),
        final_ending in any::<bool>(),
    ) {
        // AC-F.2; T081 r2 decision 2. The reader supplies original physical
        // boundaries even when adjacent CR/LF fixture pieces coalesce.
        let mut body = parts.concat();
        if !final_ending { body = body.trim_end_matches(['\r', '\n']).to_owned(); }
        let input = format!("{}{preamble}{HEADER}{body}", if bom { "\u{feff}" } else { "" });
        match import_csv(input.as_bytes()) {
            Ok(imported) => assert_import(input.as_bytes(), &imported),
            Err(error) => verify_boundary(input.as_bytes(), error),
        }
    }

    #[test]
    fn arbitrary_utf8_csv_tail_is_lossless_when_raw_and_refusals_identify_the_join(body in text(), prefix in proptest::collection::vec(part(), 0..8)) {
        let input = format!("{HEADER}{}{body}", prefix.concat());
        match import_csv(input.as_bytes()) {
            Ok(imported) => assert_import(input.as_bytes(), &imported),
            Err(error) => verify_boundary(input.as_bytes(), error),
        }
    }

    #[test]
    fn arbitrary_raw_edits_are_local_roundtrip_and_fully_undoable(
        initial in text(), changes in proptest::collection::vec((any::<usize>(), any::<usize>(), text()), 0..9)
    ) {
        // TS-2 / T081 decision 6. Size-bounded Unicode character boundaries.
        let mut editor = Editor::new(Document::from_text(&initial));
        let mut states = vec![editor.snapshot()];
        let mut revision = 0usize;
        for (a, b, replacement) in changes {
            let before = editor.snapshot();
            let bounds: Vec<_> = before.source().char_indices().map(|(i, _)| i).chain([before.source().len()]).collect();
            let x = bounds[a % bounds.len()];
            let y = bounds[b % bounds.len()];
            let range = x.min(y)..x.max(y);
            let expected = format!("{}{}{}", &before.source()[..range.start], replacement, &before.source()[range.end..]);
            let outcome = editor.apply(&[Edit::Replace { range: range.clone(), text: replacement.clone() }]).unwrap();
            prop_assert_eq!(editor.document().source(), expected.as_str());
            prop_assert_eq!(&editor.document().source()[..range.start], &before.source()[..range.start]);
            prop_assert_eq!(&editor.document().source()[range.start + replacement.len()..], &before.source()[range.end..]);
            let reparsed = Document::parse(&editor.document().serialize()).unwrap();
            prop_assert_eq!(reparsed.serialize(), editor.document().serialize());
            prop_assert_eq!(reparsed.lines(), editor.document().lines());
            prop_assert_eq!(reparsed.diagnostics(), editor.document().diagnostics());
            let after_ids = ids(editor.document());
            prop_assert_eq!(after_ids.iter().collect::<std::collections::HashSet<_>>().len(), after_ids.len());
            for (number, id) in after_ids.iter().enumerate() {
                prop_assert_eq!(editor.document().line_number(*id), Some(number + 1));
            }
            if outcome.changed { revision += 1; states.push(editor.snapshot()); }
            prop_assert_eq!(editor.revision().to_string(), format!("r{revision}"));
        }
        for state in states.iter().rev().skip(1) {
            prop_assert!(editor.undo().unwrap().changed);
            revision += 1;
            prop_assert_eq!(editor.document().serialize(), state.serialize());
            prop_assert_eq!(ids(editor.document()), ids(state));
            prop_assert_eq!(editor.revision().to_string(), format!("r{revision}"));
        }
        prop_assert_eq!(editor.document().source(), initial.as_str());
        prop_assert!(!editor.can_undo());
        for state in states.iter().skip(1) {
            prop_assert!(editor.redo().unwrap().changed);
            revision += 1;
            prop_assert_eq!(editor.document().serialize(), state.serialize());
            prop_assert_eq!(ids(editor.document()), ids(state));
            prop_assert_eq!(editor.revision().to_string(), format!("r{revision}"));
        }
        prop_assert!(!editor.can_redo());
    }

    #[test]
    fn arbitrary_decoded_fields_and_windows_reparse_exactly(value in field()) {
        let source = "tc 1\r\n  slot 1 window 300\n    Fake @100 p=0 | note\r# keep";
        for field in [Field::Command, Field::Params, Field::Description] {
            if field == Field::Command && value.is_empty() { continue; }
            let mut editor = Editor::new(Document::from_text(source));
            let before = editor.snapshot();
            let id = before.line_id(3).unwrap();
            editor.apply(&[Edit::SetField { line: id, field, value: value.clone() }]).unwrap();
            let generated = editor.document().generate().unwrap();
            let values = cells(&generated.bytes);
            let column = match field { Field::Command => 2, Field::Params => 3, Field::Description => 5, _ => unreachable!() };
            prop_assert_eq!(&values[0][column], &value);
            prop_assert_eq!(ids(editor.document()), ids(&before));
            let after_line = editor.document().line(id).unwrap();
            prop_assert_eq!(&editor.document().source()[..after_line.full.start], &source[..before.lines()[2].full.start]);
            prop_assert_eq!(&editor.document().source()[after_line.full.end..], &source[before.lines()[2].full.end..]);
            editor.undo().unwrap();
            prop_assert_eq!(editor.document().source(), source);
        }
        for number in [1, 2, 3] {
            let mut editor = Editor::new(Document::from_text(source));
            let id = editor.document().line_id(number).unwrap();
            let edit = if number == 1 { Edit::SetField { line: id, field: Field::Number, value: value.clone() } }
                else { Edit::SetWindow { line: id, value: Some(value.clone()) } };
            editor.apply(&[edit]).unwrap();
            prop_assert!(editor.document().diagnostics().is_empty());
            if number == 2 {
                let row = editor.document().line_id(3).unwrap();
                editor.apply(&[Edit::SetWindow { line: row, value: None }]).unwrap();
            }
            let values = cells(&editor.document().generate().unwrap().bytes);
            prop_assert_eq!(&values[0][if number == 1 { 0 } else { 4 }], &value);
        }
    }
}
