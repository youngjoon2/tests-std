// Assertions unwrap expected valid UTF-8 coordinates and successful supported form inputs.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_doc::*;
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";

fn text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            Just("\r\n".to_owned()),
            Just("\n".to_owned()),
            Just("\r".to_owned()),
            Just("\"".to_owned()),
            Just(";".to_owned()),
            Just("=".to_owned()),
            Just(",".to_owned()),
            Just("\u{feff}".to_owned()),
            Just("한글😀".to_owned()),
            Just("1,1,Fake,key=0;bool=false,0,fake\n".to_owned()),
            any::<char>().prop_map(|c| c.to_string()),
        ],
        0..60,
    )
    .prop_map(|parts| parts.concat())
}
fn boundaries(source: &str) -> Vec<usize> {
    source
        .char_indices()
        .map(|(i, _)| i)
        .chain([source.len()])
        .collect()
}
fn ids(doc: &Document) -> Vec<RowId> {
    doc.rows().iter().map(|r| r.id).collect()
}
#[derive(Debug, PartialEq, Eq)]
struct CellView<'a> {
    span: Span,
    column: Option<Column>,
    decoded: Result<&'a str, Uncertainty>,
    input: Input<&'a str>,
    assumptions: &'static [Assumption],
}
fn cell_view(c: &Cell) -> CellView<'_> {
    CellView {
        span: c.span(),
        column: c.column(),
        decoded: c.decoded(),
        input: c.input(),
        assumptions: c.assumptions(),
    }
}

/// T006 8: independent parse of final bytes, compare every public structural observation except ID.
fn assert_reparsed(doc: &Document) {
    let fresh = Document::from_text(doc.source());
    assert_eq!(doc.bom(), fresh.bom());
    assert_eq!(doc.diagnostics(), fresh.diagnostics());
    let position = |id| doc.rows().iter().position(|r| r.id == id).unwrap();
    let fresh_position = |id| fresh.rows().iter().position(|r| r.id == id).unwrap();
    for (line, new) in doc.lines().iter().zip(fresh.lines()) {
        assert_eq!(
            (line.number, line.span, line.content, line.ending),
            (new.number, new.span, new.content, new.ending)
        );
        match (line.kind, new.kind) {
            (LineKind::Data(a), LineKind::Data(b)) => assert_eq!(position(a), fresh_position(b)),
            (
                LineKind::Unresolved { row: a, reason: ar },
                LineKind::Unresolved { row: b, reason: br },
            ) => {
                assert_eq!(ar, br);
                assert_eq!(position(a), fresh_position(b));
            }
            (a, b) => assert_eq!(a, b),
        }
    }
    assert_eq!(doc.lines().len(), fresh.lines().len());
    // Header has no row identities; Debug includes all fields and cell source maps.
    assert_eq!(
        format!("{:?}", doc.header()),
        format!("{:?}", fresh.header())
    );
    assert_eq!(doc.rows().len(), fresh.rows().len());
    let mut unique = std::collections::HashSet::new();
    for (row, new) in doc.rows().iter().zip(fresh.rows()) {
        assert!(unique.insert(row.id));
        assert_eq!(doc.row(row.id).unwrap().span, row.span);
        assert_eq!((row.line, row.span), (new.line, new.span));
        assert_eq!(row.tc, new.tc);
        assert_eq!(row.sequence, new.sequence);
        assert_eq!(row.window_time, new.window_time);
        assert_eq!(
            row.cells.iter().map(cell_view).collect::<Vec<_>>(),
            new.cells.iter().map(cell_view).collect::<Vec<_>>()
        );
        assert_eq!(format!("{:?}", row.params), format!("{:?}", new.params));
    }
    assert_eq!(doc.test_cases().len(), fresh.test_cases().len());
    for (case, new) in doc.test_cases().iter().zip(fresh.test_cases()) {
        assert_eq!(
            (case.number, case.assumptions, case.slots.len()),
            (new.number, new.assumptions, new.slots.len())
        );
        for (slot, new) in case.slots.iter().zip(&new.slots) {
            assert_eq!(
                (slot.sequence, slot.assumptions),
                (new.sequence, new.assumptions)
            );
            assert_eq!(
                slot.rows.iter().map(|&r| position(r)).collect::<Vec<_>>(),
                new.rows
                    .iter()
                    .map(|&r| fresh_position(r))
                    .collect::<Vec<_>>()
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512, failure_persistence: None, rng_seed: RngSeed::Fixed(0x543030365f7231),
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_raw_edits_are_local_keep_untouched_ids_and_reparse(
        source in text(), replacement in text(), a in any::<usize>(), b in any::<usize>(), with_header in any::<bool>()
    ) {
        // TS-2 ②; I1; T006 1/4/8/14. Prefix/suffix oracle is independent string slicing.
        let source = if with_header { format!("{HEADER}\n{source}") } else { source };
        let mut edit = Editor::new(Document::from_text(&source));
        let old = edit.snapshot();
        let points = boundaries(&source);
        let (a,b) = (points[a % points.len()], points[b % points.len()]);
        let span = Span { start: a.min(b), end: a.max(b) };
        edit.apply(&[Edit::Replace { span, text: replacement.clone() }]).unwrap();
        let doc = edit.document();
        prop_assert_eq!(doc.source(), format!("{}{}{}", &source[..span.start], replacement, &source[span.end..]));
        let shift = replacement.len() as isize - (span.end-span.start) as isize;
        for row in old.rows() {
            let full = old.lines()[row.line-1].span;
            let target = if full.end <= span.start { Some(full) }
            else if full.start >= span.end { Some(Span { start: full.start.checked_add_signed(shift).unwrap(), end: full.end.checked_add_signed(shift).unwrap() }) }
            else { None };
            if let Some(target) = target
                && let Some(new) = doc.rows().iter().find(|r| doc.lines()[r.line-1].span == target) {
                prop_assert_eq!(row.id, new.id);
            }
        }
        assert_reparsed(doc);
        if edit.can_undo() {
            let after = edit.snapshot();
            edit.undo().unwrap();
            prop_assert_eq!(edit.document().serialize(), old.serialize());
            prop_assert_eq!(ids(edit.document()), ids(&old));
            edit.redo().unwrap();
            prop_assert_eq!(edit.document().serialize(), after.serialize());
            prop_assert_eq!(ids(edit.document()), ids(&after));
        }
    }

    #[test]
    fn generated_form_edits_are_local_and_read_back(
        prefix in text(), suffix in text(), quoted in any::<bool>(), which in 0usize..5,
        value in proptest::collection::vec(any::<char>().prop_filter("single physical cell", |c| !matches!(c,'\r'|'\n')), 0..80)
    ) {
        // HC-146; TS-2 ②; arbitrary Unicode, malformed surrounding comments and mixed endings.
        // Encode arbitrary context into physical comments so the target boundaries remain known.
        let comment = |s: String| format!("# {}\r\n", s.replace(['\r','\n'], " fake "));
        let old = if quoted { "\"old\"" } else { "old" };
        let source = format!("\u{feff}{}{HEADER}\n1,1,Fake,key=0,0,{old}\r\n{}", comment(prefix), comment(suffix));
        let mut edit = Editor::new(Document::from_text(&source));
        let id = edit.document().rows()[0].id;
        let column = [Column::Tc, Column::Sequence, Column::Command, Column::WindowTime, Column::Description][which];
        let span = edit.document().row(id).unwrap().cell(column).unwrap().span();
        let value: String = value.into_iter().collect();
        edit.apply(&[Edit::SetCell { row: id, column, value: value.clone() }]).unwrap();
        let doc = edit.document();
        let cell = doc.row(id).unwrap().cell(column).unwrap();
        prop_assert_eq!(cell.decoded(), Ok(value.as_str()));
        prop_assert_eq!(&doc.source()[..span.start], &source[..span.start]);
        prop_assert_eq!(&doc.source()[cell.span().end..], &source[span.end..]);
        assert_reparsed(doc);
    }

    #[test]
    fn generated_params_edits_preserve_other_pairs(
        old in "[a-z0-9]{0,30}", value in "[a-z0-9한글😀;,=]{0,40}", quoted in any::<bool>()
    ) {
        // Document 02 §2 L41-44 / HC-150: only target value may change inside Params.
        let params = format!("left=0;key={old};right=false");
        let params = if quoted { format!("\"{params}\"") } else { params };
        let mut edit = Editor::new(Document::from_text(&format!("{HEADER}\r\n1,1,Fake,{params},0,fake")));
        let id = edit.document().rows()[0].id;
        let before = edit.snapshot();
        let span = before.row(id).unwrap().cell(Column::Params).unwrap().span();
        edit.apply(&[Edit::SetParamValue { row: id, index: 1, value: value.clone() }]).unwrap();
        let doc = edit.document();
        let row = doc.row(id).unwrap();
        let new = row.cell(Column::Params).unwrap().span();
        prop_assert_eq!(&doc.source()[..span.start], &before.source()[..span.start]);
        prop_assert_eq!(&doc.source()[new.end..], &before.source()[span.end..]);
        for index in [0,2] {
            prop_assert_eq!(doc.text(row.params.pairs[index].span), before.text(before.row(id).unwrap().params.pairs[index].span));
        }
        let expected = match value.as_str() { "" => Input::Empty, "0" => Input::Value(ParamValue::ZeroLiteral), "false" => Input::Value(ParamValue::FalseLiteral), _ => Input::Value(ParamValue::Text(value)) };
        prop_assert_eq!(&row.params.pairs[1].value, &expected);
        assert_reparsed(doc);
    }

    #[test]
    fn random_mixed_edit_sequences_restore_every_snapshot_and_redo(
        source in text(), operations in proptest::collection::vec((any::<usize>(),any::<usize>(),text(),any::<bool>()), 1..35)
    ) {
        // TS-2 ③; T006 8/9/11/15. Raw + form edits share one history and every ID mapping.
        let mut edit = Editor::new(Document::from_text(&format!("{HEADER}\n1,1,Fake,key=0,0,fake\n{source}")));
        let mut states = vec![edit.snapshot()];
        let mut rev = edit.revision();
        for (a,b,value,form) in operations {
            let row = edit.document().rows().iter().find(|r| r.cell(Column::Description).is_some());
            let command = if form && row.is_some() {
                Edit::SetCell { row: row.unwrap().id, column: Column::Description, value: value.replace(['\r','\n'], "") }
            } else {
                let points = boundaries(edit.document().source());
                let (a,b) = (points[a % points.len()],points[b % points.len()]);
                Edit::Replace { span: Span { start: a.min(b), end: a.max(b) }, text: value }
            };
            if edit.apply(&[command]).unwrap().changed {
                prop_assert!(edit.revision() > rev);
                rev = edit.revision();
                states.push(edit.snapshot());
            }
            assert_reparsed(edit.document());
        }
        for expected in states.iter().rev().skip(1) {
            prop_assert!(edit.undo().unwrap().changed);
            prop_assert!(edit.revision() > rev); rev = edit.revision();
            prop_assert_eq!(edit.document().serialize(), expected.serialize());
            prop_assert_eq!(ids(edit.document()), ids(expected));
        }
        prop_assert!(!edit.can_undo());
        for expected in states.iter().skip(1) {
            prop_assert!(edit.redo().unwrap().changed);
            prop_assert!(edit.revision() > rev); rev = edit.revision();
            prop_assert_eq!(edit.document().serialize(), expected.serialize());
            prop_assert_eq!(ids(edit.document()), ids(expected));
        }
        prop_assert!(!edit.can_redo());
    }
}
